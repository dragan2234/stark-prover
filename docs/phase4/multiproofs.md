# Authentication frontiers

With eight leaves numbered 0 through 7, opening 2 and 3 separately
uses six hashes. Together, send both leaves and just the root of 0–1
and the root of 4–7. The verifier hashes 2 and 3 itself. Opening 2 again
adds no data. This works because the ordered tree and requested positions
determine which missing subtrees are needed.

## Canonical transport

Keep transcript versions 2 and 3 but change wire magic STK4 to STK5 for
extmp and deepmp. The caller selects the required transport. For each
tree, first derive every position from the original query list, including
both signs and trace successors. Sort and deduplicate positions, emit
canonical rows in increasing order, then LE32 hash count and 32-byte
siblings in increasing level and node order. At each level combine known
sibling pairs and request just the missing sibling of each unpaired node.
The next set consists of the distinct parents. Stop at the root. Reject
short or surplus frontiers and mismatched roots. Expand to the original
query order only after authentication.

This works for every trace, composition and committed FRI tree in the
new protocols. The terminal coefficients are sent directly. A compact
tree regenerates omitted paths through its existing opening API. The
encoder still obtains an individual path per unique position. Sharing
reduces traffic but is not a linear-time multiproof generation claim.
Metal can supply the original two-column tree. Wider trees remain CPU.
Legacy proof bytes and authentication are unchanged.

## Can you explain this yourself?

1. Why sort positions instead of serializing them?
2. Why retain repeated queries in the transcript?
3. Is a new root needed?

### Answers

1. The verifier already knows them and can enforce a single order.
2. Compression should preserve the sampling law and acceptance event.
3. No. The same ordered node hashes reconstruct the existing root.
