# bra-ket-grid

A few-qubit **quantum circuit simulator and noise engine** written in Rust from
scratch. It has no third-party crates: complex numbers, matrices, eigenvalues,
random sampling and every export format are implemented in this repository.

## Sample circuits

Qubit 0 is the top wire. `●` is a control, `⊕` is a CX target, and two joined
`●` are a CZ.

[`circuits/ghz.qc`](circuits/ghz.qc)

```text
q0: ──[H]──●─────────
           │
q1: ───────⊕────●────
                │
q2: ────────────⊕────
```

[`circuits/grover.qc`](circuits/grover.qc)

```text
q0: ─[H]──●──[H]─[X]──●──[X]─[H]─
          │           │
q1: ─[H]──●──[H]─[X]──●──[X]─[H]─
      oracle └─── diffusion ───┘
```

## Simulations

The images below come from real runs. Charts are SVG files written by the
simulator; terminal images are its standard output rendered by
[`scripts/screenshots.py`](scripts/screenshots.py).

### Noisy GHZ state

![Terminal output of a noisy GHZ simulation](assets/terminal-ghz.png)

![Ideal and noisy measurement probabilities of the GHZ circuit](assets/probabilities.svg)

![Fidelity and purity after each gate of the GHZ circuit](assets/metrics.svg)

### Which noise hurts most?

![Final GHZ fidelity against noise strength for five channels](assets/sweep.svg)

### Grover search

![Terminal output of a noisy two-qubit Grover search](assets/terminal-grover.png)

## Program diagram

Each arrow means "imports from". The `error` module, shared by `cli`,
`circuit`, `engine` and `quantum`, is left out for clarity.

```mermaid
flowchart TD
    main["main.rs"] --> cli["cli: arguments and files"]
    cli --> circuit["circuit: model and parser"]
    cli --> engine["engine: run and sweep"]
    cli --> report["report: terminal, JSON, CSV, SVG"]
    cli --> quantum["quantum: gates, states, noise"]
    report --> engine
    report --> metrics["metrics: fidelity, purity, entropy"]
    report --> quantum
    engine --> circuit
    engine --> metrics
    engine --> quantum
    engine --> sampling["sampling: seeded shots"]
    circuit --> quantum
    circuit --> linalg["linalg: complex numbers, matrices, eigenvalues"]
    metrics --> quantum
    metrics --> linalg
    quantum --> linalg
```

## Quick start

Requires stable Rust 1.85 or newer.

```bash
cargo run --release -- run circuits/bell.qc

cargo run --release -- run circuits/ghz.qc \
  --noise depolarizing:0.02 --noise amplitude_damping:0.01 \
  --readout 0.01 --shots 4096 --seed 42 \
  --json report.json --csv steps.csv --svg charts

cargo run --release -- sweep circuits/ghz.qc --max 0.2 --points 11 \
  --csv sweep.csv --svg sweep.svg
```

## Circuit format

```text
qubits 2
h 0
cx 0 1          # control, then target
rz -pi/4 1      # angle first
```

Gates: `h x y z s sdg t tdg rx ry rz p cx cz swap ccx`.
Qubit 0 is the least significant bit of a basis state.

## Noise and metrics

Channels: `bit_flip`, `phase_flip`, `depolarizing`, `amplitude_damping` and
`phase_damping`, plus classical readout error. After every gate the engine
reports trace, purity, von Neumann entropy, fidelity, trace distance and total
variation distance. Definitions are in the [design document](docs/06-design.md).

Noisy simulation supports up to 8 qubits. Large circuits are slow: an 8-qubit,
22-gate run takes about 17 s, while a 6-qubit, 20-gate run takes well under 1 s.

## Documentation

| Document | Content |
|----------|---------|
| [Vision and scope](docs/01-vision-and-scope.md) | Goals and boundaries |
| [Requirements](docs/02-requirements.md) | Functional and non-functional |
| [User stories](docs/03-user-stories.md) | Stories and acceptance criteria |
| [Use cases](docs/04-use-cases.md) | Actors and flows |
| [Architecture](docs/05-architecture.md) | Diagrams and decisions |
| [Design](docs/06-design.md) | Data model, algorithms, formulas |
| [Specifications](docs/07-specifications.md) | File formats and command line |
| [Test plan](docs/08-test-plan.md) | Test levels and traceability |

## Development

```bash
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt --check
python3 scripts/screenshots.py   # regenerate the images
```

## License

Released under the [MIT License](LICENSE).
