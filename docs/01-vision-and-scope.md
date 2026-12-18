# Vision and Scope

## Vision

**bra-ket-grid** is a small quantum circuit simulator and noise engine written in
Rust. It shows, gate by gate, how noise moves a few-qubit state away from its
ideal value. All linear algebra is written explicitly in the repository, so every
number can be traced to code that a student can read.

## Problem

Full quantum SDKs hide the math behind large dependency trees. Learners and
engineers who want to understand noise need a tool that is small, reproducible,
and measurable.

## Goals

| ID | Goal |
|----|------|
| G1 | Simulate ideal and noisy circuits of a few qubits correctly |
| G2 | Keep the linear algebra explicit and free of external crates |
| G3 | Export metrics in formats that other tools can read |
| G4 | Prove correctness with automated tests |

## Stakeholders

| Stakeholder | Interest |
|-------------|----------|
| Student | Sees how gates and noise change a state |
| Researcher / engineer | Sweeps noise strength and exports data |
| Contributor | Reads and extends a compact code base |

## In scope

- State-vector (ideal) and density-matrix (noisy) simulation
- Single-qubit Kraus noise channels and classical readout error
- A plain-text circuit format and a command-line interface
- JSON, CSV and SVG export

## Out of scope

- Running on quantum hardware
- OpenQASM compatibility
- GPU or distributed execution, tensor networks
- Correlated or multi-qubit noise channels
