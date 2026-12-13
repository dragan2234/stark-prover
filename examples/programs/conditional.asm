# Return 7 for a zero input and 11 otherwise.
JZ R0, zero
SET R0, 11
JMP done
zero:
SET R0, 7
done:
HALT
