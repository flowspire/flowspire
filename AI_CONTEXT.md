# Flowspire project context

This document is a handoff map for people and AI assistants working in this repository. It explains the current code, the boundaries between modules, and what is implemented today. It is a guide, not a substitute for reading the relevant source: if the code and this document disagree, trust the code and update this document when the difference matters.

## What Flowspire is

Flowspire is a native desktop workspace written in Rust. It uses GPUI Community Edition for its interface and Cargo for its workspace. Its longer-term direction is a small host for user-selected productivity extensions.

The checked-in product is an evolving application shell. It has a custom window frame, a first-run welcome and setup flow, persistent preferences, basic navigation, and an extension catalog. Notes, Projects, Tasks, and Focus are intended as future extension contributions. Settings lists registered extension settings.

## Repository map

```text
.
├── AGENTS.md                         # Instructions automatically useful to AI contributors
├── .agents/skills/                   # Upstream skills installed for future contributors
│   ├── frontend-design/SKILL.md      # Visual design guidance
│   ├── how/, architect/, tdd/        # Upstream pstack engineering workflows
│   ├── verify-flowspire/             # Local native verification instructions
│   └── design-pattern-advisor/SKILL.md # Evidence-based pattern and extension-point choices
├── skills-lock.json                 # Skills CLI source and revision records
├── AI_CONTEXT.md                     # This project map and behavior guide
├── ARCHITECTURE.md                   # Short architecture summary
├── DEVELOPMENT.md                    # Build, run, and verification commands
├── docs/AGENT_WORKFLOW.md            # Change workflow and feature verification map
├── LICENSE                           # PolyForm Noncommercial 1.0.0 terms for Flowspire-owned code
├── docs/                             # Proposed platform and extension contracts (Phase 1)
│   ├── README.md                     # Documentation status and index
│   ├── architecture/                 # Core, security, lifecycle, data, UI and versioning
│   └── extensions/                   # Proposed manifest and public API reference
├── Cargo.toml                        # Workspace members, shared GPUI versions, profiles
├── Cargo.lock                        # Locked Rust dependency graph
├── .gitignore                        # Ignores Cargo's target/ output and PDB files
├── .github/
│   └── workflows/                    # CI checks and manually started stable/beta releases
├── assets/
│   ├── flowspire-mark.svg            # Brand mark
│   ├── flowspire.ico.base64          # Windows app icon source embedded by build.rs
│   ├── welcome-cosmos.png            # Bundled welcome-screen background
│   ├── icons/                        # Fluent UI SVGs and their license/readme
│   └── sounds/                       # Bundled onboarding WAV effects
├── crates/
│   ├── app/                          # Binary entry point and platform startup glue
│   │   ├── Cargo.toml
│   │   ├── build.rs                  # Generates/embeds Windows icon and version resource
│   │   └── src/
│   │       ├── main.rs               # Process entry point and top-level error reporting
│   │       └── application.rs        # Starts the UI crate's ApplicationWindow
│   ├── contributions/              # Local declarative descriptor registry and lifecycle
│   └── ui/                           # GPUI app lifecycle, UI state, and presentation
│       ├── Cargo.toml
│       └── src/
│           ├── lib.rs                # Declares UI modules and public window/navigation API
│           ├── window.rs             # App startup, MainWindow state, root layout and chrome
│           ├── workspace_bar.rs      # Workspace tabs, destination history, and search
│           ├── workspaces.rs         # Named workspace switching and saved tab histories
│           ├── navigation/
│           │   ├── mod.rs            # Re-exports Navigation
│           │   └── view.rs           # Primary rail and contextual navigation panel
│           ├── onboarding.rs         # Four setup steps and reusable setup controls
│           ├── welcome.rs            # Welcome screen, transition, brand and setup buttons
│           ├── preferences.rs        # Preference defaults, file format, loading and saving
│           ├── contributions.rs      # Local contribution management and settings views
│           ├── extensions.rs         # Catalog, search, detail, download and install state
│           ├── design.rs             # Shared colors and corner radii
│           ├── motion.rs             # Reads the OS reduce-motion preference
│           └── onboarding_sound.rs   # WAV playback and onboarding sound selection
└── scripts/
    ├── generate-onboarding-sounds.rs # Regenerates bundled onboarding WAV files
    └── generate-welcome-background.mjs # Regenerates the bundled welcome PNG
```

