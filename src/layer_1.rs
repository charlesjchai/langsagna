use core::slice;
use std::ffi::c_void;

use bitvec::prelude::*;

// 128 bit when? *shivers*
type L1int = u64;

unsafe extern "C" {
    fn malloc(size: usize) -> *mut c_void;
    fn free(ptr: *mut c_void);
}

#[derive(Default)]
pub struct Layer1VM {
    pub r0: L1int,
    r1: L1int,
    r2: L1int,
    r3: L1int,
    r4: L1int,
    r5: L1int,
    // yes, it only goes up to 2^64 / 8 bytes
    rip: L1int,

    program: BitVec<u8>,
    stack: Vec<u8>,
}

#[derive(Clone, Copy)]
enum Register {
    R0,
    R1,
    R2,
    R3,
    R4,
    R5,
    Rip,
}

impl Register {
    fn decode(bits: &BitSlice<u8>) -> Result<Self, String> {
        match bits.load_le::<u8>() {
            0 => Ok(Self::R0),
            1 => Ok(Self::R1),
            2 => Ok(Self::R2),
            3 => Ok(Self::R3),
            4 => Ok(Self::R4),
            5 => Ok(Self::R5),
            6 => Ok(Self::Rip),
            bad_reg => Err(format!("Illegal register: {}", bad_reg)),
        }
    }
}
#[derive(Clone, Copy)]
enum BitWidth {
    Bit8,
    Bit16,
    Bit32,
    Bit64,
}
impl BitWidth {
    fn decode(bits: &BitSlice<u8>) -> Result<Self, String> {
        match bits.load_le::<u8>() {
            0 => Ok(Self::Bit8),
            1 => Ok(Self::Bit16),
            2 => Ok(Self::Bit32),
            3 => Ok(Self::Bit64),
            bad_width => Err(format!("Illegal bit width: {}", bad_width)),
        }
    }
}

#[derive(Clone, Copy)]
enum Instruction {
    Nope,
    Mov(Register, Register), // src -> dest
    Howl(Howling),
    Movib(u8, Register),
    Moviw(u16, Register),
    Movid(u32, Register),
    Moviq(u64, Register),
    Movif(f32, Register),
    Add(Register, Register),
    Addf(Register, Register),
    Jump(L1int),

    Unpoint(BitWidth, Register),
    Store(BitWidth, Register, Register),
    StackPush(BitWidth, Register),
    StackPop(BitWidth, Register),
}

impl Instruction {
    // IS THIS COMPILE TIME?
    const fn width(&self) -> L1int {
        match self {
            Self::Nope => 8,
            Self::Howl(_) => 12,
            Self::Unpoint(_, _) | Self::StackPush(_, _) | Self::StackPop(_, _) => 13,
            Self::Mov(_, _) | Self::Add(_, _) | Self::Addf(_, _) => 14,
            Self::Store(_, _, _) => 16,
            Self::Movib(_, _) => 19,
            Self::Moviw(_, _) => 27,
            Self::Movid(_, _) | Self::Movif(_, _) => 43,
            Self::Jump(_) => 72,
            Self::Moviq(_, _) => 75,
        }
    }
    fn decode(ins: &BitSlice<u8>) -> Result<Self, String> {
        match ins.get(0..8).ok_or("Index out of bounds")?.load_le() {
            0 => Ok(Self::Nope),
            // Registers are addressed 3 bits
            1 => Ok(Self::Mov(
                Register::decode(&ins[8..11])?,
                Register::decode(&ins[11..14])?,
            )),
            2 => Ok(Self::Howl(Howling::decode(&ins[8..12])?)),
            3 => Ok(Self::Movib(
                ins[8..16].load_le(),
                Register::decode(&ins[16..19])?,
            )),
            4 => Ok(Self::Moviw(
                ins[8..24].load_le(),
                Register::decode(&ins[24..27])?,
            )),
            5 => Ok(Self::Movid(
                ins[8..40].load_le(),
                Register::decode(&ins[40..43])?,
            )),
            6 => Ok(Self::Moviq(
                ins[8..72].load_le(),
                Register::decode(&ins[72..75])?,
            )),
            7 => Ok(Self::Movif(
                f32::from_bits(ins[8..40].load_le()),
                Register::decode(&ins[40..43])?,
            )),
            8 => Ok(Self::Add(
                Register::decode(&ins[8..11])?,
                Register::decode(&ins[11..14])?,
            )),
            9 => Ok(Self::Addf(
                Register::decode(&ins[8..11])?,
                Register::decode(&ins[11..14])?,
            )),
            10 => Ok(Self::Jump(ins[8..72].load_le())),
            11 => Ok(Self::Unpoint(
                BitWidth::decode(&ins[8..10])?,
                Register::decode(&ins[10..13])?,
            )),
            12 => Ok(Self::Store(
                BitWidth::decode(&ins[8..10])?,
                Register::decode(&ins[10..13])?,
                Register::decode(&ins[13..16])?,
            )),
            bad_ins => Err(format!("Illegal instruction: {}", bad_ins)),
        }
    }
}

