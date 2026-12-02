# ADR-0012: API contract and project resolution

- Status: Proposed

## Decision
Generate OpenAPI and runtime validation from one versioned schema contract. Resolve project/environment from trusted hostname or scoped API key, never arbitrary client tenant headers.

## Consequences
Docs match runtime and tenant spoofing is reduced; contract versioning and trusted routing are required.
