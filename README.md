# Flowspire

**A customizable desktop workspace, built in Rust.**

Flowspire is an open-source desktop workspace project focused on a small, customizable core. Its current application provides a native desktop shell, preferences, local declarative contributions, and an extension catalog. The project is under active development; Notes, Projects, Tasks, and Focus are planned as future contributions.

> **Current extension status:** The catalog can download packages and record installation state. Flowspire does not currently load or execute extension code. The extension runtime and public API remain proposals.

## Get Flowspire

## What works today

- Native desktop window with custom minimize, maximize, restore, and close controls.
- Welcome and setup flow with persistent appearance and interface preferences.
- Sidebar navigation for Extensions, Settings, and enabled local contributions.
- Searchable extension catalog with Installed and Marketplace views.
- Extension package downloads and locally stored installation records.
- Local declarative contributions for navigation and settings metadata.

The extension catalog and local contributions do not provide a guest-code runtime. See [Phase 2 status](docs/PHASE_2_STATUS.md) for the implemented contribution scope and [the platform proposal](docs/README.md) for planned architecture.

## Technology

| Area | Technology |
| --- | --- |
| Language | Rust 2021 |
| Desktop UI | GPUI Community Edition (`gpui-ce`) |
| UI components | GPUI Kit |
| Workspace | Cargo |

## Build from source

### Requirements

- Rust **1.95 or newer**, with the stable toolchain.
- Native build dependencies required by GPUI for your operating system. See the [GPUI platform setup guidance](https://github.com/zed-industries/zed/blob/main/docs/src/development/linux.md) and the project [development guide](DEVELOPMENT.md).

### Check and launch

From the repository root:

```bash
cargo check --workspace
cargo run -p flowspire
```

### Verify changes

```bash
cargo fmt --all -- --check
cargo check --workspace
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```

GPUI uses native windowing and GPU-rendering backends. Build and verify visual behavior on the operating system you intend to use; a successful compile alone does not verify the native UI.

## Repository map

| Path | Responsibility |
| --- | --- |
| `crates/app` | Application entry point and startup |
| `crates/ui` | GPUI window, application shell, and presentation |
| `crates/contributions` | Local declarative contribution registry and lifecycle |
| `assets` | Bundled icons, sounds, brand mark, and welcome artwork |
| `scripts` | Source generators for bundled onboarding assets |
| `docs` | Proposed platform architecture and current implementation status |
| `DEVELOPMENT.md` | Build and development guidance |

## Contributing

Contributions and bug reports are welcome. Before a larger change, check [ARCHITECTURE.md](ARCHITECTURE.md) so new work matches the current implementation and crate boundaries. See [open issues](https://github.com/flowspire/flowspire/issues) for tracked work.

## License

Flowspire is distributed under the [MIT License](LICENSE). Third-party assets and dependencies may have additional license terms; see their accompanying license files and notices.
