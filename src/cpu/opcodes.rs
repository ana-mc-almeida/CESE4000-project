// EOR - Exclusive-OR Memory with Accumulator
pub const OPCODE_EOR_IMM: u8 = 0x49; // Immediate
pub const OPCODE_EOR_ZP: u8 = 0x45; // Zero Page
pub const OPCODE_EOR_ZPX: u8 = 0x55; // Zero Page, X
pub const OPCODE_EOR_ABS: u8 = 0x4D; // Absolute
pub const OPCODE_EOR_ABSX: u8 = 0x5D; // Absolute, X
pub const OPCODE_EOR_ABSY: u8 = 0x59; // Absolute, Y
pub const OPCODE_EOR_INDX: u8 = 0x41; // (Indirect, X)
pub const OPCODE_EOR_INDY: u8 = 0x51; // (Indirect), Y

// INC - Increment Memory by One
pub const OPCODE_INC_ZP: u8 = 0xE6; // Zero Page
pub const OPCODE_INC_ZPX: u8 = 0xF6; // Zero Page, X
pub const OPCODE_INC_ABS: u8 = 0xEE; // Absolute
pub const OPCODE_INC_ABSX: u8 = 0xFE; // Absolute, X

// INX - Increment X Register by One
pub const OPCODE_INX: u8 = 0xE8; // Implied

// INY - Increment Y Register by One
pub const OPCODE_INY: u8 = 0xC8; // Implied
                                 // JMP - Jump to New Location
pub const OPCODE_JMP_ABS: u8 = 0x4C; // Absolute
pub const OPCODE_JMP_IND: u8 = 0x6C; // Indirect

// JSR - Jump to New Location Saving Return addressess
pub const OPCODE_JSR: u8 = 0x20; // Absolute

// LDA - Load Accumulator with Memory
pub const OPCODE_LDA_IMM: u8 = 0xA9; // Immediate
pub const OPCODE_LDA_ZP: u8 = 0xA5; // Zero Page
pub const OPCODE_LDA_ZPX: u8 = 0xB5; // Zero Page, X
pub const OPCODE_LDA_ABS: u8 = 0xAD; // Absolute
pub const OPCODE_LDA_ABSX: u8 = 0xBD; // Absolute, X
pub const OPCODE_LDA_ABSY: u8 = 0xB9; // Absolute, Y
pub const OPCODE_LDA_INDX: u8 = 0xA1; // (Indirect, X)
pub const OPCODE_LDA_INDY: u8 = 0xB1; // (Indirect), Y

// LDX - Load X Register
pub const OPCODE_LDX_IMM: u8 = 0xA2; // Immediate
pub const OPCODE_LDX_ZP: u8 = 0xA6; // Zero Page
pub const OPCODE_LDX_ZPY: u8 = 0xB6; // Zero Page, Y
pub const OPCODE_LDX_ABS: u8 = 0xAE; // Absolute
pub const OPCODE_LDX_ABSY: u8 = 0xBE; // Absolute, Y

// LDY - Load Y Register
pub const OPCODE_LDY_IMM: u8 = 0xA0; // Immediate
pub const OPCODE_LDY_ZP: u8 = 0xA4; // Zero Page
pub const OPCODE_LDY_ZPX: u8 = 0xB4; // Zero Page, X
pub const OPCODE_LDY_ABS: u8 = 0xAC; // Absolute
pub const OPCODE_LDY_ABSX: u8 = 0xBC; // Absolute, X

// LSR - Shift One Bit Right (Memory or Accumulator)
pub const OPCODE_LSR: u8 = 0x4A; // Accumulator
pub const OPCODE_LSR_ZP: u8 = 0x46; // Zero Page
pub const OPCODE_LSR_ZPX: u8 = 0x56; // Zero Page, X
pub const OPCODE_LSR_ABS: u8 = 0x4E; // Absolute
pub const OPCODE_LSR_ABSX: u8 = 0x5E; // Absolute, X

// NOP - No Operation
pub const OPCODE_NOP: u8 = 0xEA; // Implied

// ORA - OR Memory with Accumulator
pub const OPCODE_ORA_IMM: u8 = 0x09; // Immediate
pub const OPCODE_ORA_ZP: u8 = 0x05; // Zero Page
pub const OPCODE_ORA_ZPX: u8 = 0x15; // Zero Page, X
pub const OPCODE_ORA_ABS: u8 = 0x0D; // Absolute
pub const OPCODE_ORA_ABSX: u8 = 0x1D; // Absolute, X
pub const OPCODE_ORA_ABSY: u8 = 0x19; // Absolute, Y
pub const OPCODE_ORA_INDX: u8 = 0x01; // (Indirect, X)
pub const OPCODE_ORA_INDY: u8 = 0x11; // (Indirect), Y

// PHA - Push Accumulator on Stack
pub const OPCODE_PHA: u8 = 0x48; // Implied

// PHP - Push Processor Status on Stack
pub const OPCODE_PHP: u8 = 0x08; // Implied
