use std::time::Duration;

use common::opentelemetry::init_monitoring;
use protos::rpc::{GetAccountByIdRequest, account_service_client::AccountServiceClient};
use tokio::{task::JoinHandle, time::sleep};
use tonic::{Request, transport::Channel};
use tracing::info;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let _otel = init_monitoring(
        "http://opentelemetry-collector:4317",
        "client".to_string(),
    )?;

    let handler: JoinHandle<anyhow::Result<()>> = tokio::spawn(async {
        loop {
            let account_id = 123;

            let channel = Channel::from_static("http://server:50051")
                .connect()
                .await?;

            let mut client = AccountServiceClient::new(channel);

            let request = Request::new(GetAccountByIdRequest { id: account_id });

            let response = client.get_account_by_id(request).await?;
            info!(account_id, "response = {:?}", response.into_inner());

            sleep(Duration::from_secs(5)).await;
        }
    });

    handler.await??;

    Ok(())
}
