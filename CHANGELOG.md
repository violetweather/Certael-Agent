# Changelog

All notable changes to Certael Agent are documented here.

## [Unreleased]

## [1.0.0] - 2026-12-26

- Upgrade from 0.5.0-alpha.1 at the original prefix. The probe ABI, IPC and report protocol remain at 1.
- [Read the release limitations](RELEASE-1.0.0.md) for unsigned platforms, Linux dependency notices and outstanding independent verification.

- Added a read-only `doctor` command for installed slots and optional game inventories.
- Added offline assembly of public TUF roots with detached Ed25519 signatures.
  The Linux update trial now rotates all root keys and checks expired metadata,
  missing and changed targets, and an incomplete signing quorum.

## [0.5.0-alpha.1] - 2026-12-14

- Updated the signature, TLS, JSON and desktop dependencies. Linux screen-reader support still depends on the standalone zvariant, zbus_names and zvariant_derive packages. CI reports these three maintenance notices for this alpha and rejects all other warnings.

- Rebuilt the Agent with a light workspace, sidebar navigation and local illustrations. The launch window pairs the game cover with a vertical checklist. Narrow windows keep game identity and recovery controls above the history.

- Updated the native Games, Recovery and Privacy views across all eight languages. The library shows verified game names and icons when available. Recovery shows installed versions and asks before rollback.
- Added keyboard focus outlines, larger buttons and a compact launch layout that prioritizes recovery actions at high zoom.

- Fixed ordinary player launches on shared installations and version reporting after rollback. The full installer now stops if a staged update is pending.

- Added separate 0.4 upgrade and fresh-install instructions, expected slot states and verified rollback commands.

- Added [client integrity](docs/CLIENT-INTEGRITY.md) with paced inventory checks, Linux fs-verity observations and explicit verified repair.
- Added hybrid grant verification, installation-wide optional ML-DSA update pins and optional native publisher checks on Windows and macOS.

Upgrade Agent 0.4.0-alpha.1 directly to 0.5.0-alpha.1 alongside Core 0.5.0-alpha.1.
See the [upgrade procedure](docs/INSTALLING.md#upgrade-from-04).
The workspace and installer defaults use a new immutable version slot.
Compatibility decisions apply withdrawals across SemVer build labels.
A Linux fixture exercises signed TUF downloads, activation and rollback.

### Security

- Registered and automatic updates require an [installation-owned public TUF root](docs/UPDATES.md#provisioning-the-shared-agent-root). Existing installations need this root before the next registered update. Game registration keys cannot authorize shared binary replacements.
- Both installation paths compare copied bytes to the SHA-256 from signed TUF metadata. The manual version must match the signed version.

### Added

- Integrity reports include `agent.compatibility_layer`, `agent.compatibility_version`, `agent.host_system`, `agent.device_family`, and `agent.hardening`, so servers can recognize Wine, Proton, and Steam Deck.
- The Agent UI is available in Spanish, French, German, Brazilian Portuguese, Italian, Polish, and Russian. It follows `CERTAEL_AGENT_LANGUAGE`, then the OS locale.

### Changed

- Under Wine or Proton, Windows process mitigations that the compatibility layer does not implement are skipped and reported as `agent.hardening=degraded` instead of stopping the launch. On Windows, any mitigation failure still stops the Agent.
- Release builds use thin link-time optimization, one codegen unit, and stripped debug information. On Windows x86_64 the Agent is 14.9 MB instead of 16.1 MB and the launcher is 0.39 MB instead of 1.61 MB. A release build takes about 14% longer.
- CI caches Rust builds and the audit and SBOM tools, cancels a superseded run on the same pull request, gives every job a time limit, and checks that the workspace compiles with Rust 1.92, the minimum version in `Cargo.toml`. The `ci` job reports one result for branch protection.

## [0.4.0-alpha.1] - 2026-07-18

### Added

- A signed, publisher-branded launch splash with verified local PNG icon and optional cinematic hero artwork, plain-language progress, responsive layouts, and accessible large-text behavior.
- Truthful protected-launch milestones covering launcher verification, registration loading, registered-file hashing, game startup, secure-server admission, signed launch verification, and protected-session readiness.
- A versioned runtime-status contract with per-attempt correlation so stale status files cannot advance or complete a newer launch.
- Signed registration controls for registered game-file hashes, a bounded repair executable and arguments, and an explicit offline-play allowance.
- Actionable failure views that expose only the repair, offline, and close actions permitted by the signed registration.
- Debug-only splash preview controls for milestone, failure, viewport, zoom, and screenshot QA.

### Security

- Branding assets are constrained to safe registration-relative paths and verified for signature binding, SHA-256 digest, PNG type, animation, file size, decoded dimensions, and decoded memory before display.
- Repair launches only a signed, registered, hash-matched executable directly without a command shell.
- Offline launch never receives the private Agent channel and cannot weaken modes whose signed policy requires protected play.
- The splash reports `Protected session ready` only after authoritative server admission, signed bundle verification, matching build verification, and ready health.

### Changed

- `RuntimeStatus` advances to schema version 2 and records a launch-attempt identifier plus the current launch milestone.
- The native launcher uses AccessKit-backed accessibility integration and a wide publisher-launcher composition across normal, narrow, failure, and large-text states.

### Compatibility

- Probe ABI v1 and Agent protocol v1 remain current.
- This release is the recommended Agent for Core `v0.4.0-alpha.1` and remains compatible with existing action protocol v1 integrations.

## [0.3.0-alpha.3] - 2026-07-16

### Added

- Canonical rejection health responses for admission timeout, channel failure, frame mismatch, bundle rejection, registration mismatch, manifest verification, build mismatch, and required updates.
- Privacy-bounded cross-process correlation for Agent PID, game PID, build ID, payload length, and accepted session ID.

### Fixed

- Engine integrations can distinguish an Agent rejection from a missing or malformed health response while the return channel remains available.
- Protected-launch failures no longer depend exclusively on a terminal failure after session closure.

### Compatibility

- Probe ABI v1 and Agent protocol v1 remain current.
- This release is the recommended Agent for Core `v0.4.0-alpha.1`; no Agent update is required when upgrading from Core `v0.3.0-alpha.2`.

[0.4.0-alpha.1]: https://github.com/violetweather/Certael-Agent/compare/v0.3.0-alpha.3...v0.4.0-alpha.1
[0.3.0-alpha.3]: https://github.com/violetweather/Certael-Agent/compare/v0.3.0-alpha.2...v0.3.0-alpha.3
