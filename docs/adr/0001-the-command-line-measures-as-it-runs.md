# The Linux command line measures as it runs

**Status:** accepted

This is the `blinkengraphs` program on Linux. The rules, History, the engine, the sockets, the counters and the commands it shares with Windows are [blinkengraphs-rs](https://github.com/reconbot/blinkengraphs-rs)'s; how those work on Linux is its [ADR 0003](https://github.com/reconbot/blinkengraphs-rs/blob/main/docs/adr/0003-linux-sockets-and-counters.md). What is here is what differs from Windows, where a tray measures all day and the command line asks it.

- **No background app.** `status` runs the engine in its own process, with History in memory only, for about 8 seconds: a fault shows after `verdict.sustain_s` (5 s). It goes on up to 20 while a rule is firing and not yet shown, so it never says All clear over a fault it has seen, or while a Probe is answered only some of the time. Even 20 Rounds can miss light random loss; `watch` sees more. `watch` keeps the engine running. `start`, `restart`, `quit` and `update` say they don't apply, and nothing records History.
- **Every Probe goes out once more after the launch settles.** The Rounds sent during it are dropped (spec `rules/history.md`, Pauses), and the Captive-portal member's next would come after `status` has ended.

## Considered options

- **Keep it in blinkengraphs-win.** One workspace and one release, but the repo and its version would be Windows' for a Linux program.
- **Swift, on blinkengraphs-kit.** Its Probe sockets are Network.framework's, so they and the terminal view would be written again.
- **A background service that records History.** The likely next step, for `export`, `series` and faults that come and go; the command line is useful without it.

## Release

`release.yml` builds x64 and arm64, static against musl so one file runs on any distribution, and attaches a `.tar.gz` of each. They are not signed; the build attestation covers them.
