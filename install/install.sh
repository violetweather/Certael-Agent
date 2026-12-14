#!/usr/bin/env bash
set -euo pipefail

usage() {
  echo "Usage: sudo ./install.sh [--prefix /usr/local] [--agent-update-root FILE] [--agent-update-pq-key FILE] [--apple-team-id ID] [--version 0.5.0-alpha.1] [--registration FILE --publisher-trust-store FILE --update-root FILE --game-root DIR]" >&2
}

replace_link() {
  local source=$1 destination=$2
  if [[ "$(uname -s)" == Darwin ]]; then mv -fh "$source" "$destination"
  else mv -Tf "$source" "$destination"
  fi
}

prefix=/usr/local
version=0.5.0-alpha.1
agent_update_pq_key= apple_team_id=
agent_update_root= registration= publisher_trust_store= update_root= game_root=
while [[ $# -gt 0 ]]; do
  case "$1" in
    --prefix) prefix="${2:-}"; shift 2 ;;
    --version) version="${2:-}"; shift 2 ;;
    --registration) registration="${2:-}"; shift 2 ;;
    --publisher-trust-store) publisher_trust_store="${2:-}"; shift 2 ;;
    --agent-update-pq-key) agent_update_pq_key="${2:?Agent update public key required}"; shift 2 ;;
    --apple-team-id) apple_team_id="${2:?Apple Team ID required}"; shift 2 ;;
    --agent-update-root) agent_update_root="${2:?Agent public root required}"; shift 2 ;;
    --update-root) update_root="${2:-}"; shift 2 ;;
    --game-root) game_root="${2:-}"; shift 2 ;;
    *) usage; exit 2 ;;
  esac
done

provided=0
for value in "$registration" "$publisher_trust_store" "$update_root" "$game_root"; do
  [[ -n "$value" ]] && provided=$((provided + 1))
done
if [[ $provided -ne 0 && $provided -ne 4 ]]; then
  echo "Registration, publisher trust store, update root, and game root must be supplied together." >&2
  exit 2
fi
if [[ $provided -eq 4 ]]; then
  for file in "$registration" "$publisher_trust_store" "$update_root"; do
    [[ -f "$file" && ! -L "$file" ]] || { echo "$file must be a regular, non-symlink file." >&2; exit 2; }
  done
  [[ -d "$game_root" && ! -L "$game_root" ]] || { echo "Game root must be a non-symlink directory." >&2; exit 2; }
fi
if [[ ! "$version" =~ ^[0-9]+\.[0-9]+\.[0-9]+([.-][0-9A-Za-z.-]+)?$ ]]; then
  echo "The install version is invalid." >&2
  exit 2
fi

source_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
if [[ ! -x "$source_dir/certael-agent" ]]; then
  echo "certael-agent is missing from the extracted release directory." >&2
  exit 1
fi
if [[ ! -x "$source_dir/certael-agent-launcher" ]]; then
  echo "certael-agent-launcher is missing from the extracted release directory." >&2
  exit 1
fi

