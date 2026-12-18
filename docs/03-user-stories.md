# User Stories

Each story lists acceptance criteria and the requirements it covers.

## US-01 — Run a circuit
As a **student**, I want to run a circuit from a text file, so that I can see its
measurement probabilities without writing Rust.
- Given a Bell circuit, when I run it without noise, then `00` and `11` each have probability 0.5.
- Given an invalid line, when I run the file, then the error names the line.

Covers FR-01, FR-02, FR-03, FR-14.

## US-02 — Add noise
As a **student**, I want to add noise channels to a run, so that I can see how the
result degrades.
- Given depolarizing noise, then fidelity and purity fall below 1 and trace stays 1.
- Several channels can be given in one run and are applied in order.

Covers FR-04, FR-05.

## US-03 — Include measurement errors
As an **engineer**, I want to model readout error, so that counts look like those
of an imperfect detector.
- Readout error changes probabilities and counts, not the state metrics.

Covers FR-06, FR-07.

## US-04 — Follow the degradation
As a **researcher**, I want metrics after every gate, so that I can find which
part of the circuit loses the most fidelity.
- The report holds one entry for the initial state and one per gate.

Covers FR-08, FR-09.

## US-05 — Export results
As a **researcher**, I want JSON and CSV exports, so that I can analyse results
in other tools.
- JSON holds configuration, probabilities, counts and steps.
- CSV holds a header and one row per step.

Covers FR-10, FR-11.

## US-06 — Visualise results
As a **student**, I want charts, so that I can compare ideal and noisy behaviour
at a glance.

Covers FR-12.

## US-07 — Compare channels
As a **researcher**, I want to sweep noise strength, so that I can compare how
harmful each channel is for one circuit.
- At strength 0 every channel gives fidelity 1.
- The output has one row per channel and strength.

Covers FR-13.

## US-08 — Trust the numbers
As a **contributor**, I want tests for the math, so that I can change the code safely.

Covers NFR-01, NFR-07.
