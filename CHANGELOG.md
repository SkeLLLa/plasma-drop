# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [1.19.1](https://github.com/SkeLLLa/plasma-drop/compare/v1.19.0...v1.19.1) - 2026-12-25

### Other

- update Cargo.lock dependencies

## [1.19.0](https://github.com/SkeLLLa/plasma-drop/compare/v1.18.6...v1.19.0) - 2026-12-23

### Added

- *(config)* add configurable hotkey_debounce_ms

### Other

- exclude mise.lock from the packaged crate
- *(mise)* bump fff.nvim to 0.12.1, use bin option, sort lockfile
- *(config)* split log level and debounce parsing out of from_raw
- *(ci)* replace jactionlint with arbitre 3.1.0

## [1.18.6](https://github.com/SkeLLLa/plasma-drop/compare/v1.18.5...v1.18.6) - 2026-12-20

### Other

- update Cargo.lock dependencies

## [1.18.5](https://github.com/SkeLLLa/plasma-drop/compare/v1.18.4...v1.18.5) - 2026-12-08

### Other

- update Cargo.lock dependencies

## [1.18.4](https://github.com/SkeLLLa/plasma-drop/compare/v1.18.3...v1.18.4) - 2026-12-08

### Fixed

- *(deps)* bump serde_json to 1.0.157 and pin-project-lite to 0.2.19

## [1.18.3](https://github.com/SkeLLLa/plasma-drop/compare/v1.18.2...v1.18.3) - 2026-11-30

### Other

- update Cargo.lock dependencies

## [1.18.2](https://github.com/SkeLLLa/plasma-drop/compare/v1.18.1...v1.18.2) - 2026-11-22

### Other

- update Cargo.lock dependencies

## [1.18.1](https://github.com/SkeLLLa/plasma-drop/compare/v1.18.0...v1.18.1) - 2026-11-15

### Other

- *(release)* upgrade ziptie-soft/pkg-pages to v2.0.0

## [1.18.0](https://github.com/SkeLLLa/plasma-drop/compare/v1.17.9...v1.18.0) - 2026-11-13

### Added

- *(release)* publish static musl tarballs and a prebuilt Nix flake with pkg-pages

## [1.17.9](https://github.com/SkeLLLa/plasma-drop/compare/v1.17.8...v1.17.9) - 2026-11-13

### Fixed

- *(deps)* bump the all-minor-patch group with 2 updates
- *(deps)* bump rustix to 1.1.6 for RUSTSEC-2026-0486

### Other

- *(release)* sign and publish the Linux packages with ziptie-soft/pkg-pages

## [1.17.8](https://github.com/SkeLLLa/plasma-drop/compare/v1.17.7...v1.17.8) - 2026-11-06

### Other

- update Cargo.lock dependencies

## [1.17.7](https://github.com/SkeLLLa/plasma-drop/compare/v1.17.6...v1.17.7) - 2026-11-06

### Fixed

- flickering issue try 3

## [1.17.6](https://github.com/SkeLLLa/plasma-drop/compare/v1.17.5...v1.17.6) - 2026-11-05

### Fixed

- re-apply holds after outputs change and retarget parks to new screens
- let user tiling win over the pin and release holds before shutdown restore
- keep shown window docked when KWin re-places it #36

### Other

- require Plasma 6.3

## [1.17.5](https://github.com/SkeLLLa/plasma-drop/compare/v1.17.4...v1.17.5) - 2026-11-04

### Fixed

- keep hidden window offscreen through bursts of moves #36

## [1.17.4](https://github.com/SkeLLLa/plasma-drop/compare/v1.17.3...v1.17.4) - 2026-11-02

### Fixed

- focus remove on hide

## [1.17.3](https://github.com/SkeLLLa/plasma-drop/compare/v1.17.2...v1.17.3) - 2026-11-02

### Fixed

- offscreen parking #33

## [1.17.2](https://github.com/SkeLLLa/plasma-drop/compare/v1.17.1...v1.17.2) - 2026-10-30

### Other

- update Cargo.lock dependencies

## [1.17.1](https://github.com/SkeLLLa/plasma-drop/compare/v1.17.0...v1.17.1) - 2026-10-30

### Fixed

- docs
- *(ci)* release flow & cccc & fallow

