//! Isolated benchmark bridge. Swift owns the Metal resources. All words are LE.
use std::{
    io::{Read, Write},
    process::{Child, Command, Stdio},
    time::Instant,
};
struct Device(Child);
impl Device {
    fn start() -> std::io::Result<Self> {
        if !cfg!(target_os = "macos") {
            return Err(std::io::ErrorKind::Unsupported.into());
        }
        let child = Command::new(
            std::env::var_os("STARK_METAL_HELPER").ok_or(std::io::ErrorKind::NotFound)?,
        )
        .arg(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/comparisons/metal/study.metal"
        ))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()?;
        Ok(Self(child))
    }
    fn run(
        &mut self,
        op: usize,
        n: usize,
        width: usize,
        block: usize,
        input: &[u8],
    ) -> std::io::Result<([u64; 6], Vec<u8>)> {
        assert!(n.is_power_of_two() && n <= 1 << 22 && block.is_power_of_two() && block <= n);
        assert!(op <= 3 && (1..=3).contains(&width));
        assert_eq!(
            input.len(),
            4 * n
                * match op {
                    3 => width,
                    2 => 3,
                    _ => 2,
                }
        );
        let stdin = self.0.stdin.as_mut().unwrap();
        for x in [op, n, width, block] {
            stdin.write_all(&(x as u32).to_le_bytes())?;
        }
        stdin.write_all(input)?;
        let stdout = self.0.stdout.as_mut().unwrap();
        let mut stats = [0; 6];
        for x in &mut stats {
            let mut v = [0; 8];
            stdout.read_exact(&mut v)?;
            *x = u64::from_le_bytes(v);
        }
        let mut bytes = vec![
            0;
            if op == 3 {
                (2 * (n / block) - 1) * 32
            } else {
                4 * n
            }
        ];
        stdout.read_exact(&mut bytes)?;
        Ok((stats, bytes))
    }
}
impl Drop for Device {
    fn drop(&mut self) {
        drop(self.0.stdin.take());
        let _ = self.0.wait();
    }
}

pub fn screen(op: usize, n: usize) -> std::io::Result<()> {
    use crate::{
        BabyBear as F,
        fft::{DEFAULT_FFT, FftPlan},
        merkle::Tree,
    };
    assert!(n.is_power_of_two() && (2..=1 << 22).contains(&n) && op <= 3);
    let a: Vec<_> = (0..n)
        .map(|i| F::new((i as u32).wrapping_mul(1234567891)))
        .collect();
    let mut input = a.clone();
    let mut w = F::ONE;
    let root = F::root_of_unity(n);
    for i in 0..n {
        input.push(if op == 1 { w } else { a[n - 1 - i] });
        w *= root;
    }
    if op == 2 {
        input.extend_from_slice(&a);
    }
    let rows: Vec<_> = input.as_chunks::<2>().0.iter().take(n).copied().collect();
    let bytes: Vec<_> = input.iter().flat_map(|x| x.to_bytes()).collect();
    let mut device = None;
    let mut plan = None;
    let mut expected = vec![];
    for rep in 0..11 {
        let mut cpu = 0;
        let mut wall = 0;
        let mut stats = [0; 6];
        let mut output = vec![];
        for gpu in [rep % 2 == 0, rep % 2 != 0] {
            let t = Instant::now();
            if gpu {
                if device.is_none() {
                    device = Some(Device::start()?);
                }
                (stats, output) = device.as_mut().unwrap().run(op, n, 2, 1, &bytes)?;
                wall = t.elapsed().as_nanos();
            } else if op == 3 {
                let tree = Tree::cpu(rows.clone(), 1);
                cpu = t.elapsed().as_nanos();
                expected = tree.digest_bytes();
            } else {
                let out: Vec<F> = match op {
                    0 => (0..n).map(|i| input[i] * input[i + n]).collect(),
                    1 => plan
                        .get_or_insert_with(|| FftPlan::new(n, false, DEFAULT_FFT))
                        .transform(&a),
                    _ => {
                        let half = F::new(2).inverse().unwrap();
                        (0..n)
                            .map(|i| {
                                let (x, y) = (input[i], input[i + n]);
                                (x + y + input[i + 2 * n] * (x - y)) * half
                            })
                            .collect()
                    }
                };
                cpu = t.elapsed().as_nanos();
                expected = out.iter().flat_map(|x| x.to_bytes()).collect();
            }
        }
        assert!(output == expected, "Metal mismatch op {op} n {n}");
        let [setup, alloc, encode, wait, kernel, storage] = stats;
        println!("{op},{n},{rep},{cpu},{wall},{setup},{alloc},{encode},{wait},{kernel},{storage}");
    }
    Ok(())
}

