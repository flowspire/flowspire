# Phase 2 implementation status

The current implementation covers local declarative contributions. It does not execute extension code or implement the proposed public extension API.

| Area | Current status |
| --- | --- |
| Discovery | Reads JSON descriptors from the local extensions/available directory. |
| Installation and removal | Installs and removes descriptor records. The existing remote catalog download flow remains separate. |
| Activation and deactivation | Enabling publishes registered metadata to the shell. Disabling withdraws it. Guest lifecycle execution is unavailable. |
| Registry | Persists installed descriptors and enabled state in contributions.json. |
| Navigation | Enabled descriptors contribute primary rail destinations. Registered pages render declarative text and settings controls. |
| Settings | Enabled descriptors contribute settings page entries under Settings. Toggle and choice controls persist their values in the contribution registry. Guest page rendering remains unavailable. |
| Permissions and storage isolation | Planned; no implementation is provided. |

## Try a local descriptor

Open Extensions, then Local contributions. The data directory is Flowspire/extensions under the platform data root documented in [AI_CONTEXT.md](../AI_CONTEXT.md). Place a JSON descriptor in its available subdirectory and select Refresh discovery. Install it, then enable it. Removing a record leaves the source descriptor available for reinstallation.

Example descriptor

```json
{
  "id": "org.example.workspace",
  "name": "Example Workspace",
  "version": "0.1.0",
  "contributes": {
    "pages": [
      { "id": "home", "title": "Example Workspace", "body": ["Welcome to this workspace."] },
      { "id": "settings", "title": "Example Settings" }
    ],
    "navigation": [
      { "id": "home", "label": "Example Workspace", "placement": "primary", "page": "home" }
    ],
    "settings": [
      { "id": "general", "title": "Example Settings", "page": "settings",
        "controls": [
          { "kind": "toggle", "id": "tips", "label": "Show tips", "default": true },
          { "kind": "choice", "id": "density", "label": "Density", "options": ["Compact", "Comfortable"], "default": "Comfortable" }
        ]
      }
    ]
  }
}
```

Page body entries are plain text. Settings groups appear on their referenced page. Values are retained when a contribution is disabled and removed when its registry record is removed.

This descriptor is for the local metadata prototype. It is not an executable extension package or a complete implementation of the proposed manifest contract.
