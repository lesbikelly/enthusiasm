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

    #[test]
    fn test_mock_registers_info_r1() {
        let regs = MockRegisters::default();
        let r1_info = regs.info(R1);
        assert_eq!(r1_info.name, "R1");
        assert_eq!(r1_info.description, "Register 1");
        assert!(!r1_info.read_only);
        assert!(matches!(r1_info.kind, RegisterKind::GeneralPurpose));
        assert_eq!(r1_info.bits, 32);
    }

    #[test]
    fn test_mock_registers_info_pc() {
        let regs = MockRegisters::default();
        let pc_info = regs.info(PC);
        assert_eq!(pc_info.name, "PC");
        assert_eq!(pc_info.description, "Program Counter");
        assert!(!pc_info.read_only);
        assert!(matches!(pc_info.kind, RegisterKind::ProgramCounter));
        assert_eq!(pc_info.bits, 32);
    }

    #[test]
    #[should_panic(expected = "Invalid register ID")]
    fn test_mock_registers_info_invalid() {
        let regs = MockRegisters::default();
        regs.info(99);
    }

    #[test]
    fn test_register_isolation() {
        let mut regs = MockRegisters::default();
        regs.write(R0, 100);
        regs.write(R1, 200);
        regs.set_program_counter(300);

        assert_eq!(regs.read(R0), 100);
        assert_eq!(regs.read(R1), 200);
        assert_eq!(regs.program_counter(), 300);

        // Modify one, others should be unchanged
        regs.write(R0, 999);
        assert_eq!(regs.read(R0), 999);
        assert_eq!(regs.read(R1), 200);
        assert_eq!(regs.program_counter(), 300);
    }

    #[test]
    fn test_max_value() {
        let mut regs = MockRegisters::default();
        regs.write(R0, u32::MAX);
        assert_eq!(regs.read(R0), u32::MAX);
    }

    #[test]
    fn test_zero_value() {
        let mut regs = MockRegisters::default();
        regs.write(R0, 42);
        regs.write(R0, 0);
        assert_eq!(regs.read(R0), 0);
    }

    #[test]
    fn test_read_invalid_register_returns_zero() {
        let regs = MockRegisters::default();
        // Reading an invalid register returns 0
        assert_eq!(regs.read(99), 0);
    }

    #[test]
    fn test_write_invalid_register_is_noop() {
        let mut regs = MockRegisters::default();
        regs.write(99, 42);
        // Should not affect valid registers
        assert_eq!(regs.read(R0), 0);
        assert_eq!(regs.read(R1), 0);
    }

    #[test]
    fn test_registers_list() {
        let regs = MockRegisters::default();
        let list = regs.registers();
        assert_eq!(list, &[R0, R1, PC]);
    }

    #[test]
    fn test_default_values() {
        let regs = MockRegisters::default();
        assert_eq!(regs.read(R0), 0);
        assert_eq!(regs.read(R1), 0);
        assert_eq!(regs.program_counter(), 0);
    }

    #[test]
    fn test_set_returns_ok() {
        let mut regs = MockRegisters::default();
        let result = regs.set(R0, 42);
        assert!(result.is_ok());
        assert_eq!(regs.read(R0), 42);
    }

    #[test]
    fn test_program_counter_via_write() {
        let mut regs = MockRegisters::default();
        regs.write(PC, 0x1000);
        assert_eq!(regs.program_counter(), 0x1000);
        assert_eq!(regs.read(PC), 0x1000);
    }
}
