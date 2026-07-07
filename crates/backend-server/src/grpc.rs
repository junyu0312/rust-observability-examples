use protos::rpc::account_service_server::AccountService;
use protos::rpc::*;
use tonic::Request;
use tonic::Response;
use tonic::Status;
use tonic::async_trait;
use tracing::info;
use tracing::instrument;

pub struct AccountGrpcServer;

#[async_trait]
impl AccountService for AccountGrpcServer {
    #[instrument(skip(self))]
    async fn get_account_by_id(
        &self,
        request: Request<GetAccountByIdRequest>,
    ) -> Result<Response<GetAccountByIdResponse>, Status> {
        let account_id = request.into_inner().id;

        info!(account_id, "receive account request");

        Ok(Response::new(GetAccountByIdResponse {
            name: format!("account-{}", account_id),
        }))
    }
}
