//! This module provides the [`Memory`] trait for memory management in the EnthusiASM ecosystem.
//!
//! The [`Memory`] provides an interface to interact with the emulated system's memory, allowing reading and writing of data at specified addresses.

use crate::prelude::EnthusiasmResult;

/// The main trait for memory management in the EnthusiASM ecosystem.
///
/// The [`Memory`] is accessed by the [`Cpu`] and optionally by the user to read and write data in the emulated system's memory.
///
/// Access to memory may return errors, if the address is not properly aligned, or if the address is out of bounds.
pub trait Memory {
    /// The type representing an address in memory.
    type Address: Into<u64> + Copy + std::fmt::Debug + std::fmt::Display + Eq + PartialEq;

    /// Gets the size of the memory in bytes.
    fn size(&self) -> u64;

    /// Reads a byte from the specified memory address.
    fn read8(&self, address: Self::Address) -> EnthusiasmResult<u8>;

    /// Reads a 16-bit value from the specified memory address.
    fn read16(&self, address: Self::Address) -> EnthusiasmResult<u16>;

    /// Reads a 32-bit value from the specified memory address.
    fn read32(&self, address: Self::Address) -> EnthusiasmResult<u32>;

    /// Reads a 64-bit value from the specified memory address.
    fn read64(&self, address: Self::Address) -> EnthusiasmResult<u64>;

    /// Writes a byte to the specified memory address.
    fn write8(&mut self, address: Self::Address, value: u8) -> EnthusiasmResult<()>;

    /// Writes a 16-bit value to the specified memory address.
    fn write16(&mut self, address: Self::Address, value: u16) -> EnthusiasmResult<()>;

    /// Writes a 32-bit value to the specified memory address.
    fn write32(&mut self, address: Self::Address, value: u32) -> EnthusiasmResult<()>;

    /// Writes a 64-bit value to the specified memory address.
    fn write64(&mut self, address: Self::Address, value: u64) -> EnthusiasmResult<()>;
}
