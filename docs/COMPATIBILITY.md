# Compatibility and required updates

Certael Agent evaluates two independent, signed controls before protected play:

1. Core's short-lived Agent policy states the minimum Agent version for the
   requested game/environment.
2. Certael's offline-signed compatibility manifest records supported,
   deprecated, required-update, withdrawn, unknown, and indeterminate product
   states.

The authoritative Core deployment refuses to mint a new protected launch when
its signed compatibility policy does not allow the component stack. The Agent
independently checks the signed launch policy and the version/ABI declarations
inside the signed whole-build manifest.

## Player-visible states

| Agent state | Meaning | Action |
|---|---|---|
| `update_required` | Installed Agent is below the signed minimum | Wait while the trusted update is checked |
| `updating` | TUF metadata and target are being verified | Do not copy or replace Agent files |
| `update_ready` | Verified immutable version is staged | Close and relaunch to activate |
| `update_failed` | No safe update could be staged | Use **Check trusted update** or run repair as administrator |
| `rejected` | Admission failed before protected play | Read the bounded public reason and correct the named registration, manifest, build, or channel problem |

Starting with `v0.3.0-alpha.3`, the Agent sends a canonical rejection health
frame before closing whenever the response channel remains usable. Local logs
include Agent PID, game PID, build ID, admission payload length, and the bound
session ID; signed launch payloads and private keys are never logged. Pair this
release with Core `v0.3.0-alpha.2` or newer so canonical initial health messages
whose zero timestamp is omitted are decoded correctly.

For a signed registered game, `launch-game` derives the HTTPS repository,
and channel from that registration. The installed Agent selects the platform,
trust root and update state. See [shared update trust](UPDATES.md#provisioning-the-shared-agent-root). On `agent_update_required`, it automatically verifies and stages
the matching TUF target. It never executes an unverified download and never
overwrites the running process.

The GUI reads live status and offers trusted update, activation, interrupted
update recovery, and last-known-good rollback actions. Its update action uses
the platform's administrator approval UI for a system-wide installation; the
registration ID is passed as a separate bounded argument. Offline games and modes
whose server policy disables Agent remain available without this flow.

## Operator check

The Agent CLI can independently verify the Core-compatible binary manifest:

```bash
certael-agent compatibility-check \
  --manifest compatibility.pb \
  --trust-store compatibility-trust-store.json \
  --product agent --version 0.5.0-alpha.1 --protocol 1
```

The compatibility key is a dedicated offline release key. A game publisher's
Agent policy key, per-game trust store, and TUF root do not replace it.

## Breaking change in 0.3 alpha

Whole-build manifests now contain the Core SDK version, engine adapter and
version, Core C ABI, action protocol, Agent protocol, and probe ABI. Earlier
alpha Agents drop those fields during Protobuf decoding, causing canonical
encoding verification to fail safely. Upgrade Core and Agent together,
regenerate the protected build manifest, and start a fresh Agent session.

## Steam Deck, Proton, and Wine

The Windows Agent can run inside Proton or Wine (for example on Steam Deck or
desktop Linux), and the native Linux Agent runs on SteamOS. Every integrity
report now says where the Agent runs, as advisory observations:

| Observation | Values |
|---|---|
| `agent.compatibility_layer` | `none`, `wine`, or `proton` |
| `agent.compatibility_version` | Wine/Proton version string (sanitized, at most 64 characters) |
| `agent.host_system` | Host kernel reported by Wine, for example `Linux` |
| `agent.device_family` | `steam_deck` or `desktop` |
| `agent.hardening` | `full`, or `degraded` when the compatibility layer could not apply a Windows process mitigation |

Under Wine or Proton, Windows mitigations that the compatibility layer does not
implement (DEP policy, strict handle checks, extension-point and image-load
policies, and child-process mitigation attributes) are skipped instead of
stopping the launch, and the report says `agent.hardening=degraded`. On real
Windows, any mitigation failure still stops the Agent.

These signals are environmental. Detecting Wine is easy to fake in either
direction, so they must never decide a ban or a kick on their own. Use them in
signed policy to:

- keep Proton players in normal queues while you calibrate,
- separate Steam Deck telemetry when you tune behavioral thresholds, and
- explain why a report shows different loaded modules than native Windows.

If your game ships a native Linux build, prefer it on Steam Deck: the native
Linux Agent keeps full hardening and reports `agent.compatibility_layer=none`.

## Direct upgrade to 0.5.0-alpha.1

Move from Agent 0.4.0-alpha.1 and Core 0.4.0-alpha.4 to 0.5.0-alpha.1 together. Both use protocol
v1. Build metadata following a plus sign does not change whether a version is
withdrawn. Prerelease identifiers still distinguish versions. Check the
[installation steps](INSTALLING.md) before replacing the current slot.
