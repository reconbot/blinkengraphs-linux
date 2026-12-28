# A .deb, a snap file and an install script, not Flatpak

**Status:** accepted

Ubuntu and Debian get a `.deb`; every other distribution gets `install.sh`, which puts the release's static binary in place. Anyone with snapd can use the release's `.snap`. All are made from the binary the `.tar.gz` holds.

- **The `.deb` allows ping.** Ping sockets need `net.ipv4.ping_group_range`, which Ubuntu [left at the kernel's default](https://bugs.launchpad.net/bugs/2089938), nobody, before 25.04. The package installs the value systemd's defaults use, for every user and program on the computer. A file in `/etc/sysctl.d` overrides it.
- **The `.snap` is a file on the release, not in the Snap Store.** It installs with `--dangerous`, snapd's word for unsigned, and doesn't update itself. It has classic confinement: a confined snap needs the [`network-observe`](https://snapcraft.io/docs/reference/interfaces/network-observe-interface/index.html) interface connected by hand to ping, and can't change `ping_group_range`. Its install hook allows ping as the `.deb` does.
- **The packages are `blinkengraphs` and the command is `blinken`** ([spec ADR 0023](https://github.com/reconbot/blinkengraphs/blob/main/docs/adr/0023-the-command-is-blinken.md)), because the package `blinken` is KDE's game in Debian, Ubuntu and the Snap Store. A snap's command is a bare word only when it is the snap's own name, so this one is `blinkengraphs.blinken` until the user [makes the alias](https://snapcraft.io/docs/how-to-guides/manage-snaps/apps-and-aliases/).
- **`install.sh` changes no system setting.** It prints the commands instead, since it can run without root.

## Considered options

- **Flatpak.** [Flathub](https://docs.flathub.org/docs/for-app-authors/requirements) accepts no console software, and its manifests may hold no AI-assisted content. A bundle outside Flathub would still start as `flatpak run <id>` in a sandbox.
- **The Snap Store.** Updates by itself, but the owner wants no stores, and classic confinement needs a manual review there.
- **AppImage.** It bundles libraries for graphical apps; a static binary has none to bundle.
