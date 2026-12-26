"""Linux integration fixture. Requires Python cryptography and OpenSSL. No live services."""
import root_ceremony as ceremony
import datetime
import functools
import hashlib
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
import json
import os
from pathlib import Path
import ssl
import subprocess
import sys
import tempfile
import threading

from cryptography.hazmat.primitives.asymmetric.ed25519 import Ed25519PrivateKey
from cryptography.hazmat.primitives.serialization import Encoding, PublicFormat


def encode(value):
    return json.dumps(value, sort_keys=True, separators=(",", ":")).encode()


def digest(data):
    return hashlib.sha256(data).hexdigest()


pq_fixture = os.getenv("CERTAEL_TEST_PQ_FIXTURES")


def repository(base, omit_signature, fault=None):
    files = base / "repo"
    files.mkdir()
    private, keys, roles = {}, {}, {}
    for role in ("root", "targets", "snapshot", "timestamp"):
        ids = []
        for _ in range(3 if role == "root" else 1):
            key = Ed25519PrivateKey.generate()
            raw = key.public_key().public_bytes(Encoding.Raw, PublicFormat.Raw)
            public = dict(keytype="ed25519", scheme="ed25519", keyval=dict(public=raw.hex()))
            kid = digest(encode(public))
            private[kid], keys[kid] = key, public
            ids.append(kid)
        roles[role] = dict(keyids=ids, threshold=2 if role == "root" else 1)

    def publish(role, **fields):
        expiry = datetime.datetime.now(datetime.timezone.utc) + datetime.timedelta(hours=1)
        if fault == "expired" and role == "timestamp":
            expiry -= datetime.timedelta(hours=2)
        body = dict(_type=role, spec_version="1.0.0", version=1,
                    expires=expiry.strftime("%Y-%m-%dT%H:%M:%SZ"), **fields)
        signers = roles[role]["keyids"][:roles[role]["threshold"]]
        signatures = [dict(keyid=k, sig=private[k].sign(encode(body)).hex()) for k in signers]
        data = encode(dict(signed=body, signatures=signatures))
        (files / (role + ".json")).write_bytes(data)
        return dict(version=1, length=len(data), hashes=dict(sha256=digest(data)))

    publish("root", keys=keys, roles=roles, consistent_snapshot=False)
    # Rotate all three offline signers. The real updater must verify both thresholds.
    trusted = json.loads((files / "root.json").read_bytes())
    offline = [Ed25519PrivateKey.generate() for _ in range(3)]
    public = [k.public_key().public_bytes(Encoding.Raw, PublicFormat.Raw).hex() for k in offline]
    online = [keys[roles[r]["keyids"][0]]["keyval"]["public"] for r in ceremony.ROLES[1:]]
    body = ceremony.profile(2, trusted["signed"]["expires"], public + online)
    old_ids = roles["root"]["keyids"]
    new_ids = body["roles"]["root"]["keyids"]
    private.update(zip(new_ids, offline))
    signatures = [dict(keyid=k, sig=private[k].sign(encode(body)).hex()) for k in old_ids[:2] + new_ids[:2]]
    for bad in (signatures[:2], signatures[2:], signatures[1:], signatures + signatures[:1]):
        try:
            ceremony.assemble(body, bad, trusted)
        except ValueError:
            continue
        raise RuntimeError("Accepted an invalid root transition")
    rotated = ceremony.assemble(body, signatures, trusted)
    (files / "2.root.json").write_bytes(encode(rotated))
    targets = {}
    for version in ("1.0.0", "1.1.0"):
        name = "fixture-" + version
        data = ("Certael inert fixture " + version).encode()
        (files / name).write_bytes(data)
        custom = dict(version=version, channel="test", platform="linux")
        if pq_fixture:
            custom = json.loads((Path(pq_fixture) / (version + ".json")).read_text())
        if omit_signature:
            custom.pop("ml_dsa_65")
        targets[name] = dict(length=len(data), hashes=dict(sha256=digest(data)),
                             custom=custom)
    target_meta = publish("targets", targets=targets)
    snapshot = publish("snapshot", meta={"targets.json": target_meta})
    publish("timestamp", meta={"snapshot.json": snapshot})
    if fault == "removed":
        (files / "fixture-1.0.0").unlink()
    elif fault == "changed":
        (files / "fixture-1.0.0").write_bytes(b"unexpected")
    elif fault == "quorum":
        rotated["signatures"].pop()
        (files / "2.root.json").write_bytes(encode(rotated))
    return files


