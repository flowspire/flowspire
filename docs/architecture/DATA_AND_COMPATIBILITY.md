# Data ownership and compatibility

**Status: proposed target rules plus current format facts.** Existing preference behavior is documented in [AI_CONTEXT.md](../../AI_CONTEXT.md).

## Ownership

| Data | Owner | Extension access |
| --- | --- | --- |
| Window, theme, density, core navigation, global shortcuts, permission grants | Core | Read only through explicit API values; no direct file access |
| Extension package and registry record | Core extension manager | None |
| Extension settings | Core settings service, namespaced by extension ID | Only the owning extension through Settings API |
| Extension records/files | Core storage service, namespaced by extension ID | Only through Storage API and granted scopes |
| Catalog metadata and package signatures | Ecosystem/catalog | Read and verify; never trusted without host validation |

Core preference data and extension-owned data must never share a mutable file or namespace.

## Preserve the existing user format

Current global settings live in `Flowspire/preferences.ini` as line-oriented `key=value` data. `Preferences::from_text` retains unknown key/value pairs and handles the legacy three-stop layout format when `layout_version=2` is absent. Supported theme, accent, layout, sidebar, and sound values remain readable. Legacy module, workflow, reminder, and shortcut values are retained as opaque key/value pairs when saving.

Keep this file and its parser while adding platform settings infrastructure. New global settings can first be added through the existing parser with explicit defaults. If a future release moves core settings into another store, read and back up the old file, map each supported field, write the new format atomically, and retain a rollback copy until the migrated value has been verified. Do not reset onboarding or overwrite saved choices during migration.

## Extension storage contract

The storage API is logical key/value access, not filesystem access. Keys are UTF-8 and relative to the calling extension. Values are structured JSON with explicit size limits and a documented encoding. The host adds the immutable extension ID namespace and performs writes atomically. Guests never receive physical paths, database handles, or directory traversal semantics.

Proposed logical separation:

```text
<app-data>/Flowspire/
  preferences.ini                 # Existing global preferences, preserved
  extensions/
    registry.json                 # Host-owned package and lifecycle metadata
    packages/<id>/<version>/      # Verified, immutable package contents
    permissions.json              # Host-owned grants by extension/scope
    data/<id>/settings.json       # Extension-owned settings values
    data/<id>/records/            # Extension-owned structured records/blobs
    data/orphaned/<id>/           # Retained data after uninstall
```

This is a logical layout proposal, not a commitment to a specific backend. Select the backend after an implementation prototype. Required semantics: namespace isolation, atomic writes, quota enforcement, backup/export, recovery from partial updates, and migration by extension ID/version. Prefer a transactional backend if file-based locking and migration become unreliable.

## Extension data migration

An extension declares its data schema version independently of the Flowspire API version. The host runs its migration transaction before activating the new package. Migration input and output are scoped to that extension; global settings and other extension namespaces are unavailable. A failed migration rolls back and disables the updated extension without deleting the prior data snapshot.

Keep a backup until the extension completes activation. Document migration code requirements in the developer API before allowing third-party migration hooks.

## Disable, update, and removal behavior

- **Disable:** stop execution, revoke active host calls and remove contributions. Keep package, settings, and data.
- **Update:** stage and validate the new version; snapshot extension data; migrate transactionally; atomically switch package; roll back the package/data snapshot on failure.
- **Uninstall:** remove package and registry records. Keep settings and data as orphaned by default so reinstall can restore them. Offer an explicit data deletion action and export first. Never modify global settings.
- **Delete extension data:** require an explicit confirmation, identify the extension and amount of data when available, and remove only its namespace.

Retained data can contain sensitive user content. The UI must explain where it remains and provide a clear way to export or permanently delete it.

## Current legacy extension files

The current app writes `installed.txt` and `<id>.package` beneath its extension directory. The boolean installed list is not proof of package validity, execution, or activation. The migration must:

1. Snapshot these files before touching them.
2. Import IDs as legacy catalog state only; do not mark a package enabled/running.
3. Validate downloaded bytes against the new package rules before promoting them.
4. Keep unrecognized/invalid files available for export or manual deletion.
5. Avoid deleting package bytes just because an ID is absent from the legacy `installed.txt`.
6. Make migration idempotent and record a migration version.

If the legacy package format cannot be validated, label it as legacy/unverified and require a fresh download. Never execute it for convenience.
