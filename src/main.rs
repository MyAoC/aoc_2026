use std::{env, io};
use tokio::net::TcpListener;
use tracing::info;
use tracing_subscriber::{EnvFilter, fmt};

mod days;
use days::*;

#[dotenvy::load]
#[tokio::main]
async fn main() -> io::Result<()> {
    day_01::solution::find_appearances();
    day_02::solution::distance_calc();

    fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .init();

    let listener = TcpListener::bind(format!(
        "{}:{}",
        env::var("HOST").expect("HOST is not set!"),
        env::var("PORT").expect("PORT is not set!")
    ))
    .await
    .expect("Failed to build TCP listener");

    loop {
        let (_socket, addr) = listener.accept().await?;
        info!("Request from: {:?}", addr);
    }

    // Screw it! I am too lazy to do the fetcher for it.
}
