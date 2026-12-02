# Bekratos

Bekratos is being rebuilt as a modular, metadata-driven Backend-as-a-Service (BaaS).

## Current stage

**Foundation + network entry layer** — architecture documents, Rust workspace, service skeletons, API Gateway, Nginx edge, and GitHub Actions. This repository is not yet a production BaaS.

## Architecture at a glance

```
External Client
      |
      v
Edge Load Balancer / Reverse Proxy (Nginx)
      |  TLS termination
      |  connection-level balancing
      |  edge limits / proxy headers
      v
API Gateway (Rust + Axum)
      |  validated routing
      |  request correlation
      |  timeout / body limits
      |  trusted proxy handling
      v
  +-------------------+--------------------+
  |                   |                    |
Control Plane       Runtime              Worker
```

- **Edge (Nginx)** — public TLS termination and load balancing to Gateway instances.
- **API Gateway** — dedicated routing, limits, request IDs and trusted-proxy handling (see [ADR-0014](docs/adr/ADR-0014-api-gateway-and-edge.md)).
- **Control Plane** — platform identity, organizations, projects, environments, module catalog, configuration and release orchestration.
- **Runtime** — shared API runtime with project/environment isolation, generated CRUD endpoints and authorization.
- **Worker** — durable provisioning, migrations, deployment jobs, quota reconciliation and cleanup.
- **PostgreSQL** — authoritative platform metadata, tenant data, durable jobs and usage accounting.
- **Object storage** — S3-compatible media storage with reservation-based quota enforcement.

See [Architecture Blueprint](docs/01-architecture-blueprint.md), [Technical Foundation Specification](docs/02-technical-foundation-spec.md), and [ADRs](docs/adr/README.md).

## Repository layout

```
apps/           independently runnable Rust applications
  api-gateway/  network entry layer
  control-plane/
  runtime/
  worker/
crates/         shared domain and infrastructure libraries
deploy/         edge Nginx configuration and Docker assets
docs/           architecture, specification and ADRs
.github/        CI, security, release automation and contribution templates
```

## Development

Prerequisites: Rust stable, rustfmt and Clippy (provided by rust-toolchain.toml).

```bash
cargo fmt --all -- --check
cargo check --workspace --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo deny check
```

Run an app:

```bash
export GATEWAY_DEVELOPMENT=1
cargo run -p bekratos-api-gateway
cargo run -p bekratos-control-plane
cargo run -p bekratos-runtime
cargo run -p bekratos-worker
```

Multi-instance edge demonstration:

```bash
docker compose up --build --scale gateway=2
curl -sS http://localhost:8080/healthz
curl -sS http://localhost:8080/control/healthz
curl -sS http://localhost:8080/v1/healthz
```

## Engineering principles

1. Tenant and environment isolation are security boundaries, not conventions.
2. Module definitions and releases are versioned and immutable.
3. Cross-module composition uses typed relationships, not field copying.
4. Schema changes are planned, reviewed and migration-safe.
5. Durable jobs are resumable and idempotent.
6. AI-generated changes require tests and human approval.
7. Network trust boundaries (edge → gateway → upstream) are explicit and tested.

## Status

See [docs/roadmap.md](docs/roadmap.md). No production deployment target or secrets are configured yet.
