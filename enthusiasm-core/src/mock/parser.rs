use crate::error::EnthusiasmResult;
use crate::mock::instruction::MockOp;
use crate::mock::register::{PC, R0, R1};
use crate::prelude::{
    EnthusiasmError, InstructionParser, ParseError, ParsedInstruction, ParsedLine,
};

#[derive(Debug, Clone, Copy)]
pub enum MockToken {
    Op(MockOp),
    Register(u8),
    Immediate(i16),
}

pub struct MockParser;

impl MockParser {
    fn parse_reg(&self, r: &str, line: usize, column: usize) -> EnthusiasmResult<u8> {
        match r {
            "r0" => Ok(R0),
            "r1" => Ok(R1),
            "pc" => Ok(PC),
            _ => Err(EnthusiasmError::Parse(ParseError::UnexpectedToken {
                line,
                column,
                token: r.to_string(),
            })),
        }
    }

    fn parse_add<'a>(
        &self,
        line: usize,
        mut iter: impl Iterator<Item = &'a str>,
    ) -> EnthusiasmResult<ParsedLine<MockToken>> {
        let mut col = "add".len() + 1;

        let dest_str = iter.next().ok_or(EnthusiasmError::Parse(ParseError::Eof {
            line,
            column: col,
        }))?;
        let dest = self.parse_reg(dest_str, line, col)?;
        col += dest_str.len() + 1;
        let src1_str = iter.next().ok_or(EnthusiasmError::Parse(ParseError::Eof {
            line,
            column: col,
        }))?;
        let src1 = self.parse_reg(src1_str, line, col)?;
        col += src1_str.len() + 1;
        let src2_str = iter.next().ok_or(EnthusiasmError::Parse(ParseError::Eof {
            line,
            column: col,
        }))?;
        let src2 = self.parse_reg(src2_str, line, col)?;

        // must be empty
        if let Some(t) = iter.next() {
            return Err(EnthusiasmError::Parse(ParseError::UnexpectedToken {
                line,
                column: col,
                token: t.to_string(),
            }));
        }

        Ok(ParsedLine {
            line,
            tokens: vec![ParsedInstruction {
                line,
                content: format!("add {dest_str}, {src1_str}, {src2_str}"),
                tokens: vec![
                    MockToken::Op(MockOp::Add),
                    MockToken::Register(dest),
                    MockToken::Register(src1),
                    MockToken::Register(src2),
                ],
            }],
        })
    }

    fn parse_addi<'a>(
        &self,
        line: usize,
        mut iter: impl Iterator<Item = &'a str>,
    ) -> EnthusiasmResult<ParsedLine<MockToken>> {
        let mut col = "addi".len() + 1;

        let dest_str = iter.next().ok_or(EnthusiasmError::Parse(ParseError::Eof {
            line,
            column: col,
        }))?;
        let dest = self.parse_reg(dest_str, line, col)?;
        col += dest_str.len() + 1;
        let src_str = iter.next().ok_or(EnthusiasmError::Parse(ParseError::Eof {
            line,
            column: col,
        }))?;
        let src = self.parse_reg(src_str, line, col)?;
        col += src_str.len() + 1;
        let imm_str = iter.next().ok_or(EnthusiasmError::Parse(ParseError::Eof {
            line,
            column: col,
        }))?;
        let immediate: i16 = imm_str.parse().map_err(|_| {
            EnthusiasmError::Parse(ParseError::InvalidLiteral {
                line,
                column: col,
                literal: imm_str.to_string(),
            })
        })?;

        // must be empty
        if let Some(t) = iter.next() {
            return Err(EnthusiasmError::Parse(ParseError::UnexpectedToken {
                line,
                column: col,
                token: t.to_string(),
            }));
        }

        Ok(ParsedLine {
            line,
            tokens: vec![ParsedInstruction {
                line,
                content: format!("addi {dest_str}, {src_str}, {imm_str}"),
                tokens: vec![
                    MockToken::Op(MockOp::AddImmediate),
                    MockToken::Register(dest),
                    MockToken::Register(src),
                    MockToken::Immediate(immediate),
                ],
            }],
        })
    }
}

impl InstructionParser for MockParser {
    type Token = MockToken;

    fn parse(&self, line: &str, line_number: usize) -> EnthusiasmResult<ParsedLine<Self::Token>> {
        let trimmed = line.trim();
        if line.starts_with('#') || trimmed.is_empty() {
            return Ok(ParsedLine {
                line: line_number,
                tokens: vec![],
            });
        }

        // split
        let (op, args) = match trimmed.find(' ') {
            Some(idx) => (&trimmed[..idx], &trimmed[idx + 1..]),
            None => (trimmed, ""),
        };
        let args = args.split(',').map(|s| s.trim());

        match op {
            "add" => self.parse_add(line_number, args),
            "addi" => self.parse_addi(line_number, args),
            _ => Err(EnthusiasmError::Parse(ParseError::UnexpectedToken {
                line: line_number,
                column: 0,
                token: op.to_string(),
            })),
        }
    }
}

