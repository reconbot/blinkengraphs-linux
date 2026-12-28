#!/bin/sh
# Packs a built binary as a .deb: scripts/deb.sh BINARY VERSION amd64|arm64 OUTPUT.deb
set -eu
bin=$1 version=$2 arch=$3 out=$4
repo=$(cd "$(dirname "$0")/.." && pwd)
root=$(mktemp -d)
trap 'rm -rf "$root"' EXIT
chmod 755 "$root"

install -Dm755 "$bin" "$root/usr/bin/blinkengraphs"
install -Dm644 "$repo/LICENSE" "$root/usr/share/doc/blinkengraphs/copyright"
install -Dm644 "$repo/packaging/50-blinkengraphs.conf" "$root/usr/lib/sysctl.d/50-blinkengraphs.conf"
install -Dm755 "$repo/packaging/postinst" "$root/DEBIAN/postinst"
# No Depends: the binary is static. HTTPS Probes and lookups trust the system's certificates.
cat > "$root/DEBIAN/control" <<EOF
Package: blinkengraphs
Version: $version
Architecture: $arch
Maintainer: blinkengraphs <noreply@github.com>
Installed-Size: $(du -sk "$root/usr" | cut -f1)
Recommends: ca-certificates
Section: net
Priority: optional
Homepage: https://github.com/reconbot/blinkengraphs-linux
Description: tells whether trouble is this computer, the Wi-Fi or the provider
 A command line that measures latency, loss and the routers on the way, then
 says in plain words where the trouble is.
EOF
# xz, because dpkg before Debian 12 can't read Ubuntu's default, zstd.
dpkg-deb --root-owner-group -Zxz --build "$root" "$out"
