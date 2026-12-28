#!/usr/bin/env bash
# Creates the key that signs the apt index (docs/adr/0003). Run it once: the private key goes to
# the repo secret APT_SIGNING_KEY and stays in a gpg folder as the backup, and the public key goes
# to packaging/blinkengraphs.sources, which is safe to publish and has to be committed.
# Needs gpg and an authenticated gh. Move the folder somewhere safe: without the key, everyone
# who installed with apt has to set it up again.
set -euo pipefail
cd "$(dirname "$0")/.."
export GNUPGHOME=${1:-$HOME/blinkengraphs-apt-key}
sources=packaging/blinkengraphs.sources
for path in "$GNUPGHOME" "$sources"; do
    [[ -e "$path" ]] && { echo "$path exists; refusing to replace a key" >&2; exit 1; }
done

mkdir -m 700 "$GNUPGHOME"
gpg --batch --quiet --passphrase '' --quick-generate-key 'blinkengraphs apt repository' ed25519 sign never
gpg --batch --armor --export-secret-keys | gh secret set APT_SIGNING_KEY -R reconbot/blinkengraphs-linux
{
    echo "Types: deb"
    echo "URIs: https://github.com/reconbot/blinkengraphs-linux/releases/latest/download/"
    echo "Suites: ./"
    echo "Signed-By:"
    # deb822 continuation lines: indented, with a dot for an empty one.
    gpg --armor --export | sed 's/^$/./; s/^/ /'
} > "$sources"
gpgconf --kill gpg-agent
echo "Private key: the APT_SIGNING_KEY secret, and the backup in $GNUPGHOME"
echo "Commit $sources:"
cat "$sources"