/// Keep one command queue per process. No GPU helper runs unless explicitly configured.
pub(crate) fn active() -> bool {
    cfg!(target_os = "macos")
        && std::env::var_os("STARK_METAL_HELPER").is_some()
        && !matches!(crate::study(), "m8pool" | "serial" | "all")
}
pub(crate) fn dispatch<const W: usize>(
    rows: &[[crate::BabyBear; W]],
    block: usize,
) -> std::io::Result<Vec<[u8; 32]>> {
    let n = rows.len();
    assert!(
        (1..=3).contains(&W)
            && n.is_power_of_two()
            && n <= 1 << 22
            && block.is_power_of_two()
            && block <= n
    );
    use std::sync::Mutex;
    static WORKER: Mutex<Option<Device>> = Mutex::new(None);
    let mut worker = WORKER.lock().map_err(|_| std::io::ErrorKind::Other)?;
    if worker.is_none() {
        *worker = Some(Device::start()?);
    }
    let device = worker.as_mut().unwrap();
    let result = (|| {
        let chunk = std::env::var("P2_CHUNK")
            .ok()
            .and_then(|s| s.parse::<usize>().ok())
            .unwrap_or(0);
        if chunk == 0 {
            let input: Vec<_> = rows.iter().flatten().flat_map(|x| x.to_bytes()).collect();
            return device
                .run(3, n, W, block, &input)
                .map(|(_, bytes)| bytes.as_chunks::<32>().0.to_vec());
        }
        let stdin = device.0.stdin.as_mut().unwrap();
        for x in [3, n, W, block] {
            stdin.write_all(&(x as u32).to_le_bytes())?;
        }
        let fields = rows.as_flattened();
        let specialized = W == 3 && std::env::var("P2_PACK").is_ok();
        if specialized {
            let mut packets = vec![[0u8; 12]; (chunk / 3).clamp(1, n)];
            for part in rows.chunks(packets.len()) {
                for (packet, row) in packets.iter_mut().zip(part) {
                    packet[..4].copy_from_slice(&row[0].to_bytes());
                    packet[4..8].copy_from_slice(&row[1].to_bytes());
                    packet[8..].copy_from_slice(&row[2].to_bytes());
                }
                stdin.write_all(packets[..part.len()].as_flattened())?;
            }
        } else {
            let mut buf = vec![[0u8; 4]; chunk.min(fields.len())];
            for part in fields.chunks(buf.len()) {
                for (d, x) in buf.iter_mut().zip(part) {
                    *d = x.to_bytes();
                }
                stdin.write_all(buf[..part.len()].as_flattened())?;
            }
        }
        let stdout = device.0.stdout.as_mut().unwrap();
        stdout.read_exact(&mut [0u8; 48])?;
        let mut digests = vec![[0; 32]; 2 * (n / block) - 1];
        stdout.read_exact(digests.as_flattened_mut())?;
        Ok(digests)
    })();
    if result.is_err() {
        *worker = None;
    }
    result
}

#[cfg(test)]
#[test]
fn retained_oracle() {
    if !cfg!(target_os = "macos") || std::env::var_os("STARK_METAL_HELPER").is_none() {
        return;
    }
    fn check<const W: usize>(device: &mut Device) {
        use crate::{BabyBear as F, merkle::Tree};
        for n in [128, 1024, 16384] {
            let rows: Vec<[F; W]> = (0..n)
                .map(|i| {
                    std::array::from_fn(|j| F::new(((i * W + j) as u32).wrapping_mul(24110121)))
                })
                .collect();
            let input: Vec<_> = rows.iter().flatten().flat_map(|x| x.to_bytes()).collect();
            for b in [1, 2, 4, 8, 16, 32, 64, 128] {
                let expected = Tree::cpu(rows.clone(), b).digest_bytes();
                let (_, actual) = device.run(3, n, W, b, &input).unwrap();
                assert!(expected == actual, "width {W} block {b}");
            }
        }
    }
    let mut d = Device::start().unwrap();
    check::<1>(&mut d);
    check::<2>(&mut d);
    check::<3>(&mut d);
}
