# Requirements

Priority follows MoSCoW: **M**ust, **S**hould, **C**ould.

## Functional requirements

| ID | Requirement | Priority |
|----|-------------|----------|
| FR-01 | Parse a plain-text circuit file and report errors with line numbers | M |
| FR-02 | Support `h x y z s sdg t tdg rx ry rz p cx cz swap ccx` | M |
| FR-03 | Simulate the ideal state vector from the all-zero state | M |
| FR-04 | Simulate the noisy density matrix in lockstep with the ideal state | M |
| FR-05 | Provide bit flip, phase flip, depolarizing, amplitude damping and phase damping channels, combinable | M |
| FR-06 | Model classical readout error on measurement only | S |
| FR-07 | Sample measurement shots reproducibly from a seed | M |
| FR-08 | Compute trace, purity, von Neumann entropy, fidelity, trace distance and total variation distance after every gate | M |
| FR-09 | Compute the Bloch vector of every qubit at the end of the circuit | C |
| FR-10 | Export the full report as JSON | M |
| FR-11 | Export per-step metrics as CSV | M |
| FR-12 | Render SVG charts of probabilities and metrics | S |
| FR-13 | Sweep noise strength across channels and export final fidelity and purity | S |
| FR-14 | Print a readable summary in the terminal | M |

## Non-functional requirements

| ID | Requirement | Measure |
|----|-------------|---------|
| NFR-01 | Correctness | Numerical identities hold within `1e-10` |
| NFR-02 | No third-party crates | `[dependencies]` is empty |
| NFR-03 | No `unsafe` code | `#![forbid(unsafe_code)]` |
| NFR-04 | Reproducibility | Same input and seed give identical output |
| NFR-05 | Robustness | Invalid input yields a message and exit code 1 or 2, never a panic |
| NFR-06 | Performance | A 6-qubit, 20-gate noisy run finishes within 1 s in release mode |
| NFR-07 | Maintainability | `cargo fmt` and `cargo clippy -D warnings` pass in CI |
| NFR-08 | Portability | Builds on stable Rust (edition 2024) |

## Constraints

- Noisy simulation is limited to 8 qubits (a 256 × 256 density matrix).
- The `StateVector` library type accepts up to 20 qubits.
