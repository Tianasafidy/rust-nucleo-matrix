use std::io::{self, Write};

pub const MEMORY_SIZE: usize = 4096;
const NREGS: usize = 16;

const IP: usize = 0;

type Result<T, E = Error> = std::result::Result<T, E>;

// enum for instructions that contains the opcode and as arrays
#[derive(Debug, Clone, Copy)]
enum Instruction {
    MoveIf {
        ri: usize,
        rj: usize,
        rk: usize,
        len: usize,
    }, // opcode 1
    Store {
        ri: usize,
        rj: usize,
        len: usize,
    }, // opcode 2
    Load {
        ri: usize,
        rj: usize,
        len: usize,
    }, // opcode 3
    LoadImm {
        ri: usize,
        low: i16,
        high: i16,
        len: usize,
    }, // opcode 4
    Sub {
        ri: usize,
        rj: usize,
        rk: usize,
        len: usize,
    }, // opcode 5
    Out {
        ri: usize,
        len: usize,
    }, // opcode 6
    Exit {
        len: usize,
    }, // opcode 7
    OutNum {
        ri: usize,
        len: usize,
    }, // opcode 8
}

impl<'a> TryFrom<&'a [u8]> for Instruction {
    type Error = Error;

    fn try_from(value: &'a [u8]) -> std::result::Result<Self, Error> {
        let op = value[0];

        // helper function to get the arguments and return an error if the length is not correct
        fn get_args<const N: usize>(value: &[u8]) -> Result<[u8; N], Error> {
            let mut args = [0u8; N];

            if value.len() < 1 + N {
                return Err(Error::InvalidInstruction);
            }

            args.copy_from_slice(&value[1..1 + N]);
            Ok(args)
        }

        // match the opcode and return the instruction with the arguments, error if unknown opcode
        match op {
            1 => {
                let args = get_args::<3>(value)?;
                Ok(Self::MoveIf {
                    ri: args[0] as usize,
                    rj: args[1] as usize,
                    rk: args[2] as usize,
                    len: 4,
                })
            }
            2 => {
                let args = get_args::<2>(value)?;
                Ok(Self::Store {
                    ri: args[0] as usize,
                    rj: args[1] as usize,
                    len: 3,
                })
            }
            3 => {
                let args = get_args::<2>(value)?;
                Ok(Self::Load {
                    ri: args[0] as usize,
                    rj: args[1] as usize,
                    len: 3,
                })
            }
            4 => {
                let args = get_args::<3>(value)?;
                Ok(Self::LoadImm {
                    ri: args[0] as usize,
                    low: args[1] as i16,
                    high: args[2] as i16,
                    len: 4,
                })
            }
            5 => {
                let args = get_args::<3>(value)?;
                Ok(Self::Sub {
                    ri: args[0] as usize,
                    rj: args[1] as usize,
                    rk: args[2] as usize,
                    len: 4,
                })
            }
            6 => {
                let args = get_args::<1>(value)?;
                Ok(Self::Out {
                    ri: args[0] as usize,
                    len: 2,
                })
            }
            7 => Ok(Self::Exit { len: 1 }),
            8 => {
                let args = get_args::<1>(value)?;
                Ok(Self::OutNum {
                    ri: args[0] as usize,
                    len: 2,
                })
            }
            _ => Err(Error::InvalidInstruction),
        }
    }
}

impl Instruction {
    pub fn decode(mem: &[u8], pc: usize) -> Result<Self, Error> {
        if pc >= mem.len() {
            return Err(Error::InvalidMemoryAccess);
        }
        Self::try_from(&mem[pc..])
    }
    fn len(&self) -> usize {
        match *self {
            Instruction::MoveIf { len, .. }
            | Instruction::Store { len, .. }
            | Instruction::Load { len, .. }
            | Instruction::LoadImm { len, .. }
            | Instruction::Sub { len, .. }
            | Instruction::Out { len, .. }
            | Instruction::OutNum { len, .. }
            | Instruction::Exit { len, .. } => len,
        }
    }
}

pub struct Machine {
    memory: [u8; MEMORY_SIZE],
    regs: [u32; NREGS],
}

#[derive(Debug)]
pub enum Error {
    /// Attempt to create a machine with too large a memory
    MemoryOverflow,
    /// Attempt to access an invalid memory address greater than MEMORY_SIZE or less than 0
    InvalidMemoryAccess,
    /// Attempt to execute an invalid instruction
    InvalidInstruction,
    /// Attempt to execute unknown instruction
    UnknownInstruction,
    /// Attempt to set an invalid register
    InvalidRegister,
    /// Write to some fd failed
    FailedOutput,
}

impl Machine {
    /// Create a new machine in its reset state. The `memory` parameter will
    /// be copied at the beginning of the machine memory.
    ///
    /// # Errors
    /// This function returns an error when the memory exceeds `MEMORY_SIZE`.
    pub fn new(memory: &[u8]) -> Result<Self> {
        let mem_size = memory.len();
        if mem_size > MEMORY_SIZE {
            return Err(Error::MemoryOverflow);
        }
        let mut machine = Self {
            memory: [0; MEMORY_SIZE],
            regs: [0; NREGS],
        };
        // copy from slice imposes that the two slice have the same size
        machine.memory[0..mem_size].copy_from_slice(memory);
        Ok(machine)
    }

