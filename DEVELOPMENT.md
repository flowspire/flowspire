# Development

## Prerequisites

Install Rust 1.95 or newer and the native build prerequisites for GPUI on your operating system.

## Build and run

From the repository root:

```powershell
cargo check --workspace
cargo run -p flowspire
```

## Tests and formatting

```powershell
cargo test --workspace
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
```

## GitHub releases

Both GitHub Actions workflows are manual. In the Actions tab, run **Build beta
artifacts** to build test archives for Windows x64, macOS Intel, macOS Apple
Silicon, and Linux x64. The archives are attached to that workflow run for 14
days and do not create a GitHub Release. Each beta build first runs formatting,
workspace compilation, tests, and Clippy on Windows.

Run **Build and release** when you are ready to publish a stable version. Enter
the version without the `v` prefix (for example, `1.0.0`); the workflow builds
the same platform archives and publishes them in a GitHub Release tagged
`v1.0.0`. Linux builds install the GPUI system libraries in the workflow; Linux
users may also need those libraries to run the binary on their distribution.
The release workflow runs the same code checks before building the platform
archives. The standalone **CI** workflow is also available for manual checks.

## GPUI platform requirements

GPUI uses native windowing and GPU-rendering backends. Follow the GPUI platform setup documentation for Windows, macOS, or Linux before building. Builds must be verified natively on each target platform.

## Measuring application performance

Compare the same screen and window size on the same machine using
`cargo run --release -p flowspire`. Measure time to the first visible window,
navigation and search responsiveness, and idle CPU and memory after animations
finish. Use Task Manager on Windows, Activity Monitor on macOS, or `top` on
Linux to inspect CPU and memory. Repeat each measurement several times before
comparing changes. Check both the welcome screen and the extension marketplace.

The welcome artwork is shared through a `OnceLock`, and embedded SVG data uses
static bytes. GPUI handles rendering and its image cache. Actual frame times
and memory usage depend on the platform and GPU.


## Adding features

Keep the active application shell in `crates/ui`. Introduce feature modules, shared components, domain logic, persistence, and platform abstractions when an implemented feature needs them. Avoid adding empty crates or placeholder abstractions ahead of their first real use.

See [AI_CONTEXT.md](AI_CONTEXT.md) for the current project map, implemented behavior, data locations, and suggested source files for common changes.

See [docs/README.md](docs/README.md) for the proposed extension-platform architecture. Treat it as planned behavior until implementation and tests land.
