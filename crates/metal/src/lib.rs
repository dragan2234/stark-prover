#![forbid(unsafe_code)]
//! Isolated benchmark bridge. Swift owns the Metal resources. All words are LE.
use std::{
    io::{Read, Write},
    process::{Child, Command, Stdio},
};
pub struct Device(Child);
impl Device {
    pub fn start() -> std::io::Result<Self> {
        if !cfg!(target_os = "macos") {
            return Err(std::io::ErrorKind::Unsupported.into());
        }
        let child = Command::new(
            std::env::var_os("STARK_METAL_HELPER").ok_or(std::io::ErrorKind::NotFound)?,
        )
        .arg(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../comparisons/metal/study.metal"
        ))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()?;
        Ok(Self(child))
    }
    pub fn run(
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

/// Keep one command queue per process. No GPU helper runs unless explicitly configured.
pub fn active() -> bool {
    cfg!(target_os = "macos")
        && std::env::var_os("STARK_METAL_HELPER").is_some()
        && !matches!(stark_runtime::study(), "m8pool" | "serial" | "all")
}
pub fn dispatch<const W: usize>(
    rows: &[[stark_field::BabyBear; W]],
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
