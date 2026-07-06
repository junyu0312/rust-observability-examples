use std::time::Duration;

use protos::rpc::{GetAccountByIdRequest, account_service_client::AccountServiceClient};
use tokio::time::sleep;
use tonic::{Request, transport::Channel};
use tracing::info;

pub async fn simple_grpc_client() -> anyhow::Result<()> {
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
}
