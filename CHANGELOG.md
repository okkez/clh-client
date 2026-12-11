# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.1.8](https://github.com/okkez/clh-client/compare/v0.1.7...v0.1.8) - 2026-12-11

### Other

- update Cargo.lock dependencies

## [0.1.7](https://github.com/okkez/clh-client/compare/v0.1.6...v0.1.7) - 2026-12-02

### Added

- allow deleting multiple history records at once

### Other

- *(deps)* update taiki-e/install-action action to v2.90.12
- Merge pull request #98 from okkez/renovate/regex-1.x-lockfile
- Merge pull request #100 from okkez/renovate/anyhow-1.x-lockfile
- Merge pull request #97 from okkez/renovate/clap-4.x-lockfile
- *(deps)* update github actions

## [0.1.6](https://github.com/okkez/clh-client/compare/v0.1.5...v0.1.6) - 2026-11-06

### Added

- include main worktree history in pwd search from linked git worktrees

### Fixed

- make the Ctrl+D note match what was actually deleted
- report history fetch errors instead of showing an empty list
- normalize --pwd before using it as an exact-match key
- skip a non-UTF-8 main worktree path instead of converting it lossily
- map the main worktree path through the same symlink as $PWD
- don't treat a bare repository named .git as a main working tree

### Other

- rename worktree helpers to say what they return
- inline delete_by_id into delete_selected
- stop cloning fetched records on every Ctrl+D
- derive the Ctrl+D target dir from the search scope
- cover search_pwds inside a linked worktree
- isolate worktree test git calls from the developer environment
- *(deps)* update taiki-e/install-action action to v2.90.1

## [0.1.5](https://github.com/okkez/clh-client/compare/v0.1.4...v0.1.5) - 2026-11-02

### Fixed

- *(deps)* update rust crate skim to v5
- *(deps)* update rust crate dirs to v7
- *(deps)* adapt reqwest features to 0.13 feature names
- *(deps)* update rust crate reqwest to 0.13

### Other

