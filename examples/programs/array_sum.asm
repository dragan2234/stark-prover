SET R0, 3
SET R1, 1
fill:
    STORE [R1], R1
    ADD R1, R1, 1
    SUB R0, R0, 1
    JNZ R0, fill
SET R1, 3
sum:
    LOAD R2, [R1]
    ADD R3, R3, R2
    SUB R1, R1, 1
    JNZ R1, sum
HALT