Cargo's generated `target/` directory is ignored and is not source. There are currently no backend, database, network service, migrations directory, guest runtime, or separate productivity feature crates.

Flowspire's source is available under the PolyForm Noncommercial License 1.0.0. This is not an OSI-approved open-source license. It applies only to Flowspire-owned material; third-party assets and dependencies keep their own license terms. The license does not assign contributor copyrights to Flowspire.

The new [`docs/`](docs/README.md) directory is a **proposed architecture contract**, not evidence that these interfaces are implemented. It recommends evaluating WebAssembly Components with a host-owned declarative UI, but the runtime has not been selected or integrated. The proposed API must remain marked planned until a machine-readable interface, host enforcement, tests, and an independent example exist.

## Workspace and dependencies

The root `Cargo.toml` defines a three-member workspace using resolver 2, Rust edition 2021, and Rust 1.95 or newer. Shared workspace dependencies pin compatible GPUI Community Edition 0.3 packages:

| Package | Role |
| --- | --- |
| `flowspire` (`crates/app`) | `Flowspire` executable, startup and Windows resource embedding |
| `flowspire-contributions` (`crates/contributions`) | Local descriptor discovery, registry and contribution lifecycle |
| `flowspire-ui` (`crates/ui`) | UI library and application behavior |
| `gpui` | UI framework (`gpui-ce`) |
| `gpui_platform` | Native application adapter (`gpui_ce_platform`) |
| `gpui_kit` | Shared components and theme support (`gpui_ce_kit`) |

The UI crate also uses `anyhow` for errors, `futures` for async/thread bridging, `reqwest` with blocking and Rustls features for extension HTTP requests, `rodio` with WAV support for onboarding sounds, and `serde_json` for catalog parsing. The app crate uses `base64` and `embed-resource` in its build script for the Windows icon and version resources.

GPUI uses native windowing and GPU rendering. The development guide points to the platform-specific prerequisites; builds and visual behavior need native checks on the target operating system.

## Startup and state flow

1. `crates/app/src/main.rs` calls `application::run()` and prints an error if startup returns one. In non-debug Windows builds, it selects the Windows GUI subsystem.
2. `application.rs` delegates to `flowspire_ui::window::ApplicationWindow::run()`.
3. `ApplicationWindow` configures GPUI with the extension HTTP client, reads the OS reduce-motion setting, initializes GPUI Kit, and opens a titlebar-less, resizable window. The initial size is 1120×720 and the minimum is 760×500.
4. `MainWindow::new` loads `Preferences`, builds `Navigation`, creates layout slider state and the `ExtensionsPage`, and initializes welcome state. The catalog is requested when the marketplace or onboarding extensions step is first shown.
5. `MainWindow::render` selects the welcome, setup, extension, or empty content surface and builds the custom window chrome and sidebars.

`MainWindow` is the central owner of app-level preferences and shell state. The extension catalog has a separate GPUI entity (`ExtensionsPage`) because it owns search, loading, selected item, download, and install state. `Navigation` owns selected primary/secondary destinations and contextual sidebar visibility/expansion. UI event handlers generally update state through GPUI listeners, persist preference changes through `MainWindow`, and call `cx.notify()` to redraw.

The extension page caches normalized search text, categories, and installed navigation summaries when catalog or installation state changes. Contribution navigation is also cached and refreshed when the registry changes. Welcome artwork is shared, and card entrance animations are limited to the first six cards and respect reduced motion.

The window toolbar sits above the sidebar and workspace, with the Flowspire
mark at the top left. It provides independent tabs and back/forward history for
workspace destinations. Its centered global search finds core pages, registered
navigation and settings entries, and extensions in the loaded catalog. Tabs
and history are held in memory for the current session.

## Current feature status

