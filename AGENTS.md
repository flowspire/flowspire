# Instructions for AI contributors

Before changing this repository, read [AI_CONTEXT.md](AI_CONTEXT.md) for the project map, current behavior, persistence, and module ownership. Then inspect the relevant source files: the guide describes the checked-in implementation but source code is authoritative if they differ.

Use the existing upstream skills in `.agents/skills` when they fit the task: [frontend-design](.agents/skills/frontend-design/SKILL.md) for visual design, and [design-pattern-advisor](.agents/skills/design-pattern-advisor/SKILL.md) for concrete architecture and extension-point choices. Apply the design skill's visual principles to Flowspire's native GPUI interface, not its unrelated web stack examples. For extension design, use pattern advice only when there is a concrete change in behavior or boundary; follow the current contribution implementation and proposed-status notes below.

The upstream pstack skills [how](.agents/skills/how/SKILL.md),
[architect](.agents/skills/architect/SKILL.md), and
[tdd](.agents/skills/tdd/SKILL.md) support tracing a subsystem, designing
significant boundaries, and fixing bugs with a cheap regression test,
respectively. Invoke them when relevant. Their Cursor model and delegation
settings depend on the host. Work within the available tools and delegation
permissions. For native verification use [verify-flowspire](.agents/skills/verify-flowspire/SKILL.md).

Keep these facts in view:

- This is a Rust 2021 Cargo workspace using GPUI Community Edition. The executable is in `crates/app`; the active application shell and UI are in `crates/ui`.
- Notes, Projects, Tasks, and Focus are planned extension contributions. The core has Extensions and Settings destinations. Local declarative contributions can register navigation and settings entries.
- The Extensions screen downloads and records packages but does not load or run them in the application.
- Onboarding configures core appearance and preferences and offers the extension catalog. Legacy feature preferences are retained as opaque values when saving.
- The documents under `docs/` define a proposed platform architecture. Treat every capability marked proposed/planned there as unimplemented until matching source code and tests exist.
- The proposed WebAssembly/Wasmtime execution model is a recommendation to prototype, not a dependency or implemented runtime.
- Keep changes in the existing owning module when possible. Add domain, persistence, platform, or new crate boundaries when an implemented feature needs them. Avoid empty placeholder modules or crates.
- Preserve existing user data formats and migration behavior when changing preferences or extension persistence.
- Update the relevant project documentation when code changes make this map inaccurate.

For build, run, platform, and verification commands, see [DEVELOPMENT.md](DEVELOPMENT.md). Do not claim a native UI or platform check unless it was actually performed on that platform.

For a task-oriented feature map, change sequence, and verification evidence
guide, see [docs/AGENT_WORKFLOW.md](docs/AGENT_WORKFLOW.md).
