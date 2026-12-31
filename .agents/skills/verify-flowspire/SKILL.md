---
name: verify-flowspire
description: Verify Flowspire desktop journeys using the isolated native launch profile and catalog fixture. Use for GPUI, onboarding, workspace, extension, and preference changes that need manual evidence.
---

# Verify Flowspire

Read [the workflow map](../../../docs/AGENT_WORKFLOW.md) and select the affected
journey. Inspect the owning source before deciding what to check.

From the repository root in PowerShell, run
`./scripts/verify-flowspire.ps1 -Action doctor`, then
`./scripts/verify-flowspire.ps1 -Action launch`. The script builds the app,
opens a fresh temporary profile, and supplies a local catalog fixture. Use
`-NoBuild` only when the debug binary reflects the current source.

Exercise the affected journey in the native window. Check success, empty and
error states where reachable. For persistence, close the app and launch again
with `-Profile '<printed profile path>' -NoBuild`. Record the OS, actions,
observed result, and any screenshots the user wants to retain. The profile
remains in the temporary directory for inspection and can be removed afterward.

The script launches the app and isolates its data. It does not drive clicks or
assert visual correctness. If no native window is available, report that limit
and use the applicable automated checks from DEVELOPMENT.md.
