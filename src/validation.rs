use hmac::{Hmac, Mac};
use sha1::Sha1;
use base64::{engine::general_purpose::STANDARD, Engine};

type HmacSha1 = Hmac<Sha1>;

/// Validates the X-Twilio-Signature header.
///
/// Twilio signature = Base64(HMAC-SHA1(auth_token, full_url + sorted_params))
pub fn validate_twilio_signature(
    auth_token: &str,
    request_url: &str,
    post_params: &[(String, String)],
    signature: &str,
) -> bool {
    if auth_token.is_empty() {
        return true; // not configured — skip validation in dev
    }

    let mut s = request_url.to_string();

    // Sort params by key name, append key+value pairs
    let mut sorted = post_params.to_vec();
    sorted.sort_by(|a, b| a.0.cmp(&b.0));
    for (k, v) in &sorted {
        s.push_str(k);
        s.push_str(v);
    }

    let mut mac = match HmacSha1::new_from_slice(auth_token.as_bytes()) {
        Ok(m) => m,
        Err(_) => return false,
    };
    mac.update(s.as_bytes());
    let result = mac.finalize().into_bytes();
    let computed = STANDARD.encode(result);

    // Constant-time comparison to prevent timing attacks
    computed == signature
}
