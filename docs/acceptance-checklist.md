# SP1 Acceptance Checklist

Run `cargo test --workspace` and verify each:

| # | Item | Status | Command |
|---|------|--------|---------|
| 1 | Line coverage >= 80% | ⬜ | `cargo llvm-cov --workspace --summary` |
| 2 | E2E >= 50 cases | ⬜ | `grep -c '#[test].*fn' tests/ crates/*/tests/` |
| 3 | Integration >= 30 | ⬜ | `grep -c '#[test].*fn' crates/*/tests/*.rs` |
| 4 | Visual diff baseline | ⬜ | `ls tests/snapshots/` |
| 5 | Criterion benchmarks | ⬜ | `cargo bench` |
| 6 | CI green (Linux+Windows) | ⬜ | GitHub Actions status |
| 7 | docs.rs public API | ⬜ | `cargo doc --no-deps` |
| 8 | >= 3 example plugins | ⬜ | `ls examples/plugins/*/manifest.json` |
| 9 | Plugin author manual | ⬜ | `ls docs/plugin-author.md` |
| 10 | Bench regression CI | ⬜ | `.github/workflows/benchmark-nightly.yml` |
| 11 | clippy -D warnings | ⬜ | `cargo clippy -- -D warnings` |
| 12 | cargo fmt --check | ⬜ | `cargo fmt --all -- --check` |
| 13 | cargo audit | ⬜ | `cargo audit` |
| 14 | Fuzzing 1M runs | ⬜ | `.github/workflows/fuzz.yml` |
| 15 | AddressSan+ThreadSan | ⬜ | `RUSTFLAGS="-Zsanitizer=address" cargo test` |
| 16 | Performance benchmarks | ⬜ | `cargo bench` |
| 17 | vcpkg cross-platform | ⬜ | `ls vcpkg.json` |
| 18 | lcms2 static linking | ⬜ | Windows CI |
