"""Process and protocol adapters used by the benchmark runner."""

import base64
from contextlib import contextmanager
import http.client
import json
import os
from queue import Empty, Queue
import socket
import subprocess
import sys
from threading import Event, Thread
import time
from urllib.request import Request, urlopen

import psutil
import websocket


POLL_SECONDS = 0.005
TIMEOUT_SECONDS = 45
PROCESS_OPTIONS = {"creationflags": getattr(subprocess, "CREATE_NO_WINDOW", 0)}


def memory_tree(pid):
    try:
        root = psutil.Process(pid)
        processes = [root, *root.children(recursive=True)]
    except (psutil.NoSuchProcess, psutil.AccessDenied):
        return 0
    rss = 0
    for process in processes:
        try:
            rss += process.memory_info().rss
        except (psutil.NoSuchProcess, psutil.AccessDenied):
            continue
    return rss


class Sampling:
    def __init__(self, pid):
        self.pid = pid
        self.peak = 0
        self.stop = Event()
        self.thread = Thread(target=self.sample, daemon=True)

    def sample(self):
        while not self.stop.is_set():
            self.peak = max(self.peak, memory_tree(self.pid))
            self.stop.wait(POLL_SECONDS)

    def __enter__(self):
        self.thread.start()
        return self

    def __exit__(self, *_):
        self.stop.set()
        self.thread.join()


def elapsed_ms(started):
    return (time.perf_counter() - started) * 1000


def run_cli(command, output):
    started = time.perf_counter()
    with subprocess.Popen(command, stdout=subprocess.DEVNULL, stderr=subprocess.PIPE, **PROCESS_OPTIONS) as process:
        with Sampling(process.pid) as sampling:
            try:
                _, error = process.communicate(timeout=TIMEOUT_SECONDS)
                duration = elapsed_ms(started)
            except subprocess.TimeoutExpired:
                stop_process(process)
                raise
        if process.returncode:
            raise RuntimeError(f"{command[0]} exited {process.returncode}: {error.decode(errors='replace')[-1000:]}")
    return duration, sampling.peak, output.read_bytes()


def stop_process(process):
    try:
        descendants = psutil.Process(process.pid).children(recursive=True)
    except psutil.NoSuchProcess:
        descendants = []
    for child in reversed(descendants):
        try:
            child.terminate()
        except psutil.NoSuchProcess:
            pass
    if process.poll() is None:
        process.terminate()
        try:
            process.wait(timeout=5)
        except subprocess.TimeoutExpired:
            process.kill()
            process.wait(timeout=5)


@contextmanager
def worker(command, **kwargs):
    with subprocess.Popen(command, stderr=subprocess.DEVNULL, **PROCESS_OPTIONS, **kwargs) as process:
        try:
            yield process
        finally:
            stop_process(process)


def wait_for(process, probe):
    deadline = time.monotonic() + 15
    while time.monotonic() < deadline and process.poll() is None:
        try:
            value = probe()
            if value:
                return value
        except OSError:
            pass
        time.sleep(0.025)
    raise RuntimeError(f"Worker did not become ready: {process.args[0]}")


def browser_args(profile):
    args = ["--disable-gpu", f"--user-data-dir={profile}"]
    if sys.platform == "linux":
        # The benchmark runs trusted fixtures on an isolated GitHub-hosted runner.
        args.append("--no-sandbox")
    return args


class DevTools:
    def __init__(self, connection):
        self.connection = connection
        self.next_id = 0

    def call(self, method, **params):
        self.next_id += 1
        self.connection.send(json.dumps({"id": self.next_id, "method": method, "params": params}))
        while True:
            response = json.loads(self.connection.recv())
            if response.get("id") != self.next_id:
                continue
            if "error" in response:
                raise RuntimeError(response["error"])
            return response["result"]

    def render(self, html):
        self.call("Page.setDocumentContent", frameId=self.frame, html=html)
        ready = self.call(
            "Runtime.evaluate", awaitPromise=True,
            expression="""(async () => {
                if (document.readyState !== 'complete') {
                    await new Promise(resolve => window.addEventListener('load', resolve, {once: true}));
                }
                await document.fonts.ready;
                await Promise.all(Array.from(document.images, image => image.decode()));
            })()""",
        )
        if "exceptionDetails" in ready:
            raise RuntimeError(f"Chrome resources were not ready: {ready['exceptionDetails']['text']}")
        return base64.b64decode(self.call("Page.printToPDF", printBackground=True, preferCSSPageSize=True)["data"])


