use crate::error::EnthusiasmResult;
use crate::prelude::{RegisterInfo, RegisterKind, Registers};

pub const R0: u8 = 0;
pub const R1: u8 = 1;
pub const PC: u8 = 32;

#[derive(Debug, Default)]
pub struct MockRegisters {
    r0: u32,
    r1: u32,
    pc: u32,
}

impl Registers for MockRegisters {
    type Address = u32;
    type Word = u32;
    type RegisterId = u8;

    fn registers(&self) -> &[Self::RegisterId] {
        &[R0, R1, PC]
    }

    fn info(&self, id: Self::RegisterId) -> RegisterInfo {
        match id {
            R0 => RegisterInfo {
                name: "R0",
                description: "Register 0",
                read_only: false,
                kind: RegisterKind::GeneralPurpose,
                bits: 32,
            },
            R1 => RegisterInfo {
                name: "R1",
                description: "Register 1",
                read_only: false,
                kind: RegisterKind::GeneralPurpose,
                bits: 32,
            },
            PC => RegisterInfo {
                name: "PC",
                description: "Program Counter",
                read_only: false,
                kind: RegisterKind::ProgramCounter,
                bits: 32,
            },
            _ => panic!("Invalid register ID"),
        }
    }

    fn read(&self, id: Self::RegisterId) -> Self::Word {
        match id {
            R0 => self.r0,
            R1 => self.r1,
            PC => self.pc,
            _ => 0,
        }
    }

    fn write(&mut self, id: Self::RegisterId, value: Self::Word) {
        match id {
            R0 => self.r0 = value,
            R1 => self.r1 = value,
            PC => self.pc = value,
            _ => {}
        }
    }

    fn set(&mut self, id: Self::RegisterId, value: Self::Word) -> EnthusiasmResult<()> {
        self.write(id, value);
        Ok(())
    }

    fn set_program_counter(&mut self, address: Self::Address) {
        self.pc = address;
    }

    fn program_counter(&self) -> Self::Address {
        self.pc
    }
}

#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn test_mock_registers() {
        let mut regs = MockRegisters {
            r0: 0,
            r1: 0,
            pc: 0,
        };
        regs.write(R0, 42);
        assert_eq!(regs.read(R0), 42);
        regs.set_program_counter(100);
        assert_eq!(regs.read(PC), 100);
        assert_eq!(regs.program_counter(), 100);

        // use set
        regs.set(R1, 84).unwrap();
        assert_eq!(regs.read(R1), 84);
    }

    #[test]
    fn test_mock_registers_info() {
        let regs = MockRegisters::default();
        let r0_info = regs.info(R0);
        assert_eq!(r0_info.name, "R0");
        assert_eq!(r0_info.bits, 32);
    }
}
