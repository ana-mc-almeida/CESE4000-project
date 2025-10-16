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

//Set Carry Flag
pub const OPCODE_SEC: u8 = 0x38; // Implied
                                 //Set Decimal Flag
pub const OPCODE_SED: u8 = 0xF8; //Implied
                                 //Set Interrupt Flag
pub const OPCODE_SEI: u8 = 0x78; //Implied
                                 //Transfer Accumulator to X register
pub const OPCODE_TAX: u8 = 0xAA; //Implied
                                 //Transfer Accumulator to Y register
pub const OPCODE_TAY: u8 = 0xA8; //Implied
                                 //Transfer Stack Pointer to X register
pub const OPCODE_TSX: u8 = 0xBA; //Implied
                                 //Transfer  X register to accumulator
pub const OPCODE_TXA: u8 = 0x8A; //Implied
                                 //Transfer  X register to stack pointer
pub const OPCODE_TXS: u8 = 0x9A; //Implied
                                 //Transfer  Y register to Accumulator
pub const OPCODE_TYA: u8 = 0x98; //Implied
                                 //Store X at address
pub const OPCODE_STX_ZP: u8 = 0x86; //zeropage
pub const OPCODE_STX_ZPY: u8 = 0x96; //zeropage_yindexed
pub const OPCODE_STX_ABS: u8 = 0x8E; //absolute
                                     //Store Y at address
pub const OPCODE_STY_ZP: u8 = 0x84; //zeropage
pub const OPCODE_STY_ZPX: u8 = 0x94; //zeropage_xindexed
pub const OPCODE_STY_ABS: u8 = 0x8C; //absolute
                                     //Store Accumulator at address
pub const OPCODE_STA_ZP: u8 = 0x85; //zeropage
pub const OPCODE_STA_ZPX: u8 = 0x95; //zeropage_xindexed
pub const OPCODE_STA_ABS: u8 = 0x8D; //absolute
pub const OPCODE_STA_ABSX: u8 = 0x9D; //absolute X indexed
pub const OPCODE_STA_ABSY: u8 = 0x99; //absolute y indexed
pub const OPCODE_STA_INDX: u8 = 0x81; //indirect X
pub const OPCODE_STA_INDY: u8 = 0x91; //indirect Y
                                      //Subtract Accumulator with borrow
pub const OPCODE_SBC_IMM: u8 = 0xE9; //immediate
pub const OPCODE_SBC_ZP: u8 = 0xE5; //zeropage
pub const OPCODE_SBC_ZPX: u8 = 0xF5; //zeropage_xindexed
pub const OPCODE_SBC_ABS: u8 = 0xED; //absolute
pub const OPCODE_SBC_ABSX: u8 = 0xFD; //absolute X indexed
pub const OPCODE_SBC_ABSY: u8 = 0xF9; //absolute y indexed
pub const OPCODE_SBC_INDX: u8 = 0xE1; //indirect X
pub const OPCODE_SBC_INDY: u8 = 0xF1; //indirect Y

// ADC - Add with Carry
pub const OPCODE_ADC_IMMEDIATE: u8 = 0x69;
pub const OPCODE_ADC_ZEROPAGE: u8 = 0x65;
pub const OPCODE_ADC_ZEROPAGE_X: u8 = 0x75;
pub const OPCODE_ADC_ABSOLUTE: u8 = 0x6D;
pub const OPCODE_ADC_ABSOLUTE_X: u8 = 0x7D;
pub const OPCODE_ADC_ABSOLUTE_Y: u8 = 0x79;
pub const OPCODE_ADC_INDIRECT_X: u8 = 0x61;
pub const OPCODE_ADC_INDIRECT_Y: u8 = 0x71;

// AND - AND Memory with Accumulator
pub const OPCODE_AND_IMMEDIATE: u8 = 0x29;
pub const OPCODE_AND_ZEROPAGE: u8 = 0x25;
pub const OPCODE_AND_ZEROPAGE_X: u8 = 0x35;
pub const OPCODE_AND_ABSOLUTE: u8 = 0x2D;
pub const OPCODE_AND_ABSOLUTE_X: u8 = 0x3D;
pub const OPCODE_AND_ABSOLUTE_Y: u8 = 0x39;
pub const OPCODE_AND_INDIRECT_X: u8 = 0x21;
pub const OPCODE_AND_INDIRECT_Y: u8 = 0x31;

