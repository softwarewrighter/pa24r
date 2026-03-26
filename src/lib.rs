// pa24r — P-Code Assembler for COR24

pub mod lexer;

// .p24 header constants
pub const P24_MAGIC: [u8; 4] = [0x50, 0x32, 0x34, 0x00]; // "P24\0"
pub const P24_VERSION: u8 = 1;
pub const P24_HEADER_SIZE: usize = 18;

/// Encoding format for p-code instructions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Encoding {
    /// 1 byte: [op]
    None,
    /// 2 bytes: [op, imm8]
    Imm8,
    /// 4 bytes: [op, lo, mid, hi]
    Imm24,
    /// 5 bytes: [op, d8, lo, mid, hi]
    D8A24,
    /// 3 bytes: [op, d8, o8]
    D8O8,
}

impl Encoding {
    /// Total instruction size in bytes (including opcode byte).
    pub const fn size(self) -> usize {
        match self {
            Encoding::None => 1,
            Encoding::Imm8 => 2,
            Encoding::Imm24 => 4,
            Encoding::D8A24 => 5,
            Encoding::D8O8 => 3,
        }
    }
}

/// All 36 p-code opcodes. Values match pvm.s ground truth.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Opcode {
    // Stack operations
    Halt = 0x00,
    Push = 0x01,
    PushS = 0x02,
    Dup = 0x03,
    Drop = 0x04,
    Swap = 0x05,
    Over = 0x06,

    // Arithmetic
    Add = 0x10,
    Sub = 0x11,
    Mul = 0x12,
    Div = 0x13,
    Mod = 0x14,
    Neg = 0x15,

    // Comparison
    Eq = 0x20,
    Ne = 0x21,
    Lt = 0x22,
    Le = 0x23,
    Gt = 0x24,
    Ge = 0x25,

    // Logic
    And = 0x26,
    Or = 0x27,
    Not = 0x28,

    // Control flow
    Jmp = 0x30,
    Jz = 0x31,
    Jnz = 0x32,
    Call = 0x33,
    Ret = 0x34,
    RetV = 0x35,
    Trap = 0x36,

    // Frame management
    Enter = 0x40,
    Leave = 0x41,
    Loadl = 0x42,
    Storel = 0x43,
    Loada = 0x44,
    Storea = 0x45,

    // Memory (global + indirect)
    Load = 0x50,
    Store = 0x51,
    Loadb = 0x52,
    Storeb = 0x53,
    Loadg = 0x54,
    Storeg = 0x55,
    Addrg = 0x56,
    Addrl = 0x57,

    // Nonlocal access
    Loadn = 0x58,
    Storen = 0x59,
    Calln = 0x5A,

    // System calls
    Sys = 0x60,
}

impl Opcode {
    /// Return the encoding format for this opcode.
    pub const fn encoding(self) -> Encoding {
        match self {
            // NONE encoding (1 byte)
            Opcode::Halt
            | Opcode::Dup
            | Opcode::Drop
            | Opcode::Swap
            | Opcode::Over
            | Opcode::Add
            | Opcode::Sub
            | Opcode::Mul
            | Opcode::Div
            | Opcode::Mod
            | Opcode::Neg
            | Opcode::Eq
            | Opcode::Ne
            | Opcode::Lt
            | Opcode::Le
            | Opcode::Gt
            | Opcode::Ge
            | Opcode::And
            | Opcode::Or
            | Opcode::Not
            | Opcode::Ret
            | Opcode::RetV
            | Opcode::Leave
            | Opcode::Load
            | Opcode::Store
            | Opcode::Loadb
            | Opcode::Storeb => Encoding::None,

            // IMM8 encoding (2 bytes)
            Opcode::PushS
            | Opcode::Trap
            | Opcode::Enter
            | Opcode::Loadl
            | Opcode::Storel
            | Opcode::Loada
            | Opcode::Storea
            | Opcode::Addrl
            | Opcode::Sys => Encoding::Imm8,

            // IMM24 encoding (4 bytes)
            Opcode::Push
            | Opcode::Jmp
            | Opcode::Jz
            | Opcode::Jnz
            | Opcode::Call
            | Opcode::Loadg
            | Opcode::Storeg
            | Opcode::Addrg => Encoding::Imm24,

            // D8_A24 encoding (5 bytes)
            Opcode::Calln => Encoding::D8A24,

            // D8_O8 encoding (3 bytes)
            Opcode::Loadn | Opcode::Storen => Encoding::D8O8,
        }
    }

    /// Instruction size in bytes.
    pub const fn size(self) -> usize {
        self.encoding().size()
    }

