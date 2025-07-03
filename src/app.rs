
use anyhow::Context;
use log::LevelFilter;
use tokio::net::TcpListener;

use axum::{
    routing::get,
    Router,
};

const LISTENING_ADDR: &str = "0.0.0.0:8025";

pub async fn start() -> anyhow::Result<()> {
    pretty_env_logger::formatted_builder()
        .filter_level(LevelFilter::Info)
        .parse_env("CINNANET_LOG")
        .init();

    log::info!("Starting Cinnanet on {LISTENING_ADDR}");

    let app = Router::new().route("/", get(|| async { "hi!!! :3" }));

    let listener = TcpListener::bind(LISTENING_ADDR).await.context("Failed to start TCP server")?; //config for local listening addr
    axum::serve(listener, app).await?;

    

    Ok(())
}