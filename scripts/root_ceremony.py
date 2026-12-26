"""Offline Ed25519 TUF root assembly. Only public keys and detached signatures enter this tool."""
import argparse
import datetime as dt
import hashlib
import json
from pathlib import Path
import re

from cryptography.hazmat.primitives.asymmetric.ed25519 import Ed25519PublicKey

ROLES = ("root", "targets", "snapshot", "timestamp")


def canonical(value):
    # This profile permits only ASCII field names, identifiers, hex, timestamps and integers.
    return json.dumps(value, separators=(",", ":"), sort_keys=True).encode("ascii")


def digest(data):
    return hashlib.sha256(data).hexdigest()


def require(ok, reason):
    if not ok:
        raise ValueError(reason)


def read(path):
    def unique(pairs):
        result = dict(pairs)
        require(len(result) == len(pairs), "duplicate metadata property")
        return result

    with Path(path).open("rb") as source:
        data = source.read(65537)
    require(len(data) <= 65536, "oversized root input")
    return json.loads(data, object_pairs_hook=unique)


def profile(version, expiry, public):
    require(type(version) is int and 1 <= version <= 2147483647, "invalid version")
    require(re.fullmatch(r"[0-9]{4}-[0-9]{2}-[0-9]{2}T[0-9]{2}:[0-9]{2}:[0-9]{2}Z", expiry), "UTC expiry required")
    dt.datetime.strptime(expiry, "%Y-%m-%dT%H:%M:%SZ")
    require(len(public) == 6, "expected three offline roots and three online role keys")
    roles, keys = {}, {}
    for role, group in zip(ROLES, (public[:3], public[3:4], public[4:5], public[5:6])):
        ids = []
        for value in group:
            require(re.fullmatch("[0-9a-f]{64}", value), "expected lowercase public key hex")
            key = dict(keytype="ed25519", scheme="ed25519", keyval=dict(public=value))
            kid = digest(canonical(key))
            require(kid not in keys, "duplicate role key")
            keys[kid] = key
            ids.append(kid)
        roles[role] = dict(keyids=ids, threshold=2 if role == "root" else 1)
    return dict(_type="root", spec_version="1.0.0", version=version, expires=expiry,
                consistent_snapshot=False, keys=keys, roles=roles)


def validate(body):
    public = [body["keys"][kid]["keyval"]["public"]
              for role in ROLES for kid in body["roles"][role]["keyids"]]
    expected = profile(body["version"], body["expires"], public)
    require(canonical(body) == canonical(expected), "root outside the supported 2-of-3 profile")
    return set(body["roles"]["root"]["keyids"])


def assemble(body, signatures, previous=None):
    new = validate(body)
    require(dt.datetime.fromisoformat(body["expires"].replace("Z", "+00:00")) >
            dt.datetime.now(dt.timezone.utc), "new root expired")
    old = set()
    keys = dict(body["keys"])
    if previous is None:
        require(body["version"] == 1, "rotation needs the trusted prior root")
    else:
        trusted = previous["signed"]
        old = validate(trusted)
        require(body["version"] == trusted["version"] + 1, "nonconsecutive root")
        for kid in old:
            keys[kid] = trusted["keys"][kid]
        for role in ROLES[1:]:
            require(not old.intersection(body["roles"][role]["keyids"]), "offline key reused online")
            require(not new.intersection(trusted["roles"][role]["keyids"]), "online key reused offline")
    seen = set()
    for entry in signatures:
        require(set(entry) == {"keyid", "sig"}, "unexpected signature properties")
        kid = entry["keyid"]
        require(kid in new | old and kid not in seen, "unexpected or duplicate signer")
        require(re.fullmatch("[0-9a-f]{128}", entry["sig"]), "signature format")
        key = bytes.fromhex(keys[kid]["keyval"]["public"])
        Ed25519PublicKey.from_public_bytes(key).verify(bytes.fromhex(entry["sig"]), canonical(body))
        seen.add(kid)
    require(len(seen & new) >= 2 and (not old or len(seen & old) >= 2), "missing quorum")
    return dict(signed=body, signatures=signatures)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    sub = parser.add_subparsers(dest="mode", required=True)
    plan = sub.add_parser("prepare")
    plan.add_argument("version", type=int)
    plan.add_argument("expiry")
    plan.add_argument("public", nargs=6)
    finish = sub.add_parser("assemble")
    finish.add_argument("body", type=Path)
    finish.add_argument("signatures", nargs="+", type=Path)
    finish.add_argument("--previous", type=Path)
    finish.add_argument("--pin", help="independently trusted SHA-256 of the entire prior root file")
    for command in (plan, finish):
        command.add_argument("-o", "--out", required=True, type=Path)
    args = parser.parse_args()
    if args.mode == "prepare":
        result = profile(args.version, args.expiry, args.public)
    else:
        previous = None
        if args.previous or args.pin:
            require(args.previous and args.pin, "both --previous and --pin required")
            raw = args.previous.read_bytes()
            require(len(raw) <= 65536 and digest(raw) == args.pin, "untrusted prior root")
            previous = json.loads(raw)
            require(canonical(previous) == raw, "prior root must match the canonical profile")
        body = read(args.body)
        require(canonical(body) == args.body.read_bytes(), "body is not the prepared signing payload")
        result = assemble(body, [read(path) for path in args.signatures], previous)
    payload = canonical(result)
    with args.out.open("xb") as dest:
        dest.write(payload)
    print(digest(payload), args.out)


if __name__ == "__main__":
    main()
