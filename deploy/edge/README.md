# Edge Load Balancer (Nginx)

This directory contains the production-minded Nginx configuration that sits in front of one or more API Gateway instances.

## Responsibilities

- Terminate public TLS (operator-supplied certificates).
- Connection-level load balancing to Gateway instances.
- Passive failure detection (connection errors / timeouts).
- Correct `X-Forwarded-*` and `X-Request-Id` propagation.
- Request body size limit and proxy timeouts.

## Multi-instance behaviour

The config uses **variable `proxy_pass`** with Docker embedded DNS (`resolver 127.0.0.11` in `nginx.conf`). Each request re-resolves the service name `gateway`, so:

```bash
docker compose up --build --scale gateway=2
```

distributes traffic across both Gateway containers without hard-coded IPs. After a container is recreated, DNS refresh picks up the new address within the resolver `valid=` window (10s).

**How to verify distribution locally**

1. Scale to two gateways and send repeated requests while logging Gateway instance identity (e.g. hostname in access logs or a temporary response header).
2. Stop one Gateway container (`docker compose stop <gateway_container>`) and confirm traffic continues via the remaining instance (passive failover; brief errors may occur until the connection fails).
3. Start it again and confirm both receive traffic after DNS refresh.

Open-source Nginx does **not** perform active health checks in this configuration. Only passive failure handling is used.

## Local development

```bash
docker compose up --build --scale gateway=2
curl -sS http://localhost:8080/healthz
curl -sS http://localhost:8080/control/healthz
curl -sS http://localhost:8080/v1/healthz
```

## Production notes

- Mount TLS certificates; do not commit private keys.
- Set `GATEWAY_TRUSTED_PROXIES` on every Gateway instance to the CIDR(s) of the Nginx layer.
- Monitor Nginx upstream status and Gateway `/readyz`.
- Active health checks require Nginx Plus or an external controller.

## Validation

```bash
nginx -t -c deploy/edge/nginx.conf
# or inside the edge container:
docker compose exec edge nginx -t
```
