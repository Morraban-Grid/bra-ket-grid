# Use Cases

```mermaid
flowchart LR
    user([User])
    ci([CI pipeline])
    subgraph bra-ket-grid
        uc1((UC-01 Run circuit))
        uc2((UC-02 Sweep noise))
        uc3((UC-03 Export results))
        uc4((UC-04 Validate circuit))
        uc5((UC-05 Verify build))
    end
    user --> uc1
    user --> uc2
    uc1 -. includes .-> uc4
    uc2 -. includes .-> uc4
    uc3 -. extends .-> uc1
    uc3 -. extends .-> uc2
    ci --> uc5
```

## UC-01 — Run circuit
- **Actor:** User
- **Precondition:** A circuit file exists.
- **Main flow:**
  1. The user runs `bra-ket-grid run <file>` with optional noise, readout, shots and seed.
  2. The system validates the options and the circuit (UC-04).
  3. The system simulates the ideal and noisy states gate by gate.
  4. The system computes metrics, samples shots and prints a summary.
- **Alternative flows:**
  - 2a. Invalid option: print the error and usage, exit 2.
  - 2b. Invalid circuit or more than 8 qubits: print the error, exit 1.
- **Postcondition:** No file is written unless an export is requested.

## UC-02 — Sweep noise
- **Actor:** User
- **Main flow:**
  1. The user runs `bra-ket-grid sweep <file>`, optionally choosing channels, maximum strength and points.
  2. The system runs the circuit once per channel and strength.
  3. The system prints final fidelity and purity.
- **Alternative flow:** fewer than 2 points or a maximum outside (0, 1]: exit 1.

## UC-03 — Export results
- **Actor:** User
- **Extension point:** end of UC-01 or UC-02.
- **Main flow:** the system writes each requested JSON, CSV or SVG file.
- **Alternative flow:** a path cannot be written: print the path and cause, exit 1.

## UC-04 — Validate circuit
- **Main flow:** the parser checks the qubit declaration, gate names, arity, qubit indices and angles.
- **Alternative flow:** the first invalid line stops parsing and is reported.

## UC-05 — Verify build
- **Actor:** CI pipeline
- **Main flow:** check formatting, run Clippy with warnings denied, run all tests.
