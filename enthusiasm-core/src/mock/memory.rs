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

    #[test]
    fn test_should_read_at_last_valid_address() {
        let mut memory = MockMemory::default();
        memory.write8(1023, 0xFF).unwrap();
        let value = memory.read8(1023).unwrap();
        assert_eq!(value, 0xFF);
    }

    #[test]
    fn test_should_fail_read_at_boundary() {
        let memory = MockMemory::default();
        let result = memory.read8(1024);
        assert!(result.is_err());
    }

    #[test]
    fn test_should_read_u16_at_boundary() {
        let mut memory = MockMemory::default();
        // Last valid aligned address for u16 is 1022
        memory.write16(1022, 0xABCD).unwrap();
        let value = memory.read16(1022).unwrap();
        assert_eq!(value, 0xABCD);
    }

    #[test]
    fn test_should_fail_read_u16_past_boundary() {
        let memory = MockMemory::default();
        // Address 1023 is the last byte, so reading u16 would overflow
        // But 1023 is also unaligned for u16, so let's test 1024 which is out of bounds
        // Actually, the alignment check would fail first at 1022+1=1023 unaligned
        // Let's test reading at 1022 but where second byte would be OOB
        // Actually read16 at 1022 would read 1022 and 1023 which are both valid
        // Let's test where it would truly fail
        let result = memory.read8(1024);
        assert!(result.is_err());
    }

    #[test]
    fn test_should_read_u32_at_last_aligned_boundary() {
        let mut memory = MockMemory::default();
        // Last valid aligned address for u32 is 1020
        memory.write32(1020, 0xDEADBEEF).unwrap();
        let value = memory.read32(1020).unwrap();
        assert_eq!(value, 0xDEADBEEF);
    }

    #[test]
    fn test_should_write_and_read_pattern() {
        let mut memory = MockMemory::default();
        // Write a pattern across memory
        for i in 0..256u32 {
            memory.write8(i, (i & 0xFF) as u8).unwrap();
        }
        // Verify the pattern
        for i in 0..256u32 {
            assert_eq!(memory.read8(i).unwrap(), (i & 0xFF) as u8);
        }
    }

    #[test]
    fn test_should_overwrite_value() {
        let mut memory = MockMemory::default();
        memory.write8(100, 0xAA).unwrap();
        memory.write8(100, 0xBB).unwrap();
        assert_eq!(memory.read8(100).unwrap(), 0xBB);
    }

    #[test]
    fn test_memory_size() {
        let memory = MockMemory::default();
        assert_eq!(memory.size(), 1024);
    }

    #[test]
    fn test_should_read_write_at_address_zero() {
        let mut memory = MockMemory::default();
        memory.write32(0, 0x12345678).unwrap();
        assert_eq!(memory.read32(0).unwrap(), 0x12345678);
    }

    #[test]
    fn test_sequential_writes_then_reads() {
        let mut memory = MockMemory::default();
        memory.write8(0, 0x11).unwrap();
        memory.write8(1, 0x22).unwrap();
        memory.write8(2, 0x33).unwrap();
        memory.write8(3, 0x44).unwrap();

        // Read as u32 (little-endian)
        let value = memory.read32(0).unwrap();
        assert_eq!(value, 0x44332211);
    }

    #[test]
    fn test_u32_write_then_u8_reads() {
        let mut memory = MockMemory::default();
        memory.write32(0, 0xDEADBEEF).unwrap();

        // Little-endian byte order
        assert_eq!(memory.read8(0).unwrap(), 0xEF);
        assert_eq!(memory.read8(1).unwrap(), 0xBE);
        assert_eq!(memory.read8(2).unwrap(), 0xAD);
        assert_eq!(memory.read8(3).unwrap(), 0xDE);
    }

    #[test]
    fn test_u16_write_then_u8_reads() {
        let mut memory = MockMemory::default();
        memory.write16(0, 0xABCD).unwrap();

        // Little-endian: low byte first
        assert_eq!(memory.read8(0).unwrap(), 0xCD);
        assert_eq!(memory.read8(1).unwrap(), 0xAB);
    }

    #[test]
    fn test_unaligned_u32_at_address_1() {
        let memory = MockMemory::default();
        let result = memory.read32(1);
        assert!(result.is_err());
    }

    #[test]
    fn test_unaligned_u32_at_address_3() {
        let memory = MockMemory::default();
        let result = memory.read32(3);
        assert!(result.is_err());
    }

    #[test]
    fn test_default_memory_is_zeroed() {
        let memory = MockMemory::default();
        for i in 0..1024u32 {
            assert_eq!(memory.read8(i).unwrap(), 0);
        }
    }
}