#[derive(Clone, Copy)]
enum Howling {
    Exit,
    Alloc,
    Print,
    Input,
    Free,
}
impl Howling {
    fn decode(bits: &BitSlice<u8>) -> Result<Self, String> {
        match bits.load_le::<u8>() {
            0 => Ok(Self::Exit),
            1 => Ok(Self::Alloc),
            2 => Ok(Self::Print),
            3 => Ok(Self::Input),
            4 => Ok(Self::Free),
            bad_howl => Err(format!("Invalid argument: {}", bad_howl)),
        }
    }
}

enum ExecuteStatus {
    Increment,
    NoIncrement,
    Exit,
}
impl Layer1VM {
    pub fn new(program: BitVec<u8>) -> Self {
        Self {
            program,
            ..Default::default()
        }
    }
    unsafe fn execute(&mut self, ins: Instruction) -> ExecuteStatus {
        match ins {
            Instruction::Nope => (),
            Instruction::Mov(src, dst) => {
                *self.reg_mut(dst) = self.reg(src);
            }
            Instruction::Howl(howl) => match howl {
                Howling::Exit => return ExecuteStatus::Exit,
                Howling::Alloc => {
                    self.r2 = unsafe { malloc(self.r2 as usize) }.addr() as L1int;
                }

                Howling::Print => {
                    let bytes =
                        unsafe { slice::from_raw_parts(self.r2 as *const u8, self.r3 as usize) };
                    print!("{}", str::from_utf8(bytes).expect("Invalid UTF-8"));
                }
                Howling::Input => todo!(),
                Howling::Free => unsafe { free(self.r2 as *mut c_void) },
            },
            Instruction::Movib(v, dst) => *self.reg_mut(dst) = v as L1int,
            Instruction::Moviw(v, dst) => *self.reg_mut(dst) = v as L1int,
            Instruction::Movid(v, dst) => *self.reg_mut(dst) = v as L1int,
            Instruction::Moviq(v, dst) => *self.reg_mut(dst) = v,
            Instruction::Movif(v, dst) => *self.reg_mut(dst) = v.to_bits() as L1int,
            Instruction::Add(src, dst) => {
                let v = self.reg(src);
                let d = self.reg_mut(dst);
                *d = d.wrapping_add(v);
            }
            Instruction::Addf(src, dst) => {
                let s = f32::from_bits(self.reg(src) as u32);
                let d = self.reg_mut(dst);
                *d = (f32::from_bits(*d as u32) + s).to_bits() as L1int;
            }
            Instruction::Jump(addr) => {
                self.rip = addr;
                return ExecuteStatus::NoIncrement;
            }
            Instruction::Unpoint(width, reg) => {
                // MODS *mut HIM
                let ptr = self.reg(reg) as *const u8;
                *self.reg_mut(reg) = unsafe {
                    match width {
                        BitWidth::Bit8 => ptr.read_unaligned() as L1int,
                        BitWidth::Bit16 => (ptr as *const u16).read_unaligned() as L1int,
                        BitWidth::Bit32 => (ptr as *const u32).read_unaligned() as L1int,
                        BitWidth::Bit64 => (ptr as *const u64).read_unaligned() as L1int,
                    }
                };
            }
            Instruction::Store(width, reg, addr) => unsafe {
                let val = self.reg(reg);
                let dst = self.reg(addr) as *mut u8;

                match width {
                    BitWidth::Bit8 => dst.write_unaligned(val as u8),
                    BitWidth::Bit16 => (dst as *mut u16).write_unaligned(val as u16),
                    BitWidth::Bit32 => (dst as *mut u32).write_unaligned(val as u32),
                    BitWidth::Bit64 => (dst as *mut u64).write_unaligned(val as u64),
                }
            },
            Instruction::StackPush(width, reg) => todo!(),
            Instruction::StackPop(width, reg) => todo!(),
        }
        ExecuteStatus::Increment
    }

    pub unsafe fn clock(&mut self) -> bool {
        let start = self.rip as usize;
        let ins = Instruction::decode(&self.program[start..]).expect("Decode failed");
        let status = unsafe { self.execute(ins) };
        if let ExecuteStatus::Increment = status {
            self.rip += ins.width();
        } else if let ExecuteStatus::Exit = status {
            return true;
        }
        false
    }

    const fn reg(&self, reg: Register) -> L1int {
        match reg {
            Register::R0 => self.r0,
            Register::R1 => self.r1,
            Register::R2 => self.r2,
            Register::R3 => self.r3,
            Register::R4 => self.r4,
            Register::R5 => self.r5,
            Register::Rip => self.rip,
        }
    }
    const fn reg_mut(&mut self, reg: Register) -> &mut L1int {
        match reg {
            Register::R0 => &mut self.r0,
            Register::R1 => &mut self.r1,
            Register::R2 => &mut self.r2,
            Register::R3 => &mut self.r3,
            Register::R4 => &mut self.r4,
            Register::R5 => &mut self.r5,
            Register::Rip => &mut self.rip,
        }
    }
}
