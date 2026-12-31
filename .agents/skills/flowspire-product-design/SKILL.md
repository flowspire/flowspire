---
name: flowspire-product-design
description: Design future Flowspire features and GPUI interfaces that fit the existing product, extension model, navigation, preferences, and visual system.
---

# Flowspire Product and UI Design

Use this skill when planning or implementing a visible Flowspire feature, reviewing an interaction, or proposing a product direction. Read `AI_CONTEXT.md` and inspect the relevant screen before deciding how the feature should work.

This skill draws on the [GPUI development skill on skills.sh](https://www.skills.sh/johnlindquist/script-kit-next/gpui) and its [Design & UI guidance](https://www.skills.sh/topic/design), adapted for Flowspire's native desktop UI and current implementation.

Before relying on a third-party skill or design recommendation, inspect its current instructions, source, and available security review. Verify time-sensitive GPUI or OS guidance against current upstream documentation. Prioritize a feature's fit and usefulness to Flowspire over popularity or visual trends.

## Start with the user's job

- Describe the user goal in one sentence, then design the smallest complete flow that fulfills it.
- Fit the feature into the current shell: a primary destination, contextual sidebar, workspace page, onboarding step, or settings view. Add a new destination only when it represents a durable top-level job.
- Use existing language and patterns so the feature feels like part of Flowspire, while giving each screen a clear hierarchy and one obvious primary action.
- Include loading, empty, error, selected, disabled, and completion states where the flow needs them. Keep feedback near the action that caused it.

## Use the existing visual system

- Use constants from `crates/ui/src/design.rs` for shared color and geometry. If a repeated value or pattern is missing, add a shared token or component instead of scattering near-duplicates.
- Support the existing light and dark themes, density and scale settings, and minimum window size. Check how a layout behaves when the context sidebar is hidden.
- Keep text concise, preserve readable contrast, and give interactive controls clear labels and hit areas.
- Follow existing GPUI composition and state patterns in `crates/ui`; don't apply web-only assumptions or bring in a second component system.
- Respect the operating system's reduce-motion preference. Use motion to communicate a state change, not as decoration.
- Preserve the current calm, compact workspace aesthetic. Use accent color for selected or primary states and reserve high contrast for actions and status.

## Plan future extension and AI features honestly

- Treat Notes, Projects, Tasks, and Focus as planned extension contributions, not built-in destinations.
- Local declarative contributions can provide navigation and settings metadata and render the supported controls. Marketplace `.package` downloads are bookkeeping and are not executable plugins.
- Skills from skills.sh are procedural instruction files for compatible coding agents. Adding a skill reference or browser does not create an in-app AI agent or extension runtime.
- For an AI or extension proposal, first define what the user can do, what data the feature can access, where its state lives, and what the app actually executes. Surface permission and review steps before any future capability that can change user data or run third-party code.
- Prefer a small demonstrable first slice, such as a read-only skill catalog or a declarative contribution example, over UI that implies unavailable execution.

## Before finishing a UI change

- Compare the new flow with the neighboring screen and reuse its established navigation and feedback patterns.
- Check keyboard and screen-reader labels for controls, including icon-only actions.
- Inspect narrow supported window sizes and both themes when native visual inspection is available.
- Update `AI_CONTEXT.md` when implemented behavior or module ownership changes. Don't claim a native visual check unless it was run on the target platform.

