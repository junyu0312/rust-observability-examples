use std::sync::Arc;

use protos::rpc::account_service_client::AccountServiceClient;
use protos::rpc::account_service_server::AccountService;
use protos::rpc::*;
use tokio::sync::Mutex;
use tonic::Request;
use tonic::Response;
use tonic::Status;
use tonic::async_trait;
use tonic::transport::Channel;
use tracing::info;
use tracing::instrument;

pub struct AccountGrpcServer {
    pub client: Arc<Mutex<AccountServiceClient<Channel>>>,
}

#[async_trait]
impl AccountService for AccountGrpcServer {
    #[instrument(skip(self))]
    async fn get_account_by_id(
        &self,
        request: Request<GetAccountByIdRequest>,
    ) -> Result<Response<GetAccountByIdResponse>, Status> {
        info!(account_id = request.get_ref().id, "receive account request");

        let response = self
            .client
            .lock()
            .await
            .get_account_by_id(request)
            .await?
            .into_inner();

        Ok(Response::new(GetAccountByIdResponse {
            name: response.name,
        }))
    }
}
