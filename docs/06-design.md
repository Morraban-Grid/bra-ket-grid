# Design

## Conventions

- Qubit 0 is the least significant bit of a basis index; bit strings read `q(n-1)…q0`.
- In a local gate matrix, the first listed qubit is the least significant bit.
- Controls are listed before the target.

## Data model

```mermaid
classDiagram
    class Circuit {
        qubits: usize
        ops: Vec~Operation~
        parse(text) Circuit
    }
    class Operation {
        label: String
        matrix: Matrix
        qubits: Vec~usize~
    }
    class StateVector {
        amps: Vec~C64~
        apply(matrix, qubits)
    }
    class DensityMatrix {
        rho: Matrix
        apply_unitary(matrix, qubits)
        apply_channel(channel, qubit)
    }
    class Channel {
        kind: ChannelKind
        p: f64
        kraus() Vec~Matrix~
    }
    class Config {
        noise: Vec~Channel~
        readout: f64
        shots: u64
        seed: u64
    }
    class Report {
        steps: Vec~Step~
        probabilities
        bloch
        counts
    }
    Circuit *-- Operation
    Config o-- Channel
    Report <.. Circuit
    Report <.. Config
```

## Algorithms

**Local operator application.** For a k-qubit operator, visit every basis index
whose target bits are zero, gather the 2ᵏ amplitudes, multiply, and write back.

**Density matrix update.** `ρ → AρA†` applies `A` to every column of ρ and
`conj(A)` to every row. A channel sums this over its Kraus operators.

**Noise placement.** After each gate, every configured channel is applied, in
order, to every qubit that the gate touched.

**Eigenvalues.** Cyclic complex Jacobi rotations until the off-diagonal norm
vanishes. Used for entropy and trace distance.

**Sampling.** SplitMix64 and inverse-CDF sampling.

## Noise channels

| Channel | Kraus operators |
|---------|-----------------|
| Bit flip | √(1−p) I, √p X |
| Phase flip | √(1−p) I, √p Z |
| Depolarizing, ρ → (1−p)ρ + pI/2 | √(1−3p/4) I, √(p/4) X, Y, Z |
| Amplitude damping | diag(1, √(1−p)), √p \|0⟩⟨1\| |
| Phase damping | diag(1, √(1−p)), diag(0, √p) |

Readout error flips each measured bit independently with probability `p`.

## Metrics

| Name | Definition |
|------|------------|
| trace | Tr ρ |
| purity | Tr ρ² |
| entropy | −Σ λ log₂ λ over the eigenvalues of ρ |
| fidelity | ⟨ψ\|ρ\|ψ⟩ |
| trace distance | ½ Σ \|λ\| over the eigenvalues of ρ − \|ψ⟩⟨ψ\| |
| TV distance | ½ Σ \|p − q\| of noisy and ideal probabilities, without readout error |

## Error handling

All fallible functions return `Result<_, Error>`. `Error::Usage` exits with code 2;
parse, configuration and I/O errors exit with code 1.
