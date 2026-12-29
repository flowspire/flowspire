# API versioning and compatibility

**Status: proposed policy.** API version 1 is not yet implemented or stable.

## Separate version axes

The platform has distinct version numbers for different compatibility concerns:

1. **Flowspire application version** — release version of the desktop host.
2. **Extension API version** — version of the public guest/host interface and supported component vocabulary.
3. **Extension package version** — SemVer version of one extension's code and behavior.
4. **Extension data schema version** — version used by that extension's stored values and migrations.
5. **Manifest schema version** — version of manifest fields and their meanings.

Do not use the Flowspire app version as a substitute for API compatibility. Do not bump an extension's package version solely to indicate a data schema unless its normal release also changes.

## Proposed compatibility rule

The manifest declares an API major/minor range and minimum host version. The runtime exposes one explicit API version selected by the host. The extension manager compares the manifest against actual supported versions before activation and reports why a package is incompatible.

- Additive optional fields and new capabilities may be introduced in a compatible minor release. Older guests do not receive new imports unless they target that version.
- Removing or changing the meaning of an existing type/function, changing serialization, or making an optional behavior required is a breaking major release.
- The host can support more than one API major during a transition, but must have an explicit compatibility adapter and tests. Do not promise this before it exists.
- The draft manifest schema is strict and rejects unknown fields to catch typos. A future schema may add an explicitly namespaced extension-metadata field with defined ignore behavior. Unknown permission IDs and required capabilities always make an extension incompatible.
- A minimum host version is a lower bound; it does not assert that every later host version works. API range remains authoritative.

WIT package/interface versioning is the likely machine-readable representation if the Wasm Component Model prototype is selected. WIT worlds explicitly state imports and exports; generated bindings can keep the Rust host adapter from hand-maintaining duplicate wire types. See the [WIT world guide](https://component-model.bytecodealliance.org/design/worlds.html) and [Wasmtime bindgen API](https://docs.wasmtime.dev/api/wasmtime/component/index.html). Final syntax and compatibility conventions must be validated in the prototype before the contract is frozen.

## Stable versus private

Public and versioned: manifest schema, WIT/API definitions, permission IDs, contribution IDs/semantics, storage encoding, lifecycle states visible to extensions, and error categories.

Private and changeable: GPUI entities, Rust struct layout, file paths, runtime internals, thread/executor choices, app navigation implementation, database layout, and marketplace UI. Extensions must not rely on these details.

## Deprecation and migration

Before removing a public API, publish a deprecation in documentation and tooling, keep the old API available for at least one declared compatibility window, add a migration guide, and provide diagnostics. A security emergency may require faster revocation; document the affected capability and recovery steps.

Data migrations are separate from API migrations. The host backs up extension-owned data and performs a migration only when the extension's versioned migration hook is implemented and approved by the extension author. On failure, roll back and keep the extension disabled.

## Compatibility testing

For each supported API major, keep fixtures for the oldest supported manifest and guest. Test package parsing, contribution registration, storage behavior, denial of missing capabilities, lifecycle cleanup, and a working example. CI must report which API and manifest versions were actually tested.
