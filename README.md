<p align="center"><img src="https://raw.githubusercontent.com/reconbot/blinkengraphs/main/brand/icon.svg" width="96" height="96" alt="blinkengraphs icon: three bars in blue, green and light blue"></p>

<h1 align="center">blinkengraphs for Linux</h1>

<p align="center"><strong>Is it this computer, your Wi-Fi, or your internet provider?</strong></p>

<p align="center"><a href="https://github.com/reconbot/blinkengraphs-linux/releases/latest"><b>Download</b></a> · <a href="#install">Install</a> · <a href="#commands">Commands</a> · <a href="https://github.com/reconbot/blinkengraphs#download">Windows, Mac, iPhone and Apple TV</a></p>

A command line that measures your connection for a few seconds, then says in plain words where the trouble is: your router, your provider, or the site you asked about.

- **An answer, not just numbers.** It compares checks of your router, the internet and the site itself.
- **More than ping.** It says who runs a domain and whether it is in order, whether its email works, what a host runs, and how fast your connection is.
- **One file, no root.** A static program for any distribution, with nothing left running and no settings to keep.
- **Private.** No account and no telemetry.

Inspired by [gping](https://github.com/orf/gping) and [mtr](https://www.bitwizard.nl/mtr/).

## Install

**Ubuntu 22.04, Debian 12 and later:** `apt upgrade` then keeps it up to date. The package is `blinkengraphs` and the command is `blinken`: the package called `blinken` is a KDE game.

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
sudo snap alias blinkengraphs.blinken blinken
```

**By hand:** the release's `.tar.gz` holds one static program that runs from anywhere.

`gh attestation verify <file> -R reconbot/blinkengraphs-linux` confirms this repository's workflow built a file. [ADR 0002](docs/adr/0002-packages.md) says why there is no Flatpak.

## Commands

`blinken example.com` checks one site. A target is a name, an address, `host:port` or a pasted link; `gateway` is your router.

| Command | Answers |
|---|---|
| `blinken check [target]` | Is it my network or the target? Measures for 8 to 20 seconds; `--every S` keeps going |
| `blinken ping [target]` | How long do pings take? A live graph |
| `blinken trace [target]` | Which routers are on the way? A live table |
| `blinken domain <target>` | Who runs it, and is the domain in order? Registration and its public contacts, name servers, DNSSEC, certificate, records, names in public certificates |
| `blinken email <target>` | Does its email work? Mail servers, SPF, DMARC, DKIM, encryption, brand logo |
| `blinken services <target>` | What does it run? Tries common ports, so check only a host you may test |
| `blinken speed` | Is the connection fast enough? Uses up to 300 MB with Cloudflare |
| `blinken probe [URL ...]` | A live graph and hop table of any number of Probes: `icmp://host`, `tcp://host:port`, `dns://host`, `https://…` |

`blinken help <command>` lists a command's options. `--json` prints records for a script, and `--fail-on warn` or `bad` makes a fault the exit code 3. The [spec](https://github.com/reconbot/blinkengraphs/blob/main/rules/cli.md) has every record and rule.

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
| [blinkengraphs-mac](https://github.com/reconbot/blinkengraphs-mac) | macOS menu bar app (Swift) and command line (Rust) |
| [blinkengraphs-ios](https://github.com/reconbot/blinkengraphs-ios) | iPhone, iPad and Apple TV app (Swift) |
| [blinkengraphs-android](https://github.com/reconbot/blinkengraphs-android) | Android app (Kotlin) |
| [blinkengraphs-kit](https://github.com/reconbot/blinkengraphs-kit) | Swift package the Apple apps share |
| [blinkengraphs-rs](https://github.com/reconbot/blinkengraphs-rs) | Rust crates the Windows and Linux programs share |

## License

[MIT](LICENSE)
