# Flowspire platform documentation

This documentation is the architectural handoff for turning Flowspire into an extension host. It separates design decisions from current implementation so a developer can use it without mistaking a proposal for a working feature.

## Status

**Phase 1: architecture contract (proposed).** These documents define the target boundary and initial public contract. They do not mean the repository already has a guest-code runtime, guest-driven navigation or settings, permission prompts, or isolated extension storage. The app does have a separate local declarative contribution prototype; its implemented scope is described in [Phase 2 status](PHASE_2_STATUS.md) and [AI_CONTEXT.md](../AI_CONTEXT.md).

No extension API should be advertised as stable until a versioned machine-readable interface, host implementation, compatibility tests, and a working example ship together. Proposed contract changes in this directory require review before that point.

Notes, Projects, Tasks, and Focus are intended as future extension contributions. The current shell has no built-in feature destinations for them.

See [Phase 2 implementation status](PHASE_2_STATUS.md) for the local declarative registry prototype and remaining work.

## Architecture

- [Design guide](DESIGN_GUIDE.md) — visual direction and conventions for the native interface.

- [Core architecture](architecture/CORE_ARCHITECTURE.md) — platform responsibilities, private/public boundaries, target repository shape, and migration from today's shell.
- [Extension lifecycle](architecture/EXTENSION_LIFECYCLE.md) — distinct discovery, install, enable, run, update, failure, and uninstall states.
- [Security model](architecture/SECURITY_MODEL.md) — threat model, Wasm recommendation, permissions, integrity, and failure limits.
- [Data and compatibility](architecture/DATA_AND_COMPATIBILITY.md) — ownership, persistence, uninstall retention, and migration rules.
- [Navigation and settings](architecture/NAVIGATION_AND_SETTINGS.md) — dynamic contributions and the boundary between global and extension settings.
- [API versioning](architecture/API_VERSIONING.md) — compatibility policy for host, API, manifests, and extension data.

## Extension author contract

- [Manifest specification](extensions/MANIFEST_SPECIFICATION.md) — proposed manifest, package contents, and validation rules.
- [API reference](extensions/API_REFERENCE.md) — proposed host capabilities and guest entry points, each marked by implementation status.
- [Draft JSON Schema](extensions/extension-manifest.schema.json) and [manifest example](extensions/examples/minimal/manifest.json) — review fixtures only; neither is an installable extension yet.

## Implementation rule

When a phase implements one of these contracts, update its status, add the implementation and tests, provide a working example, and revise the root `AI_CONTEXT.md`. Keep a proposal explicitly marked as planned until all of those parts exist.
