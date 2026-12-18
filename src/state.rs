use redis::aio::ConnectionManager;
use tonic::transport::{Channel, Endpoint};

use crate::config::Config;

pub mod pb {
    pub mod account {
        tonic::include_proto!("account.v1");
    }
}

use pb::account::account_service_client::AccountServiceClient;

#[derive(Clone)]
pub struct AppState {
    pub config: Config,
    pub redis: ConnectionManager,
    pub account_client: AccountServiceClient<Channel>,
   
}

impl AppState {
    pub async fn new(config: Config) -> Result<Self, Box<dyn std::error::Error>> {
        let redis_client = redis::Client::open(config.redis_url.as_str())?;
        let redis = ConnectionManager::new(redis_client).await?;

        let endpoint = Endpoint::from_shared(config.account_grpc_url.clone())?
            .timeout(config.upstream_timeout)
            .connect_timeout(std::time::Duration::from_secs(3));

        // Lazy connection: gateway boots cleanly even before downstream gRPC server is up
        let channel = endpoint.connect_lazy();
        let account_client = AccountServiceClient::new(channel);

        Ok(Self {
            config,
            redis,
            account_client,
        })
    }
}