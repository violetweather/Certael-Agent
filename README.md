# Certael Agent

Certael Agent is the optional user-mode integrity companion for [Certael](https://github.com/violetweather/Certael). It launches approved game builds, establishes a private inherited channel with the game, and produces nonce-bound, signed integrity reports for the authoritative server.

The Agent has no kernel driver, does not make a client trustworthy, and never authorizes gameplay state. Its evidence is advisory and must be combined with server-authoritative validation.

## Agent 1.0.0

[Agent downloads and checksums](https://github.com/violetweather/Certael-Agent/releases/tag/v1.0.0) ·
[Matching Core release](https://github.com/violetweather/Certael/releases/tag/v1.0.0) ·
[Release notes](CHANGELOG.md)

The redesigned desktop app brings Games, Recovery and Privacy together in
eight languages. Launch progress shows when a game is still waiting for
server admission. Signed updates use installation-owned trust. Wine, Proton
and Steam Deck compatibility reporting is available to game operators.

Use the checksum file from this exact tag. The platform archive names stay
the same across versions. Version 1.0.0 does not include Windows Authenticode
signing or macOS notarization.

## Upgrade to 1.0.0

[Move Agent 0.5.0-alpha.1 directly to 1.0.0](docs/INSTALLING.md)
at the original install location. Use the target [Agent archive](docs/INSTALLING.md#get-the-100-package)
for your platform. Keep the previous slot, update metadata, trust files and
registrations. [Verify the active version](docs/INSTALLING.md#verify-the-upgrade)
and test the game with Core 1.0.0. If needed, [roll back](docs/UPDATES.md#roll-back-a-failed-upgrade).

See [AGENTS.md](AGENTS.md) for automation and [client integrity](docs/CLIENT-INTEGRITY.md)
for optional features after the upgrade.

## Install a prebuilt release

Use the commands below only for a fresh installation from a verified platform release.

Normal players and game developers do not need Rust or a native compiler.
Extract the archive and run the included installer as an administrator. The
Agent installs once; each game is added with a publisher-signed registration.

```powershell
.\install\install.ps1
```

```bash
sudo ./install/install.sh
```

See [the complete installation guide](docs/INSTALLING.md), including installed
paths, launch commands, upgrades, and status checks. Verified staged
updates and rollback are documented in [the secure update guide](docs/UPDATES.md).
Required-update states and cross-product support decisions are documented in
[the compatibility guide](docs/COMPATIBILITY.md). Publisher branding,
registered-file verification, and launch recovery actions are documented in
[the launch splash guide](docs/LAUNCH-SPLASH.md).

## Using the desktop Agent

Open the installed launcher without arguments. The sidebar moves above the content in narrow windows. **Games** shows the games
registered on this computer. If a game is missing, finish its publisher's
installation and select **Refresh games**. The last reported status is a
record of the last launch. Wait for server admission on each new launch.

**Recovery** shows the active, previous and pending versions. Close games
before repair or rollback. Check the proposed version before confirming a
rollback. A pending update must be resolved first. See [update recovery](docs/UPDATES.md#check-activation-and-rollback).

**Privacy** explains the data the Agent can report, the data it leaves
private and the game server's role. Tab moves between controls. Enter or
Space activates the focused button.

## Installation diagnostics and offline tools

Agent 1.0.0 adds [installation diagnostics](docs/INSTALLING.md#diagnose-a-source-build)
and [offline root assembly](docs/TUF-CEREMONY.md#assemble-a-public-root).
Use the packaged binary for diagnostics and the reviewed source checkout for the offline script. Read the [release limitations](https://github.com/violetweather/Certael-Agent/blob/main/RELEASE-1.0.0.md) before rollout.

## Build from source

```bash
cargo test --workspace
cargo run -p certael-agent -- inspect --game /path/to/game
cargo run -p certael-agent -- launch --game /path/to/game \
  --trust-store /path/to/certael-agent-trust.json -- --game-argument
```

Run the complete local format, lint, test, release-build, installer, launcher,
and trust-store smoke suite with `./scripts/verify-local.sh` on macOS or Linux.

For source-only development, the legacy explicit `launch` command accepts one
trust store. Production installs use `register-game` and `launch-game`, which
isolate trust and update roots per game. A trust store pins the game operator's
Ed25519 Agent signing roots. Start from
[`examples/trust-store.example.json`](examples/trust-store.example.json), replace
the example public key and validity window, and install it outside the
game-writable directory. It must not be group- or world-writable on Unix:

```json
{
  "keys": [{
    "key_id": "production-agent-2026-01",
    "public_key_hex": "64 lowercase hexadecimal characters",
    "not_before_unix": 1782864000,
    "not_after_unix": 1814400000,
    "revoked": false
  }]
}
```

The launched game receives a private inherited socket descriptor in `CERTAEL_AGENT_FD` on Unix. Windows receives separate restricted inherited anonymous-pipe handles. These are local process handles, not network listeners.

After `AgentHelloV1`, the game obtains a signed policy, short-lived launch
grant, and signed whole-build manifest from its authoritative server. It sends
all three in `AgentLaunchBundleV1`, relays fresh server challenges, forwards
signed reports, and can relay a signed revocation. Missing trust roots, altered
files, wrong builds, expired state, missed deadlines, changed process identity,
and malformed frames fail closed.

When Core's signed policy requires a newer Agent, a registered launch publishes
an `update_required` state, verifies and stages the matching TUF target, and
surfaces relaunch, repair, or rollback actions in the GUI. The game is not left
running after a failed protected admission.

## Privacy boundary

The Agent reports approved build-file hashes, executable identity, its own/game process relationship, loaded image basenames, debugger observation, probe health, and timestamps. It does not collect keystrokes, screenshots, window titles, unrelated processes, network history, raw memory, usernames, email addresses, or full command lines.

See [SECURITY.md](SECURITY.md) for reporting vulnerabilities.
