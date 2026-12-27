use axum::{
    Router,
    http::header,
    response::{Html, IntoResponse},
    routing::get,
};

use crate::AppState;

async fn doc_scalar_page() -> Html<&'static str> {
    Html(include_str!("docs.html"))
}
async fn openapi() -> impl IntoResponse {
    (
        [(header::CONTENT_TYPE, "application/yaml")],
        include_str!("../api.yaml"),
    )
}

pub fn docs_rotuer() -> Router<AppState> {
    let router = Router::new()
        .route("/openapi.yaml", get(openapi))
        .route("/", get(doc_scalar_page));
    router
}
