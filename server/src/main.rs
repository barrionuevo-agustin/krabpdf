use std::{env, io, net::SocketAddr, sync::Arc, time::Duration};

use axum::{
    Json, Router,
    extract::{DefaultBodyLimit, State},
    http::{StatusCode, header},
    response::{IntoResponse, Response},
    routing::{get, post},
};
use krabpdf::{
    CancellationToken, MAX_HTML_BYTES, PageMargins, PaperSize, RenderError, RenderOptions,
    render_cancellable,
};
use krabpdf_server::proto::{
    self,
    renderer_server::{Renderer, RendererServer},
};
use serde::{Deserialize, Serialize};
use tokio::{net::TcpListener, sync::Semaphore, time::Instant};
use tonic::{Request, Status, service::Routes};

#[cfg(test)]
mod tests;

const MAX_REQUEST_BYTES: usize = 2 * MAX_HTML_BYTES;
const MAX_RESPONSE_BYTES: usize = 32 * 1024 * 1024;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let address: SocketAddr = env::var("KRABPDF_LISTEN")
        .unwrap_or_else(|_| "127.0.0.1:8080".into())
        .parse()?;
    let workers: usize = env::var("KRABPDF_WORKERS")
        .unwrap_or_else(|_| "2".into())
        .parse()?;
    if !(1..=64).contains(&workers) {
        return Err(io::Error::other("KRABPDF_WORKERS must be between 1 and 64").into());
    }
    let service = PdfService {
        workers: Arc::new(Semaphore::new(workers)),
    };
    let listener = TcpListener::bind(address).await?;
    eprintln!("KrabPdf listening on {}", listener.local_addr()?);
    axum::serve(listener, router(service))
        .with_graceful_shutdown(shutdown())
        .await?;
    Ok(())
}

fn router(service: PdfService) -> Router {
    let grpc = RendererServer::new(service.clone())
        .max_decoding_message_size(MAX_REQUEST_BYTES)
        .max_encoding_message_size(MAX_RESPONSE_BYTES + 1024);
    Router::new()
        .route("/healthz", get(|| async { StatusCode::NO_CONTENT }))
        .route(
            "/v1/render",
            post(render_http).layer(DefaultBodyLimit::max(MAX_REQUEST_BYTES)),
        )
        .with_state(service)
        .merge(Routes::new(grpc).into_axum_router())
}

async fn shutdown() {
    #[cfg(unix)]
    {
        use tokio::signal::unix::{SignalKind, signal};
        if let Ok(mut terminate) = signal(SignalKind::terminate()) {
            tokio::select! { _ = tokio::signal::ctrl_c() => {}, _ = terminate.recv() => {} }
            return;
        }
    }
    let _ = tokio::signal::ctrl_c().await;
}

#[derive(Clone)]
struct PdfService {
    workers: Arc<Semaphore>,
}

impl PdfService {
    async fn render(
        &self,
        html: String,
        options: RenderOptions,
        client_timeout: Option<Duration>,
    ) -> Result<Vec<u8>, ServiceError> {
        self.render_with(options, client_timeout, move |options, token| {
            render_cancellable(&html, options, token)
        })
        .await
    }

    async fn render_with(
        &self,
        options: RenderOptions,
        client_timeout: Option<Duration>,
        render: impl FnOnce(&RenderOptions, &CancellationToken) -> Result<Vec<u8>, RenderError>
        + Send
        + 'static,
    ) -> Result<Vec<u8>, ServiceError> {
        let permit = Arc::clone(&self.workers)
            .try_acquire_owned()
            .map_err(|_| ServiceError::Busy)?;
        let timeout = options.render_timeout()?;
        let deadline = Instant::now() + timeout.min(client_timeout.unwrap_or(timeout));
        let cancellation = CancelOnDrop(CancellationToken::default());
        let token = cancellation.0.clone();
        let worker = tokio::task::spawn_blocking(move || {
            // A timed-out request can leave layout running until its next checkpoint.
            let _permit = permit;
            render(&options, &token)
        });
        let result = tokio::select! {
            biased;
            _ = tokio::time::sleep_until(deadline) => return Err(RenderError::Timeout.into()),
            result = worker => result.map_err(|_| ServiceError::Internal)??,
        };
        if result.len() > MAX_RESPONSE_BYTES {
            return Err(ServiceError::Render(RenderError::Limit(
                "PDF exceeds the response size limit",
            )));
        }
        Ok(result)
    }
}

struct CancelOnDrop(CancellationToken);

