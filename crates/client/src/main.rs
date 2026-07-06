#![deny(warnings)]

use common::opentelemetry::init_monitoring;
use tokio::task::JoinHandle;

use simple_grpc_client::simple_grpc_client;

pub mod simple_grpc_client;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let _otel = init_monitoring("http://opentelemetry-collector:4317", "client".to_string())?;

    let handler: JoinHandle<anyhow::Result<()>> =
        tokio::spawn(async { simple_grpc_client().await });

    handler.await??;

    Ok(())
}
