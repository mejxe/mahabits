use axum::{http::Uri, response::Response};
use rust_embed::Embed;

#[derive(Embed)]
#[folder = "../frontend/dist"]
struct Assets;

pub fn frontend_handler(uri: Uri) -> Response {
    let path = uri.path().trim_start_matches("/");
    if let Some(res) = serve(path) {
        return res;
    }
    serve("index.html").unwrap_or_else(|| StatusCode::NOT_FOUND.into_response())
}

fn serve(path: &str) -> Option<Response> {
    let file = Assets::get(path)?;
    Some(
        (
            [(header::CONTENT_TYPE, file.metadata.mimetype())],
            file.data,
        )
            .into_response(),
    )
}
