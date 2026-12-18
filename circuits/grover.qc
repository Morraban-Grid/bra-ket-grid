# Two-qubit Grover search for |11>: one iteration finds it with certainty.
qubits 2
h 0
h 1
cz 0 1      # oracle marks |11>
h 0         # diffusion
h 1
x 0
x 1
cz 0 1
x 0
x 1
h 0
h 1