if [[ "$prefix" != /* ]]; then
  echo "Use an absolute installation prefix." >&2
  exit 2
fi
base="$prefix/lib/certael-agent"
destination="$base/versions/$version"
binary_dir="$prefix/bin"
umask 022
mkdir -p "$base/versions" "$binary_dir"
temporary="$(mktemp -d "$base/versions/.install.XXXXXX")"
trap 'rm -rf "$temporary"' EXIT

install -m 0755 "$source_dir/certael-agent" "$temporary/certael-agent"
for file in libcertael_agent_probe.so libcertael_agent_probe.dylib \
  certael_agent_probe.h compatibility-v1.json LICENSE README.md; do
  if [[ -f "$source_dir/$file" ]]; then install -m 0644 "$source_dir/$file" "$temporary/$file"; fi
done
install -m 0755 "$source_dir/certael-agent-launcher" "$temporary/certael-agent-launcher"
if [[ -n "$apple_team_id" ]]; then
  if [[ "$(uname -s)" != Darwin || ! "$apple_team_id" =~ ^[A-Z0-9]{10}$ ]]; then
    echo "Expected a ten-character Team ID on macOS." >&2
    exit 2
  fi
  for file in certael-agent certael-agent-launcher libcertael_agent_probe.dylib; do
    /usr/bin/codesign --verify --strict "$temporary/$file"
    details="$(/usr/bin/codesign -dv --verbose=4 "$temporary/$file" 2>&1)"
    grep -Fxq "TeamIdentifier=$apple_team_id" <<<"$details"
    grep -Eq 'flags=.*runtime' <<<"$details"
  done
fi
"$temporary/certael-agent" --help >/dev/null

if [[ -e "$destination" ]]; then
  echo "Certael Agent $version is already installed." >&2
  exit 1
fi
"$temporary/certael-agent" update-status --install-root "$base" --require-no-pending >/dev/null
pin="$base/agent-update-ml-dsa-65.pem"
if [[ -n "$agent_update_pq_key" ]]; then
  if [[ ! -f "$agent_update_pq_key" || -L "$agent_update_pq_key" ||
        -e "$pin" || -L "$pin" ]] || (( $(wc -c < "$agent_update_pq_key") > 8192 )); then
    echo "Expected a new regular Agent public key. Omit --agent-update-pq-key on upgrades." >&2
    exit 2
  fi
  install -m 0644 "$agent_update_pq_key" "$temporary/update-pin.pem"
  "$temporary/certael-agent" check-update-pin "$temporary/update-pin.pem"
elif [[ -e "$pin" || -L "$pin" ]]; then
  "$temporary/certael-agent" check-update-pin "$pin"
fi
if [[ -n "$agent_update_root" ]]; then
  if [[ ! -f "$agent_update_root" || -L "$agent_update_root" || ! -s "$agent_update_root" ]] ||
      (( $(wc -c < "$agent_update_root") > 1048576 )); then
    echo "Expected a regular Agent public root file up to 1 MiB." >&2
    exit 2
  fi
  anchor="$base/agent-update-root.json"
  if [[ -e "$anchor" || -L "$anchor" ]]; then
    echo "An Agent root already exists. Omit --agent-update-root on upgrades." >&2
    exit 2
  fi
  install -m 0644 "$agent_update_root" "$temporary/agent-update-root.json"
  ln "$temporary/agent-update-root.json" "$anchor"
  unlink "$temporary/agent-update-root.json"
fi
if [[ -n "$agent_update_pq_key" ]]; then
  ln "$temporary/update-pin.pem" "$pin"
  unlink "$temporary/update-pin.pem"
fi
# mktemp directories start owner-only. Allow players to traverse the
# completed slot and the published 0.4 rollback slot, never the staging data.
chmod 0755 "$temporary"
legacy="$base/versions/0.4.0-alpha.1"
if [[ -d "$legacy" && ! -L "$legacy" ]]; then
  chmod go+x "$legacy"
fi
mv "$temporary" "$destination"
trap - EXIT
"$destination/certael-agent" register-installed-version \
  --install-root "$base" --version "$version" --installed-name certael-agent --activate

launcher_new="$base/.certael-agent-launcher.$$"
install -m 0755 "$destination/certael-agent-launcher" "$launcher_new"
replace_link "$launcher_new" "$base/certael-agent-launcher"
command_link="$binary_dir/.certael-agent.$$"
ln -s "$base/certael-agent-launcher" "$command_link"
replace_link "$command_link" "$binary_dir/certael-agent"

if [[ $provided -eq 4 ]]; then
  "$binary_dir/certael-agent" register-game --registration "$registration" \
    --publisher-trust-store "$publisher_trust_store" --update-root "$update_root" \
    --game-root "$game_root"
fi

echo "Installed Certael Agent $version."
echo "Launcher: $binary_dir/certael-agent"
