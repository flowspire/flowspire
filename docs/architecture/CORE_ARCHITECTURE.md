# Core architecture

**Status: proposed target architecture.** This is a contract for phased work, not a description of capabilities currently in the binary. Current facts are in [AI_CONTEXT.md](../../AI_CONTEXT.md).

## Principle

Flowspire Core is the native host and platform. Extensions own productivity features. The core owns the window, lifecycle, shared UI rules, global settings, extension registry, capability broker, and stable extension contracts. It must not contain Notes, Projects, Tasks, Focus, Calendar, or another productivity feature's data model or page implementation.

The host may expose a built-in platform page such as Extension Management or Global Settings. Such a page is platform infrastructure, not an embedded feature module.

## Three layers

### Flowspire Core

- Start the native GPUI application and manage windows.
- Load and persist global preferences.
- Discover and validate extension packages.
- Own install, enable, activation, update, deactivation, and removal transitions.
- Enforce permissions and resource limits at every host capability call.
- Render extension-contributed pages through approved GPUI-backed UI primitives.
- Maintain global navigation, commands, search aggregation, notifications, and settings infrastructure.
- Isolate extension data and settings from global preferences and from other extensions.
- Detect compatibility issues and contain extension failures.

### Extension API

This is the only supported boundary between guest code and the host. It is versioned independently from Flowspire and GPUI. The initial proposed transport is the WebAssembly Component Model with WIT interfaces. Public UI descriptions are declarative; an extension never receives a `gpui::Window`, `MainWindow`, Rust pointer, filesystem path, or internal entity.

The concrete API must be published as versioned WIT and generated SDK bindings before being called stable. The proposed capabilities are listed in [API_REFERENCE.md](../extensions/API_REFERENCE.md).

### Extension ecosystem

The ecosystem owns catalog metadata, package publication, compatibility and dependency metadata, package signatures, update discovery, and developer tooling. The marketplace is a client of this ecosystem. It is not the package trust boundary: local packages must receive the same validation, permission, and lifecycle checks as catalog packages.

## Recommended execution model

Prototype WebAssembly Components hosted by Wasmtime, with a Flowspire-owned WIT world and no default WASI filesystem, socket, environment, or process imports. This is the best first fit for a cross-platform, lightweight host API because it allows different guest languages to target a defined interface and lets the host explicitly supply capabilities. WIT worlds describe a component's imports and exports, and Wasmtime's component embedding API supports defining host functions. See the [Component Model world contract](https://component-model.bytecodealliance.org/design/worlds.html) and [Wasmtime component API](https://docs.wasmtime.dev/api/wasmtime/component/index.html).

The first prototype must measure packaged size, startup, platform availability, support diagnostics, and API ergonomics. If an acceptable footprint cannot be met, compare a separate process with structured IPC. A child process gives a clearer OS process boundary but needs platform-specific sandboxing and IPC permission enforcement. Do not switch to in-process native dynamic libraries as an escape hatch.

GPUI is private to the host. Extensions return a constrained view description (supported containers, text, standard controls, and action identifiers). The host validates that description and constructs GPUI elements. This keeps the extension contract independent from GPUI releases and makes accessibility, theme adaptation, layout bounds, and event checks host responsibilities.

## Target repository shape

Only create a directory when it owns a real contract or implementation. This is the intended direction, not a requirement to create every crate immediately:

```text
crates/
  app/                         # Native process entry point and platform startup
  ui/                          # GPUI host, shell, core pages and rendering adapters
  extension-api/               # Versioned WIT contract and generated/handwritten SDK types
  extension-host/              # Registry, lifecycle, capability broker and runtime adapter
  extension-store/             # Package validation, state transitions and persistence
docs/
  architecture/                # Core, security, lifecycle, data, navigation/settings, versioning
  extensions/                  # Author contract, manifest, API, packaging and publishing
extensions/
  examples/                    # Independently buildable extensions once the SDK works
tools/
  extension-cli/               # Scaffolding, validation, packaging and local development
```

During the transition, small responsibilities can begin in `crates/ui` if that avoids an unused abstraction. Extract a crate when the interface has multiple concrete consumers or needs an independent test boundary. Do not create placeholder crates just to match this diagram.

## Runtime ownership and trust boundary

```text
Native Flowspire process
  App + GPUI host
    Global settings / navigation / command and search registries
    Extension manager
      Manifest and package verifier
      Permission broker + resource policy
      Runtime adapter (proposed Wasmtime component host)
        Guest A: only granted host imports and A-scoped storage
        Guest B: only granted host imports and B-scoped storage
```

The extension host owns all IDs, contribution registries, permission decisions, storage namespaces, and lifecycle state. Guest input is untrusted at every boundary, including manifest strings, UI trees, events, search results, and errors. The host validates lengths, identifiers, item counts, values, and permission grants before acting.

## Migration from the current application

1. Keep `crates/app` startup and the GPUI window shell in place.
2. Introduce a core-owned extension registry alongside the existing catalog/download UI. A downloaded package is not an installed extension until validation succeeds.
3. Introduce generic navigation contributions. Preserve legacy preference values without interpreting them as active feature settings.
4. Develop Notes, Projects, Tasks, and Focus as future first-party extension contributions after extension pages can register, render, persist data, and fail without taking down the shell.
5. Keep appearance and global preferences in their current file during migration. Do not move or reinterpret user values silently.
6. Add a compatibility report and backup/rollback strategy before changing on-disk extension state.

At no migration stage should a package marked only as downloaded be loaded or executed.

## Core invariants

- The app can launch with zero third-party and zero feature extensions.
- Removing every feature extension leaves a useful shell and extension manager.
- Extensions cannot mutate global preference files or another extension's storage through the public API.
- The host validates every contributed page and item before rendering or registering it.
- Extension execution can be disabled globally and per extension.
- The host owns API compatibility decisions; a marketplace's claims are not trusted as runtime proof.
- A crash or trap is recorded against the extension and does not skip cleanup or corrupt global state.