## [1.17.0](https://github.com/SkeLLLa/plasma-drop/compare/v1.16.0...v1.17.0) - 2026-10-30

### Added

- single modifier hotkeys & notify on conflicts

## [1.16.0](https://github.com/SkeLLLa/plasma-drop/compare/v1.15.0...v1.16.0) - 2026-10-29

### Added

- handle maximized and fullscreen windows

### Fixed

- launch apps in their own systemd scope
- re-apply placement at end of show

## [1.15.0](https://github.com/SkeLLLa/plasma-drop/compare/v1.14.2...v1.15.0) - 2026-10-28

### Added

- *(ci)* new release flow with immutable releases
- add sec scorecard

## [1.14.2](https://github.com/SkeLLLa/plasma-drop/compare/v1.14.1...v1.14.2) - 2026-10-28

### Other

- *(readme)* add mp4 video to the side

## [1.14.1](https://github.com/SkeLLLa/plasma-drop/compare/v1.14.0...v1.14.1) - 2026-10-28

### Other

- *(readme)* add mp4 video demo

## [1.14.0](https://github.com/SkeLLLa/plasma-drop/compare/v1.13.2...v1.14.0) - 2026-10-27

### Added

- refactor, msrv 1.89, hardening, stability

## [1.13.2](https://github.com/SkeLLLa/plasma-drop/compare/v1.13.1...v1.13.2) - 2026-10-27

### Fixed

- window positioning

## [1.13.1](https://github.com/SkeLLLa/plasma-drop/compare/v1.13.0...v1.13.1) - 2026-10-25

### Other

- update Cargo.lock dependencies

## [1.13.0](https://github.com/SkeLLLa/plasma-drop/compare/v1.12.2...v1.13.0) - 2026-10-25

### Added

- *(ci)* repo signing

## [1.12.2](https://github.com/SkeLLLa/plasma-drop/compare/v1.12.1...v1.12.2) - 2026-10-23

### Other

- restructure readme

## [1.12.1](https://github.com/SkeLLLa/plasma-drop/compare/v1.12.0...v1.12.1) - 2026-10-23

### Fixed

- *(layout)* ignore screens disabled

## [1.12.0](https://github.com/SkeLLLa/plasma-drop/compare/v1.11.2...v1.12.0) - 2026-10-12

### Added

- set slide animation direction

### Other

- show animation direction in README

## [1.11.2](https://github.com/SkeLLLa/plasma-drop/compare/v1.11.1...v1.11.2) - 2026-10-09

### Fixed

- docs

## [1.11.1](https://github.com/SkeLLLa/plasma-drop/compare/v1.11.0...v1.11.1) - 2026-10-05

### Fixed

- proper packslip release & rust 1.99

## [1.11.0](https://github.com/SkeLLLa/plasma-drop/compare/v1.10.0...v1.11.0) - 2026-10-05

### Added

- add build cache

## [1.10.0](https://github.com/SkeLLLa/plasma-drop/compare/v1.9.1...v1.10.0) - 2026-09-30

### Added

- add per-app placement.screen option
- dynamically read 'screen' config to bypass Wayland placement restrictions

## [1.9.1](https://github.com/SkeLLLa/plasma-drop/compare/v1.9.0...v1.9.1) - 2026-09-23

### Fixed

- add more tests and packaging update

## [1.9.0](https://github.com/SkeLLLa/plasma-drop/compare/v1.8.2...v1.9.0) - 2026-09-23

### Added

- packslip release

## [1.8.2](https://github.com/SkeLLLa/plasma-drop/compare/v1.8.1...v1.8.2) - 2026-09-18

### Other

- update Cargo.lock dependencies

## [1.8.1](https://github.com/SkeLLLa/plasma-drop/compare/v1.8.0...v1.8.1) - 2026-09-17

### Other

- update Cargo.lock dependencies

## [1.8.0](https://github.com/SkeLLLa/plasma-drop/compare/v1.7.0...v1.8.0) - 2026-09-17

### Added

- *(hotkey)* add support for the '²' (twosuperior) key

## [1.7.0](https://github.com/SkeLLLa/plasma-drop/compare/v1.6.0...v1.7.0) - 2026-09-07

### Added

