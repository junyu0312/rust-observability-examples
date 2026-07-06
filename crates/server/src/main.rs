#![deny(warnings)]

use common::opentelemetry::init_monitoring;
use protos::rpc::account_service_server::AccountServiceServer;
use tonic::transport::Server;

use crate::grpc::AccountGrpcServer;

pub mod grpc;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let _otel = init_monitoring(
        "http://opentelemetry-collector:4317",
        "server".to_string(),
    )?;

    let addr = "0.0.0.0:50051".parse()?;

    let service = AccountGrpcServer;

    println!("gRPC server listening on {}", addr);

    Server::builder()
        .add_service(AccountServiceServer::new(service))
        .serve(addr)
        .await?;

    Ok(())
}
