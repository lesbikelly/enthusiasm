use crate::mock::memory::MockMemory;
use crate::mock::{MockInstruction, MockRegisters};
use crate::prelude::{Cpu, EnthusiasmResult, Memory as _, Registers as _};

#[derive(Default, Debug)]
pub struct MockCpu {
    registers: MockRegisters,
    memory: MockMemory,
}

impl MockCpu {
    #[inline]
    fn fetch(&self) -> EnthusiasmResult<u32> {
        self.memory.read32(self.registers.program_counter())
    }

    #[inline]
    fn decode(&self, data: u32) -> MockInstruction {
        MockInstruction::from(data.to_le_bytes())
    }

    fn execute(&mut self, mock_instruction: MockInstruction) -> EnthusiasmResult<()> {
        match mock_instruction {
            MockInstruction::Add { dest, src1, src2 } => {
                let val1 = self.registers.read(src1);
                let val2 = self.registers.read(src2);
                let result = val1.wrapping_add(val2);
                self.registers.write(dest, result);
                let pc = self.registers.program_counter();
                self.registers.set_program_counter(pc.wrapping_add(4));
                Ok(())
            }
            MockInstruction::AddImmediate {
                dest,
                src,
                immediate,
            } => {
                let val = self.registers.read(src);
                let result = val.wrapping_add(immediate as u32);
                self.registers.write(dest, result);
                let pc = self.registers.program_counter();
                self.registers.set_program_counter(pc.wrapping_add(4));
                Ok(())
            }
        }
    }
}

impl Cpu for MockCpu {
    type Registers = MockRegisters;
    type Memory = MockMemory;

    fn reset(&mut self) {
        self.registers = MockRegisters::default();
        self.memory = MockMemory::default();
    }

    fn step(&mut self) -> EnthusiasmResult<()> {
        let data = self.fetch()?;
        let instruction = self.decode(data);
        self.execute(instruction)
    }

    fn registers(&self) -> &Self::Registers {
        &self.registers
    }

    fn registers_mut(&mut self) -> &mut Self::Registers {
        &mut self.registers
    }

    fn memory(&self) -> &Self::Memory {
        &self.memory
    }

    fn memory_mut(&mut self) -> &mut Self::Memory {
        &mut self.memory
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mock::assembler::MockAssembler;
    use crate::mock::parser::MockParser;
    use crate::mock::register::{R0, R1};
    use crate::prelude::{Assembler as _, InstructionParser as _, load_program};

    #[test]
    fn test_should_execute_program() {
        let parser = MockParser;
        let mut lines = vec![];
        for (lineno, line) in PROGRAM.lines().enumerate() {
            let parsed = parser.parse(line, lineno).expect("program parse error");
            for instruction in parsed.tokens {
                lines.push(instruction);
            }
        }
        let program = MockAssembler.assemble(lines).expect("failed to assemble");
        let mut cpu = MockCpu::default();

        load_program(&mut cpu, 0x100, &program).expect("failed to load program");

        // execute the program
        for _ in 0..3 {
            cpu.step().expect("failed to execute step");
        }

        // verify registers
        assert_eq!(cpu.registers().read(R0), 20);
        assert_eq!(cpu.registers().read(R1), 15);
        assert_eq!(cpu.registers().program_counter(), 0x100 + 12);
    }

    #[test]
    fn test_should_reset_cpu() {
        let mut cpu = MockCpu::default();
        cpu.registers_mut().write(R0, 42);
        cpu.memory_mut().write32(0x00, 0xDEADBEEF).unwrap();

        cpu.reset();

        assert_eq!(cpu.registers().read(R0), 0);
        assert_eq!(cpu.memory().read32(0x00).unwrap(), 0);
    }

    const PROGRAM: &str = r#"
addi r0, r0, 5
addi r1, r0, 10
add  r0, r0, r1
"#;
}
