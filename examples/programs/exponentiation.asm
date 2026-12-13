SET R0, 1
SET R1, 3
SET R2, 5
loop:
    MUL R0, R0, R1
    SUB R2, R2, 1
    JNZ R2, loop
HALT
