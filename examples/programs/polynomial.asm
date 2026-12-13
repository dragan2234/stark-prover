# Horner evaluation of 2x^3 + 3x^2 - 4x + 5 at x = 5
SET R1, 5
SET R0, 2
MUL R0, R0, R1
ADD R0, R0, 3
MUL R0, R0, R1
SUB R0, R0, 4
MUL R0, R0, R1
ADD R0, R0, 5
HALT
