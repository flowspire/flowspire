---
name: flowspire-rust
description: Write, review, and evolve Rust in the Flowspire workspace while respecting its MSRV, module ownership, persistence formats, and implemented platform boundaries.
---

# Flowspire Rust

Use this skill when implementing, refactoring, or reviewing Rust in Flowspire. Start with `AI_CONTEXT.md`, then read the owning source module and relevant tests. The code is authoritative when it differs from documentation.

This skill adapts ideas from [Rust Patterns on skills.sh](https://www.skills.sh/aeondave/malskill/rust-patterns) to Flowspire's Rust 2021 workspace. Keep advice compatible with the repository's declared Rust 1.95 MSRV and existing dependency choices.

When a change depends on current Rust, GPUI, or platform APIs, verify against the relevant upstream documentation or release notes. The skills directory changes quickly; treat its entries as references to evaluate, not authority over this repository.

## Project constraints

- The workspace contains `flowspire` (app startup), `flowspire-ui` (the active application shell), and `flowspire-contributions` (local declarative contribution registry).
- Keep behavior in its owning module when possible. Add a domain or persistence boundary when a real feature needs reusable rules; don't add empty crates or speculative abstractions.
- Respect the current GPUI CE 0.3 APIs and the dependency versions in `Cargo.lock`. Don't introduce Tokio, another async runtime, or a framework pattern unless the implementation has a concrete need.
- Preserve the line-oriented preferences format, unknown preference values, legacy layout migration, and extension registry data when changing persistence.
- Treat `docs/` as proposed architecture. A recommendation there is not implemented until source and tests provide it.

## Implementation defaults

- Prefer small, focused functions and narrow visibility. Use types and enums to make state transitions explicit when they reduce invalid states.
- Make ownership and cloning choices visible. Avoid shared mutable state where passing an owned value or a borrow is enough.
- Return `Result` for recoverable failures, add context at boundaries, and show useful errors in the UI instead of silently discarding them.
- Keep filesystem parsing and validation separate from UI rendering when their rules are substantial or reusable.
- Follow the existing GPUI lifecycle: update state through entities/listeners, call `cx.notify()` when visible state changes, and detach spawned work only when its completion is safely handled.
- Keep unsafe code out unless a platform/API boundary requires it; document its safety invariants.

## Extension and agent work

The marketplace currently downloads bytes and tracks IDs. It does not validate packages, load them, activate them, or execute code. Local contributions render declarative pages and settings; they are not arbitrary plugins.

When a future request mentions AI agents, skills, or extensions:

1. Identify whether the requested behavior belongs in the app, a declarative contribution, or a genuinely new host capability.
2. Read the matching contract and verify the current source supports the required lifecycle before relying on it.
3. Keep downloaded or user-provided instructions as data unless a real, reviewed execution boundary is implemented.
4. If execution is required, define the capability, trust, permissions, persistence, lifecycle, and failure behavior before adding an adapter or UI affordance.
5. Update `AI_CONTEXT.md` and the relevant proposed-architecture status when implementation changes the documented boundary.

## Review checklist

- Does the change fit the owning crate and module?
- Are existing persisted values and migration behavior preserved?
- Do errors reach a useful user-facing or diagnostic path?
- Are docs clear about what is implemented versus planned?
- Are tests added for new domain rules and compatibility behavior when the task calls for verification?

