---
name: flowspire-gpui
description: Use when changing Flowspire's Rust/GPUI desktop UI, window chrome, interaction state, or platform packaging.
---

# Flowspire GPUI development

Use this skill for changes to Flowspire's native desktop UI and its Rust application shell.

## Start with the repository's current rules

- Read `AGENTS.md`, `AI_CONTEXT.md`, and the relevant sections of `DEVELOPMENT.md` before changing code.
- Treat checked-in source as authoritative when it differs from documentation, and update the documentation when implemented behavior changes.
- Keep work in the existing owning module unless a real feature requires a new boundary. Do not add empty modules or crates.

## Follow this project's stack

- This is a Rust 2021 Cargo workspace using GPUI Community Edition. Keep its edition, resolved GPUI CE versions, crate boundaries, and existing build patterns intact.
- The executable is in `crates/app`; the active window shell and UI are in `crates/ui`.
- Prefer the UI patterns already used in this repository for GPUI elements, entities, event listeners, async work, and notifications. Check the locked dependency API or nearby source before assuming an API exists.
- Do not introduce Tauri, Iced, egui, Slint, a web frontend, or a new runtime unless the user asks for that architectural change.

## Preserve behavior and data

- Keep presentation and interaction logic in the owning UI module. Move reusable domain or persistence behavior only when the feature needs a real shared boundary.
- Preserve preference and workspace file formats, unknown-value behavior, and migration compatibility when changing persisted state.
- Keep UI updates on GPUI's entity/context flow. Do not block the UI thread on network, disk, or long-running work.
- Respect reduce-motion behavior and the app's established theme, sizing, and accessibility conventions when building interactions.
- Distinguish implemented features from planned architecture in `docs/`; documentation of a proposal does not make it an implemented dependency or runtime.

## Verify changes accurately

- Use `cargo fmt --all -- --check` and the relevant Cargo checks when requested or appropriate to the task.
- Run tests only when the user asks for tests or verification.
- Do not claim a native UI or platform check unless the app was actually run and checked on that operating system.
