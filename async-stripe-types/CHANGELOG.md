# Changelog
All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).


## [1.0.0-rc.11](https://github.com/arlyon/async-stripe/compare/async-stripe-types-v1.0.0-rc.10...async-stripe-types-v1.0.0-rc.11) - 2026-12-17

### Added

- *(codegen)* build struct FromValueOpt on the streaming deserializer

### Fixed

- require serde_qs 1.1.3 so a literal `%` is escaped ([#1007](https://github.com/arlyon/async-stripe/pull/1007))

## [1.0.0-rc.10](https://github.com/arlyon/async-stripe/compare/async-stripe-types-v1.0.0-rc.9...async-stripe-types-v1.0.0-rc.10) - 2026-10-26

### Fixed

- *(types)* preserve unknown currency codes in Display ([#982](https://github.com/arlyon/async-stripe/pull/982))
- *(types)* preserve integer precision in arbitrary JSON adapters ([#981](https://github.com/arlyon/async-stripe/pull/981))
- *(types)* reject invalid optional values and signed integer overflow ([#980](https://github.com/arlyon/async-stripe/pull/980))

## [1.0.0-rc.9](https://github.com/arlyon/async-stripe/compare/async-stripe-types-v1.0.0-rc.8...async-stripe-types-v1.0.0-rc.9) - 2026-09-11

### Other

- update Cargo.toml dependencies

## [1.0.0-rc.5](https://github.com/arlyon/async-stripe/compare/async-stripe-types-v1.0.0-rc.4...async-stripe-types-v1.0.0-rc.5) - 2026-04-13

### Added

- redact-generated-debug feature

## [1.0.0-rc.3](https://github.com/arlyon/async-stripe/compare/async-stripe-types-v1.0.0-rc.2...async-stripe-types-v1.0.0-rc.3) - 2026-03-10

### Added

- implement derive eq

## [1.0.0-alpha.5](https://github.com/arlyon/async-stripe/compare/async-stripe-types-v1.0.0-alpha.4...async-stripe-types-v1.0.0-alpha.5) - 2025-10-30

### Other

- update Cargo.toml dependencies

## [1.0.0-alpha.4](https://github.com/arlyon/async-stripe/compare/async-stripe-types-v1.0.0-alpha.3...async-stripe-types-v1.0.0-alpha.4) - 2025-10-02

### Other

- update everything else to edition 2024

## [1.0.0-alpha.3](https://github.com/arlyon/async-stripe/compare/async-stripe-types-v1.0.0-alpha.2...async-stripe-types-v1.0.0-alpha.3) - 2025-09-16

### Added

- owned types on requests

### Fixed

- fix clippy

### Other

- Remove unused total count field from list ([#730](https://github.com/arlyon/async-stripe/pull/730))
- Fix currency by adding unknown variant
- Fix clippy
- Client split ([#525](https://github.com/arlyon/async-stripe/pull/525))
