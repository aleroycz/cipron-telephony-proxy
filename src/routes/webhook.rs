use crate::{state::AppState, validation::validate_twilio_signature};
use axum::{
    body::Body,
    extract::{Path, Request, State},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
};

/// Forward any /api/telephony/** request to the Spring Boot backend.
/// Called by Twilio/Vonage as webhook callbacks.
pub async fn forward(
    State(state): State<AppState>,
    Path(tail): Path<String>,
    headers: HeaderMap,
    req: Request<Body>,
) -> Response {
    let method = req.method().clone();
    let query = req.uri().query().map(|q| format!("?{}", q)).unwrap_or_default();

    // Read the full body so we can validate signature and forward
    let body_bytes = match axum::body::to_bytes(req.into_body(), 4 * 1024 * 1024).await {
        Ok(b) => b,
        Err(_) => return StatusCode::BAD_REQUEST.into_response(),
    };

    // Twilio signature validation
    if let Some(sig) = headers.get("x-twilio-signature").and_then(|v| v.to_str().ok()) {
        let auth_token = &state.config.twilio.auth_token;
        let full_url = format!("{}/api/telephony/{}{}", state.config.backend_url, tail, query);

        // Parse form body for signature check
        let params: Vec<(String, String)> =
            serde_urlencoded::from_bytes(&body_bytes).unwrap_or_default();

        if !validate_twilio_signature(auth_token, &full_url, &params, sig) {
            tracing::warn!(tail, "Twilio signature validation failed");
            return StatusCode::FORBIDDEN.into_response();
        }
    }

    let target = format!("{}/api/telephony/{}{}", state.config.backend_url, tail, query);
    tracing::debug!(target, method = %method, "Proxying webhook");

    // Forward to backend
    let mut builder = state.http.request(method.clone(), &target);

    // Forward relevant headers
    for (name, value) in &headers {
        let n = name.as_str();
        if n.starts_with("x-twilio")
            || n.starts_with("x-vonage")
            || n == "content-type"
            || n == "accept"
            || n == "user-agent"
        {
            if let Ok(v) = value.to_str() {
                builder = builder.header(name.as_str(), v);
            }
        }
    }

    builder = builder.body(reqwest::Body::from(body_bytes));

    match builder.send().await {
        Ok(resp) => {
            let status = StatusCode::from_u16(resp.status().as_u16())
                .unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);
            let content_type = resp
                .headers()
                .get("content-type")
                .and_then(|v| v.to_str().ok())
                .unwrap_or("application/octet-stream")
                .to_string();
            let body_bytes = resp.bytes().await.unwrap_or_default();

            (
                status,
                [(axum::http::header::CONTENT_TYPE, content_type)],
                body_bytes,
            )
                .into_response()
        }
        Err(e) => {
            tracing::error!(error = %e, "Failed to forward webhook to backend");
            StatusCode::BAD_GATEWAY.into_response()
        }
    }
}
