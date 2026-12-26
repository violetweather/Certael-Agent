# Secure updates

For 1.0.0 see [optional hybrid update verification](CLIENT-INTEGRITY.md#pin-the-shared-updater). Keep the installation pin on upgrades.

**Agent 0.5.0-alpha.1 to 1.0.0** uses the [same-prefix installer](INSTALLING.md#upgrade-from-050-alpha1).
A full installer activates the new slot. A staged download follows the
separate activation process below. Preserve existing trust material.

The updater uses the audited `tough` implementation of The Update Framework. It always enables safe expiration enforcement, persists metadata for rollback detection, follows signed root rotation, applies strict metadata size/update limits, requires HTTPS repositories, and stages targets only after their signed length and hash verify.

The trusted root is shipped out of band with the Agent. Stable releases require an exercised offline 2-of-3 root-key ceremony and separate online timestamp, snapshot, and targets roles. Private keys are never placed in this repository or ordinary workflow configuration.
The exact custody, rotation, negative-test, and public-evidence procedure is in
[TUF-CEREMONY.md](TUF-CEREMONY.md).

Staging does not replace a running executable. After TUF verification, the
installer copies the target into an immutable version directory, verifies its
SHA-256 digest again while copying, fsyncs it, and records a pending slot. A
single bounded `activation.json` state file selects the active, previous, and
pending slots. Unix uses atomic rename; Windows uses write-through
`MoveFileExW` replacement. Activation, rollback, and interrupted-update
recovery never execute bytes whose recorded digest no longer matches.

The running Agent is never overwritten. The installed `certael-agent-launcher`
re-verifies the selected slot and its complete SHA-256 digest on every start,
then executes that immutable version. Incomplete temporary directories are not
eligible slots, invalid pending versions are discarded during recovery, and an
invalid active version can only fall back to a still-valid previous slot.

Normal users run `update-registered-game --registration-id ID --activate` or
use the GUI. The game registration selects the HTTPS mirrors and channel. Only the Agent
installation's public TUF root authorizes changes to the shared binary.
Metadata and staging live in the installation's `updates/` directory.
The installer compares the bytes it copied with the SHA-256 value from the
signed target metadata. The
lower-level `update` command remains for release engineering. Inspect an install
with `update-status`, then use `activate-update` for the next launch. If operational
checks fail, `rollback-update` atomically selects the prior verified slot.

## Provisioning the shared Agent root

An administrator must obtain the Agent's public TUF root from the trusted
Agent distribution and verify it out of band. Use the optional
`--agent-update-root FILE` on Linux and macOS or `-AgentUpdateRoot FILE` on
Windows for the first installation. For an existing installation, provision
`agent-update-root.json` in the protected installation directory alongside
`activation.json`. Only administrators should be able to write the directory.
Preserve the root and metadata when upgrading. Follow the TUF rotation
procedure for root changes. Never substitute a game's registration file
or its `--update-root` value. Without the installation root, registered
updates fail closed. Ordinary launches that require no update still work.

During protected launch, a signed `agent_update_required` decision triggers the
same TUF verification and immutable staging automatically for registered games.
The live state progresses through `update_required`, `updating`, and
`update_ready` (or `update_failed`). Activation remains a relaunch boundary so
the running executable is never replaced. System-wide installations use the
GUI's OS-native administrator approval flow (Windows UAC, macOS administrator
authorization, or Linux PolicyKit) before writing the immutable install slot.
See [COMPATIBILITY.md](COMPATIBILITY.md).

The 1.0.0 archives lack Windows Authenticode, Apple Developer ID and
notarization. Sites enforcing those checks must keep their approved version.
The normal platform-signing requirements resume with the next 1.x release. Archives are checksummed,
SBOM-attached, provenance-attested, and keyless-signed. The offline 2-of-3 TUF
root ceremony remains an operator release gate.

## Check activation and rollback

Run from an administrator-managed terminal for a system-wide installation.
For a trial, substitute your actual prefix and run as its owner. Close active
games before switching versions. Inspect status before taking any action.

```bash
prefix="${prefix:?Set the existing prefix first, normally /usr/local}"
base="$prefix/lib/certael-agent"
"$prefix/bin/certael-agent" update-status --install-root "$base"
```

```powershell
$base = Join-Path $env:ProgramFiles 'Certael'
$launcher = Join-Path $base 'certael-agent.exe'
& $launcher update-status --install-root $base
```

Expect the active version to match the installed package. For a verified staged
download with a pending slot, replace `update-status` with `activate-update`.
The full installer already activates its new slot. When a previous verified
slot exists and rollback is intended, use `rollback-update` in the same command.
Repeat the status check and launch a test game. The compatibility policy still
applies after rollback. If no previous slot exists, restore a complete
compatible distribution from trusted backups. Keep the installation root,
metadata and registrations intact.

### Roll back a failed upgrade

Only proceed if the prior signed compatibility policy permits that version,
the previous slot is verified and the game is closed. Keep the original
launcher and root variables from the checks above. The Linux and macOS
commands use the current prefix. Windows uses the current PowerShell variables.

```bash
"$prefix/bin/certael-agent" rollback-update --install-root "$base"
"$prefix/bin/certael-agent" update-status --install-root "$base"
```

```powershell
& $launcher rollback-update --install-root $base
& $launcher update-status --install-root $base
```

Expect the original version to be active again. Rollback swaps the active
and previous slots. Running it twice switches back. If the new version is
still listed as previous, resolve the issue and verify the policy and slot
before switching back. Do not reinstall over that directory. On a shared
installation, recheck status as a regular player. Keep the trust files.

<a id="return-to-05-after-a-rollback"></a>

### Return to 1.0 after rollback

Confirm 0.5.0-alpha.1 is active, 1.0.0 is the verified previous slot and
no operation is pending. Once the original problem is fixed and policy
permits 1.0.0, run the rollback command above exactly once to swap slots.
Check the active version, then repeat a protected launch as a regular user.
Keep the installation root, supplemental pin and metadata throughout.

## Verification fixture

The Linux test in `scripts/smoke-signed-update.py` uses a disposable two-of-three
root, a loopback HTTPS repository, and inert targets. It exercises staging,
activation, and rollback. Production key custody and live publishing remain
separate [ceremony requirements](TUF-CEREMONY.md).
