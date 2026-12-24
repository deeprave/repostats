# Introduce subsystem service facades

## Problem

The baseline exposed global managers directly through `api.rs`, with no stable service-wrapper boundary for notifications, plugins, and queues. Call sites depended on raw global-manager access patterns, subsystem API modules re-exported more than most callers needed, and locking/initialization details were expressed inconsistently.

## Outcome

- Introduced small service facade types (`NotificationService`, `PluginService`, `QueueService`) for global notifications, plugin, and queue access.
- Standardized how shared global managers are initialized and borrowed.
- Reduced direct exposure of internal manager construction details through public API modules.
- Started `PluginService` with a narrow stable lifecycle surface; kept notification's global event-bus role explicit.
- Trimmed subsystem API exports from a minimum-first baseline.

## Boundaries

- Affected code: `src/notifications/api.rs`, `src/plugin/api.rs`, `src/queue/api.rs`, and call sites depending on global manager access.
- Governed by [ADR-0001](../../adr/ADR-0001-public-api-export-boundaries.md), [ADR-0002](../../adr/ADR-0002-plugin-facade-lifecycle-boundaries.md), and [ADR-0003](../../adr/ADR-0003-notification-manager-global-event-bus.md).
- Out of scope: replacing the underlying managers, CLI/library separation, external plugin loading.

## Capability

- New: `service-facades` — consistent service-wrapper access to global `repostats` subsystems.
