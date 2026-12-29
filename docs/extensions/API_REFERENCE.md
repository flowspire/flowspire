# Extension API reference

**Status: proposed, not implemented.** The interfaces below are the API design target. They are not available to extension authors yet, are not a promise of API 1.0, and do not correspond to current Rust types. The canonical machine-readable interface must be added and tested before external use.

## Design rules

- Stable, versioned host/guest interfaces; no direct access to core Rust structs or GPUI types.
- Host-mediated capabilities only. The host checks permission and quotas on every call.
- Namespaced IDs: `<extension-id>/<local-id>`.
- Declarative, bounded UI rendered by GPUI in the host.
- Plain typed records/enums and documented structured values; no arbitrary code or native callbacks crossing the boundary.
- Every operation returns a documented error category. Internal diagnostics are not guest API.

## Guest lifecycle exports

| Proposed export | Purpose | Status |
| --- | --- | --- |
| `activate` | Validate guest startup and stage contributions via host registration calls | Planned |
| `deactivate` | Stop work and release guest-owned resources | Planned |
| `render_page(page_id)` | Return a declarative document for one registered page | Planned |
| `handle_ui_event(page_id, component_id, event)` | Handle a validated user event and return a bounded document update | Planned |
| `invoke_command(command_id, arguments)` | Run one registered command | Planned |
| `search(query)` | Return bounded results for a registered search provider | Planned |

The host stages registrations until activation succeeds, and removes all contributions on deactivation/failure. Guest functions run on a managed runtime executor, never during a GPUI render call.

## Host capabilities

| Capability | Proposed operations | Permission / behavior | Status |
| --- | --- | --- | --- |
| Navigation and pages | Register page/navigation descriptors; request navigation to a registered page | No raw UI/window access; registration is validated and scoped to guest | Planned |
| Settings | Register a settings group and typed control descriptors; read/write own values | Stored outside global prefs under guest ID; host validates type/range | Planned |
| Storage | `get`, `put`, `delete`, list keys in own namespace | `storage`; JSON values with quotas; no physical paths | Planned |
| Commands | Register command metadata; host later invokes guest handler | Shortcut conflicts resolved by core; local IDs namespaced | Planned |
| Notifications | Submit category, title, body, and optional action | `notifications`; category preferences and rate limits apply | Planned |
| Search | Register provider metadata; host calls guest search and validates results | Bounded queries/results; target must be registered page | Planned |
| Theme/UI | Use semantic theme tokens and supported declarative controls | No direct GPUI or arbitrary CSS/HTML/SVG | Planned |
| Network/files/clipboard | Not in the default interface | Separate scoped permissions and mediated APIs required | Not in v1 draft |

## Declarative UI model

The first UI contract should describe a flat, bounded node list with IDs and parent IDs. The host rejects duplicate IDs, cycles, missing parents, excessive depth/count/size, unsupported node kinds, and invalid values. Initial node kinds: vertical stack, horizontal row, text, button, toggle, text input, select, separator, and spacer.

Every interactive node has a local action ID. The host sends a typed event with the page ID, component ID, event kind, and bounded value. The guest returns either a new full document or a documented patch form; choose one in the WIT prototype and keep it stable for the API major. Initial design should prefer full documents until profiling proves patches are needed.

All UI uses host-owned spacing, typography, theme, focus, accessibility, and motion settings. External image URLs and arbitrary executable renderers are outside the first API.

## Error categories

The public API should distinguish at least:

- `permission-denied`
- `not-found`
- `invalid-input`
- `quota-exceeded`
- `incompatible-api`
- `temporarily-unavailable`
- `extension-error`

User-facing messages come from host-owned translation/diagnostic surfaces. Guest strings are untrusted plain text. Detailed runtime errors are stored locally with sensitive payloads redacted.

## Contract implementation gate

Before changing the status from planned, the repository must contain:

1. Versioned WIT or another validated machine-readable contract.
2. Host-side implementation for every advertised capability.
3. Permission and resource enforcement tests.
4. Generated or maintained SDK bindings and developer docs.
5. At least one independent example extension that uses only the public contract.
6. Compatibility tests showing the declared API versions actually work.
