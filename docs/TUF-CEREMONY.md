# TUF root ceremony and release evidence

For [the 0.5.0-alpha.1 upgrade](INSTALLING.md#upgrade-from-04), preserve the installation-owned root and metadata. A routine binary upgrade does not require a new root ceremony.

After the ceremony, provision only the verified public root using the [installation procedure](UPDATES.md#provisioning-the-shared-agent-root). Keep publisher registration roots separate. Preserve the active root and metadata during a package update.

Stable 1.0 updates require a witnessed offline root ceremony. This document is
a runbook; checking the roadmap gate requires carrying it out with real
operator-controlled keys and publishing the non-secret evidence.

## Roles and custody

- Root: three offline Ed25519 keys held by three distinct custodians; threshold 2.
- Targets: online release signer, threshold 1, short rotation interval.
- Snapshot: separate online signer, threshold 1.
- Timestamp: separate online signer, threshold 1, shortest expiry.
- No root private key may exist on a CI runner, network service, source tree,
  engine project, release archive, or shared password manager entry.

Each custodian generates their root key on a freshly prepared offline device,
records the public key fingerprint by two independent channels, and keeps an
encrypted offline backup under separate physical control. Ceremony workstations
must have synchronized clocks before disconnection and must not be reconnected
until secret material has been removed.

## Initial ceremony

1. Record date, location, participants, tool binary digest, OS image digest,
   and the intended root metadata version and expiry.
2. Verify all three public-key fingerprints aloud and in the written record.
3. Construct root metadata with exactly the roles and thresholds above.
4. Have two custodians independently sign the exact canonical root bytes.
5. On a separate clean machine, verify both signatures, threshold, expiry,
   version, and role separation from the resulting public root.
6. Copy only the signed public `root.json` and ceremony record out through
   write-once media. Hash them before and after transfer.
7. Destroy temporary plaintext secret material and record the disposition.
8. Install the public root in release packages and test an update, an expired
   timestamp, a tampered target, and a rollback attempt.

## Rotation and emergency recovery

Every root rotation is signed by the threshold of both the old root and the new
root. Versions increase by exactly one. Test sequential rotation through every
intermediate root because clients reject skipped trust transitions. A suspected
online-role compromise rotates that role with the offline root; a suspected
root compromise triggers the documented incident process and must not be
handled by silently replacing the shipped root.

## Evidence bundle

Publish no secrets. Retain:

- signed public root metadata and SHA-256 digest;
- redacted ceremony minutes and custodian attestations;
- tool and clean-OS provenance;
- independent verification output;
- successful update/rotation test output;
- negative-test output for tampering, expiration, rollback, and missing target;
- issue references for every deviation.

The checkbox in `ROADMAP.md` stays unchecked until this evidence exists and a
second trusted maintainer has reviewed it.

## Assemble a public root

The development tool requires Python 3.11+ and the cryptography package.
Prepare dependencies on a separate machine and verify them before offline use.
This profile uses six distinct Ed25519 public keys and non-consistent snapshots.
Use lowercase 32-byte public keys in hex, in the indicated order.

```sh
python3 scripts/root_ceremony.py prepare 1 "$EXPIRES" \
  "$ROOT_A" "$ROOT_B" "$ROOT_C" "$TARGETS" "$SNAPSHOT" "$TIMESTAMP" \
  -o root.body
```

Use a UTC expiry such as `2028-01-01T00:00:00Z`. Inspect the output, verify
key IDs and confirm the printed SHA-256 independently. Each custodian signs
the exact bytes of root.body with their offline signer, without a final
newline. Each detached signature file is one JSON object with `keyid`
from the root role and `sig` containing the lowercase 64-byte signature in
hex. Private keys never go into the assembly tool.

```sh
python3 scripts/root_ceremony.py assemble root.body a.json b.json -o root.json
python3 scripts/root_ceremony.py assemble next.body a.json b.json d.json e.json \
  --previous root.json --pin "$TRUSTED_PRIOR_SHA256" -o 2.root.json
```

For rotation, prepare the next sequential version first. Use an independently
trusted prior file digest. The assembler accepts the canonical root profile
it generates. Two distinct authorized signatures are required for each of the
previous and next root roles. A continuing signer submits one signature.
Check expiry and verify the new metadata with an independent TUF client
before provisioning it. The tool refuses to overwrite existing outputs.

The Linux rehearsal in `scripts/smoke-signed-update.py` uses throwaway keys,
an isolated repository, and real update and recovery calls. It demonstrates
a rotation and failed updates without changing installed player software.
