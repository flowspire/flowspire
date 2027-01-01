# Flowspire design guide

## Direction

Use the supplied reference as inspiration for a calm, polished desktop interface. The reference pairs charcoal surfaces, softly rounded panels, clear white headings, muted secondary information, and evenly spaced icon-and-label rows. Green communicates success and amber communicates work in progress. Keep the workspace quiet enough for its content to stand out.

## Color

Use the shared tokens in `crates/ui/src/design.rs` for native UI. The dark palette is the reference direction and the light palette is its accessible counterpart.

| Role | Dark | Light |
| --- | --- | --- |
| Workspace | #141619 | #E9EBEF |
| Frame | #1B1E22 | #F5F6F8 |
| Card | #23272C | #FFFFFF |
| Field | #181B1F | #EEF0F3 |
| Hover | #2C3036 | #E5E8ED |
| Selected | #343941 | #E0E4EA |
| Border | #383D44 | #D2D6DD |
| Text | #F0F1F3 | #20242A |
| Secondary text | #A2A7B0 | #59616D |

Use the user's accent preference for emphasis and focus. Reserve status colors for meaningful states and accompany them with a label or icon. Check contrast on both themes and on image-backed cards.

## Type and spacing

Use the platform UI sans-serif family from the shared tokens. Start with 14 px for body text, 12 px for metadata, 17 px semibold for card titles and 24 px semibold for page headings. Keep labels in sentence case. Use the user's font-size and density settings for navigation.

Use a spacing rhythm of 4, 8, 12, 16, 20 and 24 px. Give cards room around their contents and use 16 px between catalog cards. Align icons, labels and trailing values consistently. Prefer subtle borders and surface changes for separation.

## Shape and interaction

Use 16 px corners for major panels and cards, 9 px for controls and 10 px for navigation rows. Keep smaller icon containers proportionate. Reuse the bundled outline icons for consistent stroke weight and size. Provide visible hover, selected and keyboard-focus states. Keep action labels and status text readable at smaller window sizes and with larger text settings.

## Review

When changing UI, inspect the affected screens in both themes, including empty, loading and selected states where applicable. Check keyboard navigation, long labels and narrow windows. Run formatting and the workspace checks described in [DEVELOPMENT.md](../DEVELOPMENT.md). Record any native visual checks actually performed in the PR.
