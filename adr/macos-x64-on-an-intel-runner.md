# The macOS x64 binary is built on an Intel runner

## Context

`macos-latest` is arm64, and GitHub is often short of those runners. A job that gets none within 15
minutes is dropped, and a release needs every build. On 23 December 2026 this held back a release of
yate for over an hour, with both of its macOS builds on `macos-latest`.

## Decision

**CI builds `todoer-macos-x64` on `macos-15-intel` and `todoer-macos-arm64` on `macos-latest`.**

## Consequences

- A release needs one arm64 macOS runner in place of two.
- When GitHub drops its Intel runners, the build moves back to `macos-latest`, which can compile for
  x64.
