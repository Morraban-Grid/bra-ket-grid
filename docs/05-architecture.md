# Architecture

## Context

```mermaid
flowchart LR
    user([User]) -->|command| cli[bra-ket-grid]
    file[(circuit .qc)] --> cli
    cli --> term[Terminal summary]
    cli --> out[(JSON / CSV / SVG)]
```

## Modules

Dependencies point downwards only. `linalg` knows nothing about quantum mechanics,
and only `cli` touches the file system.

```mermaid
flowchart TD
    main[main.rs] --> cli
    cli --> engine
    cli --> circuit
    cli --> report
    cli --> quantum
    report --> engine
    engine --> circuit
    engine --> metrics
    engine --> sampling
    engine --> quantum
    metrics --> quantum
    circuit --> quantum
    circuit --> linalg
    metrics --> linalg
    report --> metrics
    report --> quantum
    quantum --> linalg
```

| Module | Responsibility |
|--------|----------------|
| `linalg` | Complex numbers, dense matrices, Hermitian eigenvalues |
| `quantum` | Gates, state vector, density matrix, noise channels |
| `circuit` | Circuit model and text parser |
| `engine` | Lockstep simulation and noise sweeps |
| `metrics` | Figures of merit |
| `sampling` | Seeded random sampling |
| `report` | Terminal, JSON, CSV and SVG rendering as pure functions returning strings |
| `cli` | Argument parsing and file input/output |
| `error` | One error type shared by all modules |

## Run sequence

```mermaid
sequenceDiagram
    actor U as User
    participant C as cli
    participant P as circuit
    participant E as engine
    participant Q as quantum
    participant M as metrics
    participant R as report
    U->>C: run file --noise ...
    C->>P: parse(text)
    P-->>C: Circuit
    C->>E: run(circuit, config)
    loop each gate
        E->>Q: apply to state vector
        E->>Q: apply to density matrix, then noise
        E->>M: compare(noisy, ideal)
    end
    E-->>C: Report
    C->>R: render(report)
    R-->>C: text
    C-->>U: summary and files
```

## Architecture decisions

| ID | Decision | Reason | Consequence |
|----|----------|--------|-------------|
| ADR-01 | No external crates | Keeps the math visible (G2) | JSON, SVG, RNG and argument parsing are hand written |
| ADR-02 | Density matrix for noise, not Monte Carlo trajectories | Exact, deterministic metrics | Memory grows as 4ⁿ, so 8 qubits at most |
| ADR-03 | Apply local operators by index arithmetic | Avoids building 2ⁿ × 2ⁿ operators | Tests compare it with explicit Kronecker products |
| ADR-04 | Run ideal and noisy states in lockstep | Per-gate comparison is direct | The ideal vector is evolved even when unused |
| ADR-05 | Jacobi method for eigenvalues | Short, stable for Hermitian matrices | Fine up to 256 × 256 only |
