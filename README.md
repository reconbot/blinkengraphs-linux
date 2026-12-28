<p align="center"><img src="https://raw.githubusercontent.com/reconbot/blinkengraphs/main/brand/icon.svg" width="96" height="96" alt="blinkengraphs icon: three bars in blue, green and light blue"></p>

<h1 align="center">blinkengraphs for Linux</h1>

<p align="center"><strong>Is it this computer, your Wi-Fi, or your internet provider?</strong></p>

<p align="center"><a href="https://github.com/reconbot/blinkengraphs-linux/releases/latest"><b>Download</b></a> · <a href="#install">Install</a> · <a href="#commands">Commands</a> · <a href="https://github.com/reconbot/blinkengraphs#download">Windows, Mac, iPhone and Apple TV</a></p>

A command line that measures CPU, memory, network, disk and latency, then says in plain words where the trouble is.

- **An answer, not just numbers.** The verdict compares checks of your router and the internet to tell local trouble from your provider's.
- **One file, no root.** A static program for any distribution, with nothing left running.
- **`probe`** draws live latency in the terminal, with every router on the way.
- **Private.** No account and no telemetry.

Inspired by [gping](https://github.com/orf/gping) and [mtr](https://www.bitwizard.nl/mtr/).

## Install

apt, the `.deb` and the `.snap` start with version 0.3.0, which is not out yet. Until then, use the script or the `.tar.gz`.

**Ubuntu 22.04, Debian 12 and later:** `apt upgrade` then keeps it up to date.

```sh
sudo curl -fsSLo /etc/apt/sources.list.d/blinkengraphs.sources https://raw.githubusercontent.com/reconbot/blinkengraphs-linux/main/packaging/blinkengraphs.sources
sudo apt update && sudo apt install blinkengraphs
```

It also lets every user on the computer send pings, which Ubuntu before 25.04 doesn't. The [latest release](https://github.com/reconbot/blinkengraphs-linux/releases/latest) has the `.deb` files too, for a computer you'd rather update by hand.

**Any distribution:** this puts the program in `~/.local/bin`, or in `/usr/local/bin` as root. Run it again to update.

```sh
curl -fsSL https://raw.githubusercontent.com/reconbot/blinkengraphs-linux/main/install.sh | sh
```

**Snap:** download the `.snap` from the [latest release](https://github.com/reconbot/blinkengraphs-linux/releases/latest). It isn't in the Snap Store, so it doesn't update itself, and snapd asks for `--dangerous` because the store didn't sign it. It has the same access as any program you install.

```sh
sudo snap install --dangerous --classic ./blinkengraphs_*.snap
```

**By hand:** the release's `.tar.gz` holds one static program that runs from anywhere.

`gh attestation verify <file> -R reconbot/blinkengraphs-linux` confirms this repository's workflow built a file. [ADR 0002](docs/adr/0002-packages.md) says why there is no Flatpak.

## Commands

| Command | Does |
|---|---|
| `blinkengraphs status` | measure for about 10 seconds, then the verdict and every readout; `--json` for scripts |
| `blinkengraphs watch` | the same, kept up to date until Ctrl+C; `--every S`, `--json` (one object per line) |
| `blinkengraphs probe [URL ...]` | a live round-trip graph above the hops to each Probe. A Probe is `icmp://host`, `tcp://host:port`, `dns://host`, `http(s)://…` or `trace://host`; a bare host or `gateway` is ICMP; `?via=eth0` sends it out that adapter. `--log FILE` keeps a log |
| `blinkengraphs get [KEY]` | every setting, or the ones named |
| `blinkengraphs set --KEY=VALUE` | change settings, in `~/.config/blinkengraphs/config.toml`; `--reset=KEY` restores a default |

It keeps no History yet: [ADR 0001](docs/adr/0001-the-command-line-measures-as-it-runs.md).

## Build

```sh
cargo build --release
```

Needs [Rust](https://rustup.rs) and a C compiler.

## Repositories

| Repo | Contents |
|---|---|
| [blinkengraphs](https://github.com/reconbot/blinkengraphs) | Start here: what it is, downloads, and the shared spec |
| [blinkengraphs-win](https://github.com/reconbot/blinkengraphs-win) | Windows 11 app and command line (Rust) |
| [blinkengraphs-linux](https://github.com/reconbot/blinkengraphs-linux) | Linux command line (Rust) |
| [blinkengraphs-mac](https://github.com/reconbot/blinkengraphs-mac) | macOS menu bar app and command line (Swift) |
| [blinkengraphs-ios](https://github.com/reconbot/blinkengraphs-ios) | iPhone, iPad and Apple TV app (Swift) |
| [blinkengraphs-android](https://github.com/reconbot/blinkengraphs-android) | Android app (Kotlin) |
| [blinkengraphs-kit](https://github.com/reconbot/blinkengraphs-kit) | Swift package the Apple apps share |
| [blinkengraphs-rs](https://github.com/reconbot/blinkengraphs-rs) | Rust crates the Windows and Linux programs share |

## License

[MIT](LICENSE)
