# Bekratos

Bekratos is being rebuilt as a modular, metadata-driven Backend-as-a-Service (BaaS).

## Current stage

**Foundation bootstrap** — architecture documents, Rust workspace, service skeletons, and GitHub Actions. This repository is not yet a production BaaS.

## Architecture at a glance

- **Control Plane** — platform identity, organizations, projects, environments, module catalog, configuration and release orchestration.
- **Runtime** — shared API runtime with project/environment isolation, generated CRUD endpoints and authorization.
- **Worker** — durable provisioning, migrations, deployment jobs, quota reconciliation and cleanup.
- **PostgreSQL** — authoritative platform metadata, tenant data, durable jobs and usage accounting.
- **Object storage** — S3-compatible media storage with reservation-based quota enforcement.

See [Architecture Blueprint](docs/01-architecture-blueprint.md), [Technical Foundation Specification](docs/02-technical-foundation-spec.md), and [ADRs](docs/adr/README.md).

## Repository layout

```
apps/       independently runnable Rust applications
crates/     shared domain and infrastructure libraries
docs/       architecture, specification and ADRs
.github/    CI, security, release automation and contribution templates
```

## Development

Prerequisites: Rust stable, rustfmt and Clippy (provided by rust-toolchain.toml).

```bash
cargo fmt --all -- --check
cargo check --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

Run an app:

```bash
cargo run -p bekratos-control-plane
cargo run -p bekratos-runtime
cargo run -p bekratos-worker
```

Each HTTP app exposes `GET /healthz`. These are scaffolds; readiness checks, persistence and production configuration will be added in later milestones.

## Engineering principles

1. Tenant and environment isolation are security boundaries, not conventions.
2. Module definitions and releases are versioned and immutable.
3. Cross-module composition uses typed relationships, not field copying.
4. Schema changes are planned, reviewed and migration-safe.
5. Durable jobs are resumable and idempotent.
6. AI-generated changes require tests and human approval.

## Status

See [docs/roadmap.md](docs/roadmap.md). No production deployment target or secrets are configured yet.
