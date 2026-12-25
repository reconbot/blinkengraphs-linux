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

Download the file for your computer from the [latest release](https://github.com/reconbot/blinkengraphs-linux/releases/latest): `linux-x64` for Intel and AMD, `linux-arm64` for Arm. Then:

```sh
tar -xzf blinkengraphs-*-linux-*.tar.gz
sudo install blinkengraphs /usr/local/bin/
blinkengraphs status
```

If it says Linux doesn't let you ping, run the `sysctl` command it names. `gh attestation verify <file> -R reconbot/blinkengraphs-linux` confirms this repository's workflow built the file.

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
| [blinkengraphs-kit](https://github.com/reconbot/blinkengraphs-kit) | Swift package the Apple apps share |
| [blinkengraphs-rs](https://github.com/reconbot/blinkengraphs-rs) | Rust crates the Windows and Linux programs share |

## License

[MIT](LICENSE)
