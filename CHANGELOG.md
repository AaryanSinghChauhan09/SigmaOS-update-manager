# Changelog

## Unreleased

### Added

- activate update engine modules; replace missing entropy dep (2026-12-03, `7a9fa57`)
- Add CONTRIBUTING.md (2026-12-02, `0fad9d7`)
- enhance update-manager with comprehensive implementation (2026-11-30, `5daac00`)
- Add wiki content (2026-11-21, `2b3951c`)
- Add module(s) extracted from SigmaOS-system monolith (2026-11-21, `b6cf01c`)
- Initial SigmaOS-update-manager with OOPS principles (2026-11-19, `7b18991`)

### Fixed

- mutex poison recovery via into_inner (2026-12-08, `258048c`)
- duration_since(UNIX_EPOCH).unwrap() -> unwrap_or_default (pre-epoch clock safety) (2026-12-08, `639af9d`)

### Changed

- Parse real checkupdates/-Qu arrow format; count only successes (2026-12-09, `3dbf54c`)
- update_manager: real pacman -Qu/-S instead of fabricated updates (2026-12-08, `0b26539`)
- tools-sigmaos.sh: replace stub with working interconnect tool (2026-12-08, `f910c90`)
- Update wiki: Standardize format with AAA pattern, principles, architecture (2026-11-22, `f572aa5`)
