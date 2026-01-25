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
}
