use crate::prelude::{EnthusiasmError, EnthusiasmResult, Memory, MemoryError};

type Address = u32;

#[derive(Debug, Clone)]
pub struct MockMemory {
    data: [u8; 1024], // 1KB of memory
}

impl Default for MockMemory {
    fn default() -> Self {
        MockMemory { data: [0; 1024] }
    }
}

impl MockMemory {
    fn read_at(&self, address: Address) -> EnthusiasmResult<u8> {
        if address >= self.size() as Address {
            return Err(EnthusiasmError::Memory(MemoryError::OutOfBounds {
                address: address.into(),
                size: self.size(),
            }));
        }
        Ok(self.data[address as usize])
    }

    fn write_at(&mut self, address: Address, value: u8) -> EnthusiasmResult<()> {
        if address >= self.size() as Address {
            return Err(EnthusiasmError::Memory(MemoryError::OutOfBounds {
                address: address.into(),
                size: self.size(),
            }));
        }
        self.data[address as usize] = value;
        Ok(())
    }

    fn check_alignment(&self, address: Address, alignment: u32) -> EnthusiasmResult<()> {
        if !address.is_multiple_of(alignment) {
            Err(EnthusiasmError::Memory(MemoryError::UnalignedAccess {
                address: address.into(),
                alignment: size_of::<Address>() as u64,
            }))
        } else {
            Ok(())
        }
    }
}

impl Memory for MockMemory {
    type Address = Address;

    fn size(&self) -> u64 {
        self.data.len() as u64
    }

    fn read8(&self, address: Self::Address) -> EnthusiasmResult<u8> {
        self.read_at(address)
    }

    fn read16(&self, address: Self::Address) -> EnthusiasmResult<u16> {
        self.check_alignment(address, 2)?;
        let low = self.read_at(address)? as u16;
        let high = self.read_at(address + 1)? as u16;
        Ok((high << 8) | low)
    }

    fn read32(&self, address: Self::Address) -> EnthusiasmResult<u32> {
        self.check_alignment(address, 4)?;
        let b0 = self.read_at(address)? as u32;
        let b1 = self.read_at(address + 1)? as u32;
        let b2 = self.read_at(address + 2)? as u32;
        let b3 = self.read_at(address + 3)? as u32;
        Ok((b3 << 24) | (b2 << 16) | (b1 << 8) | b0)
    }

    fn read64(&self, _address: Self::Address) -> EnthusiasmResult<u64> {
        Err(EnthusiasmError::Memory(MemoryError::UnsupportedAccess {
            size: 8,
        }))
    }

    fn write8(&mut self, address: Self::Address, value: u8) -> EnthusiasmResult<()> {
        self.write_at(address, value)
    }

    fn write16(&mut self, address: Self::Address, value: u16) -> EnthusiasmResult<()> {
        self.check_alignment(address, 2)?;
        self.write_at(address, (value & 0xFF) as u8)?;
        self.write_at(address + 1, (value >> 8) as u8)?;
        Ok(())
    }

    fn write32(&mut self, address: Self::Address, value: u32) -> EnthusiasmResult<()> {
        self.check_alignment(address, 4)?;
        self.write_at(address, (value & 0xFF) as u8)?;
        self.write_at(address + 1, ((value >> 8) & 0xFF) as u8)?;
        self.write_at(address + 2, ((value >> 16) & 0xFF) as u8)?;
        self.write_at(address + 3, ((value >> 24) & 0xFF) as u8)?;
        Ok(())
    }

    fn write64(&mut self, _address: Self::Address, _value: u64) -> EnthusiasmResult<()> {
        Err(EnthusiasmError::Memory(MemoryError::UnsupportedAccess {
            size: 8,
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mock_memory_read_write() {
        let mut memory = MockMemory { data: [0; 1024] };
        memory.write_at(0, 0x12).unwrap();
        memory.write_at(1, 0x34).unwrap();
        let value = memory.read16(0).unwrap();
        assert_eq!(value, 0x3412);
    }

    #[test]
    fn test_mock_memory_out_of_bounds() {
        let mut memory = MockMemory { data: [0; 1024] };
        let result = memory.write8(1024, 0x12);
        assert!(result.is_err());
    }

    #[test]
    fn test_mock_memory_unaligned_access() {
        let memory = MockMemory { data: [0; 1024] };
        let result = memory.read16(1);
        assert!(result.is_err());
    }

    #[test]
    fn test_should_read_write_u8() {
        let mut memory = MockMemory { data: [0; 1024] };
        memory.write8(0, 0xAB).unwrap();
        let value = memory.read8(0).unwrap();
        assert_eq!(value, 0xAB);
    }

    #[test]
    fn test_should_read_write_u16() {
        let mut memory = MockMemory { data: [0; 1024] };
        memory.write16(0, 0xABCD).unwrap();
        let value = memory.read16(0).unwrap();
        assert_eq!(value, 0xABCD);
    }

    #[test]
    fn test_unsupported_read_write_u16_unaligned() {
        let mut memory = MockMemory { data: [0; 1024] };
        let read_result = memory.read16(1);
        assert!(read_result.is_err());
        let write_result = memory.write16(1, 0xABCD);
        assert!(write_result.is_err());
    }

    #[test]
    fn test_should_read_write_u32() {
        let mut memory = MockMemory { data: [0; 1024] };
        memory.write32(0, 0xABCDEF12).unwrap();
        let value = memory.read32(0).unwrap();
        assert_eq!(value, 0xABCDEF12);
    }

    #[test]
    fn test_unsupported_read_write_u32_unaligned() {
        let mut memory = MockMemory { data: [0; 1024] };
        let read_result = memory.read32(2);
        assert!(read_result.is_err());
        let write_result = memory.write32(2, 0xABCDEF12);
        assert!(write_result.is_err());
    }

    #[test]
    fn test_unsupported_read_write_u64() {
        let mut memory = MockMemory { data: [0; 1024] };
        let read_result = memory.read64(0);
        assert!(read_result.is_err());
        let write_result = memory.write64(0, 0x1234567890ABCDEF);
        assert!(write_result.is_err());
    }
}
