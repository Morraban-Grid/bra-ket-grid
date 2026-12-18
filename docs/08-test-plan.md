# Test Plan

## Levels

| Level | Location | Purpose |
|-------|----------|---------|
| Unit | `src/**` (`#[cfg(test)]`) | Math, parser, channels, sampling, rendering helpers |
| Acceptance | `tests/acceptance.rs` | Physics behaviour and user stories through the library |
| End to end | `tests/cli.rs` | Commands, files written and exit codes |

Run everything with `cargo test`. CI also runs `cargo fmt --check` and
`cargo clippy --all-targets -- -D warnings`.

## Traceability

| Requirement | Verified by |
|-------------|-------------|
| FR-01, FR-02 | `circuit` unit tests, `gates` unit tests |
| FR-03 | `bell_state`, `local_application_matches_kronecker_product` |
| FR-04, FR-05 | `noise_degrades_but_preserves_trace`, `channels_shrink_the_bloch_vector`, `kraus_operators_preserve_trace` |
| FR-06 | `readout_error_only_affects_measurement` |
| FR-07, NFR-04 | `same_seed_same_report`, `matches_reference_sequence` |
| FR-08 | `noiseless_run_stays_ideal`, `trace_distance_respects_bounds` |
| FR-09 | `channels_shrink_the_bloch_vector` |
| FR-10, FR-11, FR-12 | `run_writes_all_exports`, `report` unit tests |
| FR-13 | `sweep_starts_ideal_and_covers_every_channel`, `sweep_writes_exports` |
| FR-14 | `run_prints_summary` |
| NFR-05 | `errors_have_the_documented_exit_codes` |
| NFR-02 | Review of `Cargo.toml` |
| NFR-03, NFR-07, NFR-08 | Compiler attribute and CI |
| NFR-06 | Manual timing of a release build |
