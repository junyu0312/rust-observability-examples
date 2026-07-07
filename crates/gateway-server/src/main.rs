#![deny(warnings)]

use std::sync::Arc;

use common::opentelemetry::init_monitoring;
use protos::rpc::{
    account_service_client::AccountServiceClient, account_service_server::AccountServiceServer,
};
use tokio::sync::Mutex;
use tonic::transport::{Channel, Server};

use crate::grpc::AccountGrpcServer;

pub mod grpc;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let _otel = init_monitoring(
        "http://opentelemetry-collector:4317",
        "gateway-server".to_string(),
    )?;

    let addr = "0.0.0.0:50051".parse()?;

    let channel = Channel::from_static("http://backend-server:50051")
        .connect()
        .await?;

    let client = Arc::new(Mutex::new(AccountServiceClient::new(channel)));

    let service = AccountGrpcServer { client };

    println!("gRPC server listening on {}", addr);

    Server::builder()
        .add_service(AccountServiceServer::new(service))
        .serve(addr)
        .await?;

    Ok(())
}
