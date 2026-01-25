//! This module contains the main trait of the EnthusiASM ecosystem: the [`CPU`] trait.

use crate::error::EnthusiasmResult;
use crate::prelude::{Memory, Registers};

/// The main trait of the EnthusiASM ecosystem.
///
/// Each emulator must implement this trait to be compatible with the EnthusiASM framework.
///
/// The Cpu trait provides methods to execute instructions, manage registers, and handle memory operations.
pub trait Cpu {
    /// Defines the type representing the CPU registers.
    ///
    /// Each CPU implementation must provide its own register by having a specific type implementing the [`Registers`] trait.
    type Registers: Registers;

    /// Defines the implementation of the main [`Memory`] trait for this CPU.
    type Memory: Memory;

    /// Reset the CPU to its initial state.
    ///
    /// This method should reset all registers and memory to their default values.
    ///
    /// This method cannot fail.
    fn reset(&mut self);

    /// Execute the next instruction in the loaded program.
    fn step(&mut self) -> EnthusiasmResult<()>;

    /// Get a reference to the CPU's registers.
    fn registers(&self) -> &Self::Registers;

    /// Get a mutable reference to the CPU's registers.
    fn registers_mut(&mut self) -> &mut Self::Registers;

    /// Get a reference to the CPU's memory.
    fn memory(&self) -> &Self::Memory;

    /// Get a mutable reference to the CPU's memory.
    fn memory_mut(&mut self) -> &mut Self::Memory;
}
