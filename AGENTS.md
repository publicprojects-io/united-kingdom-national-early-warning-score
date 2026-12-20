# AGENTS.md

Guidance for AI coding agents, and people, working in this repository.

## Layout

| Path | Purpose |
|---|---|
| `spec/` | Source of truth: the NEWS2 rules, plus language-neutral CSV test data |
| `united-kingdom-national-early-warning-score-rust-crate/` | Rust library crate, published on crates.io |
| `bin/check` | All checks: format, lint, tests, docs, minimum supported Rust version |

## Rules

- This is clinical logic. Never change a band, weight, or threshold except to match the Royal College of Physicians source cited in `spec/index.md`. Change `spec/` first, then the code.
- Every implementation must pass `spec/bands.csv` and `spec/test-vectors.csv`.
- The library is `no_std`, has no required dependencies, and forbids unsafe code.
- Never commit real patient data.
- Minimum supported Rust version is N-2, set by `rust-version` in `Cargo.toml`.
