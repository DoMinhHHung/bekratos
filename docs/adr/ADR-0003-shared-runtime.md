# ADR-0003: Shared runtime

- Status: Proposed

## Decision
Use a shared runtime with logical project/environment isolation. Dedicated runtimes are a future tier.

## Consequences
Lower per-project cost and simpler fleet management; requires strict tenant context, RLS, rate limits and noisy-neighbor controls.
