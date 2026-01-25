//! This module exposes the [`crate::prelude::InstructionParser`] for the EnthusiASM ecosystem.

use std::fmt::Debug;

use crate::error::EnthusiasmResult;

/// The result of parsing a single line of assembly code.
#[derive(Debug, Clone)]
pub struct ParsedLine<Token>
where
    Token: Clone + Debug,
{
    pub line: usize,
    /// The tokens produced by parsing the line.
    ///
    /// Each inner [`ParsedInstruction`] represents a separate instruction or directive
    /// that was parsed from the line.
    pub tokens: Vec<ParsedInstruction<Token>>,
}

/// A structure representing parsed tokens from a directive or instruction.
#[derive(Debug, Clone)]
pub struct ParsedInstruction<Token>
where
    Token: Clone + Debug,
{
    /// Line number
    pub line: usize,
    /// The original content of the directive or instruction.
    pub content: String,
    /// The tokens produced by parsing the directive or instruction.
    pub tokens: Vec<Token>,
}

/// The main trait for instruction parsers in the EnthusiASM ecosystem.
///
/// This trait doesn't produce instructions directly, but rather tokens that can be further processed
/// into instructions by the [`crate::prelude::Assembler`].
///
/// This is needed because some instruction (such as a jump to a label) require more context to
/// be fully resolved.
/// This is not possible when parsing a single line, but can only be done when all lines are parsed
pub trait InstructionParser {
    /// This type represents a token produced by the parser.
    type Token: Clone + Debug;

    /// Parses a single line of assembly code into a [`Self::Token`].
    ///
    /// This method takes the line of code as a string slice and the line number for error reporting.
    /// It returns a result containing the parsed tokens or an error if the parsing fails.
    fn parse(&self, line: &str, line_number: usize) -> EnthusiasmResult<ParsedLine<Self::Token>>;
}
