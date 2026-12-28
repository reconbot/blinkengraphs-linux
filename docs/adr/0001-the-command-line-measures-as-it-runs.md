# The Linux command line measures as it runs

**Status:** accepted

This is the `blinkengraphs` program on Linux. The rules, History, the engine, the sockets, the counters and the commands it shares with Windows are [blinkengraphs-rs](https://github.com/reconbot/blinkengraphs-rs)'s; how those work on Linux is its [ADR 0003](https://github.com/reconbot/blinkengraphs-rs/blob/main/docs/adr/0003-linux-sockets-and-counters.md). Since [spec ADR 0019](https://github.com/reconbot/blinkengraphs/blob/main/docs/adr/0019-the-command-line-stands-alone.md) the command line is the same program on every system, so `src/main.rs` only calls blinkengraphs-rs's `cli::run`.

- **It measures in its own process**, with History in memory only and no app or service to ask. `check` takes at least 8 seconds, because a fault shows after `verdict.sustain_s` (5 s), and up to 20 while a fault or a check is undecided. Even that can miss light random loss; `check --every S` sees more.

## Considered options

- **Keep it in blinkengraphs-win.** One workspace and one release, but the repo and its version would be Windows' for a Linux program.
- **Swift, on blinkengraphs-kit.** Its Probe sockets are Network.framework's, so they and the terminal view would be written again.
- **A background service that records History.** It would catch faults that come and go, but the command line is to be a utility that stands alone.

## Release

`release.yml` builds x64 and arm64, static against musl so one file runs on any distribution, and attaches a `.tar.gz` of each. They are not signed; the build attestation covers them.
