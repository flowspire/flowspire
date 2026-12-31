# Agent workflow and feature verification map

This guide helps contributors make focused Flowspire changes and report what
they verified. It complements [AI_CONTEXT.md](../AI_CONTEXT.md), which remains
the source map for implementation and persistence. Read the relevant source
before relying on either document.

## Change sequence

1. **Define the user-visible result.** Describe the starting state, the action,
   and the expected result. Include the target operating system or a11y,
   persistence, and compatibility constraints when they matter.
2. **Trace the existing path.** Read the owning source module and its callers,
   state, persistence, and UI tests. Check `docs/PHASE_2_STATUS.md` and the
   proposed platform docs before assuming an extension capability exists.
3. **Choose the smallest owning change.** Keep presentation and interaction in
   the current owning module unless a real feature needs a reusable domain,
   persistence, or platform boundary. Don’t introduce an abstraction without a
   concrete use.
4. **Make behavior machine-checkable where practical.** Preserve or add focused
   tests for state transitions, parsing, and persistence rules. Prefer types,
   validation, tests, and CI checks over prose for requirements the compiler or
   a repeatable check can enforce. When a review finds a recurring mistake,
   fix its root cause in code or checks when practical, then update guidance if
   judgment is still needed.
5. **Verify in layers.** Run formatting and relevant tests first, then the
   workspace checks listed in [DEVELOPMENT.md](../DEVELOPMENT.md) when the
   change warrants them. For UI work, run Flowspire on the target OS and
   exercise the changed interaction at a realistic window size. A successful
   compile is not a visual or native-platform check.
6. **Report evidence and limits.** State the files or behavior changed, the
   exact checks run, and the platform used for any manual UI check. Separate
   verified behavior from assumptions and unverified platforms.

## Product workflow map

Use this map to plan a user journey and its verification. The source remains
authoritative if behavior changes.

| User journey | Start in | Exercise and verify |
| --- | --- | --- |
| First launch and setup | `welcome.rs`, `onboarding.rs`, `preferences.rs` | Move through setup, go back, finish, and relaunch. Check selected preferences and setup completion persist. |
| Core navigation and workspace state | `navigation/view.rs`, `workspace_bar.rs`, `workspaces.rs`, `window.rs` | Switch destinations and workspaces, use back/forward history and search, and confirm the visible content and selected state agree. |
| Extension catalog | `extensions.rs` | Load or recover from catalog errors, search/filter, open details, and check download/install bookkeeping. Do not describe a downloaded package as running: the app has no package loader or runtime. |
| Local contributions | `crates/contributions`, `contributions.rs`, `navigation/view.rs` | Check descriptor discovery, enable/disable behavior, and registered navigation/settings entries. Keep validation and lifecycle behavior aligned with the contribution crate. |
| Preferences and compatibility | `preferences.rs` | Check defaults, save/load round trips, unknown-key retention, and legacy layout migration when relevant. Preserve existing user data formats. |
| Visual design and motion | `design.rs`, `motion.rs`, relevant UI module | Check hierarchy, spacing, focus/hover/selected states, reduced-motion behavior, and realistic window sizes on the target platform. |

## Verification levels

- **Source-level:** inspect control flow, types, error paths, and compatibility
  handling. This is review evidence, not proof that the app runs.
- **Automated:** run the applicable formatting, compile, test, and Clippy
  commands from `DEVELOPMENT.md`. GitHub Actions runs those checks on Windows
  for pull requests and pushes to `main`.
- **Native UI:** run the app on the target OS and exercise the relevant journey.
  Record the OS and what was checked. Don’t infer macOS/Linux behavior from a
  Windows CI result, or visual correctness from compilation.

For UI changes, a short manual checklist is usually more useful than a broad
claim that the UI was “tested.” For example: “Windows 11; opened Settings,
changed density, restarted, and confirmed the choice persisted.” Add or update
automated tests for behavior that can be exercised reliably without a native
window.

Use the [Flowspire verification skill](../.agents/skills/verify-flowspire/SKILL.md)
and `scripts/verify-flowspire.ps1` for an isolated native walkthrough. The
helper supplies a local catalog and retains the temporary profile for relaunch.
Record manual observations in the pull request template.

## Parallel work

Use parallel contributors only for independent files or questions with clear
ownership. Keep edits to shared UI state and the same feature module with one
owner, then integrate and run checks once. Multiple agents editing one checkout
can overwrite work or contend for Cargo build output; parallelism is useful
only when the tasks can stay isolated.
