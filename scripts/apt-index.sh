#!/bin/sh
# Signs an apt index for the .deb files in a folder: scripts/apt-index.sh DIR
# Needs apt-ftparchive (apt-utils), and the private key in the environment as APT_SIGNING_KEY.
# For the release runner: it leaves the key in a temporary folder that goes with the machine.
set -eu
cd "$1"
GNUPGHOME=$(mktemp -d)
export GNUPGHOME
printf '%s\n' "$APT_SIGNING_KEY" | gpg --batch --quiet --import

apt-ftparchive packages . > Packages
# Written elsewhere first, or the index would list itself half-written.
apt-ftparchive \
    -o APT::FTPArchive::Release::Origin=blinkengraphs \
    -o APT::FTPArchive::Release::Label=blinkengraphs \
    -o APT::FTPArchive::Release::Architectures="amd64 arm64" \
    release . > "$GNUPGHOME/Release"
gpg --batch --yes --clearsign --digest-algo SHA512 -o InRelease "$GNUPGHOME/Release"
