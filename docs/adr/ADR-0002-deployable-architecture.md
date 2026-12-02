# ADR-0002: Deployable boundaries

- Status: Proposed

## Decision
Start with three deployable Rust applications: Control Plane, Runtime and Worker. Schema, module catalog, relationship, quota and deployment capabilities are workspace crates.

## Consequences
Reduces operational overhead while preserving module boundaries. Extract a service only when scaling, isolation or ownership demands it.
