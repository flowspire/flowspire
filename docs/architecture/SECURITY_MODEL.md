# Extension security model

**Status: proposed design.** No third-party extension code currently runs in Flowspire. The current marketplace is a downloader; it is not a security sandbox.

## Threat model

Assume an extension package, its manifest, declared UI, and runtime output may be malicious or malformed. Also assume a legitimate extension may have bugs, consume too much CPU or memory, or fail during an app update.

The first release should protect against direct ambient access to user files, global preferences, other extensions' data, the network, clipboard, and process execution. It should also keep ordinary guest traps and invalid data from crashing or corrupting the core.

The first release cannot promise protection against every vulnerability in the WebAssembly engine, the host operating system, GPUI, or the Flowspire host API. It cannot establish that signed code is benign. High-risk integrations may require a separate OS process and stronger platform sandboxing.

## Runtime recommendation and trade-offs

Use WebAssembly Components with a host-defined WIT world for the first prototype. Give guests no broad WASI imports by default. A component can only call imported host interfaces, so the host can expose only capabilities approved for that extension. WIT makes imports and exports explicit; see the [Component Model world documentation](https://component-model.bytecodealliance.org/design/worlds.html). Wasmtime has a Rust component embedding API for defining host functions and invoking components ([API reference](https://docs.wasmtime.dev/api/wasmtime/component/index.html)).

WebAssembly is not a complete security policy. The host must enforce permission checks, memory and CPU limits, cancellation, input validation, and data isolation. In-process runtime bugs can still affect the app process. Keep the runtime behind a private adapter so Flowspire can move selected extension classes to an out-of-process worker if the risk assessment requires it.

| Model | Benefits | Costs and limits | Recommendation |
| --- | --- | --- | --- |
| WebAssembly Component in process | Cross-language interface, explicit imports, good host integration, no arbitrary native plugin ABI | Runtime adds binary/build cost; host/runtime vulnerabilities share process; guest must use declarative UI | Prototype first; measure size and platform support |
| Separate process with structured IPC | OS process failure boundary; can be paired with OS sandboxing and permissions | More startup/resource cost, IPC protocol and UI complexity, different sandbox policy per OS | Consider for high-risk or resource-heavy integrations |
| Native dynamic library | Direct Rust/GPUI access and low call overhead | Full process privileges, compiler/ABI coupling, cannot safely isolate third-party code | Do not use for marketplace extensions |

## Default-deny capabilities

Permissions are declared by stable identifiers in the manifest and checked again by the host at each call. Installation may inspect a request, but enabling asks the user to grant required permissions. Optional permissions stay denied until granted. Revocation takes effect immediately and can disable a capability or deactivate the guest if it is required.

| Capability | Default | Scope |
| --- | --- | --- |
| Extension-owned storage | Granted | Only this extension's namespace, bounded by quota |
| Global notifications | Denied | Named categories; user can mute individual categories |
| Network requests | Denied | Host-mediated HTTPS requests; user/admin policy may restrict domains |
| User-selected file read/write | Denied | Explicit picker grant to selected paths, not arbitrary paths |
| Clipboard read/write | Denied | Separate read/write grants; prompt or policy check at use time |
| Other extensions' data | Denied | No cross-extension access in initial API |
| Process launch, raw sockets, arbitrary filesystem | Never exposed in initial API | Not part of the initial public world |

Permission names are durable public identifiers. A request explains why it is needed. Broader scopes require a new permission ID/versioned policy rather than silently widening an existing permission.

## Resource and UI limits

- Assign independent runtime state and resource counters per extension.
- Limit linear memory, table growth, fuel or interrupt epochs, concurrent calls, output size, and activation time.
- Never run guest code on GPUI's main/render thread.
- Cap manifest, package, asset, UI node, text, search-result, storage-value, and notification sizes.
- Validate UI parent IDs, detect cycles/orphans, reject duplicate IDs and unsupported controls, and enforce a bounded tree depth.
- Escape or render plain text; do not allow arbitrary HTML, script, CSS, native widgets, or arbitrary SVG.
- Rate-limit notifications, storage writes, search queries, and network operations.

Exact numeric limits are implementation decisions. Set them in the host policy and test boundary cases before API 1.0.

## Package trust

Use a canonical package digest and detached signature metadata from the catalog or a local trust store. Verify before extraction and before update. Signatures establish package integrity and publisher identity under a trust root; they are not a safety certification. Show publisher identity and requested permissions to the user.

Reject archive path traversal, symlinks, duplicate entries, decompression bombs, unexpected file types, mismatched digest, invalid signature, and packages whose manifest entry point escapes the package. Local development packages use an explicit developer mode and must not silently bypass production policy.

## Permission persistence and revocation

Persist grants keyed by immutable extension ID and a permission scope. Treat changed or expanded permission requirements as a new consent decision. The host checks a grant on every call; it does not trust a guest-side check. Revoking a grant blocks future calls immediately and stops in-flight operations where possible. If a required grant is revoked, deactivate the extension.

Uninstall and disabled states revoke runtime access. Reinstall does not silently restore network, clipboard, or file permissions; the user reviews them again. Extension data retention is defined in [data and compatibility](DATA_AND_COMPATIBILITY.md).

## Failure containment

Treat every guest return value as untrusted. A guest trap, invalid UI model, timeout, permission denial, or quota violation is attributed to that extension. Withdraw its contributions and keep the core and other guests running. Store redacted diagnostics and do not include file contents, tokens, clipboard data, or full user queries in logs.

## Security review gates

Before enabling third-party package execution, review:

1. Threat model and host imports for the exact API version.
2. Package parsing, signature verification, trust roots, and key rotation.
3. Resource limit behavior under infinite loops, memory growth, huge output, and repeated calls.
4. Permission request, persistence, revocation, and changed-scope behavior.
5. Failure and shutdown behavior on Windows, macOS, and Linux.
6. Dependency and update rollback handling.
7. Privacy and data-retention disclosures.

Security tests and review are a release gate; a successful compile alone is not evidence that the isolation model works.
