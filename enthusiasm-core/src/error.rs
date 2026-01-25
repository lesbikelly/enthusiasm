//! Error and result types for the Enthusiasm library.

pub type EnthusiasmResult<T> = Result<T, EnthusiasmError>;

/// The main error type for the Enthusiasm library.
#[derive(Debug, thiserror::Error)]
pub enum EnthusiasmError {
    #[error("Address overflow occurred")]
    AddressOverflow,
    #[error(transparent)]
    Assembly(#[from] AssemblyError),
    #[error(transparent)]
    Cpu(#[from] CpuError),
    #[error(transparent)]
    Memory(#[from] MemoryError),
    #[error(transparent)]
    Parse(#[from] ParseError),
    #[error(transparent)]
    Register(#[from] RegisterError),
}

/// Errors related to the assembly process.
#[derive(Debug, thiserror::Error)]
pub enum AssemblyError {
    #[error("Immediate value out of range at {line}:{column}: `{value}`")]
    ImmediateOutOfRange {
        line: usize,
        column: usize,
        value: i64,
    },
    #[error("Invalid operand at {line}:{column}: `{operand}`")]
    InvalidOperand {
        operand: String,
        line: usize,
        column: usize,
    },
    #[error("Symbol redefined at {line}:{column}: `{name}`")]
    SymbolRedefinition {
        name: String,
        line: usize,
        column: usize,
    },
    #[error("Undefined label at {line}:{column}: `{name}`")]
    UndefinedLabel {
        name: String,
        line: usize,
        column: usize,
    },
}

/// Errors related to the line parser.
#[derive(Debug, thiserror::Error)]
pub enum ParseError {
    #[error("Unexpected end of input at {line}:{column}:")]
    Eof { line: usize, column: usize },
    #[error("Invalid literal at {line}:{column}:: `{literal}`")]
    InvalidLiteral {
        literal: String,
        line: usize,
        column: usize,
    },
    #[error("Unexpected token at {line}:{column}: `{token}`")]
    UnexpectedToken {
        token: String,
        line: usize,
        column: usize,
    },
    #[error("Unknown register at {line}:{column}: `{name}`")]
    UnknownRegister {
        name: String,
        line: usize,
        column: usize,
    },
}

#[derive(Debug, thiserror::Error)]
pub enum CpuError {
    #[error("CPU is in an invalid state")]
    InvalidState,
    #[error("Execution halted")]
    Halted,
}

/// Errors related to memory operations.
#[derive(Debug, thiserror::Error)]
pub enum MemoryError {
    #[error("Memory region is read-only at address {address:#x}")]
    ReadOnly { address: u64 },
    #[error("Memory access fault at address {address:#x}")]
    Fault { address: u64 },
    #[error("Memory access out of bounds: address {address:#x} with size {size} bytes")]
    OutOfBounds { address: u64, size: u64 },
    #[error("Unaligned memory access at address {address:#x} with alignment {alignment} bytes")]
    UnalignedAccess { address: u64, alignment: u64 },
    #[error("Unsupported memory access size: {size} bytes")]
    UnsupportedAccess { size: u64 },
}

/// Errors related to register operations.
#[derive(Debug, thiserror::Error)]
pub enum RegisterError {
    #[error("Register is read-only: {name}")]
    ReadOnly { name: &'static str },
    #[error("Invalid register")]
    InvalidRegister,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_address_overflow_error_display() {
        let err = EnthusiasmError::AddressOverflow;
        assert_eq!(format!("{err}"), "Address overflow occurred");
    }

    #[test]
    fn test_assembly_error_immediate_out_of_range() {
        let err = AssemblyError::ImmediateOutOfRange {
            line: 10,
            column: 5,
            value: 99999,
        };
        assert!(format!("{err}").contains("Immediate value out of range"));
        assert!(format!("{err}").contains("10:5"));
        assert!(format!("{err}").contains("99999"));
    }

    #[test]
    fn test_assembly_error_invalid_operand() {
        let err = AssemblyError::InvalidOperand {
            operand: "bad".to_string(),
            line: 1,
            column: 2,
        };
        assert!(format!("{err}").contains("Invalid operand"));
        assert!(format!("{err}").contains("bad"));
    }

    #[test]
    fn test_assembly_error_symbol_redefinition() {
        let err = AssemblyError::SymbolRedefinition {
            name: "label".to_string(),
            line: 3,
            column: 0,
        };
        assert!(format!("{err}").contains("Symbol redefined"));
        assert!(format!("{err}").contains("label"));
    }

    #[test]
    fn test_assembly_error_undefined_label() {
        let err = AssemblyError::UndefinedLabel {
            name: "missing".to_string(),
            line: 5,
            column: 10,
        };
        assert!(format!("{err}").contains("Undefined label"));
        assert!(format!("{err}").contains("missing"));
    }

    #[test]
    fn test_parse_error_eof() {
        let err = ParseError::Eof {
            line: 1,
            column: 10,
        };
        assert!(format!("{err}").contains("Unexpected end of input"));
    }

    #[test]
    fn test_parse_error_invalid_literal() {
        let err = ParseError::InvalidLiteral {
            literal: "abc".to_string(),
            line: 2,
            column: 5,
        };
        assert!(format!("{err}").contains("Invalid literal"));
        assert!(format!("{err}").contains("abc"));
    }

    #[test]
    fn test_parse_error_unexpected_token() {
        let err = ParseError::UnexpectedToken {
            token: "???".to_string(),
            line: 1,
            column: 0,
        };
        assert!(format!("{err}").contains("Unexpected token"));
    }

    #[test]
    fn test_parse_error_unknown_register() {
        let err = ParseError::UnknownRegister {
            name: "r99".to_string(),
            line: 1,
            column: 5,
        };
        assert!(format!("{err}").contains("Unknown register"));
        assert!(format!("{err}").contains("r99"));
    }

    #[test]
    fn test_cpu_error_invalid_state() {
        let err = CpuError::InvalidState;
        assert_eq!(format!("{err}"), "CPU is in an invalid state");
    }

    #[test]
    fn test_cpu_error_halted() {
        let err = CpuError::Halted;
        assert_eq!(format!("{err}"), "Execution halted");
    }

    #[test]
    fn test_memory_error_read_only() {
        let err = MemoryError::ReadOnly { address: 0x1000 };
        assert!(format!("{err}").contains("read-only"));
        assert!(format!("{err}").contains("0x1000"));
    }

    #[test]
    fn test_memory_error_fault() {
        let err = MemoryError::Fault { address: 0xDEAD };
        assert!(format!("{err}").contains("fault"));
        assert!(format!("{err}").contains("0xdead"));
    }

    #[test]
    fn test_memory_error_out_of_bounds() {
        let err = MemoryError::OutOfBounds {
            address: 0x2000,
            size: 1024,
        };
        assert!(format!("{err}").contains("out of bounds"));
    }

    #[test]
    fn test_memory_error_unaligned_access() {
        let err = MemoryError::UnalignedAccess {
            address: 0x1001,
            alignment: 4,
        };
        assert!(format!("{err}").contains("Unaligned"));
    }

    #[test]
    fn test_memory_error_unsupported_access() {
        let err = MemoryError::UnsupportedAccess { size: 16 };
        assert!(format!("{err}").contains("Unsupported"));
        assert!(format!("{err}").contains("16"));
    }

    #[test]
    fn test_register_error_read_only() {
        let err = RegisterError::ReadOnly { name: "ZERO" };
        assert!(format!("{err}").contains("read-only"));
        assert!(format!("{err}").contains("ZERO"));
    }

    #[test]
    fn test_register_error_invalid() {
        let err = RegisterError::InvalidRegister;
        assert_eq!(format!("{err}"), "Invalid register");
    }

    #[test]
    fn test_error_conversions_from_assembly() {
        let assembly_err = AssemblyError::InvalidOperand {
            operand: "x".to_string(),
            line: 1,
            column: 0,
        };
        let err: EnthusiasmError = assembly_err.into();
        assert!(matches!(err, EnthusiasmError::Assembly(_)));
    }

    #[test]
    fn test_error_conversions_from_cpu() {
        let cpu_err = CpuError::Halted;
        let err: EnthusiasmError = cpu_err.into();
        assert!(matches!(err, EnthusiasmError::Cpu(_)));
    }

    #[test]
    fn test_error_conversions_from_memory() {
        let mem_err = MemoryError::Fault { address: 0 };
        let err: EnthusiasmError = mem_err.into();
        assert!(matches!(err, EnthusiasmError::Memory(_)));
    }

    #[test]
    fn test_error_conversions_from_parse() {
        let parse_err = ParseError::Eof { line: 0, column: 0 };
        let err: EnthusiasmError = parse_err.into();
        assert!(matches!(err, EnthusiasmError::Parse(_)));
    }

    #[test]
    fn test_error_conversions_from_register() {
        let reg_err = RegisterError::InvalidRegister;
        let err: EnthusiasmError = reg_err.into();
        assert!(matches!(err, EnthusiasmError::Register(_)));
    }
}
