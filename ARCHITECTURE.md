# Flowspire Architecture

Flowspire is a Rust desktop application built with GPUI. The current codebase is an application shell with an extension catalog/downloader and a local declarative contribution registry. Guest execution remains unavailable. The target direction is a small platform core whose feature pages are supplied by extensions.

For the full source tree, current feature status, persistence details, and module ownership, see [AI_CONTEXT.md](AI_CONTEXT.md).

The proposed platform contract is indexed in [docs/README.md](docs/README.md). It is explicitly a design proposal; the public guest API, permission infrastructure, storage isolation, and guest activation remain unimplemented. Local metadata navigation is available.

## Workspace

- `crates/app`: executable entry point and application startup.
- `crates/contributions`: local descriptor discovery and registry.
- `crates/ui`: GPUI application lifecycle, custom window frame, navigation, and extension management.

## UI organisation

- `window.rs`: application lifecycle, root window, custom window controls, and sidebar layout.
- `navigation/`: primary and contextual sidebar navigation.
- `extensions.rs`: remote extension catalog loading, local installation state, and management interface.

The UI crate owns the currently implemented presentation and interaction logic. Add reusable components when they have more than one real consumer. Add feature modules and supporting domain, persistence, or platform layers alongside working feature implementations rather than maintaining unused placeholder crates.

## Framework

The UI uses GPUI Community Edition (`gpui-ce`), its platform adapter (`gpui_ce_platform`), and GPUI Kit. Keep these packages on compatible releases and verify changes with the native application.

## Verification

Run `cargo fmt --all -- --check`, `cargo check --workspace`, and `cargo test --workspace`. Run the desktop application on each supported OS before claiming visual or platform verification.