// ASL - Shift Left One Bit (Memory or Accumulator)
pub const OPCODE_ASL_ACCUMULATOR: u8 = 0x0A;
pub const OPCODE_ASL_ZEROPAGE: u8 = 0x06;
pub const OPCODE_ASL_ZEROPAGE_X: u8 = 0x16;
pub const OPCODE_ASL_ABSOLUTE: u8 = 0x0E;
pub const OPCODE_ASL_ABSOLUTE_X: u8 = 0x1E;

// BCC - Branch on Carry Clear
pub const OPCODE_BCC_RELATIVE: u8 = 0x90;

// BCS - Branch on Carry Set
pub const OPCODE_BCS_RELATIVE: u8 = 0xB0;

// BEQ - Branch on Result Zero
pub const OPCODE_BEQ_RELATIVE: u8 = 0xF0;

// BIT - Test Bits in Memory with Accumulator
pub const OPCODE_BIT_ZEROPAGE: u8 = 0x24;
pub const OPCODE_BIT_ABSOLUTE: u8 = 0x2C;

// BMI - Branch on Result Minus
pub const OPCODE_BMI_RELATIVE: u8 = 0x30;

// BNE - Branch on Result not Zero
pub const OPCODE_BNE_RELATIVE: u8 = 0xD0;

// BPL - Branch on Result Plus
pub const OPCODE_BPL_RELATIVE: u8 = 0x10;

// BRK - Force Break
pub const OPCODE_BRK_IMPLIED: u8 = 0x00;

// BVC - Branch on Overflow Clear
pub const OPCODE_BVC_RELATIVE: u8 = 0x50;

// BVS - Branch on Overflow Set
pub const OPCODE_BVS_RELATIVE: u8 = 0x70;

// CLC - Clear Carry Flag
pub const OPCODE_CLC_IMPLIED: u8 = 0x18;

// JSR
pub const OPCODE_JSR_ABSOLUTE: u8 = 0x20;

// LDA
pub const OPCODE_LDA_IMMEDIATE: u8 = 0xA9;
pub const OPCODE_LDA_ZEROPAGE: u8 = 0xA5;
pub const OPCODE_LDA_ZEROPAGE_X: u8 = 0xB5;
pub const OPCODE_LDA_ABSOLUTE: u8 = 0xAD;
pub const OPCODE_LDA_ABSOLUTE_X: u8 = 0xBD;
pub const OPCODE_LDA_ABSOLUTE_Y: u8 = 0xB9;
pub const OPCODE_LDA_INDIRECT_X: u8 = 0xA1;
pub const OPCODE_LDA_INDIRECT_Y: u8 = 0xB1;

// LDX
pub const OPCODE_LDX_IMMEDIATE: u8 = 0xA2;
pub const OPCODE_LDX_ZEROPAGE: u8 = 0xA6;
pub const OPCODE_LDX_ZEROPAGE_Y: u8 = 0xB6;
pub const OPCODE_LDX_ABSOLUTE: u8 = 0xAE;
pub const OPCODE_LDX_ABSOLUTE_Y: u8 = 0xBE;

// LDY
pub const OPCODE_LDY_IMMEDIATE: u8 = 0xA0;
pub const OPCODE_LDY_ZEROPAGE: u8 = 0xA4;
pub const OPCODE_LDY_ZEROPAGE_X: u8 = 0xB4;
pub const OPCODE_LDY_ABSOLUTE: u8 = 0xAC;
pub const OPCODE_LDY_ABSOLUTE_X: u8 = 0xBC;

// LSR
pub const OPCODE_LSR_ACCUMULATOR: u8 = 0x4A;
pub const OPCODE_LSR_ZEROPAGE: u8 = 0x46;
pub const OPCODE_LSR_ZEROPAGE_X: u8 = 0x56;
pub const OPCODE_LSR_ABSOLUTE: u8 = 0x4E;
pub const OPCODE_LSR_ABSOLUTE_X: u8 = 0x5E;

// NOP
pub const OPCODE_NOP: u8 = 0xEA;

