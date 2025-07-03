use tokio::net::TcpListener;

use axum::{
    routing::get,
    Router,
};

#[tokio::main]
async fn main() {
    let app = Router::new().route("/", get(|| async { "hi!!! :3" }));

    let listener = TcpListener::bind("0.0.0.0:8025").await.unwrap(); //config for local listening addr
    axum::serve(listener, app).await.unwrap();
}