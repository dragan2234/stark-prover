# Cargo workspace

## Design decision

Keep the root package as the stable Rust facade and owner of the vm binary,
integration tests, examples and benchmark targets. Move command handling into
a library so the existing binary name and CARGO_BIN_EXE_vm remain unique.
Keep the separate Plonky3 and Winterfell manifests and lockfiles outside
the workspace.

BabyBear underlies transforms, Merkle leaves and GPU encoding. Keep dense
polynomials, domains and transforms together because their plans and tests
share implementation details. Protocol code consumes transforms and trees.
The VM consumes the protocol, with no dependency in the opposite direction.

The Metal bridge cannot depend on the CPU Merkle tree that dispatches to it.
Keep the CPU comparison and retained-tree oracle in commitments, above the
optional device bridge. Keep Swift and shader paths stable for existing drivers.
A small shared runtime owns the process-wide study selector and Rayon stage
policy so that independent CPU backends use one selection without depending
on each other. No field traits, dynamic dispatch or protocol changes are needed.
