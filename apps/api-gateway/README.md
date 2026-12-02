# API Gateway

Dedicated network entry layer for Bekratos (see [ADR-0014](../../docs/adr/ADR-0014-api-gateway-and-edge.md)).

## Role

```
Client → Nginx (TLS, balancing) → API Gateway → Control Plane | Runtime
```

The Gateway performs validated routing, request correlation, body/time limits and trusted-proxy header handling. It does **not** implement authentication, tenant resolution or business APIs.

## Route contract

| Path | Behaviour |
|------|-----------|
| `GET /healthz` | Process liveness (no upstream dependency) |
| `GET /readyz` | Readiness of configured Control Plane and Runtime upstreams |
| `/control/*` | Proxied to Control Plane; `/control` prefix is stripped |
| `/v1/*` | Proxied to Runtime; full `/v1...` path is preserved |
| other | 404 |

WebSocket / HTTP Upgrade is **unsupported** in this milestone.

## Configuration

| Variable | Required (prod) | Default (dev) | Notes |
|----------|-----------------|---------------|-------|
| `GATEWAY_LISTEN_ADDR` | yes | `0.0.0.0:8082` | Bind address |
| `CONTROL_PLANE_UPSTREAM` | yes | `http://127.0.0.1:8080` | Must be http/https |
| `RUNTIME_UPSTREAM` | yes | `http://127.0.0.1:8081` | Must be http/https |
| `GATEWAY_CONNECT_TIMEOUT_SECS` | no | `3` | Upstream connect |
| `GATEWAY_REQUEST_TIMEOUT_SECS` | no | `30` | Full request |
| `GATEWAY_MAX_BODY_SIZE` | no | `2097152` (2 MiB) | Request body limit |
| `GATEWAY_TRUSTED_PROXIES` | no | loopback (dev only) | Comma-separated CIDRs |
| `GATEWAY_READINESS_TIMEOUT_SECS` | no | `2` | Probe timeout |
| `GATEWAY_DEVELOPMENT` / `BEKRATOS_DEV` | no | unset | Enables local defaults |
| `RUST_LOG` | no | `info` | Tracing filter |

Production starts **fail fast** when required values are missing or invalid. Upstream URLs are never taken from the request.

## Security controls

- Strict upstream allowlist (config only).
- No open-proxy / SSRF path.
- Forwarding headers accepted only from configured trusted proxy CIDRs.
- Hop-by-hop headers stripped.
- Request ID generated or validated and propagated.
- Body size and timeout enforcement.
- Access logs omit Authorization, Cookie and query strings.
- Error bodies never leak internal upstream addresses.

## Local run

```bash
export GATEWAY_DEVELOPMENT=1
cargo run -p bekratos-api-gateway
```

With the multi-instance edge stack:

```bash
docker compose up --build --scale gateway=2
curl -sS http://localhost:8080/healthz
curl -sS http://localhost:8080/control/healthz
curl -sS http://localhost:8080/v1/healthz
```

## Future integration boundary

Authentication (JWT / API keys), rate limiting and tenant/project resolution will attach at this boundary or inside Control Plane / Runtime. They are intentionally absent from BEK-T02.
