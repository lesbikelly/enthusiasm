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
