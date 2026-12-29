use std::{future::Future, sync::mpsc};

use axum::{
    body::{Body, Bytes, to_bytes},
    http::{Method, Request as HttpRequest},
};
use hyper::client::conn::{http1, http2};
use hyper_util::rt::{TokioExecutor, TokioIo};
use krabpdf_server::proto::renderer_client::RendererClient;
use prost::Message;
use serde_json::{Value, json};
use tokio::{net::TcpStream, sync::oneshot, task::JoinHandle, time::timeout};
use tonic::{Code, transport::Channel};

use super::*;

const PDF_HTML: &str = "<!doctype html><h1>Worker available</h1>";
const WAITING_HTML: &str = "<!doctype html><script>while (true) {}</script>";
const LONG_RENDER_MS: u64 = 20_000;
const SHORT_RENDER_MS: u64 = 100;
const TEST_WAIT: Duration = Duration::from_secs(5);

struct TestServer {
    address: SocketAddr,
    service: PdfService,
    _task: AbortOnDrop,
}

impl TestServer {
    async fn start() -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        let service = PdfService {
            workers: Arc::new(Semaphore::new(1)),
        };
        let app = router(service.clone());
        let task = AbortOnDrop(tokio::spawn(async move {
            axum::serve(listener, app).await.unwrap();
        }));
        Self {
            address,
            service,
            _task: task,
        }
    }

    async fn grpc(&self) -> RendererClient<Channel> {
        within(RendererClient::connect(format!("http://{}", self.address)))
            .await
            .unwrap()
    }

    async fn wait_for_permits(&self, expected: usize) {
        timeout(TEST_WAIT, async {
            while self.service.workers.available_permits() != expected {
                tokio::time::sleep(Duration::from_millis(10)).await;
            }
        })
        .await
        .unwrap_or_else(|_| panic!("the server did not reach {expected} available workers"));
    }

    async fn assert_saturated(&self, grpc: &mut RendererClient<Channel>) {
        let (status, body) = rest_render(self.address, PDF_HTML, LONG_RENDER_MS).await;
        assert_eq!(status, StatusCode::TOO_MANY_REQUESTS);
        assert_http_error(&body, "render capacity exhausted");
        let error = within(grpc.render(grpc_request(PDF_HTML, LONG_RENDER_MS)))
            .await
            .unwrap_err();
        assert_eq!(error.code(), Code::ResourceExhausted);
        assert_eq!(error.message(), "render capacity exhausted");

        let (status, _) = rest_request(self.address, Method::GET, "/healthz", Body::empty()).await;
        assert_eq!(status, StatusCode::NO_CONTENT);
    }

    async fn assert_recovered(&self, grpc: &mut RendererClient<Channel>) {
        self.wait_for_permits(1).await;
        let (status, body) = rest_render(self.address, PDF_HTML, LONG_RENDER_MS).await;
        assert_eq!(status, StatusCode::OK);
        assert_pdf(&body);
        let response = within(grpc.render(grpc_request(PDF_HTML, LONG_RENDER_MS)))
            .await
            .unwrap();
        assert_pdf(&response.into_inner().pdf);
    }
}

struct AbortOnDrop(JoinHandle<()>);

impl Drop for AbortOnDrop {
    fn drop(&mut self) {
        self.0.abort();
    }
}

async fn within<F: Future>(future: F) -> F::Output {
    timeout(TEST_WAIT, future)
        .await
        .expect("test request timed out")
}

fn assert_pdf(pdf: &[u8]) {
    let pdf = lopdf::Document::load_mem(pdf).expect("recovery returned a valid PDF");
    assert_eq!(pdf.get_pages().len(), 1);
    assert!(pdf.extract_text(&[1]).unwrap().contains("Worker available"));
}

fn assert_http_error(body: &[u8], message: &str) {
    let response: Value = serde_json::from_slice(body).unwrap();
    assert_eq!(response, json!({ "error": message }));
}

fn grpc_request(html: &str, timeout_ms: u64) -> Request<proto::RenderRequest> {
    Request::new(proto::RenderRequest {
        html: html.into(),
        options: Some(proto::RenderOptions {
            timeout_ms: Some(timeout_ms),
            ..Default::default()
        }),
    })
}

async fn rest_render(address: SocketAddr, html: &str, timeout_ms: u64) -> (StatusCode, Bytes) {
    let body =
        Body::from(json!({ "html": html, "options": { "timeoutMs": timeout_ms } }).to_string());
    rest_request(address, Method::POST, "/v1/render", body).await
}

async fn rest_request(
    address: SocketAddr,
    method: Method,
    path: &str,
    body: Body,
) -> (StatusCode, Bytes) {
    within(async {
        let stream = TcpStream::connect(address).await.unwrap();
        let (mut client, connection) = http1::handshake(TokioIo::new(stream)).await.unwrap();
        // Dropping the request also closes this HTTP/1 connection, as a client disconnect would.
        let _connection = AbortOnDrop(tokio::spawn(async move {
            let _ = connection.await;
        }));
        let request = HttpRequest::builder()
            .method(method)
            .uri(path)
            .header(header::HOST, address.to_string())
            .header(header::CONTENT_TYPE, "application/json")
            .body(body)
            .unwrap();
        let response = client.send_request(request).await.unwrap();
        let status = response.status();
        let body = to_bytes(Body::new(response.into_body()), MAX_RESPONSE_BYTES)
            .await
            .unwrap();
        (status, body)
    })
    .await
}

#[tokio::test]
async fn rest_disconnect_cancels_render_and_frees_capacity_for_both_protocols() {
    let server = TestServer::start().await;
    let mut grpc = server.grpc().await;
    let request = tokio::spawn(rest_render(server.address, WAITING_HTML, LONG_RENDER_MS));
    server.wait_for_permits(0).await;
    server.assert_saturated(&mut grpc).await;

    request.abort();
    assert!(request.await.unwrap_err().is_cancelled());
    server.assert_recovered(&mut grpc).await;
}

