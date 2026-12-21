# Changelog

## Unreleased

### Added

- Add CONTRIBUTING.md (2026-12-02, `b51fd64`)
- Add SECURITY.md (2026-12-02, `4bee729`)
- Add docs directory (2026-12-02, `f93bd2a`)
- Add CHANGELOG.md (2026-12-02, `2627bbc`)
- Add CI workflow and normalize formatting (2026-11-30, `3469f4d`)
- Add missing component files (2026-11-30, `794e3b0`)
- Implement real launcher CLI replacing scaffold stub (2026-11-29, `ee71ce6`)
- implement SigmaOS sql integration component (2026-11-27, `1b1c490`)

### Fixed

- duration_since(UNIX_EPOCH).unwrap() -> unwrap_or_default (pre-epoch clock safety) (2026-12-08, `b89b5fb`)

### Changed

- satisfy clippy -D warnings gate (2026-12-07, `e9387ec`)
- Write DB state atomically with owner-only permissions (2026-12-02, `af707f0`)
- Enhance SigmaOS-sql from stub to real SQL query interface (2026-11-30, `431c966`)
