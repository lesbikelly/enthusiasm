//! This module exposes the [`Assembler`] trait for the EnthusiASM ecosystem.

use std::fmt::Debug;

use crate::error::EnthusiasmResult;
use crate::prelude::ParsedInstruction;

/// Represents a compiled program ready to be loaded into the [`Memory`](crate::prelude::Memory)
/// and executed by the [`CPU`](crate::prelude::Cpu).
#[derive(Debug, Clone)]
pub struct Program<Address>
where
    Address: Into<u64> + Copy + Debug + std::fmt::Display + Eq + PartialEq,
{
    pub bytes: Vec<u8>,
    pub entry_point: Address,
}

/// The assembler trait must take care of assembling instructions into machine code.
///
/// It must take the parsed instructions from the [`InstructionParser`](crate::prelude::InstructionParser)
/// and convert them into the binary format understood by the target [`CPU`](crate::prelude::Cpu) architecture.
pub trait Assembler {
    /// This type represents the address format used by the target architecture.
    type Address: Into<u64> + Copy + Debug + std::fmt::Display + Eq + PartialEq;

    /// This type represents a token produced by the [`InstructionParser`](crate::prelude::InstructionParser).
    type Token: Clone + Debug;

    /// Assembles a list of [`tokens`](Self::Token) belonging to [`ParsedInstruction`](crate::prelude::ParsedInstruction) and
    /// produces a [`Program`](crate::prelude::Program).
    ///
    /// This method returns a result containing
    /// the assembled program or an error if the assembly process fails.
    fn assemble(
        &self,
        tokens: Vec<ParsedInstruction<Self::Token>>,
    ) -> EnthusiasmResult<Program<Self::Address>>;
}
