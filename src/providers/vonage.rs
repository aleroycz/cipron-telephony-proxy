use crate::state::AppState;
use anyhow::{anyhow, Result};

pub struct VonageProvider;

impl VonageProvider {
    /// Initiate an outbound PSTN call via Vonage Voice API.
    pub async fn initiate_call(
        state: &AppState,
        call_id: &str,
        to_number: &str,
        answer_url: &str,
    ) -> Result<String> {
        let cfg = &state.config.vonage;

        if !cfg.enabled {
            return Err(anyhow!("Vonage provider is not enabled"));
        }

        let payload = serde_json::json!({
            "to": [{ "type": "phone", "number": to_number }],
            "from": { "type": "phone", "number": cfg.from_number },
            "answer_url": [answer_url],
            "answer_method": "GET"
        });

        let resp = state
            .http
            .post("https://api.nexmo.com/v1/calls")
            .basic_auth(&cfg.api_key, Some(&cfg.api_secret))
            .json(&payload)
            .send()
            .await?;

        if !resp.status().is_success() {
            let status = resp.status();
            let body = resp.text().await.unwrap_or_default();
            return Err(anyhow!("Vonage API error {}: {}", status, body));
        }

        let body: serde_json::Value = resp.json().await?;
        let uuid = body["uuid"]
            .as_str()
            .ok_or_else(|| anyhow!("Vonage response missing 'uuid'"))?
            .to_string();

        tracing::info!(call_id, provider_call_id = %uuid, "Vonage call initiated");
        Ok(uuid)
    }

    pub async fn hangup(state: &AppState, provider_call_id: &str) -> Result<()> {
        let cfg = &state.config.vonage;
        let url = format!("https://api.nexmo.com/v1/calls/{}", provider_call_id);

        state
            .http
            .put(&url)
            .basic_auth(&cfg.api_key, Some(&cfg.api_secret))
            .json(&serde_json::json!({ "action": "hangup" }))
            .send()
            .await?;

        tracing::info!(provider_call_id, "Vonage call hung up");
        Ok(())
    }
}
