# cipron-telephony-proxy

Lightweight Rust reverse proxy / gateway between telephony providers (Twilio, Vonage) and the Cipron Spring Boot API.

## Architecture

```
Internet (Twilio/Vonage) → [proxy :7070] → Spring Boot :8080
Spring Boot :8080         → POST /internal/outbound → [proxy :7070] → Twilio/Vonage REST
Twilio Media Stream WS    → [proxy :7070/ws/stream/{callId}] → Spring Boot WS
```

## Routes

| Method | Path | Description |
|--------|------|-------------|
| GET | `/health` | Liveness check |
| ANY | `/api/telephony/**` | Forward provider webhooks to backend |
| GET WS | `/ws/stream/{callId}` | Proxy Twilio Media Stream to backend |
| POST | `/internal/outbound` | Initiate outbound call via provider |
| POST | `/internal/hangup` | Hang up a live call |

## Running

```bash
cp .env.example .env
# Edit .env with your credentials
source .env
cargo run --release
```

## Twilio webhook configuration

Set your Twilio webhook URLs to point at this proxy:
- **Voice webhook**: `https://proxy.cipron.eu/api/telephony/twilio/ivr/welcome`
- **Status callback**: `https://proxy.cipron.eu/api/telephony/twilio/ivr/status`
- **Media stream**: `wss://proxy.cipron.eu/ws/stream/{callSid}`
