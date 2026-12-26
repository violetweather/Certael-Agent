# Install or upgrade Certael Agent

<a id="platform-preview"></a>

## Get the 1.0.0 package

Upgrade **Agent 0.5.0-alpha.1 directly to 1.0.0**. Coordinate
with the game operator upgrading Core from 0.5.0-alpha.1 to 1.0.0.
Only desktop modes configured for the Agent need this step.

Windows Authenticode and macOS Developer ID signing and notarization are absent
for 1.0.0. If OS or publisher policy requires them, retain the approved version.
Do not remove a publisher pin, bypass OS warnings or weaken installation policy.
See [rollout limitations](https://github.com/violetweather/Certael-Agent/blob/main/RELEASE-1.0.0.md).
For an older 0.4 deployment use the [prior guide](https://github.com/violetweather/Certael-Agent/blob/v0.5.0-alpha.1/docs/INSTALLING.md) first.

| Starting point | Next step |
|---|---|
| 0.5.0-alpha.1 installed | [Upgrade at the same prefix](#upgrade-from-050-alpha1). |
| No Agent installed | [Install on your OS](#installation-layout) or [try an empty Linux prefix](#fresh-linux-trial). |
| 1.0.0 active | [Verify the game](#verify-the-upgrade). Skip installation. |

Select **v1.0.0** on [Agent Releases](https://github.com/violetweather/Certael-Agent/releases).
The archive names are the same across versions. Keep each tag in its own
folder. Use the Agent checksum file and signature materials from that tag.
If the matching package is missing or verification fails, stay on 0.5.0-alpha.1.

| Platform | Archive |
|---|---|
| Windows x64 | `certael-agent-windows-x86_64.zip` |
| Linux x64 | `certael-agent-linux-x86_64.tar.gz` |
| macOS Apple silicon | `certael-agent-macos-arm64.tar.gz` |
| macOS Intel | `certael-agent-macos-x86_64.tar.gz` |

Verify the selected filename, SHA-256 and provenance before extraction.
On Windows compare the result of `Get-FileHash` with the exact entry.
On macOS use `shasum -a 256`. On Linux run the following from the folder
containing the target archive and verified `checksums-sha256.txt`. Require
an OK result for that filename. Stop on any failure.

```bash
archive=certael-agent-linux-x86_64.tar.gz
grep -F "  $archive" checksums-sha256.txt | sha256sum --check
```

Extract into an empty folder. The Linux examples use the same Bash shell.

```bash
package="$(mktemp -d)"
tar -xzf "$archive" -C "$package"
```

<a id="upgrading-alpha1"></a>

<a id="upgrade-from-04"></a>

## Upgrade from 0.5.0-alpha.1

Close the game and Agent. Preserve the old version folder, stable launcher,
activation record, game registrations, trust files and update metadata.
Keep an approved backup. The installer automatically activates its new slot.

### Linux upgrade

Set `prefix` to the directory containing the existing `bin` and `lib` folders.
For the default system install use `prefix=/usr/local`. Use a terminal with
permission to manage that installation. For a user-owned trial keep your
existing prefix and run as its owner.

```bash
base="${prefix:?Set prefix to the existing installation}/lib/certael-agent"
launcher="$prefix/bin/certael-agent"
"$launcher" update-status --install-root "$base"
```

Confirm `active.version` is `0.5.0-alpha.1` and `pending` is empty.
If a pending slot exists, reconcile it through [the update guide](UPDATES.md#check-activation-and-rollback)
before continuing. If the 1.0.0 directory already exists, inspect
its activation state. After a rollback follow [Return to 1.0 after rollback](UPDATES.md#return-to-10-after-rollback).
Do not delete it, change the version flag or reinstall
over it. Otherwise run the following from the same shell.

```bash
"$package/install/install.sh" --prefix "$prefix"
"$launcher" update-status --install-root "$base"
```

Repeat the status command as a regular player after a system-wide installation.
Use the same absolute prefix in both shells. The player account only needs
read and execute access to run the launcher. Keep writes with the installer.
Expect `active.version` to be `1.0.0`, `previous.version` to match
`0.5.0-alpha.1` and `pending` to be empty. Do not activate twice.
Proceed to [check the game](#verify-the-upgrade).

### Windows and macOS

Use the verified package for the installed OS and CPU. For Windows
at the default path, run in elevated PowerShell from the extracted Windows directory.
Adjust `$base` for a custom prefix and inspect status before installing.

```powershell
$base = Join-Path $env:ProgramFiles 'Certael'
$launcher = Join-Path $base 'certael-agent.exe'
& $launcher update-status --install-root $base
```

Stop if an update is pending. With 0.5.0-alpha.1 active, run the installer
with the original prefix. Repeat the status check as a regular player in a
new PowerShell session, setting the same variables first.

```powershell
.\install\install.ps1 -Prefix $base
& $launcher update-status --install-root $base
```

On macOS use the same prefix and launcher layout as Linux with the macOS
package. Use trusted platform-specific packages for system installations.
Consult [publisher checks](CLIENT-INTEGRITY.md#pin-the-shared-updater) before
running the corresponding installer.

## Fresh Linux trial

After extracting the archive above, create a temporary user-owned prefix.
Save its path for future status checks. A fresh install has no prior slot.

```bash
prefix="$(mktemp -d)"
printf 'Trial directory %s\n' "$prefix"
base="$prefix/lib/certael-agent"
launcher="$prefix/bin/certael-agent"
"$package/install/install.sh" --prefix "$prefix"
"$launcher" update-status --install-root "$base"
```

Expect `active.version` to be `1.0.0`. To build from source instead,
run `cargo build --workspace --release --locked` at the Agent root. Use
a complete distribution with both executables and the matching probe.

## Verify the upgrade

1. Confirm Core is ready through migration 028. Keep registrations and
   the existing shared TUF root and update pin. Omit both provisioning
   arguments on upgrades. A game's `--update-root` is separate.
   For the first shared root, follow [root provisioning](UPDATES.md#provisioning-the-shared-agent-root).
   Registered updates require a configured, trusted update service.
2. For a registered build with a signed inventory on Linux or macOS, set `REGISTRATION_ID`
   to the actual ID. Use the same registry and account as the original
   installation. A new installation needs [registration](#register-a-game)
   before this check. For a custom registry, supply its `--registry-root`.

```bash
"$launcher" list-games
"$launcher" check-game --registration-id "${REGISTRATION_ID:?Choose a registered test game}"
```

For the default Windows install use the PowerShell variables set above.
Set `$registrationId` to a verified game ID from the list.

```powershell
& $launcher list-games
& $launcher check-game --registration-id $registrationId
```

3. Review any mismatch with the publisher. Use [repair](CLIENT-INTEGRITY.md#launch-and-file-checks)
   only with user consent. Relaunch the protected test game and confirm
   server acceptance of a fresh session. Check the previous slot again.
4. If validation fails, keep protected admissions closed. With the game
   closed and a verified previous slot confirmed, use [rollback](UPDATES.md#check-activation-and-rollback).
   Restore the matching game and policies. Check status after switching.

## Installation layout

These commands are for a new system-wide installation. Existing installations should use [the upgrade steps](#upgrade-from-050-alpha1).
The Agent is installed once per computer. Games do not copy it into their own
directory. The base install has no game-specific global trust store. Each game
is added through a signed registration binding its public verification keys,
TUF update root, executable path, channel, and publisher endpoints.

For shared Agent updates, [provision the Agent public TUF root](UPDATES.md#provisioning-the-shared-agent-root)
separately from game registration. The per-game root remains part of the
signed registration format and cannot authorize installation-wide updates.

## Windows 11 x64

1. Extract the Windows release ZIP.
2. Open an elevated PowerShell in the extracted directory.
3. Run:

   ```powershell
   .\install\install.ps1
   ```

The launcher is installed at `C:\Program Files\Certael\certael-agent.exe`.

## macOS 15 or Ubuntu 24.04

1. Extract the matching release archive.
2. Run:

   ```bash
   sudo ./install/install.sh
   ```

The launcher is `/usr/local/bin/certael-agent`.

## Register a game

The publisher distributes `registration.pb`, `publisher-trust-store.json`, and
`update-root.json` with the game. Register them with the installed game root:

```powershell
& 'C:\Program Files\Certael\certael-agent.exe' register-game `
  --registration C:\Game\Certael\registration.pb `
  --publisher-trust-store C:\Game\Certael\publisher-trust-store.json `
  --update-root C:\Game\Certael\update-root.json --game-root C:\Game
```

```bash
sudo certael-agent register-game \
  --registration /opt/game/certael/registration.pb \
  --publisher-trust-store /opt/game/certael/publisher-trust-store.json \
  --update-root /opt/game/certael/update-root.json --game-root /opt/game
```

The installer accepts the same four options to install and register in one
step. They are all-or-nothing. Registrations are isolated under
`C:\ProgramData\Certael\games` or `/usr/local/etc/certael/games` and contain
public material only. Never distribute a signing private key.

Before a registration or key expires, install the publisher's newly signed
replacement atomically with `update-game-registration` and the same four
arguments. The registration ID must remain the same. Interrupted replacement
is recovered on the next registration operation; incomplete trust bindings fail
closed.

Publishers can add a signed local icon and optional cinematic hero image with
`--branding-manifest` and `--branding-root`. The arguments must be supplied
together. See [the publisher launch splash guide](LAUNCH-SPLASH.md) for the
manifest fields, asset checks, registered-file hashing, repair, and offline-play
controls.

## Launch a protected game

```bash
certael-agent list-games
certael-agent launch-game --registration-id my-game-production
```

Windows uses the equivalent installed paths. The Agent starts the game with a
private inherited channel. The game relays a server-signed policy, short-lived
launch grant, and signed whole-build manifest through its engine SDK. Offline and Agent-disabled game
modes may start the game directly.

The stable launcher is separate from versioned Agent binaries. It validates the
atomic activation record and hashes the selected Agent before every start. This
allows a verified update or rollback to take effect on the next launch without
overwriting a running executable. See [UPDATES.md](UPDATES.md).

Use registrations from a verified publisher. Keep private keys outside the
installation. If game registration fails, inspect the active slot before
retrying. The Agent installer can activate a slot before registering a game.

## Diagnose a source build

Use the **direct binary** from the verified 1.0.0 archive. A stable launcher can
attempt automatic recovery before it starts the selected binary. The diagnostic
itself makes no repairs or activation changes.

```sh
target/release/certael-agent doctor --install-root "$ROOT"
target/release/certael-agent doctor --install-root "$ROOT" --registration-id "$GAME"
```

Use the directory that holds activation.json. All recorded slots must match
their expected file hashes. With a registration, the signed game inventory
must also be present and match. A verified pending update prints a summary
and returns a failure exit code until it is resolved. A missing previous
slot on a new installation is normal. A listed but damaged previous slot
requires attention even when the active copy is healthy. Only the regular
protected launch verifies admission, live policy and server challenges.
