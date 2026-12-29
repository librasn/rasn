# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.30.1](https://github.com/librasn/rasn/compare/rasn-its-v0.30.0...rasn-its-v0.30.1) - 2026-12-29

### Added

- *(derive)* allow specifying `rasn(remote = "Self")` on derives ([#601](https://github.com/librasn/rasn/pull/601))

## [0.29.0](https://github.com/librasn/rasn/compare/rasn-its-v0.28.15...rasn-its-v0.29.0) - 2026-10-05

### Other

- [**breaking**] change API signatures to take constraints by reference

## [0.28.8](https://github.com/librasn/rasn/compare/rasn-its-v0.28.7...rasn-its-v0.28.8) - 2026-02-20

### Other

- *(rustc)* bump workspace to rust 2024 edition ([#539](https://github.com/librasn/rasn/pull/539))

## [0.28.4](https://github.com/librasn/rasn/compare/rasn-its-v0.28.3...rasn-its-v0.28.4) - 2026-01-15

### Fixed

- Add depth limit to decoder to prevent stack overflow ([#514](https://github.com/librasn/rasn/pull/514)) ([#516](https://github.com/librasn/rasn/pull/516))

## [0.27.0](https://github.com/librasn/rasn/compare/rasn-its-v0.26.6...rasn-its-v0.27.0) - 2025-06-19

### Other

- reexport rasn default-features in standard crates ([#477](https://github.com/librasn/rasn/pull/477))
- *(ci)* fix clippy lints

## [0.26.6](https://github.com/librasn/rasn/compare/rasn-its-v0.26.5...rasn-its-v0.26.6) - 2025-05-18

### Added

- Add IEEE 1609.2-2022 , ETSI TS 103097 standards ([#389](https://github.com/librasn/rasn/pull/389))
