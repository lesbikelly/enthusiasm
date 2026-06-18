#![crate_name = "enthusiasm_core"]
#![crate_type = "lib"]
#![deny(clippy::print_stdout)]
#![deny(clippy::print_stderr)]

//! # EnthusiASM Core Library
//!
//! This library provides the core functionality for the EnthusiASM assembler and CPU emulator.
//!
//! It exposes just the traits and types necessary for building assemblers and emulators, without any
//! command-line interface or user interaction components.
//!
//! This allows the EnthusiASM project to easily provide different emulators for any architecture.
//!
//! The purpose of this crate is to be a foundational building block for more specialized assemblers and emulators.
//!
//! ## Implementing New Architectures
//!
//! Implementing a new architecture involves creating modules that define the specific instructions, registers,
//! the memory model, the assembly parser, and the CPU behavior for that architecture.
//!
//! In this example I won't of course provide a full implementation, but the general steps would be:
//!
//! 1. Define the CPU [`Registers`](crate::prelude::Registers) and their behavior.
//! 2. Define the instruction set for the architecture.
//! 3. Create a [`Memory`](crate::prelude::Memory) model that represents the architecture's memory layout.
//! 4. Implement the [`CPU`](crate::prelude::Cpu) logic to fetch, decode, and execute instructions.
//! 5. Implement a [`Parser`](crate::prelude::InstructionParser) that can read assembly lines and convert them into tokens that can be assembled.
//! 6. Define an [`Assembler`](crate::prelude::Assembler) for the parsed tokens to assemble them into machine code. (e.g. I/R/J formats on MIPS).
//!
//! You can find a complete guide and example on [the EnthusiASM GitHub documentation](https://github.com/lesbikelly/enthusiasm/blob/main/docs/new-arch.md).
//!
//! ## Executing Assembly Code
//!
//! Once the architecture is implemented, you can use the core library to assemble and execute assembly code.
//!
//! The steps to follow are:
//!
//! 1. Parse the assembly code using the architecture-specific [`parser`](crate::prelude::InstructionParser).
//! 2. Assemble the parsed instructions into machine code using the architecture-specific [`assembler`](crate::prelude::Assembler).
//! 3. Set up the [`cpu`](crate::prelude::Cpu) and [`memory`](crate::prelude::Memory) for the architecture.
//! 4. Load the assembled machine code into memory using the [`load_program`](crate::prelude::load_program) function.
//! 5. Execute the program using the [`Cpu`](crate::prelude::Cpu)'s [`step`](crate::prelude::Cpu::step) function.
//!

mod assembler;
mod cpu;
mod error;
mod load;
mod memory;
#[cfg(test)]
mod mock;
mod parser;
pub mod prelude;
mod registers;
