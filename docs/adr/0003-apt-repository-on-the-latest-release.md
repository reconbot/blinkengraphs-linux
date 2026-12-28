# The apt repository is the latest release

**Status:** accepted

`apt upgrade` needs a signed index beside the packages. The release workflow attaches `Packages` and `InRelease` to each release, and apt reads them from `releases/latest/download/`, which GitHub redirects to the newest release's files. There is no other host, branch or service.

- **It holds only the newest version.** To go back, install an older release's `.deb`.
- **One file sets it up.** `packaging/blinkengraphs.sources` has the address and the public key inside it, which apt reads from Debian 12 and Ubuntu 22.04 on. That key is trusted for this repository only.
- **The private key is the `APT_SIGNING_KEY` secret,** made once by `scripts/apt-key.sh`. Once the `.sources` file is committed, a release that can't sign stays a draft, because a latest release without an index breaks `apt update` for everyone.

## Considered options

- **GitHub Pages.** Keeps old versions, but adds a branch of binaries that grows with every release.
- **A Launchpad PPA.** Ubuntu only, and it builds from source without network access, so every Rust crate would have to be vendored.
- **Debian and Ubuntu's own archives.** Each crate has to be packaged first, and a stable release would hold an old version for years.