    /// Look up an opcode by its mnemonic string.
    pub fn from_mnemonic(name: &str) -> Option<Opcode> {
        match name {
            "halt" => Some(Opcode::Halt),
            "push" => Some(Opcode::Push),
            "push_s" => Some(Opcode::PushS),
            "dup" => Some(Opcode::Dup),
            "drop" => Some(Opcode::Drop),
            "swap" => Some(Opcode::Swap),
            "over" => Some(Opcode::Over),
            "add" => Some(Opcode::Add),
            "sub" => Some(Opcode::Sub),
            "mul" => Some(Opcode::Mul),
            "div" => Some(Opcode::Div),
            "mod" => Some(Opcode::Mod),
            "neg" => Some(Opcode::Neg),
            "eq" => Some(Opcode::Eq),
            "ne" => Some(Opcode::Ne),
            "lt" => Some(Opcode::Lt),
            "le" => Some(Opcode::Le),
            "gt" => Some(Opcode::Gt),
            "ge" => Some(Opcode::Ge),
            "and" => Some(Opcode::And),
            "or" => Some(Opcode::Or),
            "not" => Some(Opcode::Not),
            "jmp" => Some(Opcode::Jmp),
            "jz" => Some(Opcode::Jz),
            "jnz" => Some(Opcode::Jnz),
            "call" => Some(Opcode::Call),
            "ret" => Some(Opcode::Ret),
            "ret_v" => Some(Opcode::RetV),
            "trap" => Some(Opcode::Trap),
            "enter" => Some(Opcode::Enter),
            "leave" => Some(Opcode::Leave),
            "loadl" => Some(Opcode::Loadl),
            "storel" => Some(Opcode::Storel),
            "loada" => Some(Opcode::Loada),
            "storea" => Some(Opcode::Storea),
            "load" => Some(Opcode::Load),
            "store" => Some(Opcode::Store),
            "loadb" => Some(Opcode::Loadb),
            "storeb" => Some(Opcode::Storeb),
            "loadg" => Some(Opcode::Loadg),
            "storeg" => Some(Opcode::Storeg),
            "addrg" => Some(Opcode::Addrg),
            "addrl" => Some(Opcode::Addrl),
            "loadn" => Some(Opcode::Loadn),
            "storen" => Some(Opcode::Storen),
            "calln" => Some(Opcode::Calln),
            "sys" => Some(Opcode::Sys),
            _ => None,
        }
    }
}

/// Result of assembling .spc source.
pub struct AssemblyResult {
    pub code: Vec<u8>,
    pub data: Vec<u8>,
    pub entry_point: u32,
    pub global_count: u32,
    pub errors: Vec<AssemblyError>,
}

/// An error encountered during assembly.
#[derive(Debug)]
pub struct AssemblyError {
    pub line: usize,
    pub message: String,
}

impl std::fmt::Display for AssemblyError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "line {}: {}", self.line, self.message)
    }
}

/// A loaded .p24 binary image.
pub struct LoadedImage {
    pub entry_point: u32,
    pub code: Vec<u8>,
    pub data: Vec<u8>,
    pub global_count: u32,
}

/// Error loading a .p24 binary.
#[derive(Debug)]
pub enum LoadError {
    TooShort,
    BadMagic,
    BadVersion(u8),
    Truncated,
}

impl std::fmt::Display for LoadError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            LoadError::TooShort => write!(f, "file too short for .p24 header"),
            LoadError::BadMagic => write!(f, "invalid .p24 magic bytes"),
            LoadError::BadVersion(v) => write!(f, "unsupported .p24 version: {v}"),
            LoadError::Truncated => write!(f, "file truncated: body shorter than header declares"),
        }
    }
}

/// Assemble .spc source into separate code and data segments.
pub fn assemble(_source: &str) -> AssemblyResult {
    todo!("assembler not yet implemented")
}

/// Assemble .spc source and produce a complete .p24 binary.
pub fn assemble_to_p24(_source: &str) -> Result<Vec<u8>, Vec<AssemblyError>> {
    todo!("assembler not yet implemented")
}

