# A .deb and an install script, not Flatpak or Snap

**Status:** accepted

Ubuntu and Debian get a `.deb`; every other distribution gets `install.sh`, which puts the release's static binary in place. Both are made from the binary the `.tar.gz` holds.

- **The `.deb` allows ping.** Ping sockets need `net.ipv4.ping_group_range`, which Ubuntu [left at the kernel's default](https://bugs.launchpad.net/bugs/2089938), nobody, before 25.04. The package installs the value systemd's defaults use, for every user and program on the computer. A file in `/etc/sysctl.d` overrides it.
- **`install.sh` changes no system setting.** It prints the commands instead, since it can run without root.

## Considered options

- **Flatpak.** [Flathub](https://docs.flathub.org/docs/for-app-authors/requirements) accepts no console software, and its manifests may hold no AI-assisted content. A bundle outside Flathub would still start as `flatpak run <id>` in a sandbox.
- **Snap.** Ping needs the [`network-observe`](https://snapcraft.io/docs/reference/interfaces/network-observe-interface/index.html) interface, which doesn't connect by itself: each user would run `snap connect`, or the store would have to grant an exception.
- **AppImage.** It bundles libraries for graphical apps; a static binary has none to bundle.
