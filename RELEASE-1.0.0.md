# Certael Agent 1.0.0

Upgrade from 0.5.0-alpha.1 using the [same-prefix installer](https://github.com/violetweather/Certael-Agent/blob/v1.0.0/docs/INSTALLING.md).
Keep the update root, metadata, previous slot, pins and registrations. Use
`doctor` to inspect installation health and the registered game inventory.
Launch a protected match with the matching Core adapter before broad rollout.
The probe ABI, IPC and report protocol stay at version 1.

## Release limitations

- Windows binaries lack Authenticode. macOS binaries lack Developer ID signing and notarization. Keep enforced publisher checks in place. Use an approved build if your environment requires them.
- Verify the exact archive, checksum, Sigstore bundle and provenance. These checks authenticate release artifacts independently of operating-system signatures.
- Linux screen-reader support depends on three libraries with maintenance notices, RUSTSEC-2026-0370, RUSTSEC-2026-0371 and RUSTSEC-2026-0372. Only those three notices receive a 1.0.0 audit exception. Known vulnerability checks stay enabled.
- Independent review, real-device validation, scale testing and production offline key custody remain outstanding. The offline root rehearsal uses disposable keys. No new production update root is distributed here.

Roll out to a small group first. If verification or a protected launch fails,
stop and follow [rollback](https://github.com/violetweather/Certael-Agent/blob/v1.0.0/docs/UPDATES.md#roll-back-a-failed-upgrade).
