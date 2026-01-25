use crate::mock::MockInstruction;
use crate::mock::instruction::MockOp;
use crate::mock::parser::MockToken;
use crate::prelude::{
    Assembler, AssemblyError, EnthusiasmError, EnthusiasmResult, ParsedInstruction, Program,
};

pub struct MockAssembler;

impl MockAssembler {
    fn encode_add(&self, line: usize, tokens: Vec<MockToken>) -> EnthusiasmResult<Vec<u8>> {
        // expect tokens: [Register(dest), Register(src1), Register(src2)]
        if tokens.len() != 3 {
            return Err(EnthusiasmError::Assembly(AssemblyError::InvalidOperand {
                operand: format!("{tokens:?}"),
                line,
                column: 0,
            }));
        }

        match (&tokens[0], &tokens[1], &tokens[2]) {
            (MockToken::Register(dest), MockToken::Register(src1), MockToken::Register(src2)) => {
                let instruction = MockInstruction::Add {
                    dest: *dest,
                    src1: *src1,
                    src2: *src2,
                };
                Ok(instruction.encode().to_vec())
            }
            _ => Err(EnthusiasmError::Assembly(AssemblyError::InvalidOperand {
                operand: format!("{tokens:?}"),
                line,
                column: 0,
            })),
        }
    }

    fn encode_addi(&self, line: usize, tokens: Vec<MockToken>) -> EnthusiasmResult<Vec<u8>> {
        // expect tokens: [Register(dest), Register(src), Immediate(imm)]
        if tokens.len() != 3 {
            return Err(EnthusiasmError::Assembly(AssemblyError::InvalidOperand {
                operand: format!("{tokens:?}"),
                line,
                column: 0,
            }));
        }

        match (&tokens[0], &tokens[1], &tokens[2]) {
            (MockToken::Register(dest), MockToken::Register(src), MockToken::Immediate(imm)) => {
                let instruction = MockInstruction::AddImmediate {
                    dest: *dest,
                    src: *src,
                    immediate: *imm,
                };
                Ok(instruction.encode().to_vec())
            }
            _ => Err(EnthusiasmError::Assembly(AssemblyError::InvalidOperand {
                operand: format!("{tokens:?}"),
                line,
                column: 0,
            })),
        }
    }
}

impl Assembler for MockAssembler {
    type Address = u32;
    type Token = MockToken;

    fn assemble(
        &self,
        tokens: Vec<ParsedInstruction<Self::Token>>,
    ) -> EnthusiasmResult<Program<Self::Address>> {
        let mut prog = vec![];
        for instruction_tokens in tokens {
            let mut line_tokens = instruction_tokens.tokens;
            let op = line_tokens.remove(0);
            match op {
                MockToken::Op(op) => match op {
                    MockOp::Add => {
                        // encode add instruction
                        let encoded = self.encode_add(instruction_tokens.line, line_tokens)?;
                        prog.extend_from_slice(&encoded);
                    }
                    MockOp::AddImmediate => {
                        // encode addi instruction
                        let encoded = self.encode_addi(instruction_tokens.line, line_tokens)?;
                        prog.extend_from_slice(&encoded);
                    }
                },
                _ => {
                    return Err(EnthusiasmError::Assembly(AssemblyError::InvalidOperand {
                        operand: format!("{op:?}",),
                        line: instruction_tokens.line,
                        column: 0,
                    }));
                }
            }
        }

        Ok(Program {
            bytes: prog,
            entry_point: 0,
        })
    }
}

