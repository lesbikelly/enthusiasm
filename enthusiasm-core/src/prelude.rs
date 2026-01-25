//! Prelude module for the Enthusiasm core library.
//!
//! This module re-exports commonly used types and traits from the Enthusiasm core library,
//! allowing users to easily import them with a single use statement.

pub use crate::assembler::{Assembler, Program};
pub use crate::cpu::Cpu;
pub use crate::error::{
    AssemblyError, CpuError, EnthusiasmError, EnthusiasmResult, MemoryError, ParseError,
    RegisterError,
};
pub use crate::load::load_program;
pub use crate::memory::Memory;
pub use crate::parser::{InstructionParser, ParsedInstruction, ParsedLine};
pub use crate::registers::{RegisterInfo, RegisterKind, Registers};
