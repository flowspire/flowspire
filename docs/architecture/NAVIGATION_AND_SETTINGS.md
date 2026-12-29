# Navigation and settings architecture

**Status: proposed target behavior.** The current sidebar has core Extensions and Settings destinations and supports local declarative primary navigation and settings entries. Onboarding configures core preferences and offers the catalog. See [Phase 2 status](../PHASE_2_STATUS.md) for limitations. See [AI_CONTEXT.md](../../AI_CONTEXT.md) for what works today.

## Dynamic navigation

The core owns a registry of navigation contributions. Extensions register items during activation through the public API; the host validates and publishes them. Each item has a namespaced ID, label, semantic icon reference, placement, optional parent/group, default order, target page ID, and visibility state.

Initial placements:

- `primary`: top-level destinations in the icon rail.
- `contextual`: items shown when their parent extension/page is active.
- `settings`: an extension settings page under the core's Extensions settings group.

Nested groups are represented by parent IDs. The host rejects cycles, missing parents, duplicate IDs, invalid target pages, and contribution counts above configured limits. Icons use a bounded core icon vocabulary initially; package images may be supported later through package-contained, verified assets. Raw remote image URLs and arbitrary SVG markup are not navigation icons.

Extensions can request a default order. User order, hidden/shown preference, and pinning are core-owned overrides stored by stable contribution ID. If an extension is disabled or removed, its items disappear from active navigation without deleting unrelated user preferences. On re-enable/reinstall with the same stable ID, valid preferences can be restored.

Navigation to an extension page first checks that the contribution exists and the extension is enabled/healthy. The host displays an error or recovery surface if activation fails; it must not navigate to a dangling guest page. Changes to contribution registries update the UI without restarting the application when the runtime can safely publish them.

The core's Extensions and Global Settings destinations remain available with no feature extensions installed. Notes, Projects, Tasks, Focus, Calendar, and other feature names are not hardcoded core destinations in the target design; future first-party extensions would contribute them through the same contract as third-party extensions.

## Page and view boundary

An extension registers page metadata and returns a declarative, bounded UI document for a page. The host validates the document and maps supported nodes to GPUI. Events are sent back as typed host/guest calls. The extension cannot provide native GPUI elements, event listeners, arbitrary code, or a full WebView.

The first component vocabulary should be deliberately small: vertical/horizontal layout, text, button, toggle, text input, select, separator, and spacer. Extend it only when a real first-party extension demonstrates a need. All controls receive host theme tokens, focus behavior, accessibility labels, keyboard navigation, and reduced-motion behavior.

This boundary is the main trade-off of a sandboxed extension platform: simple forms and dashboards fit well; highly custom editors may require additional carefully designed components or a separate trusted integration model.

## Global settings

Global settings belong to Flowspire Core and apply independently of any extension:

- Appearance, theme, accent, density, and scale.
- Core navigation and keyboard shortcut preferences.
- Notifications and privacy/security policy.
- Extension discovery, install, enable, update, permissions, and removal.
- Application behavior and storage management.

Preserve the current `preferences.ini` values and parser during migration. The existing onboarding flow can seed or edit global settings, but onboarding is not the settings architecture.

## Extension settings

An extension registers a settings group and one or more settings pages. Standard settings are declarative descriptors: stable setting ID, label, description, control kind, default, validation constraints, and choices where needed. The host renders and persists these through the settings service. Extension settings are stored under that extension's namespace and do not live in the global preference file.

For advanced settings behavior, the page may use the extension's normal declarative page/event API. It still receives no direct database, preferences file, GPUI window, or other extension's settings.

Settings groups follow extension lifecycle:

- Installed and disabled: show the group as inactive with an Enable action; do not instantiate guest code just to render settings.
- Enabled/running: show registered settings and values.
- Failed/incompatible: keep prior values available for export/reset and show diagnosis; don't run the guest.
- Uninstalled: retain data under the orphaned namespace by default and offer restore/delete controls in Extension Management.

Settings IDs are stable within an extension. Renaming or deleting IDs requires an extension data migration. The host never silently maps two extension IDs to one settings namespace.

## Commands, shortcuts, search, and notifications

These are platform registries with extension ownership:

- Commands are namespaced and invoke a guest command handler. The host owns shortcut conflicts and prompts/resolution.
- Search providers receive bounded queries and return bounded, structured results with a registered page target. The host aggregates ranking and navigation.
- Notifications pass through the host category/preferences service and are permission checked and rate limited.
- Cross-extension command calls are not part of v1. A later API may expose explicit, user-visible contracts with per-call permission checks.

No extension may shadow a core command or impersonate another extension's item.
