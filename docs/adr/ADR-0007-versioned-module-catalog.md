# ADR-0007: Versioned module catalog

- Status: Proposed

## Decision
Every published module version is immutable. Dependencies and incompatibilities are resolved as a graph.

## Consequences
Existing releases remain reproducible; catalog updates require compatibility metadata and migration plans.