- Merge pull request #80 from okkez/renovate/dirs-7.x
- Merge pull request #86 from okkez/renovate/toml-1.x-lockfile
- *(deps)* update rust crate toml to v1.1.8
- *(deps)* update rust crate serde_json to v1.0.154
- use assert_eq! for empty check to satisfy clippy
- *(deps)* update github actions
- *(deps)* update github actions
- Merge pull request #81 from okkez/renovate/major-github-actions
- *(deps)* update taiki-e/install-action action to v2.87.24
- *(deps)* update github actions
- *(deps)* update github actions
- *(deps)* update rust crate clap to v4.6.7 ([#83](https://github.com/okkez/clh-client/pull/83))
- *(deps)* update rust crate toml to v1.1.6 ([#82](https://github.com/okkez/clh-client/pull/82))
- *(deps)* update github actions
- *(deps)* update rust crate toml to v1.1.5 ([#78](https://github.com/okkez/clh-client/pull/78))
- *(deps)* update taiki-e/install-action action to v2.85.11
- *(deps)* update rust crate clap to v4.6.6 ([#76](https://github.com/okkez/clh-client/pull/76))
- *(deps)* update rust crate clap to v4.6.5 ([#75](https://github.com/okkez/clh-client/pull/75))
- *(deps)* update github actions
- *(deps)* update rust crate toml to v1.1.4 ([#73](https://github.com/okkez/clh-client/pull/73))
- *(deps)* update rust crate clap to v4.6.4 ([#72](https://github.com/okkez/clh-client/pull/72))
- *(deps)* update rust crate clap to v4.6.3 ([#71](https://github.com/okkez/clh-client/pull/71))
- *(deps)* update rust crate serde_json to v1.0.151 ([#70](https://github.com/okkez/clh-client/pull/70))
- *(deps)* update rust crate serde to v1.0.229 ([#69](https://github.com/okkez/clh-client/pull/69))
- *(deps)* update rust crate anyhow to v1.0.104 ([#68](https://github.com/okkez/clh-client/pull/68))
- *(deps)* update rust crate toml to v1.1.3
- *(deps)* update rust crate regex to v1.13.1 ([#65](https://github.com/okkez/clh-client/pull/65))
- *(deps)* update rust crate clap to v4.6.2 ([#64](https://github.com/okkez/clh-client/pull/64))
- *(deps)* update release-plz/action action to v0.5.131
- *(deps)* update taiki-e/install-action action to v2.83.2
- *(deps)* update rust crate regex to v1.13.0 ([#62](https://github.com/okkez/clh-client/pull/62))
- *(deps)* update taiki-e/install-action action to v2.82.10
- *(deps)* update taiki-e/install-action action to v2.82.9
- *(deps)* update taiki-e/install-action action to v2.82.7
- *(deps)* update github actions
- *(deps)* update rust crate skim to v4.10.0 ([#56](https://github.com/okkez/clh-client/pull/56))
- *(deps)* update rust crate skim to v4.9.0 ([#55](https://github.com/okkez/clh-client/pull/55))
- *(deps)* update rust crate anyhow to v1.0.103 ([#54](https://github.com/okkez/clh-client/pull/54))
- *(deps)* update github actions
- *(deps)* update github actions to v2.82.2
- *(deps)* update github actions to v7
- *(deps)* update rust crate skim to v4.8.0 ([#49](https://github.com/okkez/clh-client/pull/49))
- *(deps)* update github actions
- *(deps)* update github actions
- *(deps)* update rust crate regex to v1.12.4 ([#47](https://github.com/okkez/clh-client/pull/47))
- *(deps)* update rust crate chrono to v0.4.45 ([#46](https://github.com/okkez/clh-client/pull/46))
- *(deps)* update github actions
- *(deps)* update rust crate skim to v4.7.0 ([#44](https://github.com/okkez/clh-client/pull/44))
- *(deps)* update rust crate serde_json to v1.0.150 ([#43](https://github.com/okkez/clh-client/pull/43))
- *(deps)* update rust crate skim to v4.6.3 ([#42](https://github.com/okkez/clh-client/pull/42))
- *(deps)* update actions/create-github-app-token action to v3.2.0
- *(deps)* update github actions
- *(deps)* update github actions
- *(deps)* update rust crate skim to v4.6.2 ([#38](https://github.com/okkez/clh-client/pull/38))
- *(deps)* update taiki-e/install-action action to v2.75.26
- *(deps)* update rust crate skim to v4.6.1 ([#36](https://github.com/okkez/clh-client/pull/36))
- *(deps)* update github actions
- *(deps)* update rust crate clap to v4.6.1 ([#34](https://github.com/okkez/clh-client/pull/34))
- *(deps)* update rust crate skim to v4.6.0 ([#33](https://github.com/okkez/clh-client/pull/33))
- *(deps)* update github actions
- *(deps)* update taiki-e/install-action action to v2.75.3
- *(deps)* update taiki-e/install-action action to v2.75.1

## [0.1.4](https://github.com/okkez/clh-client/compare/v0.1.3...v0.1.4) - 2026-04-07

### Added

- *(search)* wrap long commands in preview window to fit terminal width
- drop windows support

### Fixed

- *(search)* use is_some_and instead of map_or(false, ...) for clippy
- *(search)* address PR review comments on wrap_command

### Other

- *(deps)* update rust crate skim to v4.5.0 ([#26](https://github.com/okkez/clh-client/pull/26))
- cargo fmt

## [0.1.3](https://github.com/okkez/clh-client/compare/v0.1.2...v0.1.3) - 2026-03-22

### Other

- use GitHub App token in release-plz-release to trigger downstream workflows

## [0.1.2](https://github.com/okkez/clh-client/compare/v0.1.1...v0.1.2) - 2026-03-22

### Fixed

- trigger release workflow on published release event

## [0.1.1](https://github.com/okkez/clh-client/compare/v0.1.0...v0.1.1) - 2026-03-22

### Added

- make skim window height configurable via config file
- delete history record with Ctrl+D during search
- add ignore_patterns config for clh add

### Fixed

- return immediately on Enter/abort and delete only one record in global search
- stream skim results and always dedup to fix sort order and latency
- dereference Arc before downcasting SkimItem to HistoryItem
- enable HTTPS support in reqwest
- move AddConfig import to test module to remove unused import warning

### Other

- update README to reflect current keybindings and shell support
- move make_deduped_items to test scope to fix dead_code warning
- enforce strict Clippy lints and add nextest
- fix some warnings reported by clippy
- add Renovate config for automated dependency updates
