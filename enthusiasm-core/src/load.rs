//! This module exposes the utility to load a [`Program`](crate::prelude::Program) into the
//! [`Memory`](crate::prelude::Memory) and set the [`CPU`](crate::prelude::Cpu) state accordingly to
//! prepare it for execution.

use crate::prelude::{Cpu, EnthusiasmError, EnthusiasmResult, Memory, Program, Registers};

/// Loads a [`Program`](crate::prelude::Program) into the [`Memory`](crate::prelude::Memory)
/// of the given [`CPU`](crate::prelude::Cpu) starting at the specified base address.
///
/// It also sets the program counter to the program's entry point.
pub fn load_program<C, M, A, R>(cpu: &mut C, base: A, program: &Program<A>) -> EnthusiasmResult<()>
where
    C: Cpu<Memory = M, Registers = R>,
    M: Memory<Address = A>,
    A: Into<u64> + TryFrom<u64> + Copy + std::fmt::Debug + std::fmt::Display + Eq + PartialEq,
    R: Registers<Address = A>,
{
    let memory = cpu.memory_mut();
    for (i, byte) in program.bytes.iter().enumerate() {
        let addr =
            A::try_from(base.into() + i as u64).map_err(|_| EnthusiasmError::AddressOverflow)?;
        memory.write8(addr, *byte)?;
    }

    // set program counter to entry point
    let entry_point = A::try_from(base.into() + program.entry_point.into())
        .map_err(|_| EnthusiasmError::AddressOverflow)?;
    cpu.registers_mut().set_program_counter(entry_point);

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mock::MockCpu;
    use crate::prelude::{Assembler as _, InstructionParser as _};

    #[test]
    fn test_should_load_program() {
        let parser = crate::mock::MockParser;
        let mut lines = vec![];
        for (lineno, line) in PROGRAM.lines().enumerate() {
            let parsed = parser.parse(line, lineno).expect("program parse error");
            for instruction in parsed.tokens {
                lines.push(instruction);
            }
        }
        let program = crate::mock::MockAssembler
            .assemble(lines)
            .expect("failed to assemble");
        let mut cpu = MockCpu::default();

        load_program(&mut cpu, 0x100, &program).expect("failed to load program");

        // read memory
        let memory = cpu.memory();
        for (i, byte) in program.bytes.iter().enumerate() {
            let addr = 0x100 + i as u32;
            let value = memory.read8(addr).expect("failed to read memory");
            assert_eq!(*byte, value, "memory byte mismatch at address {}", addr);
        }
        // check program counter
        let pc = cpu.registers().program_counter();
        assert_eq!(
            pc,
            program.entry_point + 0x100,
            "program counter mismatch: expected {}, got {}",
            program.entry_point + 0x100,
            pc
        );
    }

    const PROGRAM: &str = r#"
addi r0, r0, 5
addi r1, r0, 10
add  r0, r0, r1
"#;

    #[test]
    fn test_should_load_program_at_different_base_address() {
        let parser = crate::mock::MockParser;
        let mut lines = vec![];
        for (lineno, line) in PROGRAM.lines().enumerate() {
            let parsed = parser.parse(line, lineno).expect("program parse error");
            for instruction in parsed.tokens {
                lines.push(instruction);
            }
        }
        let program = crate::mock::MockAssembler
            .assemble(lines)
            .expect("failed to assemble");
        let mut cpu = MockCpu::default();

        load_program(&mut cpu, 0x200, &program).expect("failed to load program");

        // verify memory at different base
        let memory = cpu.memory();
        for (i, byte) in program.bytes.iter().enumerate() {
            let addr = 0x200 + i as u32;
            let value = memory.read8(addr).expect("failed to read memory");
            assert_eq!(*byte, value);
        }
        // check program counter
        assert_eq!(cpu.registers().program_counter(), 0x200);
    }

    #[test]
    fn test_should_load_empty_program() {
        let program = Program::<u32> {
            bytes: vec![],
            entry_point: 0,
        };
        let mut cpu = MockCpu::default();

        load_program(&mut cpu, 0x100, &program).expect("failed to load empty program");

        assert_eq!(cpu.registers().program_counter(), 0x100);
    }

    #[test]
    fn test_should_load_program_with_nonzero_entry_point() {
        let program = Program::<u32> {
            bytes: vec![0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08],
            entry_point: 4,
        };
        let mut cpu = MockCpu::default();

        load_program(&mut cpu, 0x100, &program).expect("failed to load program");

        // PC should be base + entry_point
        assert_eq!(cpu.registers().program_counter(), 0x104);
    }

    #[test]
    fn test_should_load_single_byte_program() {
        let program = Program::<u32> {
            bytes: vec![0xAB],
            entry_point: 0,
        };
        let mut cpu = MockCpu::default();

        load_program(&mut cpu, 0x00, &program).expect("failed to load program");

        assert_eq!(cpu.memory().read8(0x00).unwrap(), 0xAB);
        assert_eq!(cpu.registers().program_counter(), 0x00);
    }

    #[test]
    fn test_should_load_program_at_zero_address() {
        let program = Program::<u32> {
            bytes: vec![0xDE, 0xAD, 0xBE, 0xEF],
            entry_point: 0,
        };
        let mut cpu = MockCpu::default();

        load_program(&mut cpu, 0x00, &program).expect("failed to load program");

        assert_eq!(cpu.memory().read8(0x00).unwrap(), 0xDE);
        assert_eq!(cpu.memory().read8(0x01).unwrap(), 0xAD);
        assert_eq!(cpu.memory().read8(0x02).unwrap(), 0xBE);
        assert_eq!(cpu.memory().read8(0x03).unwrap(), 0xEF);
    }
}
