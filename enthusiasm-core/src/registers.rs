//! The Registers module defines the CPU registers and their operations.
//! Registers are specific for each CPU architecture and are used to store data temporarily during instruction execution.
//!
//! Registers are achieved through the [`Registers`] trait, which defines the necessary methods for interacting with CPU registers.

use crate::error::EnthusiasmResult;

/// The Registers trait defines the necessary methods for interacting with CPU registers.
pub trait Registers {
    /// The type representing the address format used by the target architecture.
    ///
    /// It is the type that can be set inside the Program Counter register.
    type Address: Into<u64> + Copy + std::fmt::Debug + std::fmt::Display + Eq + PartialEq;

    /// The type representing a word in the CPU registers.
    /// This type is architecture-specific and represents the size of the registers.
    type Word: Copy + Clone + std::fmt::Debug + std::fmt::Display;

    /// The type representing a register identifier.
    ///
    /// It must be [`Copy`], [`PartialEq`], and [`Eq`] to allow for easy comparison and copying of register identifiers.
    type RegisterId: Copy + PartialEq + Eq;

    /// Returns a static array over all the [`RegisterId`]s in the CPU.
    ///
    /// This should return all the registers available, already in the correct order.
    fn registers(&self) -> &[Self::RegisterId];

    /// Returns information about the register passed by its [`RegisterId`], as [`RegisterInfo`].
    fn info(&self, id: Self::RegisterId) -> RegisterInfo;

    /// Reads the value from the register identified by the given [`RegisterId`].
    fn read(&self, id: Self::RegisterId) -> Self::Word;

    /// Writes the given value to the register identified by the given [`RegisterId`].
    ///
    /// This method assumes that the register is writable. If the register is not writable, this method should do a no-op.
    fn write(&mut self, id: Self::RegisterId, value: Self::Word);

    /// Set the given value to the register identified by the given [`RegisterId`].
    ///
    /// This differs from [`Self::write`] in that it is meant to external set a value, more than writing during normal execution.
    ///
    /// For this reason, this method may fail if the register is not writable from external code. For instance, writing to the MIPS $zero register should fail.
    fn set(&mut self, id: Self::RegisterId, value: Self::Word) -> EnthusiasmResult<()>;

    /// Sets the program counter to the given address.
    fn set_program_counter(&mut self, address: Self::Address);

    /// Gets the current value of the program counter.
    fn program_counter(&self) -> Self::Address;
}

/// Information about a CPU register.
#[derive(Debug, Clone, Copy)]
pub struct RegisterInfo {
    /// The name of the register.
    pub name: &'static str,
    /// A brief description of the register.
    pub description: &'static str,
    /// Whether the register is read-only.
    pub read_only: bool,
    /// The kind of the register.
    pub kind: RegisterKind,
    /// The size of the register in bits.
    ///
    /// It must be used to get the real value of the register using:
    ///
    /// ```rust
    /// use enthusiasm_core::prelude::RegisterInfo;
    ///
    /// let info = RegisterInfo {
    ///     name: "example",
    ///     description: "An example register",
    ///     read_only: false,
    ///     bits: 16,
    ///     kind: enthusiasm_core::prelude::RegisterKind::GeneralPurpose,
    /// };
    ///
    /// let value = 128;
    /// let mask = (1u64 << info.bits) - 1;
    /// let value = value & mask;
    /// ```
    pub bits: u8,
}

/// The kind of a CPU register.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RegisterKind {
    /// A general-purpose register.
    /// These registers can be used for various purposes during instruction execution.
    GeneralPurpose,
    /// A register used as a program counter.
    /// The program counter holds the address of the next instruction to be executed.
    ProgramCounter,
    /// A register used as a stack pointer.
    /// The stack pointer holds the address of the top of the stack in memory.
    StackPointer,
    /// A register used for flags or status.
    /// The flags register holds various status flags that indicate the state of the CPU.
    Flags,
    /// A special-purpose register.
    /// These registers have specific functions defined by the CPU architecture.
    Special,
}
