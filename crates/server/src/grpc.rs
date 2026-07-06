use protos::rpc::{account_service_server::AccountService, *};
use tonic::{Request, Response, Status, async_trait};
use tracing::instrument;

pub struct AccountGrpcServer;

#[async_trait]
impl AccountService for AccountGrpcServer {
    #[instrument(skip(self))]
    async fn get_account_by_id(
        &self,
        request: Request<GetAccountByIdRequest>,
    ) -> Result<Response<GetAccountByIdResponse>, Status> {
        let id = request.into_inner().id;

        Ok(Response::new(GetAccountByIdResponse {
            name: format!("account-{}", id),
        }))
    }
}
