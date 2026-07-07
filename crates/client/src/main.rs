#![deny(warnings)]

use clap::Parser;
use clap::Subcommand;
use protos::rpc::GetAccountByIdRequest;
use protos::rpc::account_service_client::AccountServiceClient;
use tonic::Request;
use tonic::transport::Channel;

#[derive(Parser)]
#[command(name = "myapp")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    SimpleGrpcCall { account: i64 },
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();

    let channel = Channel::from_static("http://localhost:50051")
        .connect()
        .await?;

    let mut client = AccountServiceClient::new(channel);

    match cli.command {
        Commands::SimpleGrpcCall { account } => {
            let request = Request::new(GetAccountByIdRequest { id: account });

            let response = client.get_account_by_id(request).await?;
            println!("{response:?}");
        }
    }

    Ok(())
}
