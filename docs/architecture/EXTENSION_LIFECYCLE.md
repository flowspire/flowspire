# Extension lifecycle

**Status: proposed.** Current catalog and download behavior is documented in [AI_CONTEXT.md](../../AI_CONTEXT.md); the current app has no extension activation runtime.

## States

Do not represent extension state as one `installed: bool`. Discovery, bytes on disk, user intent, execution, and compatibility are different facts.

| State | Meaning |
| --- | --- |
| `available` | Catalog metadata exists; no package is claimed to be local. |
| `downloading` | A package transfer is in progress to a staging path. It is not installed or executable. |
| `downloaded` | Bytes are present in staging but have not passed package validation. |
| `installing` | Manifest, package contents, signature/trust policy, compatibility, dependencies, and permissions are being checked before commit. |
| `installed-disabled` | A valid package is committed locally, but the user has not enabled it. It is not running. |
| `enabled` | The user has opted in; host may activate it when needed. It need not currently be running. |
| `running` | Guest has passed activation and the host has registered its contributions. |
| `failed` | A validation or runtime failure prevents activation; diagnostic and recovery action are stored. |
| `incompatible` | Host or API version does not satisfy manifest constraints. The package remains inert. |
| `update-available` | A newer compatible candidate exists; currently installed version remains active until update is committed. |
| `removing` | Guest is deactivated, contributions are withdrawn, package is removed, and data-retention choice is applied. |

`enabled` and `running` must remain distinguishable. Activation may be lazy, and a stopped or failed guest may remain enabled for later retry.

## Transitions

```text
available -> downloading -> downloaded -> installing -> installed-disabled
installed-disabled -> enabled -> running
running -> enabled                 (deactivate / app shutdown)
running -> failed                  (trap / timeout / host error)
failed -> enabled                  (user retry after policy checks)
installed-disabled|enabled|running -> removing -> absent
installed-disabled|enabled|running -> update-available -> installing -> prior state
```

Every transition has a durable result, user-visible progress/error, and a cleanup path. Transition state must be committed atomically so a crash cannot leave a valid-looking half-installed package.

## Installation sequence

1. Fetch metadata and package to a staging area with bounded response sizes and a timeout.
2. Verify the catalog digest and detached publisher signature against a configured trust root. A signature authenticates the publisher and bytes; it does not prove that the code is safe.
3. Reject archive traversal, links, duplicate paths, unexpected executable formats, oversized files, malformed UTF-8/JSON, and unknown required manifest fields.
4. Validate ID, semver, API requirement, host requirement, entry point, dependency graph, and permissions.
5. Show the identity, version, publisher, requested permissions, and any required dependencies before first enablement. Required permissions not granted block enabling; optional permissions remain denied.
6. Extract to a versioned temporary directory and atomically commit the package and registry record as `installed-disabled`.
7. Activation is a separate user action or first-run choice. The host instantiates the component with only granted imports, calls activation, and records successful contributions.

No transfer or download action may invoke the extension entry point.

## Activation and contributions

On activation, the host constructs a fresh per-extension runtime context, registers capability implementations that have been granted, and invokes the guest's activation entry point. Contributions are staged first, validated together, then published atomically. If registration fails, discard the staged contributions and stop the guest.

Contribution IDs are namespaced as `<extension-id>/<local-id>`. An extension cannot replace another extension's or the core's contribution. Registration is idempotent for a given guest version and withdrawn on deactivation.

The host should activate extensions on a managed executor rather than on the GPUI render thread. A guest response is treated as untrusted data and bounded before the UI consumes it.

## Failure handling

- Catch guest traps, host capability errors, malformed replies, timeouts, and exhausted resource budgets at the runtime boundary.
- Remove that guest's navigation, commands, search provider, and notifications from active registries.
- Keep global settings and other extensions available.
- Persist a concise diagnostic with extension ID/version, stage, error category, and timestamp. Avoid recording user content or secrets.
- Offer retry, disable, update, or remove actions. Do not restart-loop a failing guest.
- Apply per-call fuel/epoch and memory limits in the runtime prototype; choose limits from measured workloads.

## Update and rollback

An update is a new installation transaction. Verify it before stopping the old version. Back up or retain the prior package until the new version activates and health checks pass. On activation failure, return to the prior package and keep the extension disabled if rollback activation also fails.

Guest data migrations must be versioned and transactional. A migration failure leaves the prior data snapshot available and the guest disabled. Never run two versions against the same writable data namespace at once.

## Uninstall and user data

Uninstall stops the guest, removes its contributions, and removes its package and registry entry. Keep extension data and settings by default, marked orphaned and unavailable, so reinstall can restore them. Offer an explicit “remove extension and its data” action with a clear irreversible-data warning. Provide export before data deletion. Neither path touches `preferences.ini` or another extension's data.

## Shutdown

The host stops accepting new work for guests, asks running guests to deactivate within a bounded interval, cancels remaining guest tasks, and records which extensions need a clean retry. A guest that ignores shutdown is stopped by runtime interruption; shutdown continues for the rest of the app.
