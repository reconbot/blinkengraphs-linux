# Changelog

## [1.0.0](https://github.com/reconbot/blinkengraphs-linux/compare/v0.5.0...v1.0.0) (2026-12-28)


### ⚠ BREAKING CHANGES

* the program is `blinken`, no longer `blinkengraphs`. The apt package keeps its name, and an upgrade swaps the command.

### Features

* the command is called blinken ([#34](https://github.com/reconbot/blinkengraphs-linux/issues/34)) ([9ee8d59](https://github.com/reconbot/blinkengraphs-linux/commit/9ee8d5924e2486f9f3053712fef1d4bc74ddd3ba))


### Performance Improvements

* the command line leaves SQLite out ([#36](https://github.com/reconbot/blinkengraphs-linux/issues/36)) ([e775c14](https://github.com/reconbot/blinkengraphs-linux/commit/e775c14cb258a676292fdb18e8464815bb19d148))

## [0.5.0](https://github.com/reconbot/blinkengraphs-linux/compare/v0.4.0...v0.5.0) (2026-12-28)


### Features

* `domain` shows public contacts, and provider loss is counted in pings ([#32](https://github.com/reconbot/blinkengraphs-linux/issues/32)) ([9812bd1](https://github.com/reconbot/blinkengraphs-linux/commit/9812bd1e1782ff055d481d33e2e80e387f00cc2a))

## [0.4.0](https://github.com/reconbot/blinkengraphs-linux/compare/v0.3.0...v0.4.0) (2026-12-28)


### Features

* `domain` lists the hostnames that public certificates name ([#30](https://github.com/reconbot/blinkengraphs-linux/issues/30)) ([23ce7ae](https://github.com/reconbot/blinkengraphs-linux/commit/23ce7ae5bf505b7e6f2c89d274bf997f9ef73f8a))

## [0.3.0](https://github.com/reconbot/blinkengraphs-linux/compare/v0.2.5...v0.3.0) (2026-12-28)


### ⚠ BREAKING CHANGES

* the ten commands of the one command line ([#27](https://github.com/reconbot/blinkengraphs-linux/issues/27))

### Features

* an IP version this network lacks isn't loss ([#28](https://github.com/reconbot/blinkengraphs-linux/issues/28)) ([24813e3](https://github.com/reconbot/blinkengraphs-linux/commit/24813e3ba018c3c8293d5c7cefa448ecde81a567))
* apt repository for Ubuntu and Debian ([#25](https://github.com/reconbot/blinkengraphs-linux/issues/25)) ([282fd0b](https://github.com/reconbot/blinkengraphs-linux/commit/282fd0bc5e4de82858f565bc25c8724f3adc14f8))
* blinkengraphs-rs 5.0.0 ([#23](https://github.com/reconbot/blinkengraphs-linux/issues/23)) ([fe21c93](https://github.com/reconbot/blinkengraphs-linux/commit/fe21c93143fdc21e80fed75841962b21fc7773a0))
* Debian package and install script ([#20](https://github.com/reconbot/blinkengraphs-linux/issues/20)) ([90bf8a4](https://github.com/reconbot/blinkengraphs-linux/commit/90bf8a47fc0f72f9c60b33843f85c7facc8586ea))
* snap file on each release, and apt signing ([#21](https://github.com/reconbot/blinkengraphs-linux/issues/21)) ([3f5f45d](https://github.com/reconbot/blinkengraphs-linux/commit/3f5f45dbebdb87f69d58be40ba1ecaeba022c871))
* the ten commands of the one command line ([#27](https://github.com/reconbot/blinkengraphs-linux/issues/27)) ([25aefaf](https://github.com/reconbot/blinkengraphs-linux/commit/25aefafdc445fc179b70d8471d53263f17d3b2ed))

## [0.2.5](https://github.com/reconbot/blinkengraphs-linux/compare/v0.2.4...v0.2.5) (2026-12-27)


### Bug Fixes

* History goes on after damage to its file or a wrong clock ([#17](https://github.com/reconbot/blinkengraphs-linux/issues/17)) ([0e7fdd6](https://github.com/reconbot/blinkengraphs-linux/commit/0e7fdd62dd4aca78aeb78edf844cff67da046e3b))

## [0.2.4](https://github.com/reconbot/blinkengraphs-linux/compare/v0.2.3...v0.2.4) (2026-12-27)


### Bug Fixes

* one deadline for a whole reply, and only printable names ([#15](https://github.com/reconbot/blinkengraphs-linux/issues/15)) ([f6cc027](https://github.com/reconbot/blinkengraphs-linux/commit/f6cc0270f53768709581ba4c8a1521e918fa75af))

## [0.2.3](https://github.com/reconbot/blinkengraphs-linux/compare/v0.2.2...v0.2.3) (2026-12-26)


### Bug Fixes

* loss on the local network is not blamed on the ISP ([#13](https://github.com/reconbot/blinkengraphs-linux/issues/13)) ([52ca26b](https://github.com/reconbot/blinkengraphs-linux/commit/52ca26b4f098d830a9f66ce4889b3f967bfe1fa2))

## [0.2.2](https://github.com/reconbot/blinkengraphs-linux/compare/v0.2.1...v0.2.2) (2026-12-26)


### Bug Fixes

* a Probe that couldn't be sent says why in status ([#10](https://github.com/reconbot/blinkengraphs-linux/issues/10)) ([ee99a71](https://github.com/reconbot/blinkengraphs-linux/commit/ee99a712bb3dcd2945c5357e2613d23e9f88ccbd))

## [0.2.1](https://github.com/reconbot/blinkengraphs-linux/compare/v0.2.0...v0.2.1) (2026-12-26)


### Bug Fixes

* the release writes its version into Cargo.lock ([#8](https://github.com/reconbot/blinkengraphs-linux/issues/8)) ([3c3a036](https://github.com/reconbot/blinkengraphs-linux/commit/3c3a0366c3fa1a5bc677f3560e79b8b3eb4639d1))

## [0.2.0](https://github.com/reconbot/blinkengraphs-linux/compare/v0.1.0...v0.2.0) (2026-12-26)


### Features

* latency is p95 of the last 10 s, in the Verdict too ([#6](https://github.com/reconbot/blinkengraphs-linux/issues/6)) ([7fcf846](https://github.com/reconbot/blinkengraphs-linux/commit/7fcf8469ac37e388a9cdc9927774e26ff39c3360))

## 0.1.0 (2026-12-25)


### Features

* the Linux command line ([8cb5528](https://github.com/reconbot/blinkengraphs-linux/commit/8cb55287da9f580c8276019e2a1fcf6e73329ef2))


### Bug Fixes

* status measures on while packets are being lost ([#1](https://github.com/reconbot/blinkengraphs-linux/issues/1)) ([f3d109f](https://github.com/reconbot/blinkengraphs-linux/commit/f3d109ff20a7bc0d030d263e90396a9bd4c52ce5))
