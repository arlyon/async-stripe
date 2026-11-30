# Changelog
All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).


## [1.0.0-rc.11](https://github.com/arlyon/async-stripe/compare/async-stripe-webhook-v1.0.0-rc.10...async-stripe-webhook-v1.0.0-rc.11) - 2026-11-30

### Fixed

- *(webhook)* drop the chrono dependency ([#1010](https://github.com/arlyon/async-stripe/pull/1010))
- *(webhook)* bound debug deserialization stack usage ([#991](https://github.com/arlyon/async-stripe/pull/991))

### Other

- Generate latest changes from OpenApi spec ([#994](https://github.com/arlyon/async-stripe/pull/994))

## [1.0.0-rc.10](https://github.com/arlyon/async-stripe/compare/async-stripe-webhook-v1.0.0-rc.9...async-stripe-webhook-v1.0.0-rc.10) - 2026-10-26

### Fixed

- *(webhook)* accept any matching v1 signature during rotation ([#985](https://github.com/arlyon/async-stripe/pull/985))
- *(webhook)* forward Serde features to optional reserve types ([#989](https://github.com/arlyon/async-stripe/pull/989))
- *(serde)* default missing optional JSON fields ([#984](https://github.com/arlyon/async-stripe/pull/984))
- *(codegen)* reject incomplete objects instead of silently dropping list items ([#978](https://github.com/arlyon/async-stripe/pull/978))

### Other

- Generate latest changes from OpenApi spec ([#971](https://github.com/arlyon/async-stripe/pull/971))

## [1.0.0-rc.9](https://github.com/arlyon/async-stripe/compare/async-stripe-webhook-v1.0.0-rc.8...async-stripe-webhook-v1.0.0-rc.9) - 2026-09-11

### Fixed

- *(webhook)* omit raw payload from tracing

### Other

- *(deps)* bump the production-dependencies group across 1 directory with 11 updates ([#958](https://github.com/arlyon/async-stripe/pull/958))
- log the event id, including when deserialization fails
- release v1.0.0-rc.8

## [1.0.0-rc.8](https://github.com/arlyon/async-stripe/compare/async-stripe-webhook-v1.0.0-rc.7...async-stripe-webhook-v1.0.0-rc.8) - 2026-08-05

### Other

- release v1.0.0-rc.7

## [1.0.0-rc.7](https://github.com/arlyon/async-stripe/compare/async-stripe-webhook-v1.0.0-rc.6...async-stripe-webhook-v1.0.0-rc.7) - 2026-07-31

### Fixed

- fix OpenAPI generation for renamed Alipay schema

### Other

- Generate latest changes from OpenApi spec

## [1.0.0-rc.6](https://github.com/arlyon/async-stripe/compare/async-stripe-webhook-v1.0.0-rc.5...async-stripe-webhook-v1.0.0-rc.6) - 2026-05-27

### Fixed

- fix collapsible_if clippy warnings

## [1.0.0-rc.5](https://github.com/arlyon/async-stripe/compare/async-stripe-webhook-v1.0.0-rc.4...async-stripe-webhook-v1.0.0-rc.5) - 2026-04-13

### Added

- redact-generated-debug feature

### Other

- regenerate codegen

## [1.0.0-rc.4](https://github.com/arlyon/async-stripe/compare/async-stripe-webhook-v1.0.0-rc.3...async-stripe-webhook-v1.0.0-rc.4) - 2026-04-07

### Fixed

- fix tests

## [1.0.0-rc.3](https://github.com/arlyon/async-stripe/compare/async-stripe-webhook-v1.0.0-rc.2...async-stripe-webhook-v1.0.0-rc.3) - 2026-03-10

### Other

- add reserve to webhook crate
- update openapi and add reserve crate

## [1.0.0-rc.0](https://github.com/arlyon/async-stripe/compare/async-stripe-webhook-v1.0.0-alpha.8...async-stripe-webhook-v1.0.0-rc.0) - 2025-12-04

### Added

- add generate_test_header for webhook signature testing

### Other

- round trip webhook
- Merge pull request #815 from arlyon/claude/issue-808-20251127-2210
- add wasm webhook parser

## [1.0.0-alpha.8](https://github.com/arlyon/async-stripe/compare/async-stripe-webhook-v1.0.0-alpha.7...async-stripe-webhook-v1.0.0-alpha.8) - 2025-11-26

### Fixed

- trace a warning when using a different SDK version than what stripe reports

### Other

- stronger compiler hints to improve stack space re-use
- run api generate
- BREAKING CHANGE: box all webhook variants to reduce clone stack usage

## [1.0.0-alpha.7](https://github.com/arlyon/async-stripe/compare/async-stripe-webhook-v1.0.0-alpha.6...async-stripe-webhook-v1.0.0-alpha.7) - 2025-11-13

### Other

- Generate latest changes from OpenApi spec

## [1.0.0-alpha.6](https://github.com/arlyon/async-stripe/compare/async-stripe-webhook-v1.0.0-alpha.5...async-stripe-webhook-v1.0.0-alpha.6) - 2025-10-31

### Other

- Generate latest changes from OpenApi spec

## [1.0.0-alpha.5](https://github.com/arlyon/async-stripe/compare/async-stripe-webhook-v1.0.0-alpha.4...async-stripe-webhook-v1.0.0-alpha.5) - 2025-10-30

### Fixed

- large stack frames lint

### Other

- deny large stack frames

## [1.0.0-alpha.4](https://github.com/arlyon/async-stripe/compare/async-stripe-webhook-v1.0.0-alpha.3...async-stripe-webhook-v1.0.0-alpha.4) - 2025-10-02

### Other

- update everything else to edition 2024

## [1.0.0-alpha.3](https://github.com/arlyon/async-stripe/compare/async-stripe-webhook-v1.0.0-alpha.2...async-stripe-webhook-v1.0.0-alpha.3) - 2025-09-16

### Other

- *(deps)* bump the production-dependencies group with 3 updates
- make sure we only run webhook billing test when billing is enabled
- Update openapi spec for next branch ([#728](https://github.com/arlyon/async-stripe/pull/728))
- Fix currency by adding unknown variant
- Fix clippy