#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn test_should_parse_add() {
        let parser = MockParser;
        let line = "add r0, r1, r0";
        let parsed = parser.parse(line, 1).unwrap();
        assert_eq!(parsed.line, 1);
        assert_eq!(parsed.tokens.len(), 1);
        let instruction = &parsed.tokens[0];
        assert_eq!(instruction.content, "add r0, r1, r0");
        assert_eq!(instruction.tokens.len(), 4);
        match instruction.tokens[0] {
            MockToken::Op(MockOp::Add) => {}
            _ => panic!("Expected Add op"),
        }
        match instruction.tokens[1] {
            MockToken::Register(r) if r == R0 => {}
            _ => panic!("Expected r0 as dest"),
        }
        match instruction.tokens[2] {
            MockToken::Register(r) if r == R1 => {}
            _ => panic!("Expected r1 as src1"),
        }
        match instruction.tokens[3] {
            MockToken::Register(r) if r == R0 => {}
            _ => panic!("Expected r0 as src2"),
        }
    }

    #[test]
    fn test_should_parse_addi() {
        let parser = MockParser;
        let line = "addi r0, r1, 42";
        let parsed = parser.parse(line, 1).unwrap();
        assert_eq!(parsed.line, 1);
        assert_eq!(parsed.tokens.len(), 1);
        let instruction = &parsed.tokens[0];
        assert_eq!(instruction.content, "addi r0, r1, 42");
        assert_eq!(instruction.tokens.len(), 4);
        assert!(matches!(
            instruction.tokens[0],
            MockToken::Op(MockOp::AddImmediate)
        ));
        assert!(matches!(instruction.tokens[1], MockToken::Register(R0)));
        assert!(matches!(instruction.tokens[2], MockToken::Register(R1)));
        assert!(matches!(instruction.tokens[3], MockToken::Immediate(42)));
    }

    #[test]
    fn test_should_fail_on_unknown_instruction() {
        let parser = MockParser;
        let line = "sub r0, r1, r0";
        let result = parser.parse(line, 1);
        assert!(result.is_err());
    }

    #[test]
    fn test_should_parse_empty_line() {
        let parser = MockParser;
        let parsed = parser.parse("", 0).unwrap();
        assert!(parsed.tokens.is_empty());
    }

    #[test]
    fn test_should_parse_whitespace_only_line() {
        let parser = MockParser;
        let parsed = parser.parse("   \t  ", 0).unwrap();
        assert!(parsed.tokens.is_empty());
    }

    #[test]
    fn test_should_parse_comment_line() {
        let parser = MockParser;
        let parsed = parser.parse("# this is a comment", 0).unwrap();
        assert!(parsed.tokens.is_empty());
    }

    #[test]
    fn test_should_fail_on_invalid_register_add() {
        let parser = MockParser;
        let result = parser.parse("add r99, r0, r1", 1);
        assert!(result.is_err());
    }

    #[test]
    fn test_should_fail_on_invalid_register_addi() {
        let parser = MockParser;
        let result = parser.parse("addi r0, invalid, 5", 1);
        assert!(result.is_err());
    }

    #[test]
    fn test_should_fail_on_missing_operand_add() {
        let parser = MockParser;
        let result = parser.parse("add r0, r1", 1);
        assert!(result.is_err());
    }

    #[test]
    fn test_should_fail_on_missing_operand_addi() {
        let parser = MockParser;
        let result = parser.parse("addi r0, r1", 1);
        assert!(result.is_err());
    }

    #[test]
    fn test_should_fail_on_extra_operand_add() {
        let parser = MockParser;
        let result = parser.parse("add r0, r1, r0, r1", 1);
        assert!(result.is_err());
    }

    #[test]
    fn test_should_fail_on_extra_operand_addi() {
        let parser = MockParser;
        let result = parser.parse("addi r0, r1, 5, extra", 1);
        assert!(result.is_err());
    }

    #[test]
    fn test_should_fail_on_invalid_immediate() {
        let parser = MockParser;
        let result = parser.parse("addi r0, r1, notanumber", 1);
        assert!(result.is_err());
    }

    #[test]
    fn test_should_parse_negative_immediate() {
        let parser = MockParser;
        let parsed = parser.parse("addi r0, r1, -10", 1).unwrap();
        assert_eq!(parsed.tokens.len(), 1);
        let instruction = &parsed.tokens[0];
        assert!(matches!(instruction.tokens[3], MockToken::Immediate(-10)));
    }

    #[test]
    fn test_should_parse_pc_register() {
        let parser = MockParser;
        let parsed = parser.parse("add pc, r0, r1", 1).unwrap();
        assert_eq!(parsed.tokens.len(), 1);
        let instruction = &parsed.tokens[0];
        assert!(matches!(instruction.tokens[1], MockToken::Register(PC)));
    }

    #[test]
    fn test_should_fail_add_with_no_arguments() {
        let parser = MockParser;
        let result = parser.parse("add", 1);
        assert!(result.is_err());
    }

    #[test]
    fn test_should_fail_addi_with_no_arguments() {
        let parser = MockParser;
        let result = parser.parse("addi", 1);
        assert!(result.is_err());
    }

    #[test]
    fn test_should_parse_with_extra_whitespace() {
        let parser = MockParser;
        let parsed = parser.parse("  add   r0,   r1,   r0  ", 1).unwrap();
        assert_eq!(parsed.tokens.len(), 1);
    }

    #[test]
    fn test_should_preserve_line_number() {
        let parser = MockParser;
        let parsed = parser.parse("add r0, r1, r0", 42).unwrap();
        assert_eq!(parsed.line, 42);
        assert_eq!(parsed.tokens[0].line, 42);
    }

    #[test]
    fn test_should_parse_max_positive_immediate() {
        let parser = MockParser;
        let parsed = parser.parse("addi r0, r1, 32767", 1).unwrap();
        assert!(matches!(
            parsed.tokens[0].tokens[3],
            MockToken::Immediate(32767)
        ));
    }

    #[test]
    fn test_should_parse_min_negative_immediate() {
        let parser = MockParser;
        let parsed = parser.parse("addi r0, r1, -32768", 1).unwrap();
        assert!(matches!(
            parsed.tokens[0].tokens[3],
            MockToken::Immediate(-32768)
        ));
    }

    #[test]
    fn test_should_fail_on_immediate_overflow() {
        let parser = MockParser;
        let result = parser.parse("addi r0, r1, 99999", 1);
        assert!(result.is_err());
    }
}
