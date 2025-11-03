// All OPCODES defined here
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
                                     //Return From Subroutine
pub const OPCODE_RTS: u8 = 0x60; // Return from Subroutine - Implied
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

// Illegal Instructions
pub const OPCODE_ALR_IMM: u8 = 0x4B; // AND + LSR - Immediate Addressing
pub const OPCODE_ANC_IMM: u8 = 0x0B; // AND + ASL - Immediate Addressing
pub const OPCODE_ANC2_IMM: u8 = 0x2B; //AND + ROL - Immediate Addressing
pub const OPCODE_ANE_IMM: u8 = 0x8B; // OR + AND - Immediate Addressing
pub const OPCODE_ARR_IMM: u8 = 0x6B; // AND + ROR - Immediate Addressing
pub const OPCODE_DCP_ZP: u8 = 0xC7; // DEC + CMP - Zero Page
pub const OPCODE_DCP_ZPX: u8 = 0xD7; // DEC + CMP - Zero Page X indexed
pub const OPCODE_DCP_ABS: u8 = 0xCF; // DEC + CMP - Absolute
pub const OPCODE_DCP_ABSX: u8 = 0xDF; // DEC + CMP - Absolute X indexed
pub const OPCODE_DCP_ABSY: u8 = 0xDB; // DEC + CMP - Absolute Y indexed
pub const OPCODE_DCP_INDX: u8 = 0xC3; // DEC + CMP - Indirect X
pub const OPCODE_DCP_INDY: u8 = 0xD3; // DEC + CMP - Indirect Y
pub const OPCODE_ISC_ZP: u8 = 0xE7; // INC + SBC - Zero Page
pub const OPCODE_ISC_ZPX: u8 = 0xF7; // INC + SBC  - Zero Page X indexed
pub const OPCODE_ISC_ABS: u8 = 0xEF; // INC + SBC  - Absolute
pub const OPCODE_ISC_ABSX: u8 = 0xFF; // INC + SBC  - Absolute X indexed
pub const OPCODE_ISC_ABSY: u8 = 0xFB; // INC + SBC - Absolute Y indexed
pub const OPCODE_ISC_INDX: u8 = 0xE3; // INC + SBC  - Indirect X
pub const OPCODE_ISC_INDY: u8 = 0xF3; // INC + SBC  - Indirect Y
pub const OPCODE_LAS_ABSY: u8 = 0xBB; // LDA + TSX - Absolute Y indexed
pub const OPCODE_LAX_ZP: u8 = 0xA7; // LDA + LDX - Zeropage
pub const OPCODE_LAX_ZPY: u8 = 0xB7; //LDA + LDX - Zeropage Y indexed
pub const OPCODE_LAX_ABS: u8 = 0xAF; //LDA +LDX - Absolute
pub const OPCODE_LAX_ABSY: u8 = 0xBF; // LDA+LDX - Absolute Y indexed
pub const OPCODE_LAX_INDX: u8 = 0xA3; // LDA + LDX - Indirect X
pub const OPCODE_LAX_INDY: u8 = 0xB3; // LDA + LDX - Indirect Y
pub const OPCODE_LXA_IMM: u8 = 0xAB; // Store + AND Acc and X
pub const OPCODE_RLA_ZP: u8 = 0x27; // ROL + AND - Zeropage
pub const OPCODE_RLA_ZPX: u8 = 0x37; //ROL+AND - Zeropage X
pub const OPCODE_RLA_ABS: u8 = 0x2F; // ROL + AND - Absolute
pub const OPCODE_RLA_ABSX: u8 = 0x3F; //ROL+AND - Absolue X
pub const OPCODE_RLA_ABSY: u8 = 0x3B; // ROL + AND - Absolute Y
pub const OPCODE_RLA_INDX: u8 = 0x23; // ROL+ AND - Indirect X
pub const OPCODE_RLA_INDY: u8 = 0x33; // ROL + AND - Indirect Y
pub const OPCODE_RRA_ZP: u8 = 0x67; // ROR + ADC - Zero page
pub const OPCODE_RRA_ZPX: u8 = 0x77; // ROR + ADC - Zero page X indexed
pub const OPCODE_RRA_ABS: u8 = 0x6F; // ROR + ADC - Absolute
pub const OPCODE_RRA_ABSX: u8 = 0x7F; // ROR + ADC - Absolute X
pub const OPCODE_RRA_ABSY: u8 = 0x7B; // ROR + ADC - Absolute Y
pub const OPCODE_RRA_INDX: u8 = 0x63; // ROR + ADC - Indirect X
pub const OPCODE_RRA_INDY: u8 = 0x73; // ROR + ADC - Indirect Y
pub const OPCODE_SAX_ZP: u8 = 0x87; // A & X - Zero page
pub const OPCODE_SAX_ZPY: u8 = 0x97; // A & X - Zero page Y
pub const OPCODE_SAX_ABS: u8 = 0x8F; // A & X - Absolute
pub const OPCODE_SAX_INDX: u8 = 0x83; // A & X - Indirect X
pub const OPCODE_SBX_IMM: u8 = 0xCB; // CMP + DEC - Immediate
pub const OPCODE_SHA_ABSY: u8 = 0x9F; // Store A & X & high+1 - Absolute Y
pub const OPCODE_SHA_INDY: u8 = 0x93; // Store A & X & high+1 - Indirect Y
pub const OPCODE_SHX_ABSY: u8 = 0x9E; // Store X & high+1 -  Absolute Y
pub const OPCODE_SHY_ABSX: u8 = 0x9C; // Store Y & high+1 - Absolute X
pub const OPCODE_SLO_ZP: u8 = 0x07; // ASL + ORA - Zeropage
pub const OPCODE_SLO_ZPX: u8 = 0x17; // ASL+ ORA - Zeropage X indexed
pub const OPCODE_SLO_ABS: u8 = 0x0F; // ASL+ ORA - Absolute
pub const OPCODE_SLO_ABSX: u8 = 0x1F; // ASL + ORA - Absolute X indexed
pub const OPCODE_SLO_ABSY: u8 = 0x1B; // ASL + ORA - Absolute Y indexed
pub const OPCODE_SLO_INDX: u8 = 0x03; // ASL + ORA - Indirect X
pub const OPCODE_SLO_INDY: u8 = 0x13; // ASL + ORA - Indirect Y
pub const OPCODE_SRE_ZP: u8 = 0x47; // LSR + EOR - Zeropage
pub const OPCODE_SRE_ZPX: u8 = 0x57; // LSR + EOR - Zeropage X
pub const OPCODE_SRE_ABS: u8 = 0x4F; // LSR + EOR - Absolute
pub const OPCODE_SRE_ABSX: u8 = 0x5F; //LSR + EOR - Absolute X
pub const OPCODE_SRE_ABSY: u8 = 0x5B; // LSR + EOR - Absolute Y
pub const OPCODE_SRE_INDX: u8 = 0x43; //LSR+ EOR - Indirect X
pub const OPCODE_SRE_INDY: u8 = 0x53; // LSR + EOR - Indirect Y
pub const OPCODE_TAS_ABSY: u8 = 0x9B; // A & X -> SP, A & X & high+1 -> addr - Absolute Y
pub const OPCODE_USBC_IMM: u8 = 0xEB; // SBC + NOP - Immediate
pub const OPCODE_NOP1: u8 = 0x1A; // NOP - Implied
pub const OPCODE_NOP2: u8 = 0x3A; // NOP - Implied
pub const OPCODE_NOP3: u8 = 0x5A; // NOP - Implied
pub const OPCODE_NOP4: u8 = 0x7A; // NOP - Implied
pub const OPCODE_NOP5: u8 = 0xDA; // NOP - Implied
pub const OPCODE_NOP6: u8 = 0xFA; // NOP - Implied
pub const OPCODE_NOP1_IMM: u8 = 0x80; // NOP - Immediate
pub const OPCODE_NOP2_IMM: u8 = 0x82; // NOP - Immediate
pub const OPCODE_NOP3_IMM: u8 = 0x89; // NOP - Immediate
pub const OPCODE_NOP4_IMM: u8 = 0xC2; // NOP - Immediate
pub const OPCODE_NOP5_IMM: u8 = 0xE2; // NOP - Immediate
pub const OPCODE_NOP1_ZP: u8 = 0x04; // NOP - Zeropage
pub const OPCODE_NOP2_ZP: u8 = 0x44; // NOP - Zeropage
pub const OPCODE_NOP3_ZP: u8 = 0x64; // NOP - Zeropage
pub const OPCODE_NOP1_ZPX: u8 = 0x14; // NOP - Zeropage X indexed
pub const OPCODE_NOP2_ZPX: u8 = 0x34; // NOP - Zeropage X indexed
pub const OPCODE_NOP3_ZPX: u8 = 0x54; // NOP - Zeropage X indexed
pub const OPCODE_NOP4_ZPX: u8 = 0x74; // NOP - Zeropage X indexed
pub const OPCODE_NOP5_ZPX: u8 = 0xD4; // NOP - Zeropage X indexed
pub const OPCODE_NOP6_ZPX: u8 = 0xF4; // NOP - Zeropage X indexed
pub const OPCODE_NOP1_ABS: u8 = 0x0C; // NOP - Absolute
pub const OPCODE_NOP1_ABSX: u8 = 0x1C; // NOP - Absolute X indexed
pub const OPCODE_NOP2_ABSX: u8 = 0x3C; // NOP - Absolute X indexed
pub const OPCODE_NOP3_ABSX: u8 = 0x5C; // NOP - Absolute X indexed
pub const OPCODE_NOP4_ABSX: u8 = 0x7C; // NOP - Absolute X indexed
pub const OPCODE_NOP5_ABSX: u8 = 0xDC; // NOP - Absolute X indexed
pub const OPCODE_NOP6_ABSX: u8 = 0xFC; // NOP - Absolute X indexed
pub const OPCODE_JAM1: u8 = 0x02; // JAM
pub const OPCODE_JAM2: u8 = 0x12; // JAM
pub const OPCODE_JAM3: u8 = 0x22; // JAM
pub const OPCODE_JAM4: u8 = 0x32; // JAM
pub const OPCODE_JAM5: u8 = 0x42; // JAM
pub const OPCODE_JAM6: u8 = 0x52; // JAM
pub const OPCODE_JAM7: u8 = 0x62; // JAM
pub const OPCODE_JAM8: u8 = 0x72; // JAM
pub const OPCODE_JAM9: u8 = 0x92; // JAM
pub const OPCODE_JAM10: u8 = 0xB2; // JAM
pub const OPCODE_JAM11: u8 = 0xD2; // JAM
pub const OPCODE_JAM12: u8 = 0xF2; // JAM
