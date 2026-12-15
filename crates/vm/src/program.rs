use super::{Error, Instruction};

/// Limit the number of public fetch selector columns.
pub const MAX_PROGRAM_LEN: usize = 256;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Program(Vec<Instruction>);

impl Program {
    pub fn new(code: Vec<Instruction>) -> Result<Self, Error> {
        if !(1..=MAX_PROGRAM_LEN).contains(&code.len()) {
            return Err(Error::ProgramLength(code.len()));
        }
        for (pc, instruction) in code.iter().enumerate() {
            if let Some(target) = instruction.target().filter(|&t| t >= code.len()) {
                return Err(Error::InvalidTarget { pc, target });
            }
        }
        Ok(Self(code))
    }
    pub fn uses_memory(&self) -> bool {
        self.0
            .iter()
            .any(|i| matches!(i, Instruction::Load(..) | Instruction::Store(..)))
    }
    pub fn instructions(&self) -> &[Instruction] {
        &self.0
    }
}

use super::{Operand, Register};
use stark_core::{BabyBear as F, MODULUS};
use std::collections::BTreeMap;

fn register(s: &str) -> Result<Register, &'static str> {
    use Register::*;
    match s.as_bytes() {
        [b'R' | b'r', n @ b'0'..=b'7'] => {
            Ok([R0, R1, R2, R3, R4, R5, R6, R7][usize::from(n - b'0')])
        }
        _ => Err("expected R0 through R7"),
    }
}
fn immediate(s: &str) -> Result<F, &'static str> {
    let value = s.parse::<i64>().map_err(|_| "expected decimal constant")?;
    if value.unsigned_abs() >= u64::from(MODULUS) {
        return Err("constant outside field range");
    }
    Ok(F::new(value.rem_euclid(i64::from(MODULUS)) as u32))
}

fn parse_line(s: &str, labels: &BTreeMap<&str, usize>) -> Result<Instruction, &'static str> {
    use Instruction::*;
    let (op, rest) = s.split_once(char::is_whitespace).unwrap_or((s, ""));
    let args: Vec<_> = rest.split_terminator(',').map(str::trim).collect();
    if rest.ends_with(',') || args.contains(&"") {
        return Err("empty operand");
    }
    let target = |arg: &str| {
        arg.parse::<usize>()
            .ok()
            .or_else(|| labels.get(arg).copied())
            .ok_or("unknown branch target")
    };
    let rhs = |arg: &str| match register(arg) {
        Ok(r) => Ok(Operand::Reg(r)),
        Err(_) => immediate(arg).map(Operand::Imm),
    };
    let address = |arg: &str| {
        let inner = arg
            .strip_prefix('[')
            .and_then(|x| x.strip_suffix(']'))
            .ok_or("expected [address]")?
            .trim();
        if let Ok(r) = register(inner) {
            Ok(Operand::Reg(r))
        } else {
            inner
                .parse::<u8>()
                .map(|i| Operand::Imm(F::new(i.into())))
                .map_err(|_| "address outside 0..255")
        }
    };
    Ok(match (op.to_ascii_uppercase().as_str(), args.as_slice()) {
        ("LOAD", [d, a]) => Load(register(d)?, address(a)?),
        ("STORE", [a, r]) => Store(address(a)?, register(r)?),
        ("NOP", []) => Nop,
        ("HALT", []) => Halt,
        ("SET", [d, k]) => Set(register(d)?, immediate(k)?),
        ("MOV", [d, a]) => Mov(register(d)?, register(a)?),
        ("ADD", [d, a, b]) => Add(register(d)?, register(a)?, rhs(b)?),
        ("SUB", [d, a, b]) => Sub(register(d)?, register(a)?, rhs(b)?),
        ("MUL", [d, a, b]) => Mul(register(d)?, register(a)?, rhs(b)?),
        ("JMP", [t]) => Jmp(target(t)?),
        ("JZ", [a, t]) => Jz(register(a)?, target(t)?),
        ("JNZ", [a, t]) => Jnz(register(a)?, target(t)?),
        _ => return Err("unknown opcode or wrong operand count"),
    })
}
impl std::str::FromStr for Program {
    type Err = Error;
    fn from_str(source: &str) -> Result<Self, Self::Err> {
        let mut labels = BTreeMap::new();
        let mut lines = Vec::new();
        for (i, raw) in source.lines().enumerate() {
            let line = i + 1;
            let mut text = raw.split(['#', ';']).next().unwrap().trim();
            if let Some((label, rest)) = text.split_once(':') {
                let name = label.trim();
                if name.is_empty()
                    || name.starts_with(|c: char| c.is_ascii_digit())
                    || !name.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_')
                {
                    return Err(Error::Syntax {
                        line,
                        message: "invalid label",
                    });
                }
                if labels.insert(name, lines.len()).is_some() {
                    return Err(Error::Syntax {
                        line,
                        message: "duplicate label",
                    });
                }
                text = rest.trim();
            }
            if !text.is_empty() {
                lines.push((line, text));
                if lines.len() > MAX_PROGRAM_LEN {
                    return Err(Error::ProgramLength(lines.len()));
                }
            }
        }
        let code = lines
            .into_iter()
            .map(|(line, text)| {
                parse_line(text, &labels).map_err(|message| Error::Syntax { line, message })
            })
            .collect::<Result<Vec<_>, _>>()?;
        Self::new(code)
    }
}