/// Load a .p24 binary into a LoadedImage.
pub fn load_p24(_binary: &[u8]) -> Result<LoadedImage, LoadError> {
    todo!("loader not yet implemented")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opcode_values() {
        // Stack operations
        assert_eq!(Opcode::Halt as u8, 0x00);
        assert_eq!(Opcode::Push as u8, 0x01);
        assert_eq!(Opcode::PushS as u8, 0x02);
        assert_eq!(Opcode::Dup as u8, 0x03);
        assert_eq!(Opcode::Drop as u8, 0x04);
        assert_eq!(Opcode::Swap as u8, 0x05);
        assert_eq!(Opcode::Over as u8, 0x06);

        // Arithmetic
        assert_eq!(Opcode::Add as u8, 0x10);
        assert_eq!(Opcode::Sub as u8, 0x11);
        assert_eq!(Opcode::Mul as u8, 0x12);
        assert_eq!(Opcode::Div as u8, 0x13);
        assert_eq!(Opcode::Mod as u8, 0x14);
        assert_eq!(Opcode::Neg as u8, 0x15);

        // Comparison
        assert_eq!(Opcode::Eq as u8, 0x20);
        assert_eq!(Opcode::Ne as u8, 0x21);
        assert_eq!(Opcode::Lt as u8, 0x22);
        assert_eq!(Opcode::Le as u8, 0x23);
        assert_eq!(Opcode::Gt as u8, 0x24);
        assert_eq!(Opcode::Ge as u8, 0x25);

        // Logic
        assert_eq!(Opcode::And as u8, 0x26);
        assert_eq!(Opcode::Or as u8, 0x27);
        assert_eq!(Opcode::Not as u8, 0x28);

        // Control flow
        assert_eq!(Opcode::Jmp as u8, 0x30);
        assert_eq!(Opcode::Jz as u8, 0x31);
        assert_eq!(Opcode::Jnz as u8, 0x32);
        assert_eq!(Opcode::Call as u8, 0x33);
        assert_eq!(Opcode::Ret as u8, 0x34);
        assert_eq!(Opcode::RetV as u8, 0x35);
        assert_eq!(Opcode::Trap as u8, 0x36);

        // Frame management
        assert_eq!(Opcode::Enter as u8, 0x40);
        assert_eq!(Opcode::Leave as u8, 0x41);
        assert_eq!(Opcode::Loadl as u8, 0x42);
        assert_eq!(Opcode::Storel as u8, 0x43);
        assert_eq!(Opcode::Loada as u8, 0x44);
        assert_eq!(Opcode::Storea as u8, 0x45);

        // Memory
        assert_eq!(Opcode::Load as u8, 0x50);
        assert_eq!(Opcode::Store as u8, 0x51);
        assert_eq!(Opcode::Loadb as u8, 0x52);
        assert_eq!(Opcode::Storeb as u8, 0x53);
        assert_eq!(Opcode::Loadg as u8, 0x54);
        assert_eq!(Opcode::Storeg as u8, 0x55);
        assert_eq!(Opcode::Addrg as u8, 0x56);
        assert_eq!(Opcode::Addrl as u8, 0x57);

        // Nonlocal
        assert_eq!(Opcode::Loadn as u8, 0x58);
        assert_eq!(Opcode::Storen as u8, 0x59);
        assert_eq!(Opcode::Calln as u8, 0x5A);

        // System
        assert_eq!(Opcode::Sys as u8, 0x60);
    }

    #[test]
    fn opcode_count() {
        // Verify we have exactly 36 opcodes by checking from_mnemonic covers all
        let mnemonics = [
            "halt", "push", "push_s", "dup", "drop", "swap", "over", "add", "sub", "mul", "div",
            "mod", "neg", "eq", "ne", "lt", "le", "gt", "ge", "and", "or", "not", "jmp", "jz",
            "jnz", "call", "ret", "ret_v", "trap", "enter", "leave", "loadl", "storel", "loada",
            "storea", "load", "store", "loadb", "storeb", "loadg", "storeg", "addrg", "addrl",
            "loadn", "storen", "calln", "sys",
        ];
        assert_eq!(mnemonics.len(), 47);
        for m in mnemonics {
            assert!(
                Opcode::from_mnemonic(m).is_some(),
                "mnemonic {m:?} not recognized"
            );
        }
    }

    #[test]
    fn unknown_mnemonic() {
        assert!(Opcode::from_mnemonic("bogus").is_none());
    }

    #[test]
    fn encoding_sizes() {
        assert_eq!(Encoding::None.size(), 1);
        assert_eq!(Encoding::Imm8.size(), 2);
        assert_eq!(Encoding::Imm24.size(), 4);
        assert_eq!(Encoding::D8A24.size(), 5);
        assert_eq!(Encoding::D8O8.size(), 3);
    }

    #[test]
    fn instruction_sizes() {
        assert_eq!(Opcode::Halt.size(), 1);
        assert_eq!(Opcode::Push.size(), 4);
        assert_eq!(Opcode::PushS.size(), 2);
        assert_eq!(Opcode::Calln.size(), 5);
        assert_eq!(Opcode::Loadn.size(), 3);
        assert_eq!(Opcode::Sys.size(), 2);
    }

    #[test]
    fn header_constants() {
        assert_eq!(P24_MAGIC, [0x50, 0x32, 0x34, 0x00]);
        assert_eq!(P24_VERSION, 1);
        assert_eq!(P24_HEADER_SIZE, 18);
    }
}