| Area | Current behavior | Main source |
| --- | --- | --- |
| Window shell | Custom titlebar-less frame; minimize, maximize/restore, close, drag area; rounded workspace and sidebar layout | `crates/ui/src/window.rs` |
| Welcome | First-run welcome scene with bundled artwork and animated rotating headline; respects reduced motion | `welcome.rs`, `motion.rs`, `assets/` |
| Onboarding | Four steps: Appearance, Extensions, Preferences, Finish. Choices save as the user makes them. Finish marks setup complete. | `onboarding.rs`, `welcome.rs`, `window.rs` |
| Preferences | Theme, accent, density, scale, navigation text size, minimal sidebar, onboarding sounds | `preferences.rs`, `onboarding.rs` |
| Extensions | Fetch remote catalog, search it, show details, download package bytes, track installed IDs, list installed catalog entries in the sidebar | `extensions.rs`, `navigation/view.rs` |
| Settings | Lists registered extension settings pages with persistent toggle and choice controls | `navigation/view.rs`, `window.rs` |

The setup preview is a UI preview. Notes, Projects, Tasks, and Focus are planned extension contributions and have no built-in destinations or setup controls. Current navigation selection is not persisted.

### Navigation details

The fixed primary destinations are Extensions (0) and Settings (1). Extensions opens the marketplace and its contextual panel lists installed catalog entries. Enabled local descriptors add primary destinations. Their pages render declarative text and settings controls. See [Phase 2 status](docs/PHASE_2_STATUS.md) for the implemented scope.

The workspace shell uses a narrow icon rail beside the context sidebar and page content. The sidebar and page content share a rounded workspace outline, with a divider between them. The marketplace shows category filters as horizontal tabs with an active underline. Setup retains its compact category controls. Layout scale applies to both navigation widths.

After setup, a title bar spans the top of the workspace above the sidebar and page content. It shares its height with the window controls and provides the window drag area.

### Extension behavior and boundaries

The catalog URL is a compile-time constant in `extensions.rs` pointing to `catalog.json` in the `flowspire/flowspire-extensions` GitHub repository. The parser expects a top-level `extensions` array. Each usable entry needs `id`, `name`, `version`, `kind`, `description`, `author`, and `source_url`; optional logo, background, download, and social URLs are accepted only when they use HTTPS. Invalid or duplicate entries are skipped.

Search matches name, description, kind, and author. Category filters are rendered during onboarding; the normal marketplace currently shows search and cards. Extension detail screens show metadata and external links.

Downloading requires a `download_url` and an ID made of ASCII letters, digits, hyphens, or underscores. The response body is written as `extensions/<id>.package`, and the ID is added to `installed.txt`. The install toggle on an extension detail screen changes the installed-ID list directly. **There is no package format validation, extension loader, sandbox, activation, or extension execution in this app.** Uninstalling updates the installed-ID file; current code does not remove a previously downloaded `.package` file. Treat this as catalog/download bookkeeping, not a functioning plugin runtime.

The UI uses GPUI's HTTP client interface, implemented by a small adapter in `extensions.rs` that runs a blocking Rustls-backed reqwest request on a named thread. Requests have a 15-second timeout and up to five redirects when enabled.

### Platform transformation design

The target platform architecture is documented under [`docs/`](docs/README.md). It separates host responsibilities, extension lifecycle, security, persistence, dynamic navigation/settings, API compatibility, and the proposed manifest/API contract. Those documents describe future behavior; keep the current feature-status table above authoritative for what this checkout can run.

## Persistent data and compatibility

### Preferences

`Preferences::load` reads a simple line-oriented `key=value` file, not JSON or a database. `Preferences::save` writes the whole settings snapshot. The path is:

1. `%APPDATA%/Flowspire/preferences.ini` when `APPDATA` exists;
2. `$XDG_CONFIG_HOME/Flowspire/preferences.ini` otherwise;
3. `$HOME/.config/Flowspire/preferences.ini` otherwise;
4. a temporary directory fallback otherwise.

Missing or unreadable preferences use defaults. Unknown key/value pairs are retained when saving and malformed lines are ignored. Numeric values are clamped to supported ranges. `layout_version=2` marks the current five-stop density/scale/font-size format; without it, legacy three-stop values are mapped to the corresponding positions in the five-stop controls. If setup is incomplete on load, the setup step resets to the first step but saved choices remain.

Defaults are setup incomplete, System theme, Violet accent, middle density/scale/font-size, non-minimal sidebar, and onboarding sounds on.

When changing preference keys or meanings, preserve old file behavior or add an explicit migration. The tests in `preferences.rs` document several existing compatibility cases.

### Extensions

The extension data root is:

