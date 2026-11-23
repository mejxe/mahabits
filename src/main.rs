use axum::{
    Router,
    extract::{Path, Query},
    routing::get,
};
use serde::Deserialize;

#[tokio::main]
async fn main() {
    // build our application with a single route
    let app = Router::new().route("/{username}/{graph}", get(get_graph));

    // run our app with hyper, listening globally on port 3000
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

#[derive(Debug, Deserialize)]
struct GetGraphPath {
    username: String,
    graph: String,
}

#[derive(Debug, Deserialize)]
struct GetGraphQuery {
    desc: String,
}

async fn get_graph(p: Path<GetGraphPath>, q: Query<GetGraphQuery>) -> String {
    let Path(id) = p;
    dbg!(&id);
    let Query(desc) = q;
    format!(
        "username: {}/graph: {} | Query: {:?}",
        id.username, id.graph, desc.desc
    )
}
