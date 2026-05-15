use crate::{
    providers::{twilio::TwilioProvider, vonage::VonageProvider},
    state::{ActiveCall, AppState},
};
use axum::{
    extract::State,
    http::{HeaderMap, StatusCode},
    response::IntoResponse,
    Json,
};
use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
pub struct OutboundCallRequest {
    pub call_id: String,
    pub to_number: String,
    pub provider: String,
    pub twiml_url: Option<String>,
    pub answer_url: Option<String>,
    pub status_callback_url: Option<String>,
}

#[derive(Serialize)]
pub struct OutboundCallResponse {
    pub success: bool,
    pub call_id: String,
    pub provider_call_id: String,
    pub provider: String,
}

pub async fn initiate(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<OutboundCallRequest>,
) -> impl IntoResponse {
    let secret = headers
        .get("x-internal-secret")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");

    if secret != state.config.internal_secret.as_str() {
        return (
            StatusCode::UNAUTHORIZED,
            Json(serde_json::json!({ "error": "unauthorized" })),
        )
            .into_response();
    }

    let result = match req.provider.to_uppercase().as_str() {
        "TWILIO" => {
            let twiml_url = req.twiml_url.unwrap_or_default();
            let callback = req.status_callback_url.unwrap_or_default();
            TwilioProvider::initiate_call(
                &state,
                &req.call_id,
                &req.to_number,
                &twiml_url,
                &callback,
            )
            .await
        }
        "VONAGE" => {
            let answer_url = req.answer_url.unwrap_or_default();
            VonageProvider::initiate_call(&state, &req.call_id, &req.to_number, &answer_url).await
        }
        p => {
            return (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({ "error": format!("unknown provider: {}", p) })),
            )
                .into_response();
        }
    };

    match result {
        Ok(provider_call_id) => {
            state.call_map.insert(
                req.call_id.clone(),
                ActiveCall {
                    call_id: req.call_id.clone(),
                    provider_call_id: provider_call_id.clone(),
                    provider: req.provider.to_uppercase(),
                },
            );

            Json(OutboundCallResponse {
                success: true,
                call_id: req.call_id,
                provider_call_id,
                provider: req.provider.to_uppercase(),
            })
            .into_response()
        }
        Err(e) => {
            tracing::error!(error = %e, "Outbound call failed");
            (
                StatusCode::BAD_GATEWAY,
                Json(serde_json::json!({ "success": false, "error": e.to_string() })),
            )
                .into_response()
        }
    }
}

#[derive(Deserialize)]
pub struct HangupRequest {
    pub call_id: String,
}

pub async fn hangup(
    State(state): State<AppState>,
    Json(req): Json<HangupRequest>,
) -> impl IntoResponse {
    let Some(active) = state.call_map.get(&req.call_id).map(|v| v.clone()) else {
        return (
            StatusCode::NOT_FOUND,
            Json(serde_json::json!({ "error": "call not found" })),
        )
            .into_response();
    };

    let result = match active.provider.as_str() {
        "TWILIO" => TwilioProvider::hangup(&state, &active.provider_call_id).await,
        "VONAGE" => VonageProvider::hangup(&state, &active.provider_call_id).await,
        _ => return StatusCode::BAD_REQUEST.into_response(),
    };

    state.call_map.remove(&req.call_id);

    match result {
        Ok(_) => Json(serde_json::json!({ "success": true })).into_response(),
        Err(e) => (
            StatusCode::BAD_GATEWAY,
            Json(serde_json::json!({ "error": e.to_string() })),
        )
            .into_response(),
    }
}