@contextmanager
def chrome_browser(program, profile):
    port = local_port()
    args = [program, *browser_args(profile), f"--remote-debugging-port={port}", "about:blank"]

    with worker(args, stdin=subprocess.PIPE, stdout=subprocess.DEVNULL) as process:
        def first_page():
            with urlopen(f"http://127.0.0.1:{port}/json/list", timeout=1) as response:
                return next((item["webSocketDebuggerUrl"] for item in json.load(response) if item["type"] == "page"), None)

        yield process.pid, port, wait_for(process, first_page)


def new_chrome_tab(port):
    endpoint = Request(f"http://127.0.0.1:{port}/json/new?about:blank", method="PUT")
    with urlopen(endpoint, timeout=5) as response:
        return json.load(response)["webSocketDebuggerUrl"]


@contextmanager
def chrome_tab(url):
    connection = websocket.create_connection(url, timeout=TIMEOUT_SECONDS, suppress_origin=True)
    try:
        cdp = DevTools(connection)
        cdp.frame = cdp.call("Page.getFrameTree")["frameTree"]["frame"]["id"]
        yield cdp.render
    finally:
        connection.close()


@contextmanager
def chrome_session(program, profile):
    with chrome_browser(program, profile) as (pid, _, page):
        with chrome_tab(page) as render:
            yield pid, render


def local_port():
    with socket.socket() as listener:
        listener.bind(("127.0.0.1", 0))
        return listener.getsockname()[1]


@contextmanager
def rest_server(program, workers):
    port = local_port()
    env = {**os.environ, "KRABPDF_LISTEN": f"127.0.0.1:{port}", "KRABPDF_WORKERS": str(workers)}
    with worker([program], env=env, stdout=subprocess.DEVNULL) as process:
        def healthy():
            with urlopen(f"http://127.0.0.1:{port}/healthz", timeout=1) as response:
                return response.status == 204

        wait_for(process, healthy)
        yield process.pid, port


@contextmanager
def rest_connection(port):
    connection = http.client.HTTPConnection("127.0.0.1", port, timeout=TIMEOUT_SECONDS)

    def request(body):
        connection.request("POST", "/v1/render", body, {"Content-Type": "application/json"})
        with connection.getresponse() as response:
            pdf = response.read()
            if response.status != 200 or response.getheader("Content-Type") != "application/pdf":
                raise RuntimeError(f"REST render failed: {response.status} {pdf[:200]!r}")
            return pdf

    try:
        yield request
    finally:
        connection.close()


def rest_payload(html, options=None):
    request = {"html": html}
    if options is not None:
        request["options"] = options
    return json.dumps(request, ensure_ascii=False).encode("utf-8")


@contextmanager
def server_session(program):
    with rest_server(program, 1) as (pid, port):
        with rest_connection(port) as request:
            yield pid, lambda html: request(rest_payload(html))


@contextmanager
def dotnet_session(host, project, cases):
    def read_output():
        for line in process.stdout:
            if line.startswith(("READY", "PDF ")):
                messages.put(line)
        messages.put("")

    def receive():
        try:
            message = messages.get(timeout=TIMEOUT_SECONDS)
        except Empty as error:
            raise RuntimeError(".NET worker timeout") from error
        if not message:
            raise RuntimeError(f".NET worker exited: {process.poll()}")
        return message

    args = [host, project, *(str(case.path) for case in cases)]
    with worker(args, stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True, encoding="utf-8", errors="replace") as process:
        messages = Queue()
        reader = Thread(target=read_output, daemon=True)
        reader.start()
        receive()

        def render(index):
            process.stdin.write(f"{index}\n")
            process.stdin.flush()
            _, duration, pdf = receive().split()
            return float(duration), base64.b64decode(pdf)

        yield process.pid, render


def cli_command(key, program, case, output, profile):
    if key == "krabpdf":
        return [program, "render", str(case.path), str(output)]
    if key.startswith("chrome"):
        return [program, *browser_args(profile), "--no-pdf-header-footer", f"--print-to-pdf={output}", case.path.as_uri()]
    if key == "weasyprint":
        return [program, "--quiet", str(case.path), str(output)]
    # wkhtmltopdf uses command-line geometry rather than CSS @page for this run.
    margins = [case.margin_mm] * 4 if case.key != "report" else [13, 14, 15, 14]
    edges = [item for side, margin in zip(("top", "right", "bottom", "left"), margins)
             for item in (f"--margin-{side}", f"{margin}mm")]
    return [program, "--quiet", "--encoding", "utf-8", "--disable-smart-shrinking", "--javascript-delay", "0",
            "--page-width", f"{case.width_mm}mm", "--page-height", f"{case.height_mm}mm", *edges,
            str(case.path), str(output)]
