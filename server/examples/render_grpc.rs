use std::{env, fs, io};

use krabpdf_server::proto::{RenderOptions, RenderRequest, renderer_client::RendererClient};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = env::args().skip(1).collect();
    let [endpoint, input, output, selectors @ ..] = args.as_slice() else {
        return Err(io::Error::other(
            "Usage: render_grpc <endpoint> <input.html> <output.pdf> [readySelector]",
        )
        .into());
    };
    if selectors.len() > 1 {
        return Err(io::Error::other("Expected at most one readiness selector").into());
    }
    let mut client = RendererClient::connect(endpoint.clone())
        .await?
        .max_decoding_message_size(32 * 1024 * 1024 + 1024);
    let result = client
        .render(RenderRequest {
            html: fs::read_to_string(input)?,
            options: Some(RenderOptions {
                ready_selector: selectors.first().cloned(),
                ..Default::default()
            }),
        })
        .await?
        .into_inner();
    fs::write(output, result.pdf)?;
    Ok(())
}
