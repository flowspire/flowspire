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

CI runs formatting, Clippy and workspace tests on Windows for pull requests
that change code or build inputs, and for pushes to `main` and release
checks. Pull requests changing only the documented Markdown files, skill
instructions, skill lock file or PR template skip the Rust steps. Unknown
paths and failed comparisons run the full checks.

Clippy checks the workspace and all targets, so CI does not repeat a separate
`cargo check`. Cargo reuses cached dependencies when available. The first run
or a changed dependency set may still take longer. A cache hit never skips
Clippy or tests. Cache reuse depends on GitHub Actions cache availability.

## GitHub releases

Start **Build and release** manually in the Actions tab and choose `patch` or
`minor`. The workflow finds the latest stable version tag, calculates the next
version (for example, `v1.3.2` becomes `v1.3.3` or `v1.4.0`), and publishes a
GitHub Release with that tag.

Start **Build beta artifacts** manually to publish a prerelease based on the
latest stable release. For example, the first beta after `v1.3.2` is
`v1.3.2-beta-0.0.0`; each next beta increments the final number. Both workflows
build packages for Windows x64, macOS Intel, macOS Apple Silicon, and Linux
x64. They run formatting, workspace compilation, tests, and Clippy on Windows
before building. Linux builds install the GPUI system libraries in the
workflow; Linux users may also need those libraries to run the binary on their
distribution.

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
