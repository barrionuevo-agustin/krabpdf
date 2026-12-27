"""Process and protocol adapters used by the benchmark runner."""

import base64
from contextlib import contextmanager
import http.client
import json
import os
import socket
import subprocess
import sys
from threading import Event, Thread
import time
from urllib.request import Request, urlopen
from uuid import uuid4

import psutil
import websocket


POLL_SECONDS = 0.005
TIMEOUT_SECONDS = 45
PROCESS_OPTIONS = {"creationflags": getattr(subprocess, "CREATE_NO_WINDOW", 0)}


def memory_tree(pid, include_root=True):
    try:
        root = psutil.Process(pid)
        processes = root.children(recursive=True)
        if include_root:
            processes.append(root)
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
    def __init__(self, pid, include_root=True):
        self.pid = pid
        self.include_root = include_root
        self.peak = 0
        self.stop = Event()
        self.thread = Thread(target=self.sample, daemon=True)

    def sample(self):
        while not self.stop.is_set():
            self.peak = max(self.peak, memory_tree(self.pid, self.include_root))
            self.stop.wait(POLL_SECONDS)

    def __enter__(self):
        self.thread.start()
        return self

    def __exit__(self, *_):
        self.stop.set()
        self.thread.join()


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

    def render(self, html, paper_mm=None, ready_selector=None):
        self.call("Page.setDocumentContent", frameId=self.frame, html=html)
        ready = self.call(
            "Runtime.evaluate", awaitPromise=True,
            expression="""(async () => {
                if (document.readyState !== 'complete') {
                    await new Promise(resolve => window.addEventListener('load', resolve, {once: true}));
                }
                await document.fonts.ready;
                await Promise.all(Array.from(document.images, image => image.decode()));
                const selector = SELECTOR;
                if (selector && !document.querySelector(selector)) throw new Error('Document is not ready');
            })()""".replace("SELECTOR", json.dumps(ready_selector)),
        )
        if "exceptionDetails" in ready:
            raise RuntimeError(f"Chrome resources were not ready: {ready['exceptionDetails']['text']}")
        paper = {}
        if paper_mm is not None:
            width, height = paper_mm
            paper = dict(paperWidth=width / 25.4, paperHeight=height / 25.4,
                         marginTop=0, marginRight=0, marginBottom=0, marginLeft=0)
        return base64.b64decode(
            self.call("Page.printToPDF", printBackground=True, preferCSSPageSize=True, **paper)["data"]
        )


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
def http_server(command, port, health_path, **kwargs):
    with worker(command, stdout=subprocess.DEVNULL, **kwargs) as process:
        def healthy():
            with urlopen(f"http://127.0.0.1:{port}{health_path}", timeout=1) as response:
                return 200 <= response.status < 300

        wait_for(process, healthy)
        yield process.pid, port


@contextmanager
def rest_connection(port, path="/v1/render", content_type="application/json"):
    connection = http.client.HTTPConnection("127.0.0.1", port, timeout=TIMEOUT_SECONDS)

    def request(body):
        try:
            connection.request("POST", path, body, {"Content-Type": content_type})
            with connection.getresponse() as response:
                pdf = response.read()
                if response.status != 200 or response.getheader("Content-Type", "").split(";", 1)[0] != "application/pdf":
                    raise RuntimeError(f"REST render failed: {response.status} {pdf[:200]!r}")
                return pdf
        except (OSError, http.client.HTTPException) as error:
            connection.close()
            raise RuntimeError(f"REST request failed: {error}") from error

    try:
        yield request
    finally:
        connection.close()


def rest_payload(html, options=None):
    request = {"html": html}
    if options is not None:
        request["options"] = options
    return json.dumps(request, ensure_ascii=False).encode("utf-8")


def gotenberg_payload(html):
    boundary = uuid4().hex
    head = (f"--{boundary}\r\n"
            'Content-Disposition: form-data; name="files"; filename="index.html"\r\n'
            "Content-Type: text/html; charset=utf-8\r\n\r\n").encode("ascii")
    return head + html + f"\r\n--{boundary}--\r\n".encode("ascii"), f"multipart/form-data; boundary={boundary}"


def cli_command(key, program, case, output, profile):
    if key == "krabpdf":
        return [program, "render", str(case.path), str(output)]
    if key.startswith("chrome"):
        return [program, *browser_args(profile), "--no-pdf-header-footer", f"--print-to-pdf={output}", case.path.as_uri()]
    if key == "weasyprint":
        return [program, "--quiet", str(case.path), str(output)]
    if key == "sghtmltopdf":
        return [program, str(case.path), "-o", str(output)]
    if key == "html2pdf":
        return [program, str(case.path), str(output)]
    if key == "pdfpecker":
        return [program, "convert", str(case.path), "-o", str(output)]
    raise ValueError(f"Unknown CLI engine: {key}")
