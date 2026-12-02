# ADR-0014: API Gateway and Edge Load Balancer boundary

- **Status:** Proposed
- **Date:** 2026-12-02
- **Decision owners:** Product Owner / Architecture
- **Related:** ADR-0002 (deployable boundaries), ADR-0012 (API contract and project resolution)

## Context

The foundation bootstrap (PR #1) delivered three deployable applications: Control Plane, Runtime and Worker. The Architecture Blueprint and Technical Foundation Specification require an external network entry layer that terminates TLS, performs connection-level balancing, applies edge limits and forwards only trusted proxy information. Without a dedicated gateway, Control Plane and Runtime would be forced to accept public traffic and untrusted client headers, violating the trusted-routing principle in ADR-0012.

## Decision

1. Introduce a fourth deployable application: **API Gateway** (`apps/api-gateway`). It is not a rename or subset of Control Plane.
2. Nginx is the initial edge load balancer / reverse proxy. It terminates public TLS and load-balances to one or more Gateway instances over internal HTTP.
3. The Gateway listens only on internal HTTP. Upstream destinations (Control Plane base URL, Runtime base URL) are supplied exclusively by operator configuration (environment variables). They are never derived from request Host, path parameters, query strings or client headers.
4. Trusted-proxy handling: the Gateway accepts `X-Forwarded-For`, `X-Forwarded-Proto`, `X-Forwarded-Host` and related headers only when the immediate peer IP lies inside configured trusted CIDRs. All other client-supplied forwarding headers are stripped or overwritten at the trust boundary.
5. Explicit route contract (tested):
   - `GET /healthz` — process liveness (no upstream dependency).
   - `GET /readyz` — readiness of configured required upstreams (bounded checks).
   - `/control/*` — reverse-proxied to the Control Plane upstream; the `/control` prefix is stripped before forwarding.
   - `/v1/*` — reverse-proxied to the Runtime upstream; the full path beginning with `/v1` is preserved.
   - All other paths return 404.
6. The Gateway generates (or propagates a validated) request ID, injects it into upstream requests and structured logs, enforces body-size and timeout limits, strips hop-by-hop headers, and never logs Authorization, Cookie or other credential material.
7. WebSocket / HTTP Upgrade is unsupported in this milestone and is documented as such.
8. Multiple Gateway instances may be placed behind the edge without application-code changes. The edge uses Docker DNS (or equivalent) and does not hard-code container IPs.

## Consequences

- Clear separation of edge TLS / connection balancing from application-level routing and policy.
- Control Plane and Runtime remain free of public-facing TLS and untrusted header logic.
- Operators can scale Gateways independently.
- Additional surface area (one more binary and Nginx config) must be maintained and tested.
- Future authentication, rate-limiting and tenant resolution attach at the Gateway or Control Plane boundary; they are intentionally absent from this decision.

## Alternatives considered

- **Embed reverse-proxy logic inside Control Plane** — rejected; violates single-responsibility deployable boundaries and couples management APIs to public edge concerns.
- **Skip Nginx and expose Gateway directly** — rejected for MVP; TLS termination, connection limits and multi-instance balancing are better handled by a mature edge proxy.
- **Dynamic service discovery / service mesh** — rejected as over-engineering for the foundation stage; static operator configuration plus Docker DNS is sufficient and auditable.
- **Open proxy or request-controlled upstream selection** — rejected on security grounds (SSRF).
