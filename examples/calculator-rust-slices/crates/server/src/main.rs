use std::future;

use server::StartError;
use tokio::net::TcpListener;

const ADDRESS: &str = "127.0.0.1:8080";
const IN_MEMORY: &str = "sqlite::memory:";

#[tokio::main]
async fn main() -> Result<(), StartError> {
    tracing_subscriber::fmt().init();
    let url = std::env::var("DATABASE_URL").unwrap_or_else(|_| IN_MEMORY.to_owned());
    let router = server::compose(server::connect(&url).await?);
    let listener = TcpListener::bind(ADDRESS).await?;
    tracing::info!(address = ADDRESS, "listening");
    axum::serve(listener, router)
        .with_graceful_shutdown(shutdown_signal())
        .await?;
    Ok(())
}

async fn shutdown_signal() {
    tokio::select! {
        () = interrupted() => {}
        () = terminated() => {}
    }
    tracing::info!("shutting down");
}

async fn interrupted() {
    if tokio::signal::ctrl_c().await.is_err() {
        future::pending::<()>().await;
    }
}

#[cfg(unix)]
async fn terminated() {
    use tokio::signal::unix::{SignalKind, signal};
    match signal(SignalKind::terminate()) {
        Ok(mut terminate) => {
            terminate.recv().await;
        }
        Err(_) => future::pending().await,
    }
}

#[cfg(not(unix))]
async fn terminated() {
    future::pending().await
}
