# Foundation Roadmap

## M0 — Repository and engineering foundation
- [x] Rust workspace/service skeleton (initial bootstrap)
- [x] Architecture Blueprint, Technical Specification and ADR baseline
- [x] CI, dependency audit workflow and release artifact automation
- [x] Committed reproducible Cargo.lock
- [ ] Product Owner approves ADRs
- [ ] Add SQLx/migration baseline

## M1 — Control Plane
Organization, membership, project, environment, module catalog, draft revision and dependency validation.

## M2 — Metadata-driven Runtime
Field validation, typed relationships, generated CRUD/OpenAPI, customer identity and authorization.

## M3 — Storage and Usage
Upload intents, atomic quota reservation, usage ledger and reconciliation.

## M4 — Release and Migration Engine
Immutable releases, migration plan, durable worker, smoke tests and activation.

## M5 — Production Readiness
Backup/restore, observability, rate limits, threat model, load tests and chosen hosting/CD target.

MVP exclusions: payments, arbitrary user code, realtime, multi-region and dedicated runtime per project.