1. `%APPDATA%/Flowspire/extensions` when `APPDATA` exists;
2. `$XDG_DATA_HOME/Flowspire/extensions` otherwise;
3. `$HOME/.local/share/Flowspire/extensions` otherwise;
4. a temporary directory fallback otherwise.

Local declarative contributions use `contributions.json` and discover descriptors from `available/*.json`. Their enabled state controls navigation and settings metadata. See [Phase 2 status](docs/PHASE_2_STATUS.md).

The catalog directory also contains `installed.txt` (one installed ID per line) and downloaded `<id>.package` files. The app uses this state to display installed entries and prevent repeated downloads. There is no separate app database.

## Where to make changes

| Change | Start here | Also inspect |
| --- | --- | --- |
| App startup, first window size/options, app-wide state, root layout, titlebar controls | `crates/ui/src/window.rs` | `crates/app/src/application.rs` |
| Binary entry point or process-level error behavior | `crates/app/src/main.rs` | `crates/app/src/application.rs` |
| Windows executable icon/version resource | `crates/app/build.rs`, `assets/flowspire.ico.base64` | build target/platform setup |
| Welcome scene, setup transition, back/continue/finish buttons | `crates/ui/src/welcome.rs` | `onboarding.rs`, `window.rs` |
| Onboarding steps, option cards, preference controls, summary | `crates/ui/src/onboarding.rs` | `preferences.rs`, `window.rs` |
| Preference fields, defaults, file location, encoding/migration | `crates/ui/src/preferences.rs` | `onboarding.rs`, `window.rs` |
| Primary/context navigation, section names and sidebar behavior | `crates/ui/src/navigation/view.rs` | `window.rs`, `preferences.rs` |
| Extension catalog schema, search, detail, download, installation | `crates/ui/src/extensions.rs` | `navigation/view.rs`, `window.rs`, remote catalog contract |
| Shared UI palette and corner radii | `crates/ui/src/design.rs` | UI modules using those constants |
| Reduced-motion detection and animation policy | `crates/ui/src/motion.rs` | `welcome.rs`, `onboarding.rs` |
| Onboarding sound playback and mappings | `crates/ui/src/onboarding_sound.rs` | `scripts/generate-onboarding-sounds.rs`, `assets/sounds/` |
| Welcome artwork | `assets/welcome-cosmos.png` | `scripts/generate-welcome-background.mjs`, `welcome.rs` |
| Icons | `assets/icons/` | `assets/icons/README.md` and the Fluent icon license |
| Workspace dependencies and build profiles | root `Cargo.toml` | package manifests and `Cargo.lock` |

The UI crate owns presentation and currently implemented interaction logic. Keep small UI features near their owning modules. Add a domain or persistence layer when a real feature needs reusable rules or data handling; do not create empty feature crates in advance. If a future feature becomes substantial, define its state, persistence, and UI boundaries before continuing to enlarge `window.rs`.

## Assets and generated content

The UI embeds the brand mark, icons, sound files, and welcome artwork at compile time using `include_bytes!`/`include_str!`. Update call sites and paths if moving an asset. Icons are Microsoft Fluent UI System Icons, with licensing details in `assets/icons/README.md` and `FLUENT-ICONS-LICENSE.txt`.

Run the sound generator from the repository root with `rustc scripts/generate-onboarding-sounds.rs` followed by the produced executable. Run the background generator with Node.js using `node scripts/generate-welcome-background.mjs`. These scripts regenerate bundled assets; generation does not happen at app runtime.

## Build and verification reference

From the repository root, the main development commands are:

```powershell
cargo check --workspace
cargo run -p flowspire
cargo fmt --all -- --check
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```

See `DEVELOPMENT.md` for prerequisites. A successful compile does not verify native window behavior or visual layout. Test those by running the app on the target OS and checking the relevant interaction at realistic window sizes.

## Useful task handoff format

When asking an AI assistant to make a change, state the goal and expected behavior, identify any constraints or target platform, and say whether you want it to edit files, review only, or run verification. For example:

> Add a real Settings page for the existing sidebar destination. Keep the current preference file format compatible, match the current GPUI UI patterns, and update the project guide. Implement the change and run formatting plus the workspace checks.

The assistant should still inspect current source before editing; this guide is intended to shorten discovery, not freeze the architecture.
