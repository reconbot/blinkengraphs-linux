# blinkengraphs for Linux

The `blinkengraphs` command line on Linux. Scope is in `README.md`.

The rules, History, the engine, the Probe sockets, the counters and most commands are reconbot/blinkengraphs-rs; `Cargo.toml` pins one commit or tag of it for every crate. A change to those is a PR there first, then a PR here that moves the pin. This repo holds only what Linux does by itself: measuring with no background app (`src/measure.rs`, ADR 0001), the help text, and the release.

The spec repo, reconbot/blinkengraphs, is the authority. blinkengraphs-rs pins its release and runs its vectors. A departure for Linux's normal use ([spec ADR 0002](https://github.com/reconbot/blinkengraphs/blob/main/docs/adr/0002-platforms-may-depart-for-their-normal-use.md)) is an ADR here. A default Linux overrides goes in `defaults.override.json`, named in `.cargo/config.toml` (blinkengraphs-rs ADR 0002); there is none yet.

Local checks before pushing: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`. To run it against an unreleased blinkengraphs-rs, add `[patch."https://github.com/reconbot/blinkengraphs-rs"]` with a path for each changed crate to `Cargo.toml`, uncommitted. Network faults can be simulated with `ip netns`, veth pairs and iptables.

Project memory lives in the repo: decisions `docs/adr/`. Record learnings there.

Skills (`mattpocock-skills`): `domain-modeling` when a term or decision changes, `codebase-design` when shaping a module interface, `tdd` for features and fixes, `writing-for-agents` for any doc or CLAUDE.md edit.

Comments carry only what code can't: the why, the platform gotcha, the source URL. Prose earns each sentence.

Commits follow Conventional Commits; release-please builds the changelog from them.

Commits, PRs and comments stay free of session links and personal or employer details; the repo is public.

Never force-push `main` once the repo has a release.

Batch commits into one push: each push builds.

Release PRs (release-please) merge only after the owner has reviewed them and said so. Feature PRs merge when tests pass.