impl Drop for CancelOnDrop {
    fn drop(&mut self) {
        self.0.cancel();
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct HttpRequest {
    html: String,
    #[serde(default)]
    options: RenderOptions,
}

async fn render_http(
    State(service): State<PdfService>,
    Json(request): Json<HttpRequest>,
) -> Result<Response, ServiceError> {
    let pdf = service.render(request.html, request.options, None).await?;
    Ok((
        [
            (header::CONTENT_TYPE, "application/pdf"),
            (header::CACHE_CONTROL, "no-store"),
        ],
        pdf,
    )
        .into_response())
}

#[tonic::async_trait]
impl Renderer for PdfService {
    async fn render(
        &self,
        request: Request<proto::RenderRequest>,
    ) -> Result<tonic::Response<proto::RenderResponse>, Status> {
        let client_timeout = grpc_timeout(&request)?;
        let request = request.into_inner();
        let options = request
            .options
            .map_or_else(RenderOptions::default, grpc_options);
        let pdf = self
            .render(request.html, options, client_timeout)
            .await
            .map_err(ServiceError::into_status)?;
        Ok(tonic::Response::new(proto::RenderResponse { pdf }))
    }
}

fn grpc_timeout(request: &Request<proto::RenderRequest>) -> Result<Option<Duration>, Status> {
    let Some(header) = request.metadata().get("grpc-timeout") else {
        return Ok(None);
    };
    let invalid = || Status::invalid_argument("invalid grpc-timeout header");
    let header = header.to_str().map_err(|_| invalid())?;
    let (value, unit) = header.split_at(header.len().saturating_sub(1));
    if value.is_empty() || value.len() > 8 || !value.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err(invalid());
    }
    let value: u64 = value.parse().map_err(|_| invalid())?;
    let timeout = match unit {
        "H" => Duration::from_secs(value * 3_600),
        "M" => Duration::from_secs(value * 60),
        "S" => Duration::from_secs(value),
        "m" => Duration::from_millis(value),
        "u" => Duration::from_micros(value),
        "n" => Duration::from_nanos(value),
        _ => return Err(invalid()),
    };
    Ok(Some(timeout))
}

fn grpc_options(options: proto::RenderOptions) -> RenderOptions {
    let defaults = RenderOptions::default();
    RenderOptions {
        java_script: options.java_script.unwrap_or(defaults.java_script),
        timeout_ms: options.timeout_ms.unwrap_or(defaults.timeout_ms),
        ready_selector: options.ready_selector,
        paper_size: options.paper_size.map(|size| PaperSize {
            width_mm: size.width_mm,
            height_mm: size.height_mm,
        }),
        media_box_size: options.media_box_size.map(|size| PaperSize {
            width_mm: size.width_mm,
            height_mm: size.height_mm,
        }),
        content_scale: options.content_scale.unwrap_or(defaults.content_scale),
        margins: options.margins.map(|margin| PageMargins {
            top_mm: margin.top_mm,
            right_mm: margin.right_mm,
            bottom_mm: margin.bottom_mm,
            left_mm: margin.left_mm,
        }),
        snap_css_page_margins: options.snap_css_page_margins,
        max_html_bytes: None,
        footer: options.footer.map(|footer| krabpdf::PageFooter {
            text: footer.text,
            page_number_format: footer.page_number_format,
            top_inset_mm: footer.top_inset_mm,
            left_inset_mm: footer.left_inset_mm,
            right_inset_mm: footer.right_inset_mm,
        }),
    }
}

enum ServiceError {
    Busy,
    Internal,
    Render(RenderError),
}

impl From<RenderError> for ServiceError {
    fn from(error: RenderError) -> Self {
        Self::Render(error)
    }
}

#[derive(Serialize)]
struct ErrorResponse {
    error: &'static str,
}

impl ServiceError {
    fn details(&self) -> (StatusCode, tonic::Code, &'static str) {
        use tonic::Code;
        match self {
            Self::Busy => (
                StatusCode::TOO_MANY_REQUESTS,
                Code::ResourceExhausted,
                "render capacity exhausted",
            ),
            Self::Render(RenderError::InvalidInput(_)) => (
                StatusCode::BAD_REQUEST,
                Code::InvalidArgument,
                "invalid render input or options",
            ),
            Self::Render(RenderError::Limit(_)) => (
                StatusCode::PAYLOAD_TOO_LARGE,
                Code::ResourceExhausted,
                "render limit exceeded",
            ),
            Self::Render(RenderError::Timeout) => (
                StatusCode::GATEWAY_TIMEOUT,
                Code::DeadlineExceeded,
                "render deadline exceeded",
            ),
            Self::Render(RenderError::Cancelled) => (
                StatusCode::REQUEST_TIMEOUT,
                Code::Cancelled,
                "render cancelled",
            ),
            Self::Render(RenderError::NotReady | RenderError::Script(_)) => (
                StatusCode::UNPROCESSABLE_ENTITY,
                Code::FailedPrecondition,
                "document script did not finish successfully",
            ),
            Self::Render(_) | Self::Internal => (
                StatusCode::INTERNAL_SERVER_ERROR,
                Code::Internal,
                "rendering failed",
            ),
        }
    }

    fn into_status(self) -> Status {
        let (_, code, message) = self.details();
        Status::new(code, message)
    }
}

impl IntoResponse for ServiceError {
    fn into_response(self) -> Response {
        let (status, _, error) = self.details();
        (status, Json(ErrorResponse { error })).into_response()
    }
}
