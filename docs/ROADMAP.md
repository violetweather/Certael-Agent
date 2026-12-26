# 1.0 evidence gates

The Linux 0.5.0-alpha.1 installer trial covers a fresh prefix, a direct upgrade from 0.4.0-alpha.1 and rollback to that slot. The [local signed fixture](UPDATES.md#check-activation-and-rollback) uses temporary keys. These checks leave production custody and cross-platform evidence open.

The 1.0.0 test fixture exercises the full offline signing threshold using
disposable public metadata and the real updater. The [ceremony](TUF-CEREMONY.md)
still needs distinct human custodians and independent verification.

1.0.0 is a product release with [explicit exceptions](https://github.com/violetweather/Certael-Agent/blob/main/RELEASE-1.0.0.md). The unchecked rows remain outstanding. The version number alone cannot establish production assurance.

- [x] Separate repository and license boundary
- [x] Canonical v1 report model and Ed25519 proof
- [x] Strict size, session, nonce, sequence, and digest-chain verification
- [x] Panic-contained probe C ABI
- [x] Private inherited Unix launch channel
- [x] Bounded typed IPC framing with malformed/oversized-frame tests
- [x] Revocable signing-key ring and canonical signed policy verification
- [x] Short-lived launch-grant verification bound to Agent key and policy digest
- [x] Fresh one-time challenge handling and chained signed report state
- [x] TUF metadata rotation, expiration, rollback, and target verification library
- [x] Restricted inherited Windows anonymous-pipe implementation
- [x] Live signed policy/grant, challenge, report, and shutdown channel loop
- [x] Permission-checked operator trust store with overlapping/revoked keys
- [x] Core-backed launch-grant, one-time challenge, report, health, and revocation transport
- [x] Core-owned signed immutable policy lifecycle with durable approvals and tenant isolation
- [x] Atomic versioned platform installer, verified launcher, activation, recovery, and rollback
- [x] Signed per-game registration with isolated trust and TUF roots
- [x] Signed whole-build manifest verification before protected admission
- [x] Timed heartbeat, report deadline, expiry, disconnect-grace, and signed-revocation state machine
- [x] Trusted automatic update selection and GUI launch/update/recovery controls
- [x] Stable process-start identity binding on Windows, macOS, and Linux
- [x] Workflow gates after 1.0.0 for Authenticode, Developer ID, and notarization credentials
- [ ] Exercised offline 2-of-3 TUF root ceremony
- [x] Windows child-process mitigations and Agent process mitigations
- [ ] Windows Authenticode signing and validation evidence
- [ ] macOS Developer ID, notarization, hardened-runtime, and Mach-O checks
- [x] Linux ELF build-ID reporting and pidfd liveness checks
- [x] Prebuilt-package automation for Godot, Unity, and Unreal Agent probes
- [ ] Pinned editor/player execution evidence for all three engines and four platforms
- [x] Native minimal UI and telemetry disclosure screen
- [x] Core-enforced configurable raw Agent report retention capped at 24 hours
- [x] Core-enforced 30-day maximum for evidence containing advisory Agent findings
- [x] Core tenant/environment-scoped raw and derived evidence deletion exercise
- [ ] 100,000-session load and 24-hour soak evidence
- [x] Nonempty SBOM, checksums, keyless signature, provenance, and verification automation
- [ ] Authenticode, Developer ID, notarization, and independently verified release evidence
- [ ] External security, cryptographic, and privacy review with no open high findings

Unchecked items are not implemented claims.
