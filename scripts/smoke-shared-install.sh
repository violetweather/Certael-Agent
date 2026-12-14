#!/usr/bin/env bash
# Linux CI. Use a second, unprivileged account to exercise a shared install.
set -euo pipefail
cd "$(dirname "$0")/.."
bin="$(cd "${1:-target/debug}" && pwd)"
trial=$(mktemp -d)
trap 'rm -rf "$trial"' EXIT
chmod 0755 "$trial"
package="$trial/package"
prefix="$trial/shared install"
base="$prefix/lib/certael-agent"
mkdir -p "$package/install"
cp install/install.sh "$package/install/"
cp "$bin/certael-agent" "$bin/certael-agent-launcher" "$package/"
"$package/install/install.sh" --prefix "$prefix"
state="$base/activation.json"
before=$(stat -c '%i' "$state")
player() { sudo -n -u nobody -- "$@"; }
player test ! -w "$base"
player test ! -w "$state"
player "$prefix/bin/certael-agent" update-status --install-root "$base" >"$trial/status"
cmp <(python3 -m json.tool "$trial/status") <(python3 -m json.tool "$state")
test "$(stat -c '%i' "$state")" = "$before"

# Returning from 0.4 writes an owner-only activation record. Exercise
# the documented one-time recovery through the new launcher.
chmod 0600 "$state"
"$prefix/bin/certael-agent" recover-update --install-root "$base" >/dev/null
player "$prefix/bin/certael-agent" update-status --install-root "$base" >/dev/null

# Stage a local fixture and ensure the full installer leaves it untouched.
mkdir "$base/versions/0.0.0-staged"
cp "$package/certael-agent" "$base/versions/0.0.0-staged/"
"$package/certael-agent" register-installed-version --install-root "$base" --version 0.0.0-staged
cp "$state" "$trial/original"
if "$package/install/install.sh" --prefix "$prefix" --version 0.0.0-test >"$trial/output" 2>&1; then
  echo 'An existing pending update was overwritten' >&2
  exit 1
fi
grep -F 'pending update' "$trial/output"
test ! -e "$base/versions/0.0.0-test"
cmp "$state" "$trial/original"
echo 'Shared launcher and pending update checks passed.'