#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn test_should_assemble_add() {
        let assembler = MockAssembler;
        let parsed_instructions = vec![ParsedInstruction {
            line: 1,
            content: "add r0, r1, r2".to_string(),
            tokens: vec![
                MockToken::Op(MockOp::Add),
                MockToken::Register(0),
                MockToken::Register(1),
                MockToken::Register(2),
            ],
        }];

        let program = assembler
            .assemble(parsed_instructions)
            .expect("Could not assemble");
        let expected_instruction = MockInstruction::Add {
            dest: 0,
            src1: 1,
            src2: 2,
        };
        assert_eq!(program.bytes, expected_instruction.encode().to_vec());
    }

    #[test]
    fn test_should_assemble_addi() {
        let assembler = MockAssembler;
        let parsed_instructions = vec![ParsedInstruction {
            line: 1,
            content: "addi r0, r1, 42".to_string(),
            tokens: vec![
                MockToken::Op(MockOp::AddImmediate),
                MockToken::Register(0),
                MockToken::Register(1),
                MockToken::Immediate(42),
            ],
        }];

        let program = assembler
            .assemble(parsed_instructions)
            .expect("Could not assemble");
        let expected_instruction = MockInstruction::AddImmediate {
            dest: 0,
            src: 1,
            immediate: 42,
        };
        assert_eq!(program.bytes, expected_instruction.encode().to_vec());
    }

    #[test]
    fn test_should_fail_on_wrong_token_count_add() {
        let assembler = MockAssembler;
        let parsed_instructions = vec![ParsedInstruction {
            line: 1,
            content: "add r0, r1".to_string(),
            tokens: vec![
                MockToken::Op(MockOp::Add),
                MockToken::Register(0),
                MockToken::Register(1),
                // Missing third register
            ],
        }];

        let result = assembler.assemble(parsed_instructions);
        assert!(result.is_err());
    }

    #[test]
    fn test_should_fail_on_wrong_token_count_addi() {
        let assembler = MockAssembler;
        let parsed_instructions = vec![ParsedInstruction {
            line: 1,
            content: "addi r0, r1".to_string(),
            tokens: vec![
                MockToken::Op(MockOp::AddImmediate),
                MockToken::Register(0),
                MockToken::Register(1),
                // Missing immediate
            ],
        }];

        let result = assembler.assemble(parsed_instructions);
        assert!(result.is_err());
    }

    #[test]
    fn test_should_fail_on_wrong_token_type_add() {
        let assembler = MockAssembler;
        let parsed_instructions = vec![ParsedInstruction {
            line: 1,
            content: "add r0, r1, 5".to_string(),
            tokens: vec![
                MockToken::Op(MockOp::Add),
                MockToken::Register(0),
                MockToken::Register(1),
                MockToken::Immediate(5), // Should be register, not immediate
            ],
        }];

        let result = assembler.assemble(parsed_instructions);
        assert!(result.is_err());
    }

    #[test]
    fn test_should_fail_on_wrong_token_type_addi() {
        let assembler = MockAssembler;
        let parsed_instructions = vec![ParsedInstruction {
            line: 1,
            content: "addi r0, r1, r2".to_string(),
            tokens: vec![
                MockToken::Op(MockOp::AddImmediate),
                MockToken::Register(0),
                MockToken::Register(1),
                MockToken::Register(2), // Should be immediate, not register
            ],
        }];

        let result = assembler.assemble(parsed_instructions);
        assert!(result.is_err());
    }

    #[test]
    fn test_should_fail_on_non_op_first_token() {
        let assembler = MockAssembler;
        let parsed_instructions = vec![ParsedInstruction {
            line: 1,
            content: "r0 r1 r2".to_string(),
            tokens: vec![
                MockToken::Register(0), // First token should be Op
                MockToken::Register(1),
                MockToken::Register(2),
            ],
        }];

        let result = assembler.assemble(parsed_instructions);
        assert!(result.is_err());
    }

    #[test]
    fn test_should_assemble_empty_program() {
        let assembler = MockAssembler;
        let parsed_instructions: Vec<ParsedInstruction<MockToken>> = vec![];

        let program = assembler
            .assemble(parsed_instructions)
            .expect("Could not assemble empty program");
        assert!(program.bytes.is_empty());
        assert_eq!(program.entry_point, 0);
    }

    #[test]
    fn test_should_assemble_multiple_instructions() {
        let assembler = MockAssembler;
        let parsed_instructions = vec![
            ParsedInstruction {
                line: 1,
                content: "add r0, r1, r0".to_string(),
                tokens: vec![
                    MockToken::Op(MockOp::Add),
                    MockToken::Register(0),
                    MockToken::Register(1),
                    MockToken::Register(0),
                ],
            },
            ParsedInstruction {
                line: 2,
                content: "addi r0, r0, 10".to_string(),
                tokens: vec![
                    MockToken::Op(MockOp::AddImmediate),
                    MockToken::Register(0),
                    MockToken::Register(0),
                    MockToken::Immediate(10),
                ],
            },
        ];

        let program = assembler
            .assemble(parsed_instructions)
            .expect("Could not assemble");
        // Each instruction is 4 bytes
        assert_eq!(program.bytes.len(), 8);
    }

    #[test]
    fn test_should_assemble_addi_with_negative_immediate() {
        let assembler = MockAssembler;
        let parsed_instructions = vec![ParsedInstruction {
            line: 1,
            content: "addi r0, r1, -5".to_string(),
            tokens: vec![
                MockToken::Op(MockOp::AddImmediate),
                MockToken::Register(0),
                MockToken::Register(1),
                MockToken::Immediate(-5),
            ],
        }];

        let program = assembler
            .assemble(parsed_instructions)
            .expect("Could not assemble");
        let expected_instruction = MockInstruction::AddImmediate {
            dest: 0,
            src: 1,
            immediate: -5,
        };
        assert_eq!(program.bytes, expected_instruction.encode().to_vec());
    }
}
