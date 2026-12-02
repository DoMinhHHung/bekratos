# Edge Load Balancer (Nginx)

This directory contains the production-minded Nginx configuration that sits in front of one or more API Gateway instances.

## Responsibilities

- Terminate public TLS (operator-supplied certificates).
- Connection-level load balancing to Gateway instances (`least_conn`).
- Passive failure detection (`max_fails` / `fail_timeout`).
- Correct `X-Forwarded-*` and `X-Request-Id` propagation.
- Request body size limit and proxy timeouts.

## Local development

See the root `compose.yaml` for a multi-instance demonstration:

```bash
docker compose up --build --scale gateway=2
```

Traffic enters on port 8080 (HTTP). Nginx resolves the `gateway` service via Docker DNS; scaling does not require editing the config.

## Production notes

- Mount TLS certificates; do not commit private keys.
- Set `GATEWAY_TRUSTED_PROXIES` on every Gateway instance to the CIDR(s) of the Nginx layer (or the mesh that fronts it).
- Monitor Nginx upstream status and Gateway `/readyz`.
- Active health checks require Nginx Plus or an external controller; this config uses only passive checks.

## Validation

```bash
nginx -t -c /path/to/deploy/edge/nginx.conf
```
