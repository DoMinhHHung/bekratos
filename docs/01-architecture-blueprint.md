# Architecture Blueprint

**Status:** Proposed foundation baseline · **Version:** 0.1.0

## Product shape

Bekratos is a Business-Module-driven Backend Generation Platform. Users compose versioned business modules, configure fields and typed relationships, preview an API/schema contract, then deploy an immutable release.

## Domain hierarchy

`User → Organization → Project → Environment → Configuration Revision → Release`

- Organization owns membership and billing scope.
- Project is one logical backend.
- Environment separates development, staging and production data/configuration.
- Configuration revision is mutable draft state.
- Release is immutable, validated and deployable.

## Logical architecture

```
Developer / Client
       |
   Edge / TLS
       |
  Control Plane API -------- PostgreSQL (platform metadata)
       |                    PostgreSQL (tenant records, MVP shared tables)
       |                    Object Storage (media)
       v
 Durable Job + Outbox
       |
     Worker -------- Migration / provisioning / reconciliation
       |
       v
 Shared Runtime ---- Project + Environment + Active Release resolution
       |
 Generated API ---- Validation / AuthN / AuthZ / tenant-safe data access
```

## Deployable units (MVP)

1. **Control Plane** — platform-facing management APIs and configuration.
2. **Runtime** — shared data-plane HTTP API for configured projects.
3. **Worker** — durable asynchronous jobs and maintenance.

Domain capabilities remain Rust workspace crates until operational evidence justifies independent services. Do not create one microservice per module or CRUD entity.

## Core engines

- Module Catalog and dependency resolver.
- Schema/field metadata engine.
- Typed relationship engine.
- API contract/OpenAPI generator.
- Authorization policy engine.
- Release and migration planner.
- Quota/accounting engine.

## Tenant/environment isolation

Every tenant-owned row is scoped by `organization_id`, `project_id` and where applicable `environment_id`. Runtime context is resolved from trusted host/API-key configuration. Database constraints and RLS provide defense in depth; application filters alone are insufficient.

MVP uses shared PostgreSQL tables and JSONB custom attributes. Cross-entity relationships remain relational with project/environment-safe constraints. Physical per-project databases are a later tier, not the default.

## Release lifecycle

`Draft → Validated → Planned → Applying → SmokeTesting → Active`

Failure states include `Failed` and `NeedsRecovery`. Keep the currently active release serving while a candidate is being prepared whenever migration compatibility permits. Releases are immutable; editing creates a new revision.

## Design principles

- API contracts are generated from validated metadata and versioned.
- Custom fields are typed, bounded and validated; never arbitrary SQL.
- Relationships are explicit and carry cardinality/delete semantics.
- Migration changes are classified and previewed.
- Jobs are durable, idempotent, resumable and observable.
- Secrets are scoped and never included in generated client configuration.
- Shared runtime is the default; dedicated resources can be a later plan.

## Explicit non-goals for MVP

Payment orchestration, arbitrary user code, multi-region, realtime, dedicated runtime per project, full visual workflow builder and unrestricted schema DDL.
