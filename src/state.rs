use crate::config::Config;
use dashmap::DashMap;
use reqwest::Client;
use std::sync::Arc;

#[derive(Clone)]
pub struct AppState {
    pub config: Arc<Config>,
    pub http: Client,
    /// Maps internal callId → provider call ID (for hangup routing)
    pub call_map: Arc<DashMap<String, ActiveCall>>,
}

#[derive(Debug, Clone)]
pub struct ActiveCall {
    pub call_id: String,
    pub provider_call_id: String,
    pub provider: String,
}

impl AppState {
    pub fn new(config: Config) -> Self {
        let http = Client::builder()
            .timeout(std::time::Duration::from_secs(30))
            .build()
            .expect("Failed to build HTTP client");

        AppState {
            config: Arc::new(config),
            http,
            call_map: Arc::new(DashMap::new()),
        }
    }
}