- follow the current virtual desktop when showing an app

### Fixed

- *(deps)* bump uuid from 1.25.0 to 1.26.0 in the all-minor-patch group

## [1.6.0](https://github.com/SkeLLLa/plasma-drop/compare/v1.5.12...v1.6.0) - 2026-09-04

### Added

- minimize window and hide on focus lost

## [1.5.12](https://github.com/SkeLLLa/plasma-drop/compare/v1.5.11...v1.5.12) - 2026-08-24

### Added

- add configurable frame delay

### Fixed

- fmt

## [1.5.11](https://github.com/SkeLLLa/plasma-drop/compare/v1.5.10...v1.5.11) - 2026-08-23

### Fixed

- support single hotkeys

## [1.5.10](https://github.com/SkeLLLa/plasma-drop/compare/v1.5.9...v1.5.10) - 2026-08-23

### Other

- update Cargo.lock dependencies

## [1.5.9](https://github.com/SkeLLLa/plasma-drop/compare/v1.5.8...v1.5.9) - 2026-07-04

### Other

- update Cargo.lock dependencies

## [1.5.8](https://github.com/SkeLLLa/plasma-drop/compare/v1.5.7...v1.5.8) - 2026-06-05

### Fixed

- *(deps)* bump uuid from 1.23.1 to 1.23.2 in the all-minor-patch group

## [1.5.7](https://github.com/SkeLLLa/plasma-drop/compare/v1.5.6...v1.5.7) - 2026-05-22

### Other

- use video tag for demo

## [1.5.6](https://github.com/SkeLLLa/plasma-drop/compare/v1.5.5...v1.5.6) - 2026-05-22

### Other

- add demo video

## [1.5.5](https://github.com/SkeLLLa/plasma-drop/compare/v1.5.4...v1.5.5) - 2026-05-22

### Other

- update Cargo.lock dependencies

## [1.5.4](https://github.com/SkeLLLa/plasma-drop/compare/v1.5.3...v1.5.4) - 2026-05-22

### Fixed

- *(deps)* bump tokio from 1.52.1 to 1.52.3

## [1.5.3](https://github.com/SkeLLLa/plasma-drop/compare/v1.5.2...v1.5.3) - 2026-04-28

### Fixed

- geometry helper after plug-unplug external monitors

## [1.5.2](https://github.com/SkeLLLa/plasma-drop/compare/v1.5.1...v1.5.2) - 2026-04-27

### Fixed

- lint
- formatting
- logging verbosity

## [1.5.1](https://github.com/SkeLLLa/plasma-drop/compare/v1.5.0...v1.5.1) - 2026-04-27

### Fixed

- multimonitor height fix

## [1.5.0](https://github.com/SkeLLLa/plasma-drop/compare/v1.4.1...v1.5.0) - 2026-04-27

### Added

- multi-monitor support

## [1.4.1](https://github.com/SkeLLLa/plasma-drop/compare/v1.4.0...v1.4.1) - 2026-04-26

### Fixed

- *(ui)* borderless placement calculation

## [1.4.0](https://github.com/SkeLLLa/plasma-drop/compare/v1.3.0...v1.4.0) - 2026-04-25

### Added

- *(ui)* add hide titlebar

## [1.3.0](https://github.com/SkeLLLa/plasma-drop/compare/v1.2.1...v1.3.0) - 2026-04-25

### Added

- add icons

## [1.2.1](https://github.com/SkeLLLa/plasma-drop/compare/v1.2.0...v1.2.1) - 2026-04-25

### Other

- add support

## [1.2.0](https://github.com/SkeLLLa/plasma-drop/compare/v1.1.1...v1.2.0) - 2026-04-25

### Added

- try github pages repo

## [1.1.1](https://github.com/SkeLLLa/plasma-drop/compare/v1.1.0...v1.1.1) - 2026-04-24

### Other

- remove docs badge

## [1.1.0](https://github.com/SkeLLLa/plasma-drop/compare/v1.0.0...v1.1.0) - 2026-04-24

### Added

- rust 1.85 & edition2024

### Fixed

- release plz plz plz
# Changelog

All notable changes to this project will be documented in this file.

The format follows Keep a Changelog, and version updates are maintained by `release-plz` from the repository commit history.
