#[derive(Clone, Copy, Debug)]
pub enum MockOp {
    Add = 0x01,
    AddImmediate = 0x02,
}

impl From<MockOp> for u8 {
    fn from(op: MockOp) -> Self {
        op as u8
    }
}

pub enum MockInstruction {
    Add { dest: u8, src1: u8, src2: u8 },
    AddImmediate { dest: u8, src: u8, immediate: i16 },
}

impl From<[u8; 4]> for MockInstruction {
    fn from(bytes: [u8; 4]) -> Self {
        let opcode = bytes[0];
        match opcode {
            0x01 => {
                let dest = bytes[1];
                let src1 = bytes[2];
                let src2 = bytes[3];
                MockInstruction::Add { dest, src1, src2 }
            }
            0x02 => {
                let dest = bytes[1];
                let src = bytes[2];
                let immediate = i16::from_le_bytes([bytes[3], 0]);
                MockInstruction::AddImmediate {
                    dest,
                    src,
                    immediate,
                }
            }
            _ => panic!("Unknown opcode: 0x{opcode:02x}"),
        }
    }
}

impl MockInstruction {
    pub fn encode(&self) -> [u8; 4] {
        match self {
            MockInstruction::Add { dest, src1, src2 } => [MockOp::Add as u8, *dest, *src1, *src2],
            MockInstruction::AddImmediate {
                dest,
                src,
                immediate,
            } => {
                let imm_bytes = immediate.to_le_bytes();
                [MockOp::AddImmediate as u8, *dest, *src, imm_bytes[0]]
            }
        }
    }
}

#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn test_mock_instruction_encoding_add() {
        let instr = MockInstruction::Add {
            dest: 1,
            src1: 2,
            src2: 3,
        };
        let encoded = instr.encode();
        assert_eq!(encoded, [0x01, 1, 2, 3]);
    }

    #[test]
    fn test_mock_instruction_encoding_add_immediate() {
        let instr = MockInstruction::AddImmediate {
            dest: 1,
            src: 2,
            immediate: 5,
        };
        let encoded = instr.encode();
        assert_eq!(encoded, [0x02, 1, 2, 5]);
    }

    #[test]
    fn test_mock_instruction_decode_add() {
        let bytes: [u8; 4] = [0x01, 3, 4, 5];
        let instr = MockInstruction::from(bytes);
        match instr {
            MockInstruction::Add { dest, src1, src2 } => {
                assert_eq!(dest, 3);
                assert_eq!(src1, 4);
                assert_eq!(src2, 5);
            }
            _ => panic!("Expected Add instruction"),
        }
    }

    #[test]
    fn test_mock_instruction_decode_addi() {
        let bytes: [u8; 4] = [0x02, 1, 2, 100];
        let instr = MockInstruction::from(bytes);
        match instr {
            MockInstruction::AddImmediate {
                dest,
                src,
                immediate,
            } => {
                assert_eq!(dest, 1);
                assert_eq!(src, 2);
                assert_eq!(immediate, 100);
            }
            _ => panic!("Expected AddImmediate instruction"),
        }
    }

    #[test]
    fn test_roundtrip_add() {
        let original = MockInstruction::Add {
            dest: 0,
            src1: 1,
            src2: 2,
        };
        let encoded = original.encode();
        let decoded = MockInstruction::from(encoded);
        match decoded {
            MockInstruction::Add { dest, src1, src2 } => {
                assert_eq!(dest, 0);
                assert_eq!(src1, 1);
                assert_eq!(src2, 2);
            }
            _ => panic!("Expected Add instruction"),
        }
    }

    #[test]
    fn test_roundtrip_addi() {
        let original = MockInstruction::AddImmediate {
            dest: 2,
            src: 1,
            immediate: 127,
        };
        let encoded = original.encode();
        let decoded = MockInstruction::from(encoded);
        match decoded {
            MockInstruction::AddImmediate {
                dest,
                src,
                immediate,
            } => {
                assert_eq!(dest, 2);
                assert_eq!(src, 1);
                assert_eq!(immediate, 127);
            }
            _ => panic!("Expected AddImmediate instruction"),
        }
    }

    #[test]
    #[should_panic(expected = "Unknown opcode")]
    fn test_decode_unknown_opcode() {
        let bytes: [u8; 4] = [0xFF, 0, 0, 0];
        let _ = MockInstruction::from(bytes);
    }

    #[test]
    fn test_mock_op_to_u8() {
        assert_eq!(u8::from(MockOp::Add), 0x01);
        assert_eq!(u8::from(MockOp::AddImmediate), 0x02);
    }

    #[test]
    fn test_encode_add_with_same_registers() {
        let instr = MockInstruction::Add {
            dest: 0,
            src1: 0,
            src2: 0,
        };
        let encoded = instr.encode();
        assert_eq!(encoded, [0x01, 0, 0, 0]);
    }

    #[test]
    fn test_encode_addi_with_zero_immediate() {
        let instr = MockInstruction::AddImmediate {
            dest: 0,
            src: 1,
            immediate: 0,
        };
        let encoded = instr.encode();
        assert_eq!(encoded, [0x02, 0, 1, 0]);
    }

    #[test]
    fn test_encode_addi_max_byte_immediate() {
        let instr = MockInstruction::AddImmediate {
            dest: 0,
            src: 0,
            immediate: 255,
        };
        let encoded = instr.encode();
        // Only low byte is encoded
        assert_eq!(encoded[3], 255);
    }
}
