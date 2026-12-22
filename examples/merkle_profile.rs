#![forbid(unsafe_code)]
//! Experiment 068: Merkle components timed in separate passes.
//! Usage: merkle_profile LOG_D WIDTH REPS. Prints one CSV row per pass and rep:
//! component,width,rows,rep,ns. Each pass runs alone, so no timer overlaps.
use stark_prover::{BabyBear as F, merkle::Tree, merkle::shared};
use std::time::Instant;

type Digest = [u8; 32];

fn rows<const W: usize>(n: usize) -> Vec<[F; W]> {
    let mut s = 0x9E37_79B9_7F4A_7C15u64;
    (0..n)
        .map(|_| {
            std::array::from_fn(|_| {
                s = s
                    .wrapping_mul(6364136223846793005)
                    .wrapping_add(1442695040888963407);
                F::new(((s >> 33) % 2013265921) as u32)
            })
        })
        .collect()
}
fn node(l: Digest, r: Digest) -> Digest {
    let mut input = [1u8; 65];
    input[1..33].copy_from_slice(&l);
    input[33..].copy_from_slice(&r);
    *blake3::hash(&input).as_bytes()
}
fn time<T>(out: &mut Vec<(String, u128)>, name: &str, f: impl FnOnce() -> T) -> T {
    let now = Instant::now();
    let v = f();
    out.push((name.to_string(), now.elapsed().as_nanos()));
    v
}

fn pass<const W: usize>(n: usize, rep: usize, positions: &[usize]) {
    let data = rows::<W>(n);
    let mut t = vec![];
    // Leaf encoding: the bytes [0, index, limbs] for every row.
    let size = 5 + 4 * W;
    let encoded: Vec<u8> = time(&mut t, "leaf_encode", || {
        let mut buf = vec![0u8; n * size];
        for (i, (row, dst)) in data.iter().zip(buf.chunks_exact_mut(size)).enumerate() {
            dst[1..5].copy_from_slice(&(i as u32).to_le_bytes());
            for (x, d) in row.iter().zip(dst[5..].as_chunks_mut::<4>().0) {
                d.copy_from_slice(&x.to_bytes());
            }
        }
        buf
    });
    // Leaf hashing of the prepared bytes, one shot.
    let leaves_oneshot: Vec<Digest> = time(&mut t, "leaf_hash_oneshot", || {
        encoded
            .chunks_exact(size)
            .map(|b| *blake3::hash(b).as_bytes())
            .collect()
    });
    // Encoding and hashing as the code does for more than 3 limbs: a streaming hasher.
    let leaves_stream: Vec<Digest> = time(&mut t, "leaf_encode_hash_streaming", || {
        data.iter()
            .enumerate()
            .map(|(i, row)| {
                let mut h = blake3::Hasher::new();
                h.update(&[0]).update(&(i as u32).to_le_bytes());
                for x in row {
                    h.update(&x.to_bytes());
                }
                *h.finalize().as_bytes()
            })
            .collect()
    });
    assert_eq!(leaves_oneshot, leaves_stream);
    // Internal nodes from the leaf digests.
    let root = time(&mut t, "node_hash", || {
        let mut level = leaves_oneshot.clone();
        while level.len() > 1 {
            level = level
                .as_chunks::<2>()
                .0
                .iter()
                .map(|p| node(p[0], p[1]))
                .collect();
        }
        level[0]
    });
    // The real tree, with its own leaf path.
    let tree = time(&mut t, "tree_new", || Tree::new(data.clone()).unwrap());
    assert_eq!(tree.root(), root, "replica disagrees with Tree");
    // Path collection: one authentication path per queried position.
    let paths = time(&mut t, "path_collection", || {
        positions
            .iter()
            .map(|&i| tree.open(i).unwrap())
            .collect::<Vec<_>>()
    });
    // The frontier includes its own path collection.
    let frontier = time(&mut t, "frontier_total", || {
        tree.frontier(positions).unwrap()
    });
    // Serialization of a compact opening: canonical rows then the frontier.
    let bytes = time(&mut t, "serialize_frontier", || {
        let keys = shared::canonical(n, positions).unwrap();
        let mut out = Vec::new();
        for &i in &keys {
            out.extend(tree.rows()[i].iter().flat_map(|x| x.to_bytes()));
        }
        out.extend((frontier.len() as u32).to_le_bytes());
        out.extend_from_slice(frontier.as_flattened());
        out
    });
    let _ = (paths, bytes);
    for (name, ns) in t {
        println!("{name},{W},{n},{rep},{ns}");
    }
}

fn main() {
    let args: Vec<usize> = std::env::args()
        .skip(1)
        .map(|a| a.parse().unwrap())
        .collect();
    let (log, width, reps) = (args[0], args[1], args[2]);
    let n = 1usize << log;
    let mut s = 12345u64;
    let positions: Vec<usize> = (0..32)
        .flat_map(|_| {
            s = s
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            let i = (s >> 33) as usize % n;
            [i % (n / 2), i % (n / 2) + n / 2]
        })
        .collect();
    println!("component,width,rows,rep,ns");
    for rep in 0..reps {
        match width {
            2 => pass::<2>(n, rep, &positions),
            4 => pass::<4>(n, rep, &positions),
            _ => panic!("width 2 or 4"),
        }
    }
}
