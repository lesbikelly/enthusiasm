//! Mock implementation of the Enthusiasm trait for testing purposes.

mod assembler;
mod cpu;
mod instruction;
mod memory;
mod parser;
mod register;

pub use self::assembler::MockAssembler;
pub use self::cpu::MockCpu;
pub use self::instruction::MockInstruction;
pub use self::parser::MockParser;
pub use self::register::MockRegisters;
