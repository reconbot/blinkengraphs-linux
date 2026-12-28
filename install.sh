#!/bin/sh
# Installs the latest blinkengraphs release on any distribution:
#   curl -fsSL https://raw.githubusercontent.com/reconbot/blinkengraphs-linux/main/install.sh | sh
# Run again to update. Goes to ~/.local/bin, or /usr/local/bin as root; BINDIR=/path changes it.

# In a function, so a download cut short runs nothing.
main() {
    set -eu
    releases=https://github.com/reconbot/blinkengraphs-linux/releases

    [ "$(uname -s)" = Linux ] || fail "this installs the Linux program; see https://github.com/reconbot/blinkengraphs#download"
    case $(uname -m) in
        x86_64 | amd64) arch=x64 ;;
        aarch64 | arm64) arch=arm64 ;;
        *) fail "there is no build for $(uname -m), only x86_64 and aarch64" ;;
    esac
    if [ "$(id -u)" = 0 ]; then
        bindir=${BINDIR:-/usr/local/bin}
    else
        bindir=${BINDIR:-$HOME/.local/bin}
    fi

    # releases/latest redirects to releases/tag/vX.Y.Z.
    latest=$(curl -fsSL -o /dev/null -w '%{url_effective}' "$releases/latest") || fail "can't reach $releases"
    version=${latest##*/v}
    tmp=$(mktemp -d)
    trap 'rm -rf "$tmp"' EXIT
    curl -fsSL -o "$tmp/blinkengraphs.tar.gz" "$releases/download/v$version/blinkengraphs-$version-linux-$arch.tar.gz" ||
        fail "can't download version $version"
    tar -xzf "$tmp/blinkengraphs.tar.gz" -C "$tmp"
    # Through 0.5.0 the program was called blinkengraphs.
    [ -e "$tmp/blinken" ] || mv "$tmp/blinkengraphs" "$tmp/blinken"
    mkdir -p "$bindir"
    install -m 755 "$tmp/blinken" "$bindir/blinken"
    echo "Installed blinken $version in $bindir"
    # An earlier run of this script put it there under that name.
    if [ -f "$bindir/blinkengraphs" ]; then
        rm -f "$bindir/blinkengraphs"
        echo "Removed $bindir/blinkengraphs, its old name"
    fi

    case ":$PATH:" in
        *":$bindir:"*) ;;
        *) echo "$bindir isn't on your PATH. Add it, or run $bindir/blinken" ;;
    esac
    # The kernel's default, 1 0, allows nobody.
    if [ "$(cut -f1 /proc/sys/net/ipv4/ping_group_range 2>/dev/null)" = 1 ]; then
        echo "Linux doesn't let you ping yet. To allow it for good:"
        echo "  echo 'net.ipv4.ping_group_range = 0 2147483647' | sudo tee /etc/sysctl.d/50-blinkengraphs.conf"
        echo "  sudo sysctl -p /etc/sysctl.d/50-blinkengraphs.conf"
    fi
}

fail() {
    echo "install.sh: $1" >&2
    exit 1
}

main
