SET R0, 1
SET R1, 1
SET R2, 10
loop:
    ADD R3, R0, R1
    MOV R0, R1
    MOV R1, R3
    SUB R2, R2, 1
    JNZ R2, loop
HALT
