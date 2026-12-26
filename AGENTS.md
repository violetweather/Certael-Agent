# Working on Certael Agent

## Direct Agent upgrade

The supported walkthrough starts at Agent `0.5.0-alpha.1` and targets
`1.0.0`. Core moves from `0.5.0-alpha.1` to `1.0.0`.
Skip desktop setup for modes that do not use the companion.

- Read [the installer guide](docs/INSTALLING.md) and [rollback steps](docs/UPDATES.md#roll-back-a-failed-upgrade).
  Verify the exact release tag and checksum before running any installer.
  The filename alone cannot distinguish these two versions.
- Read `update-status` through the stable launcher. Stop on a pending slot,
  an unexpected prefix or a failed verification. If the target is already
  active, verify the registered game and skip installation.
- Run the full installer once at the original prefix. Expect active
  `1.0.0`, previous `0.5.0-alpha.1` and no pending slot. Preserve the
  shared TUF root, optional public pin, metadata and registrations. Never
  pass `--version` to relabel a binary. No second activation is needed.
- After a shared install, test the launcher as a separate player account. On Linux run `bash scripts/smoke-shared-install.sh target/release` with a disposable test prefix and access to the `nobody` account.
- Record OS, old and new slot, protected launch result and rollback outcome.
  Consult [client integrity](docs/CLIENT-INTEGRITY.md) for optional keys.
  Run `check-game` without repair unless the user requests repair.

## Building and verifying a distribution

1. Record the source revision, target platform, active slot and installation
   path. Use a separate prefix for a staging trial. Preserve the production
   launcher, registrations, activation state and installation-owned trust.
2. Build both programs with `cargo build --workspace --release --locked`.
   Package the launcher, Agent, matching native probe, compatibility file,
   install scripts and guides together. Never replace the running executable.
3. Use the installer from the extracted package. For a new installation
   with registered updates, provision the verified public Agent root once.
   If one is already installed, omit the root argument. A publisher's game
   update root has a separate purpose. Keep signing keys outside the package.
4. Check `update-status --install-root` through the installed launcher.
   Test a protected launch with a compatible Core and a new signed game
   manifest. Restore a previous verified slot on a failed upgrade and verify
   status again. Never wipe the metadata directory to force an update.
5. Run `cargo fmt --all --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`,
   `cargo test --workspace --locked` and `scripts/verify-local.sh`. On Linux
   run `python3 scripts/smoke-signed-update.py target/release/certael-agent`
   with OpenSSL and Python cryptography installed. The fixture uses temporary
   keys and loopback HTTPS. It cannot establish production custody.
6. Keep the Cargo workspace, lockfile, both installer defaults, release
   compatibility metadata and documentation aligned. Validate the package
   contents and capture checksums before distributing a staging build.
   Preserve platform publisher policies even if an unsigned build cannot be installed. Report untested operating systems and follow [release evidence](docs/ROADMAP.md)
   for production. Label unsigned staging builds explicitly.

## Checks for 1.0.0

With the verified target binary, run `doctor --install-root <root>` directly before a staged
update. Include `--registration-id <id>` to verify the game inventory. Check the exit
status. Never infer successful admission from a local inventory check. Keep
`scripts/root_ceremony.py` on an offline machine and give it public data only.
Use disposable keys in the signed update rehearsal. Do not use them for deployment.
