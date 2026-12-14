# Desktop integrity trial

Test optional controls after upgrading Agent 0.4.0-alpha.1 and Core 0.4.0-alpha.4 to 0.5.0-alpha.1. Start with
[installation](INSTALLING.md) and preserve the previous version directory.
The Agent runs in user space with no kernel driver. A game server must still
authorize every gameplay change. Treat verification outcomes as evidence.

## Launch and file checks

The Agent rechecks the signed build inventory in the background during play.
It reads the listed game files in 256 KiB chunks, pauses between reads and
waits a minute between completed scans. Large installs can take many minutes.
Avoid logs, mutable settings, player content and caches in the inventory.
An in-progress or completed scan cannot guarantee the current memory image.

Signed reports include `game.content`. Pending means the first scan is
incomplete. Matched means the last complete pass matched. Unavailable means
some checks could not finish and a later scan can retry. Changed lasts for
the session. Close the game, check the installed version and offer repair.

```bash
certael-agent list-games
certael-agent check-game --registration-id "$REGISTRATION_ID"
certael-agent check-game --registration-id "$REGISTRATION_ID" --repair
```

Use the third command only with user consent and the game closed. It checks
the registration inventory, runs the registered and verified repair program
once if needed, waits for it and checks again. The publisher supplies the
repair program. Missing file bindings or unsafe paths need manual assistance.
Start a new session after successful repair.

On Linux x64 and arm64, `game.fsverity` reports all, partial, unconfirmed or
unknown coverage using [fs-verity measurement](https://docs.kernel.org/filesystems/fsverity.html).
No filesystem policy is changed. The Agent still compares file SHA-256 values.
Unsupported filesystems, assistive software and overlays do not establish guilt.

## Grant keys

Configure Core using `docs/client-integrity.md` in the matching Core source.
Upgrade every verifier before issuing a hybrid grant. In the trusted game
key store add a new `keys` entry with `key_id`, `public_key_hex` (Ed25519),
`not_before_unix`, `not_after_unix` and `ml_dsa_65_public_key_hex`. This last
value is 3,904 hex digits for the 1,952 raw bytes. Convert the public file
from `certaelctl pq-key generate` with the following command.

```bash
python3 - grants.pub.pem <<'PY'
import base64, pathlib, sys
lines = pathlib.Path(sys.argv[1]).read_text().strip().splitlines()
assert lines[0] == "-----BEGIN CERTAEL ML-DSA-65 PUBLIC KEY-----"
raw = base64.b64decode("".join(lines[1:-1]), validate=True)
assert len(raw) == 1952
print(raw.hex())
PY
```

A pinned ID always requires both signatures. Leave legacy IDs available only
during migration. After all policies, builds and grants have switched, set
`require_hybrid_grants` to true at the top level. Keep the key store under
64 KiB, protected from other writers. Reissue and verify the game registration
whenever its trusted file digest changes. Keep trusted time and key-expiry
checks enabled. These keys cover the four grant types in [the protocol](PROTOCOL.md).
Never copy signing seeds or private keys to a player computer.

## Pin the shared updater

First obtain and independently verify both the [Agent TUF root](UPDATES.md)
and the separate installation-wide update public key. Test the repository
with dual-signed targets before requiring them. Example for a new Linux trial
from a verified package with both public files in the current directory.

```bash
prefix="$(mktemp -d)"
./certael-agent check-update-pin updates.pub.pem
./install/install.sh --prefix "$prefix" --agent-update-root root.json \
  --agent-update-pq-key updates.pub.pem
"$prefix/bin/certael-agent" update-status --install-root "$prefix/lib/certael-agent"
```

The format check does not authenticate the source. Windows uses
`-AgentUpdateRoot` and `-AgentUpdatePqKey`. On later installs omit both
arguments to keep the same anchors. Use administrator-controlled storage.
The optional pin is `agent-update-ml-dsa-65.pem` beside `activation.json`.
Rotate it through a separately authenticated administrative procedure.
Allow only reviewed versions when rolling back. Earlier Agents do not
enforce this pin. Recheck both anchors after any interrupted install.

For a pinned installation, both normal TUF validation and an ML-DSA-65
signature in the target's `custom.ml_dsa_65` field must pass before installing.
Core's `certaelctl agent-update sign` prepares the custom object. Preserve
its version, channel, platform, exact filename and digest. TUF metadata roles
continue to use their existing keys. The library's standalone staging-only
API has no installation context. It cannot authorize an installation.
The extra signature does not authenticate a manually extracted installer.

For signed distributions, Windows installers accept
`-PublisherCertificateSha256` with the approved signer's certificate SHA-256
in hex. macOS installers accept `--apple-team-id` and check the signature,
team and Hardened Runtime. These switches cover the Agent, launcher and probe
at install time. Obtain the expected value separately and verify the package,
installer and macOS notarization independently. Verify the Linux release archive and its provenance before running its installer.

## Local update rehearsal

From the Agent repository after `scripts/verify-local.sh`, use a disposable
directory and a matching Core CLI with ML-DSA support. Python cryptography,
OpenSSL and a Linux host are needed. The fixtures contain inert text only.
Never point this test at a live installation.

```bash
(
  set -eu
  umask 077
  trial="$(mktemp -d)"
  trap 'rm -rf "$trial"' EXIT
  certaelctl pq-key generate "$trial/private.pem" "$trial/public.pem" >/dev/null
  for v in 1.0.0 1.1.0; do
    printf 'Certael inert fixture %s' "$v" >"$trial/fixture-$v"
    certaelctl agent-update sign "$trial/fixture-$v" "$v" test linux \
      "$trial/private.pem" "$trial/$v.json"
  done
  CERTAEL_TEST_PQ_FIXTURES="$trial" python3 scripts/smoke-signed-update.py target/release/certael-agent
)
```

Confirm the missing supplemental signature is refused, then both matching
versions install, activate and roll back. Repeat without the environment
variable for a legacy TUF-only install. Record results separately from
native publisher tests, public release signing and an independent review.
