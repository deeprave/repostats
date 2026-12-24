# API standards

## Current state

`repostats` has no inbound HTTP/network API. Its one outbound network path (`reqwest`, via `gix-transport`'s `http-client-reqwest-rust-tls` feature) is limited to standard git remote protocol operations, not a general-purpose API client with its own auth/pagination/retry conventions.

## Planned API

`repostats` intends to expose a directly callable Rust library API (not a network API) as its primary integration surface. The intended first consumer is a Tauri desktop application that will use this library API to scan one or more repositories and visually represent the resulting data.

Concrete conventions for that API (error types and error policy, async vs. sync surface, data shapes returned to the consumer, versioning/compatibility expectations for the library boundary) are not yet established. Record them here once that work is designed — see the ongoing public-surface narrowing work described in `tech.md` and `product.md`, and the subsystem facade pattern (`service-facades` capability record) that the library boundary already follows internally.

## Not applicable

- Authentication, pagination, rate limiting for an inbound API: not applicable, there is no inbound API.
- Retry/backoff policy for outbound calls: governed by `gix`/`gix-transport`'s own defaults for git remote operations; no project-specific override established.