    /// Run until the program terminates or until an error happens.
    /// If output instructions are run, they print on `fd`.
    pub fn run_on<T: Write>(&mut self, fd: &mut T) -> Result<()> {
        while !self.step_on(fd)? {}
        Ok(())
    }

    /// Run until the program terminates or until an error happens.
    /// If output instructions are run, they print on standard output.
    pub fn run(&mut self) -> Result<()> {
        self.run_on(&mut io::stdout().lock())
    }

    /// Execute the next instruction by doing the following steps:
    ///   - decode the instruction located at IP (register 0)
    ///   - increment the IP by the size of the instruction
    ///   - execute the decoded instruction
    ///
    /// If output instructions are run, they print on `fd`.
    /// If an error happens at either of those steps, an error is
    /// returned.
    ///
    /// In case of success, `true` is returned if the program is
    /// terminated (upon encountering an exit instruction), or
    /// `false` if the execution must continue.
    pub fn step_on<T: Write>(&mut self, fd: &mut T) -> Result<bool> {
        let pc = self.regs[IP] as usize;

        let instruction = Instruction::decode(&self.memory, pc)?;
        // increment IP before executing
        self.regs[IP] += instruction.len() as u32;

        match instruction {
            Instruction::MoveIf { ri, rj, rk, .. } => {
                self.check_regs(&[ri, rj, rk])?;
                if self.regs[rk] != 0 {
                    self.set_reg(ri, self.regs[rj])?;
                }
            }

            Instruction::Store { ri, rj, .. } => {
                self.check_regs(&[ri, rj])?;
                self.check_addr(self.regs[ri] as usize, 4)?;
                let value = self.regs[rj].to_le_bytes();
                self.memory[self.regs[ri] as usize..self.regs[ri] as usize + 4]
                    .copy_from_slice(&value);
            }
            Instruction::Load { ri, rj, .. } => {
                self.check_regs(&[ri, rj])?;
                self.check_addr(self.regs[rj] as usize, 4)?;
                let mut bytes = [0; 4];
                bytes.copy_from_slice(
                    &self.memory[self.regs[rj] as usize..self.regs[rj] as usize + 4],
                );
                self.set_reg(ri, u32::from_le_bytes(bytes))?;
            }
            Instruction::LoadImm { ri, low, high, .. } => {
                self.check_regs(&[ri])?;
                match high.checked_shl(8) {
                    Some(val) => {
                        let val = val | low;
                        let val = val as i32;
                        self.set_reg(ri, val as u32)?;
                    }
                    None => return Err(Error::InvalidInstruction),
                };
            }
            Instruction::Sub { ri, rj, rk, .. } => {
                self.check_regs(&[ri, rj, rk])?;
                let res = (self.regs[rj] as i32).wrapping_sub(self.regs[rk] as i32);
                self.set_reg(ri, res as u32)?;
            }
            Instruction::Out { ri, .. } => {
                self.check_regs(&[ri])?;
                //get the value stored in ri and filter the last 8 bits
                let value = self.regs[ri] & 0xff;
                let unicode_char = value as u8 as char;
                match write!(fd, "{}", unicode_char) {
                    Ok(()) => (),
                    _ => return Err(Error::FailedOutput),
                };
            }
            Instruction::Exit { .. } => {
                return Ok(true);
            }
            Instruction::OutNum { ri, .. } => {
                self.check_regs(&[ri])?;
                match write!(fd, "{}", self.regs[ri] as i32) {
                    Ok(()) => (),
                    _ => return Err(Error::FailedOutput),
                }
            }
        }
        Ok(false)
    }

    /// Similar to [`step_on`](Machine::step_on).
    /// If output instructions are run, they print on standard output.
    pub fn step(&mut self) -> Result<bool> {
        self.step_on(&mut io::stdout().lock())
    }

    /// Reference onto the machine current set of registers.
    #[must_use]
    pub fn regs(&self) -> &[u32] {
        &self.regs
    }

    /// Sets a register to the given value.
    pub fn set_reg(&mut self, reg: usize, value: u32) -> Result<()> {
        self.regs[reg] = value;
        Ok(())
    }

    /// Reference onto the machine current memory.
    #[must_use]
    pub fn memory(&self) -> &[u8] {
        &self.memory
    }
    fn check_regs(&self, regs: &[usize]) -> Result<()> {
        if regs.iter().any(|&r| r >= NREGS) {
            return Err(Error::InvalidRegister);
        }
        Ok(())
    }

    fn check_addr(&self, addr: usize, len: usize) -> Result<()> {
        if addr + len > MEMORY_SIZE {
            return Err(Error::InvalidMemoryAccess);
        }
        Ok(())
    }
}
