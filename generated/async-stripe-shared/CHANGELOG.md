# Changelog
All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).


## [1.0.0-rc.11](https://github.com/arlyon/async-stripe/compare/async-stripe-shared-v1.0.0-rc.10...async-stripe-shared-v1.0.0-rc.11) - 2026-12-17

### Added

- *(codegen)* build struct FromValueOpt on the streaming deserializer

### Other

- move struct builders by value in take_out ([#996](https://github.com/arlyon/async-stripe/pull/996))
- Generate latest changes from OpenApi spec ([#1009](https://github.com/arlyon/async-stripe/pull/1009))
- Generate latest changes from OpenApi spec ([#994](https://github.com/arlyon/async-stripe/pull/994))

## [1.0.0-rc.10](https://github.com/arlyon/async-stripe/compare/async-stripe-shared-v1.0.0-rc.9...async-stripe-shared-v1.0.0-rc.10) - 2026-10-26

### Fixed

- *(serde)* default missing optional JSON fields ([#984](https://github.com/arlyon/async-stripe/pull/984))
- *(codegen)* reject incomplete objects instead of silently dropping list items ([#978](https://github.com/arlyon/async-stripe/pull/978))

### Other

- Generate latest changes from OpenApi spec ([#971](https://github.com/arlyon/async-stripe/pull/971))

## [1.0.0-rc.9](https://github.com/arlyon/async-stripe/compare/async-stripe-shared-v1.0.0-rc.8...async-stripe-shared-v1.0.0-rc.9) - 2026-09-11

### Other

- Generate latest changes from OpenApi spec
- release v1.0.0-rc.8

## [1.0.0-rc.8](https://github.com/arlyon/async-stripe/compare/async-stripe-shared-v1.0.0-rc.7...async-stripe-shared-v1.0.0-rc.8) - 2026-08-05

### Other

- release v1.0.0-rc.7

## [1.0.0-rc.7](https://github.com/arlyon/async-stripe/compare/async-stripe-shared-v1.0.0-rc.6...async-stripe-shared-v1.0.0-rc.7) - 2026-07-31

### Fixed

- fix OpenAPI generation for renamed Alipay schema

### Other

- Generate latest changes from OpenApi spec
- Generate latest changes from OpenApi spec

## [1.0.0-rc.6](https://github.com/arlyon/async-stripe/compare/async-stripe-shared-v1.0.0-rc.5...async-stripe-shared-v1.0.0-rc.6) - 2026-05-27

### Other

- Generate latest changes from OpenApi spec
- Inline Deserialize::default

## [1.0.0-rc.5](https://github.com/arlyon/async-stripe/compare/async-stripe-shared-v1.0.0-rc.4...async-stripe-shared-v1.0.0-rc.5) - 2026-04-13

### Other

- regenerate codegen

## [1.0.0-rc.4](https://github.com/arlyon/async-stripe/compare/async-stripe-shared-v1.0.0-rc.3...async-stripe-shared-v1.0.0-rc.4) - 2026-04-07

### Other

- Generate latest changes from OpenApi spec

## [1.0.0-rc.3](https://github.com/arlyon/async-stripe/compare/async-stripe-shared-v1.0.0-rc.2...async-stripe-shared-v1.0.0-rc.3) - 2026-03-10

### Fixed

- version file format

### Other

- update openapi and add reserve crate
- generate eq structs

## [1.0.0-rc.1](https://github.com/arlyon/async-stripe/compare/async-stripe-shared-v1.0.0-rc.0...async-stripe-shared-v1.0.0-rc.1) - 2026-02-02

### Other

- Generate latest changes from OpenApi spec

## [1.0.0-alpha.10](https://github.com/arlyon/async-stripe/compare/async-stripe-shared-v1.0.0-alpha.9...async-stripe-shared-v1.0.0-alpha.10) - 2025-12-12

### Other

- Generate latest changes from OpenApi spec

## [1.0.0-alpha.8](https://github.com/arlyon/async-stripe/compare/async-stripe-shared-v1.0.0-alpha.7...async-stripe-shared-v1.0.0-alpha.8) - 2025-11-26

### Other

- Generate latest changes from OpenApi spec
- run api generate

## [1.0.0-alpha.7](https://github.com/arlyon/async-stripe/compare/async-stripe-shared-v1.0.0-alpha.6...async-stripe-shared-v1.0.0-alpha.7) - 2025-11-13

### Other

- Generate latest changes from OpenApi spec
- Generate latest changes from OpenApi spec

## [1.0.0-alpha.6](https://github.com/arlyon/async-stripe/compare/async-stripe-shared-v1.0.0-alpha.5...async-stripe-shared-v1.0.0-alpha.6) - 2025-10-31

### Other

- Generate latest changes from OpenApi spec

## [1.0.0-alpha.5](https://github.com/arlyon/async-stripe/compare/async-stripe-shared-v1.0.0-alpha.4...async-stripe-shared-v1.0.0-alpha.5) - 2025-10-30

### Other

- deny large stack frames

## [1.0.0-alpha.4](https://github.com/arlyon/async-stripe/compare/async-stripe-shared-v1.0.0-alpha.3...async-stripe-shared-v1.0.0-alpha.4) - 2025-10-02

### Other

- run openapi sync
- update everything else to edition 2024

## [1.0.0-alpha.3](https://github.com/arlyon/async-stripe/compare/async-stripe-shared-v1.0.0-alpha.2...async-stripe-shared-v1.0.0-alpha.3) - 2025-09-16

### Other

- Update openapi spec for next branch ([#728](https://github.com/arlyon/async-stripe/pull/728))
- Fix currency by adding unknown variant
- Fix clippy
