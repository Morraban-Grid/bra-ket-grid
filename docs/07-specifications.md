# Specifications

## Circuit file format

```ebnf
file    = { line } ;
line    = [ statement ] [ "#" comment ] ;
statement = "qubits" int
          | gate1 int
          | rotation angle int
          | ("cx" | "cz" | "swap") int int
          | "ccx" int int int ;
gate1   = "h" | "x" | "y" | "z" | "s" | "sdg" | "t" | "tdg" ;
rotation = "rx" | "ry" | "rz" | "p" ;
angle   = float | [ "-" | float "*" ] "pi" [ "/" float ] ;
```

`qubits` must be the first statement and appear once. Names are case-insensitive.
Angles are in radians and must be finite.

## Command line

```text
bra-ket-grid run   <file> [--noise NAME:P]... [--readout P] [--shots N] [--seed N]
                          [--json PATH] [--csv PATH] [--svg DIR]
bra-ket-grid sweep <file> [--channel NAME]... [--max P] [--points N]
                          [--csv PATH] [--svg PATH]
bra-ket-grid help
```

| Option | Default |
|--------|---------|
| `--readout` | 0 |
| `--shots` | 1024 (at most 10 000 000) |
| `--seed` | 0 |
| `--channel` | all five |
| `--max` | 0.2 |
| `--points` | 11 (2 to 101) |

Channel names: `bit_flip`, `phase_flip`, `depolarizing`, `amplitude_damping`, `phase_damping`.

Exit codes: `0` success, `1` runtime error, `2` usage error.

## JSON report

```json
{
  "qubits": 2,
  "noise": [{"channel": "depolarizing", "p": 0.05}],
  "readout_error": 0.0,
  "shots": 1024,
  "seed": 0,
  "ideal_probabilities": {"00": 0.5},
  "noisy_probabilities": {"00": 0.47},
  "counts": {"00": 480},
  "bloch": [[0.0, 0.0, 0.0]],
  "steps": [{"step": 0, "op": "init", "trace": 1, "purity": 1, "entropy": 0,
             "fidelity": 1, "trace_distance": 0, "tv_distance": 0}]
}
```

The example is abbreviated. Probability maps list every basis state; `counts`
lists only observed states.

## CSV files

- Run: `step,op,trace,purity,entropy,fidelity,trace_distance,tv_distance`
- Sweep: `channel,p,fidelity,purity`

## SVG files

`--svg DIR` writes `probabilities.svg` and `metrics.svg`. `sweep --svg PATH`
writes a fidelity chart with one line per channel.