def tls(base):
    def openssl(*args):
        subprocess.run(["openssl", *args], cwd=base, check=True, stdout=subprocess.DEVNULL,
                       stderr=subprocess.PIPE)
    openssl("req", "-x509", "-newkey", "ec", "-pkeyopt", "ec_paramgen_curve:P-256",
            "-nodes", "-days", "1", "-subj", "/CN=Certael fixture CA",
            "-addext", "basicConstraints=critical,CA:TRUE", "-keyout", "ca.key", "-out", "ca.pem")
    openssl("req", "-new", "-newkey", "ec", "-pkeyopt", "ec_paramgen_curve:P-256",
            "-nodes", "-subj", "/CN=localhost", "-keyout", "leaf.key", "-out", "leaf.csr")
    (base / "ext").write_text("subjectAltName=IP:127.0.0.1\nextendedKeyUsage=serverAuth\n")
    openssl("x509", "-req", "-in", "leaf.csr", "-CA", "ca.pem", "-CAkey", "ca.key",
            "-CAcreateserial", "-days", "1", "-extfile", "ext", "-out", "leaf.pem")
    context = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)
    context.load_cert_chain(base / "leaf.pem", base / "leaf.key")
    return context


def main(binary, base, omit_signature=False, fault=None):
    files = repository(base, omit_signature, fault)
    root = base / "installation"
    root.mkdir()
    if pq_fixture:
        (root / "agent-update-ml-dsa-65.pem").write_bytes((Path(pq_fixture) / "public.pem").read_bytes())
    handler = functools.partial(SimpleHTTPRequestHandler, directory=str(files))
    with ThreadingHTTPServer(("127.0.0.1", 0), handler) as server:
        server.socket = tls(base).wrap_socket(server.socket, server_side=True)
        threading.Thread(target=server.serve_forever, daemon=True).start()
        url = f"https://127.0.0.1:{server.server_port}/"

        def run(command, *args):
            return subprocess.check_output([binary, command, "--install-root", root, *args],
                env=dict(os.environ, SSL_CERT_FILE=str(base / "ca.pem"), NO_PROXY="127.0.0.1"),
                text=True, timeout=45)

        try:
            for version in ("1.0.0", "1.1.0"):
                name = "fixture-" + version
                installed = root / "versions" / version / "certael-agent"
                try:
                    run("update", "--trusted-root", files / "root.json", "--metadata-url", url,
                        "--targets-url", url, "--version", version, "--target-name", name,
                        "--datastore", base / "state", "--staging", base / "stage")
                except subprocess.CalledProcessError:
                    if (not omit_signature and not fault) or installed.exists() or (base / "stage" / name).exists():
                        raise
                    if (root / "activation.json").exists():
                        raise RuntimeError("Failed update changed activation")
                    print("Refused update", fault or "missing ML-DSA target signature")
                    return
                if fault or omit_signature:
                    raise ValueError("Expected an update failure")
                if installed.read_bytes() != (files / name).read_bytes():
                    raise ValueError("Unexpected fixture content")
                if json.loads(run("activate-update"))["active"]["version"] != version:
                    raise ValueError("Activation failed")
            if json.loads(run("rollback-update"))["active"]["version"] != "1.0.0":
                raise ValueError("Rollback failed")
            if not any(p.is_file() and b'"version":2' in p.read_bytes().replace(b' ', b'')
                       for p in (base / "state").rglob("*") if "root" in p.name):
                raise RuntimeError("Root rotation did not persist")
            print("PASS: 2-of-3 root rotation, signed upgrades, activation and rollback")
        finally:
            server.shutdown()


if __name__ == "__main__":
    for fault in ("expired", "removed", "changed", "quorum"):
        with tempfile.TemporaryDirectory(prefix="certael-invalid-") as temp:
            main(Path(sys.argv[1]).resolve(strict=True), Path(temp), fault=fault)
    if pq_fixture:
        with tempfile.TemporaryDirectory(prefix="certael-pin-") as temp:
            main(Path(sys.argv[1]).resolve(strict=True), Path(temp), omit_signature=True)
    with tempfile.TemporaryDirectory(prefix="certael-updates-") as temp:
        main(Path(sys.argv[1]).resolve(strict=True), Path(temp))
