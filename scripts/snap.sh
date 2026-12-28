#!/bin/sh
# Packs a built binary as a .snap: scripts/snap.sh BINARY VERSION amd64|arm64 OUTPUT.snap
set -eu
bin=$1 version=$2 arch=$3 out=$4
repo=$(cd "$(dirname "$0")/.." && pwd)
root=$(mktemp -d)
trap 'rm -rf "$root"' EXIT
chmod 755 "$root"

install -Dm755 "$bin" "$root/bin/blinkengraphs"
install -Dm644 "$repo/LICENSE" "$root/LICENSE"
install -Dm755 -t "$root/meta/hooks" "$repo"/packaging/snap-hooks/*
# Classic, so ping needs no `snap connect` and the hooks can allow it. Base bare: a static binary
# needs none of the libraries in core24, which snapd would otherwise download.
cat > "$root/meta/snap.yaml" <<EOF
name: blinkengraphs
version: '$version'
summary: Tells whether trouble is this computer, the Wi-Fi or the provider
description: |
  A command line that measures latency, loss and the routers on the way, then
  says in plain words where the trouble is.
license: MIT
architectures: [$arch]
base: bare
confinement: classic
grade: stable
apps:
  blinkengraphs:
    command: bin/blinkengraphs
EOF
snap pack "$root" --filename="$(basename "$out")" "$(dirname "$out")"
