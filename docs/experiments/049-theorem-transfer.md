# 049 · From an affine space to authenticated coordinates

## Question

Does the code sample the coefficients and paths required by the [literature](../phase5/literature-map.md)? Follow the [protocol model](../phase5/protocol-model.md) through the [applicability matrix](../phase5/theorem-applicability.md).

## Result and worked example

**Direct derivation.** With m=16 and b=4, query 13 reads signs 5 and 13 and successor 1. Its child is 5 on eight points, then 1 on four. The signs are deterministic functions of 13. The maps onto child domains have equal fibers. Multiplying independent probabilities for these checks would be unjustified.

**Conditional result.** BCIKS 1.7 supplies common agreement for a fixed input tuple. In the unique radius, excluding coordinate cancellations also controls the particular polynomial and the sites it matches. This works with dependent columns. The terminal coefficients force exact membership even with early stopping. For n=4096 and b=4 the protocol 2 algebra and projection budget including folds is 32753/Q, pending the accepted-path argument in [050](050-joint-proximity.md).

## Checks and limitations

Inspect prove and verify side by side, especially the order of the composition root, projection, optional claim, layers, terminal binding and query generation. Compare the same input index across trace_positions and the round loop. The default domain cap excludes two grid pairs. No full DEEP-FRI theorem, hash security result or AIR semantics proof transfers automatically.