#[tokio::test]
async fn grpc_stream_cancellation_frees_capacity_for_both_protocols() {
    let server = TestServer::start().await;
    let mut grpc = server.grpc().await;
    let mut caller = grpc.clone();
    let request = tokio::spawn(async move {
        caller
            .render(grpc_request(WAITING_HTML, LONG_RENDER_MS))
            .await
    });
    server.wait_for_permits(0).await;
    server.assert_saturated(&mut grpc).await;

    // Keep using `grpc` on the same connection after cancelling only the blocked stream.
    request.abort();
    assert!(request.await.unwrap_err().is_cancelled());
    server.assert_recovered(&mut grpc).await;
}

#[tokio::test]
async fn rest_render_timeout_returns_gateway_timeout_and_recovers() {
    let server = TestServer::start().await;
    let (status, body) = rest_render(server.address, WAITING_HTML, SHORT_RENDER_MS).await;
    assert_eq!(status, StatusCode::GATEWAY_TIMEOUT);
    assert_http_error(&body, "render deadline exceeded");
    server.assert_recovered(&mut server.grpc().await).await;
}

#[tokio::test]
async fn grpc_render_timeout_returns_deadline_exceeded_and_recovers() {
    let server = TestServer::start().await;
    let mut grpc = server.grpc().await;
    let mut request = grpc_request(WAITING_HTML, SHORT_RENDER_MS);
    // The longer client deadline cannot extend the render's own limit.
    request.set_timeout(Duration::from_secs(10));
    let error = within(grpc.render(request)).await.unwrap_err();
    assert_eq!(error.code(), Code::DeadlineExceeded);
    assert_eq!(error.message(), "render deadline exceeded");
    server.assert_recovered(&mut grpc).await;
}

#[tokio::test]
async fn grpc_timeout_header_limits_server_rendering() {
    let server = TestServer::start().await;
    // Use a transport without a client-side timeout so only the server can end this call.
    let stream = within(TcpStream::connect(server.address)).await.unwrap();
    let (mut client, connection) =
        within(http2::handshake(TokioExecutor::new(), TokioIo::new(stream)))
            .await
            .unwrap();
    let _connection = AbortOnDrop(tokio::spawn(async move {
        let _ = connection.await;
    }));
    let message = grpc_request(WAITING_HTML, LONG_RENDER_MS)
        .into_inner()
        .encode_to_vec();
    let mut body = vec![0];
    body.extend_from_slice(&(message.len() as u32).to_be_bytes());
    body.extend_from_slice(&message);
    let request = HttpRequest::post(format!(
        "http://{}/krabpdf.v1.Renderer/Render",
        server.address
    ))
    .header(header::CONTENT_TYPE, "application/grpc")
    .header(header::TE, "trailers")
    .header("grpc-timeout", format!("{SHORT_RENDER_MS}m"))
    .body(Body::from(body))
    .unwrap();
    let response = within(client.send_request(request)).await.unwrap();
    let error = Status::from_header_map(response.headers()).expect("gRPC error response");
    assert_eq!(error.code(), Code::DeadlineExceeded);
    assert_eq!(error.message(), "render deadline exceeded");
    server.assert_recovered(&mut server.grpc().await).await;
}

#[test]
fn grpc_timeout_header_accepts_protocol_units_and_rejects_malformed_values() {
    let mut request = grpc_request(PDF_HTML, LONG_RENDER_MS);
    assert_eq!(grpc_timeout(&request).unwrap(), None);
    for (header, expected) in [
        ("2H", Duration::from_secs(7_200)),
        ("3M", Duration::from_secs(180)),
        ("5S", Duration::from_secs(5)),
        ("100m", Duration::from_millis(100)),
        ("600u", Duration::from_micros(600)),
        ("42n", Duration::from_nanos(42)),
        ("0n", Duration::ZERO),
    ] {
        request
            .metadata_mut()
            .insert("grpc-timeout", header.parse().unwrap());
        assert_eq!(grpc_timeout(&request).unwrap(), Some(expected), "{header}");
    }
    for header in ["", "m", "123456789m", "+1S", "2s", "-1m", "1.5S"] {
        request
            .metadata_mut()
            .insert("grpc-timeout", header.parse().unwrap());
        assert_eq!(
            grpc_timeout(&request).unwrap_err().code(),
            Code::InvalidArgument,
            "{header}"
        );
    }
}

#[tokio::test]
async fn timeout_cancels_request_but_keeps_worker_reserved_until_render_exits() {
    let server = TestServer::start().await;
    let (started, worker_token) = oneshot::channel();
    let (release, wait_for_release) = mpsc::channel();
    let service = server.service.clone();
    let request = tokio::spawn(async move {
        let options = RenderOptions {
            timeout_ms: SHORT_RENDER_MS,
            ..Default::default()
        };
        service
            .render_with(options, None, move |_, token| {
                started
                    .send(token.clone())
                    .unwrap_or_else(|_| panic!("test worker lost its observer"));
                // Simulate a render phase that cannot stop until it returns to the caller.
                let _ = wait_for_release.recv();
                Ok(Vec::new())
            })
            .await
    });
    let token = within(worker_token).await.unwrap();
    let result = within(request).await.unwrap();
    assert!(matches!(
        result,
        Err(ServiceError::Render(RenderError::Timeout))
    ));
    assert!(token.is_cancelled());
    let mut grpc = server.grpc().await;
    server.assert_saturated(&mut grpc).await;

    release.send(()).unwrap();
    server.assert_recovered(&mut grpc).await;
}