// ORA
pub const OPCODE_ORA_IMMEDIATE: u8 = 0x09;
pub const OPCODE_ORA_ZEROPAGE: u8 = 0x05;
pub const OPCODE_ORA_ZEROPAGE_X: u8 = 0x15;
pub const OPCODE_ORA_ABSOLUTE: u8 = 0x0D;
pub const OPCODE_ORA_ABSOLUTE_X: u8 = 0x1D;
pub const OPCODE_ORA_ABSOLUTE_Y: u8 = 0x19;
pub const OPCODE_ORA_INDIRECT_X: u8 = 0x01;
pub const OPCODE_ORA_INDIRECT_Y: u8 = 0x11;

// STACK (PHA, PHP, PLA, PLP)
pub const OPCODE_PHA: u8 = 0x48;
pub const OPCODE_PHP: u8 = 0x08;
pub const OPCODE_PLA: u8 = 0x68;
pub const OPCODE_PLP: u8 = 0x28;

// ROL
pub const OPCODE_ROL_ACCUMULATOR: u8 = 0x2A;
pub const OPCODE_ROL_ZEROPAGE: u8 = 0x26;
pub const OPCODE_ROL_ZEROPAGE_X: u8 = 0x36;
pub const OPCODE_ROL_ABSOLUTE: u8 = 0x2E;
pub const OPCODE_ROL_ABSOLUTE_X: u8 = 0x3E;

// ROR
pub const OPCODE_ROR_ACCUMULATOR: u8 = 0x6A;
pub const OPCODE_ROR_ZEROPAGE: u8 = 0x66;
pub const OPCODE_ROR_ZEROPAGE_X: u8 = 0x76;
pub const OPCODE_ROR_ABSOLUTE: u8 = 0x6E;
pub const OPCODE_ROR_ABSOLUTE_X: u8 = 0x7E;

// RTI
pub const OPCODE_RTI: u8 = 0x40;

pub const OPCODE_CLD: u8 = 0xD8; // Clear Decimal Flag - Implied
pub const OPCODE_CLI: u8 = 0x58; // Clear Interrupt Disable Flag - Implied
pub const OPCODE_CLV: u8 = 0xB8; // Clear Overflow Flag - Implied

pub const OPCODE_CMP_IMM: u8 = 0xC9; // Compare Accumulator - Immediate
pub const OPCODE_CMP_ZP: u8 = 0xC5; // Compare Accumulator - ZeroPage
pub const OPCODE_CMP_ZPX: u8 = 0xD5; // Compare Accumulator - ZeroPage X
pub const OPCODE_CMP_ABS: u8 = 0xCD; // Compare Accumulator - Absolute
pub const OPCODE_CMP_ABSX: u8 = 0xDD; // Compare Accumulator - Absolute X
pub const OPCODE_CMP_ABSY: u8 = 0xD9; // Compare Accumulator - Absolute Y
pub const OPCODE_CMP_INDX: u8 = 0xC1; // Compare Accumulator - Indirect X
pub const OPCODE_CMP_INDY: u8 = 0xD1; // Compare Accumulator - Indirect Y

pub const OPCODE_CPX_IMM: u8 = 0xE0; // Compare X register - Immediate
pub const OPCODE_CPX_ZP: u8 = 0xE4; // Compare X register - Zeropage
pub const OPCODE_CPX_ABS: u8 = 0xEC; // Compare X register - Absolute

pub const OPCODE_CPY_IMM: u8 = 0xC0; // Compare Y register - Immediate
pub const OPCODE_CPY_ZP: u8 = 0xC4; // Compare Y register - Zeropage
pub const OPCODE_CPY_ABS: u8 = 0xCC; // Compare Y register - Absolute

pub const OPCODE_DEC_ZP: u8 = 0xC6; // Decrement Memory - Zeropage
pub const OPCODE_DEC_ZPX: u8 = 0xD6; // Decrement Memory - Zeropage X
pub const OPCODE_DEC_ABS: u8 = 0xCE; // Decrement Memory - Absolute
pub const OPCODE_DEC_ABSX: u8 = 0xDE; // Decrement Memory - Absolute X

pub const OPCODE_DEX: u8 = 0xCA; // Decrement X register - Implied
pub const OPCODE_DEY: u8 = 0x88; // Decrement Y register - Implied
