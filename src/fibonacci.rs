use crate::{BabyBear as F, PublicInputs, Result, Trace};
pub type FibonacciTrace = Trace<2>;
impl Trace<2> {
    pub fn generate(mut a: F, mut b: F, n: usize) -> Result<Self> {
        if !n.is_power_of_two() || !(2..=1 << 26).contains(&n) {
            return Err("invalid Fibonacci length");
        }
        let mut left = Vec::with_capacity(n);
        let mut right = Vec::with_capacity(n);
        for _ in 0..n {
            left.push(a);
            right.push(b);
            (a, b) = (b, a + b);
        }
        Self::new([left, right])
    }
    pub fn public_inputs(&self) -> PublicInputs {
        PublicInputs {
            length: self.length(),
            initial: self.row(0),
            final_state: self.row(self.length() - 1),
        }
    }
    pub fn validate(&self, public: &PublicInputs) -> Result<()> {
        if self.public_inputs() != *public {
            return Err("boundary mismatch");
        }
        for i in 1..self.length() {
            if transition(self.row(i - 1), self.row(i)) != [F::ZERO; 2] {
                return Err("invalid transition");
            }
        }
        Ok(())
    }
}
pub fn transition([a, b]: [F; 2], next: [F; 2]) -> [F; 2] {
    [next[0] - b, next[1] - a - b]
}
pub fn constraints(public: &PublicInputs, row: [F; 2], next: [F; 2]) -> [F; 6] {
    let [u, v] = transition(row, next);
    [
        u,
        v,
        row[0] - public.initial[0],
        row[1] - public.initial[1],
        row[0] - public.final_state[0],
        row[1] - public.final_state[1],
    ]
}
