# Extension manifest specification

**Status: proposed draft.** The existing remote catalog JSON is not an extension manifest and does not satisfy this contract. No manifest loader currently exists.

## Goals

The manifest provides machine-readable identity, entry point, compatibility, permissions, dependencies, and contribution metadata. It is descriptive input to validation, not permission to execute. The host remains responsible for package integrity and all runtime checks.

Use UTF-8 JSON named `manifest.json` at the package root. The structural draft is in [`extension-manifest.schema.json`](extension-manifest.schema.json), with a copyable fixture in [`examples/minimal/manifest.json`](examples/minimal/manifest.json). Archive path checks, SemVer range interpretation, component validation, signatures, and permissions still require host-side validation; JSON Schema alone is not the package validator.

## Example

```json
{
  "manifest_version": 1,
  "id": "org.example.quick-notes",
  "name": "Quick Notes",
  "version": "0.1.0",
  "description": "A small example notes workspace.",
  "authors": ["Example Publisher"],
  "category": "productivity",
  "icon": "assets/icon.png",
  "host": {
    "min_version": "0.1.0",
    "api": ">=0.1.0, <1.0.0"
  },
  "entrypoint": "extension.wasm",
  "permissions": {
    "required": ["storage"],
    "optional": ["notifications"]
  },
  "dependencies": {},
  "contributes": {
    "pages": [
      { "id": "home", "title": "Quick Notes" }
    ],
    "navigation": [
      {
        "id": "home",
        "label": "Quick Notes",
        "placement": "primary",
        "page": "home",
        "icon": "notebook"
      }
    ],
    "settings": [
      { "id": "general", "title": "General", "page": "settings" }
    ],
    "commands": [],
    "search": []
  }
}
```

This package is not executable merely because the manifest names a `.wasm` entry point. The guest must target a supported API world, pass validation, be trusted, and be explicitly enabled.

## Fields

| Field | Rule |
| --- | --- |
| `manifest_version` | Required integer selecting the manifest schema; unknown versions are incompatible. |
| `id` | Required immutable reverse-domain-style ID. Use lowercase ASCII segments with dots and hyphens; publisher owns the namespace. Never derive paths without safe encoding. |
| `name`, `description` | Required bounded display text; rendered as plain text. |
| `version` | Required SemVer package version. |
| `authors` | Required non-empty list of publisher names; catalog identity/signature is authoritative for verification. |
| `category` | Required category slug from the ecosystem vocabulary; presentation labels come from host/catalog metadata. |
| `icon` | Optional package-contained asset path; must be normalized, bounded, and verified inside the archive. |
| `host.min_version` | Required SemVer lower bound on Flowspire. |
| `host.api` | Required documented API version range. |
| `entrypoint` | Required package-relative path to the component. Must resolve inside the package and target the declared API world. |
| `permissions.required` | Capabilities needed to enable the extension; user must grant them. |
| `permissions.optional` | Capabilities that stay denied until user consent. |
| `dependencies` | Map of immutable extension IDs to SemVer ranges. Resolve before activation; no silent dependency installation. |
| `contributes` | Declares pages, navigation items, settings groups, commands, and search providers. IDs are local to the extension and become namespaced by the host. |

Draft schema version 1 rejects unknown fields to catch misspellings. Future schema revisions must define how older hosts handle every new field before it is called backward compatible. Unknown permission IDs or required capabilities cause a clear incompatibility error. URLs and social links belong in catalog metadata unless the extension needs a narrowly scoped network permission.

## Package format

Proposed extension package suffix: `.flowspire-extension`, containing a ZIP-compatible archive with:

```text
manifest.json
extension.wasm
assets/...
```

The archive uses normalized relative paths only. Reject absolute paths, `..`, symlinks, duplicate entries, unexpected native executables, and extraction that escapes a versioned staging directory. Apply compressed and uncompressed size limits.

Publisher signatures are detached metadata associated with the package digest in the catalog or local trust store. A signature embedded only inside the same archive does not establish a trusted publisher. Exact signature algorithm, key distribution, revocation, and offline import rules must be frozen before ecosystem release.

## Validation order

1. Bound archive bytes and inspect paths without extracting.
2. Verify digest/signature against a trust source.
3. Parse JSON with duplicate-key rejection and validate schema version.
4. Validate ID, SemVer fields, API range, entry-point path, contributions, permissions, and dependency references.
5. Validate entry-point component imports/exports against the selected API world.
6. Check runtime compatibility and dependency graph.
7. Extract to staging and atomically commit as `installed-disabled`.

Do not activate during package parsing or installation.
