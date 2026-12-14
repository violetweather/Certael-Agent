# Agent protocol v1

The direct upgrade from Agent 0.4.0-alpha.1 to 0.5.0-alpha.1 keeps protocol v1. Test a signed launch and revocation with the existing keys before switching formats.

The optional [hybrid grant](CLIENT-INTEGRITY.md#grant-keys) keeps the v1
envelope. Policy, launch, build manifest and revocation signatures under a
pinned ID contain byte 2, 64 Ed25519 bytes and 3,309 ML-DSA-65 bytes.
Each signs the concatenation of `certael.agent.hybrid.v2\0`, the one-byte
length of the ASCII key ID, that ID, the corresponding v1 domain including
its null terminator, and the canonical claims. Both must pass. Game
registrations and ephemeral reports keep their existing Ed25519 signatures.

The [0.5.0-alpha.1 installation](INSTALLING.md) retains protocol v1. Record product versions and wire versions separately when checking a new game build.

The normative schema is mirrored by `certael.agent.v1` in Certael Core. Production messages use deterministic Protobuf encoding with a 64 KiB limit. JSON is diagnostic only.

Signature domains are:

```text
certael.agent.policy.v1\0
certael.agent.launch.v1\0
certael.agent.report.v1\0
certael.agent.build-manifest.v1\0
certael.agent.registration.v1\0
certael.agent.revocation.v1\0
```

Reports are signed over the report with its signature field omitted. Servers verify the session ID, build ID, fresh challenge, exact next sequence, previous report digest, expiry, and Ed25519 signature before storing evidence. Protocol v1 becomes immutable at the 1.0 release.

Local engine communication uses a typed frame with `CTAL` magic, protocol version, message type, and a network-byte-order payload length. Unknown types, unsupported versions, truncated frames, and payloads over 64 KiB are rejected. The first message is `AgentHelloV1`; a hello is bootstrap identity, not an integrity report and not proof of trust.

The second message must be `AgentLaunchBundleV1`. Its nested signed policy,
launch grant, and whole-build manifest are canonically encoded and verified against a pinned,
time-bounded, non-revoked trust-store key. Admission binds the policy digest,
ephemeral Agent public key, exact manifest digest, executable build, game, environment, grant expiry,
authoritative server, tenant, and minimum Agent version. The signed policy and
launch grant must agree on tenant, game, and environment. A server migration requires a
new Agent session and signed grant; an existing binding is never edited. Trust
roots are never accepted from the game channel.

Pre-1.0 build-manifest v1 now also requires signed Core SDK, engine adapter,
adapter version, Core C ABI, action protocol, Agent protocol, and probe ABI
fields. Agent `v0.3.0-alpha.1` is therefore a coordinated breaking alpha update:
older manifests must be regenerated and older Agents cannot decode the new
canonical manifest. The `certael.compatibility.v1\0` domain is separate from
the per-game protocol domains and is verified with a dedicated offline
compatibility root.

After admission, only fresh `AgentReportChallengeV1`, canonical signed
revocations, and an empty shutdown frame are accepted from the game. Timed
health frames report admission, heartbeat, expiry, deadline loss, and
revocation. Each report response advances an exact
sequence and SHA-256 report chain. Closing the channel ends evidence production;
the server then classifies the session according to its signed grace policy.
