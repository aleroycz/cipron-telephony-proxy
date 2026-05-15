use serde::Deserialize;
use std::env;

#[derive(Debug, Clone, Deserialize)]
pub struct Config {
    pub listen_addr: String,
    pub backend_url: String,
    pub twilio: TwilioConfig,
    pub vonage: VonageConfig,
    pub internal_secret: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct TwilioConfig {
    pub enabled: bool,
    pub auth_token: String,
    pub account_sid: String,
    pub from_number: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct VonageConfig {
    pub enabled: bool,
    pub api_key: String,
    pub api_secret: String,
    pub from_number: String,
    pub application_id: String,
}

impl Config {
    pub fn from_env() -> anyhow::Result<Self> {
        Ok(Config {
            listen_addr: env::var("LISTEN_ADDR").unwrap_or_else(|_| "0.0.0.0:7070".into()),
            backend_url: env::var("BACKEND_URL")
                .unwrap_or_else(|_| "http://127.0.0.1:8080".into()),
            internal_secret: env::var("INTERNAL_SECRET")
                .unwrap_or_else(|_| "change-me-in-production".into()),
            twilio: TwilioConfig {
                enabled: env::var("TWILIO_ENABLED")
                    .map(|v| v == "true" || v == "1")
                    .unwrap_or(false),
                auth_token: env::var("TWILIO_AUTH_TOKEN").unwrap_or_default(),
                account_sid: env::var("TWILIO_ACCOUNT_SID").unwrap_or_default(),
                from_number: env::var("TWILIO_FROM_NUMBER").unwrap_or_default(),
            },
            vonage: VonageConfig {
                enabled: env::var("VONAGE_ENABLED")
                    .map(|v| v == "true" || v == "1")
                    .unwrap_or(false),
                api_key: env::var("VONAGE_API_KEY").unwrap_or_default(),
                api_secret: env::var("VONAGE_API_SECRET").unwrap_or_default(),
                from_number: env::var("VONAGE_FROM_NUMBER").unwrap_or_default(),
                application_id: env::var("VONAGE_APPLICATION_ID").unwrap_or_default(),
            },
        })
    }
}
