use crate::state::AppState;
use anyhow::{anyhow, Result};
use serde_json::Value;

pub struct TwilioProvider;

impl TwilioProvider {
    /// Initiate an outbound PSTN call via Twilio REST API.
    pub async fn initiate_call(
        state: &AppState,
        call_id: &str,
        to_number: &str,
        twiml_url: &str,
        status_callback_url: &str,
    ) -> Result<String> {
        let cfg = &state.config.twilio;

        if !cfg.enabled {
            return Err(anyhow!("Twilio provider is not enabled"));
        }

        let url = format!(
            "https://api.twilio.com/2010-04-01/Accounts/{}/Calls.json",
            cfg.account_sid
        );

        let mut params = vec![
            ("To".to_string(), to_number.to_string()),
            ("From".to_string(), cfg.from_number.clone()),
            ("Url".to_string(), twiml_url.to_string()),
            ("Method".to_string(), "GET".to_string()),
        ];

        if !status_callback_url.is_empty() {
            params.push(("StatusCallback".to_string(), status_callback_url.to_string()));
            params.push(("StatusCallbackMethod".to_string(), "POST".to_string()));
        }

        let resp = state
            .http
            .post(&url)
            .basic_auth(&cfg.account_sid, Some(&cfg.auth_token))
            .form(&params)
            .send()
            .await?;

        if !resp.status().is_success() {
            let status = resp.status();
            let body = resp.text().await.unwrap_or_default();
            return Err(anyhow!("Twilio API error {}: {}", status, body));
        }

        let body: Value = resp.json().await?;
        let sid = body["sid"]
            .as_str()
            .ok_or_else(|| anyhow!("Twilio response missing 'sid' field"))?
            .to_string();

        tracing::info!(call_id, provider_call_id = %sid, "Twilio call initiated");
        Ok(sid)
    }

    /// Hang up a live call.
    pub async fn hangup(state: &AppState, provider_call_id: &str) -> Result<()> {
        let cfg = &state.config.twilio;

        let url = format!(
            "https://api.twilio.com/2010-04-01/Accounts/{}/Calls/{}.json",
            cfg.account_sid, provider_call_id
        );

        state
            .http
            .post(&url)
            .basic_auth(&cfg.account_sid, Some(&cfg.auth_token))
            .form(&[("Status", "completed")])
            .send()
            .await?;

        tracing::info!(provider_call_id, "Twilio call hung up");
        Ok(())
    }
}
