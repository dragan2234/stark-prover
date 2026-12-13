SET R0, 0
SET R1, 6
loop:
    JZ R1, done
    ADD R0, R0, 7
    SUB R1, R1, 1
    JMP loop
done:
    HALT
