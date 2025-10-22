mod errors;
mod flags;
mod instructions;
mod memory;
mod opcodes;
mod tests;

use crate::cartridge::Cartridge;
use crate::cpu::errors::{MyGetCpuError, MyTickError};
use crate::cpu::flags::{FLAG_BREAK_COMMAND, FLAG_INTERRUPT_DISABLE, FLAG_UNUSED};
use crate::cpu::memory::Bus;
use crate::cpu::opcodes::*;
use crate::mapper::{self, *};
use std::ops::Deref;
use tudelft_nes_ppu::Mirroring;
use tudelft_nes_ppu::{Cpu, Ppu};
use tudelft_nes_test::TestableCpu;

pub const RESET_HIGH: u16 = 0xFFFD;
pub const RESET_LOW: u16 = 0xFFFC;

pub struct MyCpu {
    // Registers
    pc: u16, // program counter
    acc: u8, // accumulator
    x: u8,   // X register
    y: u8,   // Y register
    sr: u8,  // status register - flags
    sp: u8,  // stack pointer
    // Memory
    bus: struct {},
    //Cycle count
    cycles: u32,
    //mapper
    mapper: Box<dyn Mapper>,
}

impl Default for MyCpu {
    fn default() -> Self {
        Self {
            pc: Default::default(),
            acc: Default::default(),
            x: Default::default(),
            y: Default::default(),
            sr: Default::default(),
            sp: Default::default(),
            bus: Bus::new(),
            cycles: Default::default(),
            mapper: Box::new(NRom {
                prg_rom: vec![],
                chr_rom: Some(vec![]),
                screen_mirroring: Mirroring::Horizontal,
                chr_ram: None,
            }),
        }
    }
}

impl MyCpu {
    pub fn reset(&mut self, ppu: &mut Ppu) {
        self.pc = (self.bus.read(ppu, self, RESET_HIGH) as u16) << 8 | (self.bus.read(ppu, self, RESET_LOW) as u16);
        self.sp = 0xFD;
        self.cycles = 7;
        self.sr = 0x24;
        self.acc = 0x00;
        self.x = 0x00;
        self.y = 0x00;
    }

    fn interrupt_request(&mut self) {
        if !self.has_flag(FLAG_INTERRUPT_DISABLE) {
            // Write pc to stack
            self.write(0x0100 + self.sp as u16, (self.pc >> 8) as u8);
            self.sp = self.sp.wrapping_sub(1);
            self.write(0x0100 + self.sp as u16, self.pc as u8);
            self.sp = self.sp.wrapping_sub(1);

            // Push status register to stack
            self.set_flag(FLAG_BREAK_COMMAND, false);
            self.set_flag(FLAG_UNUSED, true);
            self.set_flag(FLAG_INTERRUPT_DISABLE, true);
            self.write(0x0100 + self.sp as u16, self.sr);
            self.sp = self.sp.wrapping_sub(1);

            // Set pc to IRQ vector
            let addr = 0xFFFE;
            let lo = self.memory.read(self, addr) as u16;
            let hi = self.memory.read(self, addr + 1) as u16;
            self.pc = (hi << 8) | lo;

            self.cycles += 7;
        }
    }

    fn return_from_interrupt(&mut self) {
        self.sp = self.sp.wrapping_add(1);
        self.sr = self.read(0x0100 + self.sp as u16);
        self.sr &= !(FLAG_BREAK_COMMAND | FLAG_UNUSED); // Clear B and U flags

        self.sp = self.sp.wrapping_add(1);
        self.pc = self.read(0x0100 + self.sp as u16) as u16;
        self.sp = self.sp.wrapping_add(1);
        self.pc |= (self.read(0x0100 + self.sp as u16) as u16) << 8;
    }

    fn execute(&mut self) -> Result<(), MyTickError> {
        let opcode = self.next_byte();

        match opcode {
            // EOR - Exclusive-OR Memory with Accumulator
            OPCODE_EOR_IMM => {
                self.eor_immediate();
            }
            OPCODE_EOR_ZP => {
                self.eor_zeropage();
            }
            OPCODE_EOR_ZPX => {
                self.eor_zeropage_x();
            }
            OPCODE_EOR_ABS => {
                self.eor_absolute();
            }
            OPCODE_EOR_ABSX => {
                self.eor_absolute_x();
            }
            OPCODE_EOR_ABSY => {
                self.eor_absolute_y();
            }
            OPCODE_EOR_INDX => {
                self.eor_indirect_x();
            }
            OPCODE_EOR_INDY => {
                self.eor_indirect_y();
            }
            // INC - Increment Memory by One
            OPCODE_INC_ZP => {
                self.inc_zeropage();
                self.cycles += 2;
            }
            OPCODE_INC_ZPX => {
                self.inc_zeropage_x();
                self.cycles += 2;
            }
            OPCODE_INC_ABS => {
                self.inc_absolute();
                self.cycles += 2;
            }
            OPCODE_INC_ABSX => {
                self.inc_absolute_x();
                self.cycles += 3;
            }
            // INX - Increment X Register by One
            OPCODE_INX => {
                self.inx();
            }
            // INY - Increment Y Register by One
            OPCODE_INY => {
                self.iny();
            }
            // JMP - Jump to New Location
            OPCODE_JMP_ABS => {
                self.jmp_absolute();
            }
            OPCODE_JMP_IND => {
                self.jmp_indirect();
            }
            OPCODE_RTS => self.rts(),
            OPCODE_SEC => self.sec(),
            OPCODE_SED => self.sed(),
            OPCODE_SEI => self.sei(),
            OPCODE_TAX => self.tax(),
            OPCODE_TAY => self.tay(),
            OPCODE_TSX => self.tsx(),
            OPCODE_TXA => self.txa(),
            OPCODE_TXS => self.txs(),
            OPCODE_TYA => self.tya(),
            OPCODE_STX_ZP => self.stx_zeropage(),
            OPCODE_STX_ZPY => self.stx_zeropage_yindexed(),
            OPCODE_STX_ABS => self.stx_absolute(),
            OPCODE_STY_ZP => self.sty_zeropage(),
            OPCODE_STY_ZPX => self.sty_zeropage_xindexed(),
            OPCODE_STY_ABS => self.sty_absolute(),
            OPCODE_STA_ZP => self.sta_zeropage(),
            OPCODE_STA_ZPX => self.sta_zeropage_xindexed(),
            OPCODE_STA_ABS => self.sta_absolute(),
            OPCODE_STA_ABSX => self.sta_absolute_xindexed(),
            OPCODE_STA_ABSY => self.sta_absolute_yindexed(),
            OPCODE_STA_INDX => self.sta_indirect_x(),
            OPCODE_STA_INDY => self.sta_indirect_y(),
            OPCODE_SBC_IMM | OPCODE_USBC_IMM => self.sbc_immediate(),
            OPCODE_SBC_ZP => self.sbc_zeropage(),
            OPCODE_SBC_ZPX => self.sbc_zeropage_xindexed(),
            OPCODE_SBC_ABS => self.sbc_absolute(),
            OPCODE_SBC_ABSX => self.sbc_absolute_xindexed(),
            OPCODE_SBC_ABSY => self.sbc_absolute_yindexed(),
            OPCODE_SBC_INDX => self.sbc_indirect_x(),
            OPCODE_SBC_INDY => self.sbc_indirect_y(),

            // ADC
            OPCODE_ADC_IMMEDIATE => {
                let value = self.get_immediate_value();
                self.adc(value);
            }
            OPCODE_ADC_ZEROPAGE => {
                let (value, _) = self.get_zeropage_value();
                self.adc(value);
            }
            OPCODE_ADC_ZEROPAGE_X => {
                let (value, _) = self.get_zeropage_x_value();
                self.adc(value);
            }
            OPCODE_ADC_ABSOLUTE => {
                let (value, _) = self.get_absolute_value();
                self.adc(value);
            }
            OPCODE_ADC_ABSOLUTE_X => {
                let (value, _) = self.get_absolute_x_value(true);
                self.adc(value);
            }
            OPCODE_ADC_ABSOLUTE_Y => {
                let (value, _) = self.get_absolute_y_value(true);
                self.adc(value);
            }
            OPCODE_ADC_INDIRECT_X => {
                let (value, _) = self.get_indirect_x_value();
                self.adc(value);
            }
            OPCODE_ADC_INDIRECT_Y => {
                let (value, _) = self.get_indirect_y_value(true);
                self.adc(value);
            }

            // AND
            OPCODE_AND_IMMEDIATE => {
                let value = self.get_immediate_value();
                self.and(value);
            }
            OPCODE_AND_ZEROPAGE => {
                let (value, _) = self.get_zeropage_value();
                self.and(value);
            }
            OPCODE_AND_ZEROPAGE_X => {
                let (value, _) = self.get_zeropage_x_value();
                self.and(value);
            }
            OPCODE_AND_ABSOLUTE => {
                let (value, _) = self.get_absolute_value();
                self.and(value);
            }
            OPCODE_AND_ABSOLUTE_X => {
                let (value, _) = self.get_absolute_x_value(true);
                self.and(value);
            }
            OPCODE_AND_ABSOLUTE_Y => {
                let (value, _) = self.get_absolute_y_value(true);
                self.and(value);
            }
            OPCODE_AND_INDIRECT_X => {
                let (value, _) = self.get_indirect_x_value();
                self.and(value);
            }
            OPCODE_AND_INDIRECT_Y => {
                let (value, _) = self.get_indirect_y_value(true);
                self.and(value);
            }

            // ASL
            OPCODE_ASL_ACCUMULATOR => self.asl_accumulator(),
            OPCODE_ASL_ZEROPAGE => {
                let (value, addr) = self.get_zeropage_value();
                self.asl_memory(value, addr, 2);
            }
            OPCODE_ASL_ZEROPAGE_X => {
                let (value, addr) = self.get_zeropage_x_value();
                self.asl_memory(value, addr, 2);
            }
            OPCODE_ASL_ABSOLUTE => {
                let (value, addr) = self.get_absolute_value();
                self.asl_memory(value, addr, 2);
            }
            OPCODE_ASL_ABSOLUTE_X => {
                let (value, addr) = self.get_absolute_x_value(false);
                self.asl_memory(value, addr, 3);
            }

            // BCC
            OPCODE_BCC_RELATIVE => self.bcc(),

            // BCS
            OPCODE_BCS_RELATIVE => self.bcs(),

            // BEQ
            OPCODE_BEQ_RELATIVE => self.beq(),

            // BIT
            OPCODE_BIT_ZEROPAGE => {
                let (value, _) = self.get_zeropage_value();
                self.bit(value);
            }
            OPCODE_BIT_ABSOLUTE => {
                let (value, _) = self.get_absolute_value();
                self.bit(value);
            }

            // BMI
            OPCODE_BMI_RELATIVE => self.bmi(),

            // BNE
            OPCODE_BNE_RELATIVE => self.bne(),

            // BPL
            OPCODE_BPL_RELATIVE => self.blp(),

            // BRK
            OPCODE_BRK_IMPLIED => self.brk(),

            // BVC
            OPCODE_BVC_RELATIVE => self.bvc(),

            // BVS
            OPCODE_BVS_RELATIVE => self.bvs(),

            // CLC
            OPCODE_CLC_IMPLIED => self.clc(),

            // JSR
            OPCODE_JSR_ABSOLUTE => self.jsr(),

            // LDA
            OPCODE_LDA_IMMEDIATE => {
                let value = self.get_immediate_value();
                self.lda(value);
            }
            OPCODE_LDA_ZEROPAGE => {
                let (value, _) = self.get_zeropage_value();
                self.lda(value);
            }
            OPCODE_LDA_ZEROPAGE_X => {
                let (value, _) = self.get_zeropage_x_value();
                self.lda(value);
            }
            OPCODE_LDA_ABSOLUTE => {
                let (value, _) = self.get_absolute_value();
                self.lda(value);
            }
            OPCODE_LDA_ABSOLUTE_X => {
                let (value, _) = self.get_absolute_x_value(true);
                self.lda(value);
            }
            OPCODE_LDA_ABSOLUTE_Y => {
                let (value, _) = self.get_absolute_y_value(true);
                self.lda(value);
            }
            OPCODE_LDA_INDIRECT_X => {
                let (value, _) = self.get_indirect_x_value();
                self.lda(value);
            }
            OPCODE_LDA_INDIRECT_Y => {
                let (value, _) = self.get_indirect_y_value(true);
                self.lda(value);
            }

            // LDX
            OPCODE_LDX_IMMEDIATE => {
                let value = self.get_immediate_value();
                self.ldx(value);
            }
            OPCODE_LDX_ZEROPAGE => {
                let (value, _) = self.get_zeropage_value();
                self.ldx(value);
            }
            OPCODE_LDX_ZEROPAGE_Y => {
                let (value, _) = self.get_zeropage_y_value();
                self.ldx(value);
            }
            OPCODE_LDX_ABSOLUTE => {
                let (value, _) = self.get_absolute_value();
                self.ldx(value);
            }
            OPCODE_LDX_ABSOLUTE_Y => {
                let (value, _) = self.get_absolute_y_value(true);
                self.ldx(value);
            }

            // LDY
            OPCODE_LDY_IMMEDIATE => {
                let value = self.get_immediate_value();
                self.ldy(value);
            }
            OPCODE_LDY_ZEROPAGE => {
                let (value, _) = self.get_zeropage_value();
                self.ldy(value);
            }
            OPCODE_LDY_ZEROPAGE_X => {
                let (value, _) = self.get_zeropage_x_value();
                self.ldy(value);
            }
            OPCODE_LDY_ABSOLUTE => {
                let (value, _) = self.get_absolute_value();
                self.ldy(value);
            }
            OPCODE_LDY_ABSOLUTE_X => {
                let (value, _) = self.get_absolute_x_value(true);
                self.ldy(value);
            }

            // LSR
            OPCODE_LSR_ACCUMULATOR => {
                self.acc = self.lsr(self.acc);
                self.cycles += 2;
            }
            OPCODE_LSR_ZEROPAGE => {
                let addr = self.get_zeropage_address(0);
                let value = self.memory_read(addr);
                let result = self.lsr(value);
                self.write(addr, result);
                self.cycles += 5;
            }
            OPCODE_LSR_ZEROPAGE_X => {
                let addr = self.get_zeropage_address(self.x);
                let value = self.memory_read(addr);
                let result = self.lsr(value);
                self.write(addr, result);
                self.cycles += 6;
            }
            OPCODE_LSR_ABSOLUTE => {
                let addr = self.get_absolute_address(0);
                let value = self.memory_read(addr);
                let result = self.lsr(value);
                self.write(addr, result);
                self.cycles += 6;
            }
            OPCODE_LSR_ABSOLUTE_X => {
                let addr = self.get_absolute_address(self.x);
                let value = self.memory_read(addr);
                let result = self.lsr(value);
                self.write(addr, result);
                self.cycles += 7;
            }

            // NOP
            OPCODE_NOP => {
                /* No operation */
                self.cycles += 2;
            }

            // ORA
            OPCODE_ORA_IMMEDIATE => {
                let value = self.get_immediate_value();
                self.ora(value);
            }
            OPCODE_ORA_ZEROPAGE => {
                let (value, _) = self.get_zeropage_value();
                self.ora(value);
            }
            OPCODE_ORA_ZEROPAGE_X => {
                let (value, _) = self.get_zeropage_x_value();
                self.ora(value);
            }
            OPCODE_ORA_ABSOLUTE => {
                let (value, _) = self.get_absolute_value();
                self.ora(value);
            }
            OPCODE_ORA_ABSOLUTE_X => {
                let (value, _) = self.get_absolute_x_value(true);
                self.ora(value);
            }
            OPCODE_ORA_ABSOLUTE_Y => {
                let (value, _) = self.get_absolute_y_value(true);
                self.ora(value);
            }
            OPCODE_ORA_INDIRECT_X => {
                let (value, _) = self.get_indirect_x_value();
                self.ora(value);
            }
            OPCODE_ORA_INDIRECT_Y => {
                let (value, _) = self.get_indirect_y_value(true);
                self.ora(value);
            }

            // STACK
            OPCODE_PHA => self.pha(),
            OPCODE_PHP => self.php(),
            OPCODE_PLA => self.pla(),
            OPCODE_PLP => self.plp(),

            // ROL
            OPCODE_ROL_ACCUMULATOR => {
                self.acc = self.rol(self.acc);
                self.cycles += 2;
            }
            OPCODE_ROL_ZEROPAGE => {
                let addr = self.get_zeropage_address(0);
                let value = self.memory_read(addr);
                let result = self.rol(value);
                self.cycles += 5;
                self.write(addr, result);
            }
            OPCODE_ROL_ZEROPAGE_X => {
                let addr = self.get_zeropage_address(self.x);
                let value = self.memory_read(addr);
                let result = self.rol(value);
                self.write(addr, result);
                self.cycles += 6;
            }
            OPCODE_ROL_ABSOLUTE => {
                let addr = self.get_absolute_address(0);
                let value = self.memory_read(addr);
                let result = self.rol(value);
                self.write(addr, result);
                self.cycles += 6;
            }
            OPCODE_ROL_ABSOLUTE_X => {
                let addr = self.get_absolute_address(self.x);
                let value = self.memory_read(addr);
                let result = self.rol(value);
                self.write(addr, result);
                self.cycles += 7;
            }

            // ROR
            OPCODE_ROR_ACCUMULATOR => {
                self.acc = self.ror(self.acc);
                self.cycles += 2;
            }
            OPCODE_ROR_ZEROPAGE => {
                let addr = self.get_zeropage_address(0);
                let value = self.memory_read(addr);
                let result = self.ror(value);
                self.cycles += 5;
                self.write(addr, result);
            }
            OPCODE_ROR_ZEROPAGE_X => {
                let addr = self.get_zeropage_address(self.x);
                let value = self.memory_read(addr);
                let result = self.ror(value);
                self.write(addr, result);
                self.cycles += 6;
            }
            OPCODE_ROR_ABSOLUTE => {
                let addr = self.get_absolute_address(0);
                let value = self.memory_read(addr);
                let result = self.ror(value);
                self.write(addr, result);
                self.cycles += 6;
            }
            OPCODE_ROR_ABSOLUTE_X => {
                let addr = self.get_absolute_address(self.x);
                let value = self.memory_read(addr);
                let result = self.ror(value);
                self.write(addr, result);
                self.cycles += 7;
            }

            // RTI
            OPCODE_RTI => self.rti(),

            OPCODE_CLD => self.cld(),
            OPCODE_CLI => self.cli(),
            OPCODE_CLV => self.clv(),

            OPCODE_CMP_IMM => {
                let value = self.get_immediate_value();
                self.cmp(value);
            }
            OPCODE_CMP_ZP => {
                let (value, _) = self.get_zeropage_value();
                self.cmp(value);
            }
            OPCODE_CMP_ZPX => {
                let (value, _) = self.get_zeropage_x_value();
                self.cmp(value);
            }
            OPCODE_CMP_ABS => {
                let (value, _) = self.get_absolute_value();
                self.cmp(value);
            }
            OPCODE_CMP_ABSX => {
                let (value, _) = self.get_absolute_x_value(true);
                self.cmp(value);
            }
            OPCODE_CMP_ABSY => {
                let (value, _) = self.get_absolute_y_value(true);
                self.cmp(value);
            }
            OPCODE_CMP_INDX => {
                let (value, _) = self.get_indirect_x_value();
                self.cmp(value);
            }
            OPCODE_CMP_INDY => {
                let (value, _) = self.get_indirect_y_value(true);
                self.cmp(value);
            }
            OPCODE_CPX_IMM => {
                let value = self.get_immediate_value();
                self.cpx(value);
            }
            OPCODE_CPX_ZP => {
                let (value, _) = self.get_zeropage_value();
                self.cpx(value);
            }
            OPCODE_CPX_ABS => {
                let (value, _) = self.get_absolute_value();
                self.cpx(value);
            }
            OPCODE_CPY_IMM => {
                let value = self.get_immediate_value();
                self.cpy(value);
            }
            OPCODE_CPY_ZP => {
                let (value, _) = self.get_zeropage_value();
                self.cpy(value);
            }
            OPCODE_CPY_ABS => {
                let (value, _) = self.get_absolute_value();
                self.cpy(value);
            }
            OPCODE_DEC_ZP => {
                let (value, addr) = self.get_zeropage_value();
                self.dec(value, addr);
                self.cycles += 2;
            }
            OPCODE_DEC_ZPX => {
                let (value, addr) = self.get_zeropage_x_value();
                self.dec(value, addr);
                self.cycles += 2;
            }
            OPCODE_DEC_ABS => {
                let (value, addr) = self.get_absolute_value();
                self.dec(value, addr);
                self.cycles += 2;
            }
            OPCODE_DEC_ABSX => {
                let (value, addr) = self.get_absolute_x_value(false);
                self.dec(value, addr);
                self.cycles += 3;
            }
            OPCODE_DEX => self.dex(),
            OPCODE_DEY => self.dey(),
            OPCODE_ALR_IMM => self.alr(),
            OPCODE_ANC2_IMM | OPCODE_ANC_IMM => self.anc(),
            OPCODE_ANE_IMM => self.ane(),
            OPCODE_ARR_IMM => self.arr(),
            OPCODE_DCP_ZP => {
                let (value, addr) = self.get_zeropage_value();
                self.dcp(value, addr);
                self.cycles += 2;
            }
            OPCODE_DCP_ZPX => {
                let (value, addr) = self.get_zeropage_x_value();
                self.dcp(value, addr);
                self.cycles += 2;
            }
            OPCODE_DCP_ABS => {
                let (value, addr) = self.get_absolute_value();
                self.dcp(value, addr);
                self.cycles += 2;
            }
            OPCODE_DCP_ABSX => {
                let (value, addr) = self.get_absolute_x_value(false);
                self.dcp(value, addr);
                self.cycles += 3;
            }
            OPCODE_DCP_ABSY => {
                let (value, addr) = self.get_absolute_y_value(false);
                self.dcp(value, addr);
                self.cycles += 3;
            }
            OPCODE_DCP_INDX => {
                let (value, addr) = self.get_indirect_x_value();
                self.dcp(value, addr);
                self.cycles += 2;
            }
            OPCODE_DCP_INDY => {
                let (value, addr) = self.get_indirect_y_value(false);
                self.dcp(value, addr);
                self.cycles += 3;
            }
            OPCODE_ISC_ZP => {
                let (value, addr) = self.get_zeropage_value();
                self.isc(value, addr);
                self.cycles += 2;
            }
            OPCODE_ISC_ZPX => {
                let (value, addr) = self.get_zeropage_x_value();
                self.isc(value, addr);
                self.cycles += 2;
            }
            OPCODE_ISC_ABS => {
                let (value, addr) = self.get_absolute_value();
                self.isc(value, addr);
                self.cycles += 2;
            }
            OPCODE_ISC_ABSX => {
                let (value, addr) = self.get_absolute_x_value(false);
                self.isc(value, addr);
                self.cycles += 3;
            }
            OPCODE_ISC_ABSY => {
                let (value, addr) = self.get_absolute_y_value(false);
                self.isc(value, addr);
                self.cycles += 3;
            }
            OPCODE_ISC_INDX => {
                let (value, addr) = self.get_indirect_x_value();
                self.isc(value, addr);
                self.cycles += 2;
            }
            OPCODE_ISC_INDY => {
                let (value, addr) = self.get_indirect_y_value(false);
                self.isc(value, addr);
                self.cycles += 3;
            }
            OPCODE_LAS_ABSY => {
                let (value, _) = self.get_absolute_y_value(true);
                self.las(value);
            }
            OPCODE_LAX_ZP => {
                let (value, _) = self.get_zeropage_value();
                self.lax(value);
            }
            OPCODE_LAX_ZPY => {
                let (value, _) = self.get_zeropage_y_value();
                self.lax(value);
            }
            OPCODE_LAX_ABS => {
                let (value, _) = self.get_absolute_value();
                self.lax(value);
            }
            OPCODE_LAX_ABSY => {
                let (value, _) = self.get_absolute_y_value(true);
                self.lax(value);
            }
            OPCODE_LAX_INDX => {
                let (value, _) = self.get_indirect_x_value();
                self.lax(value);
            }
            OPCODE_LAX_INDY => {
                let (value, _) = self.get_indirect_y_value(true);
                self.lax(value);
            }
            OPCODE_LXA_IMM => {
                let value = self.get_immediate_value();
                self.lxa(value);
            }
            OPCODE_RLA_ZP => {
                let (value, addr) = self.get_zeropage_value();
                self.rla(value, addr);
                self.cycles += 2;
            }
            OPCODE_RLA_ZPX => {
                let (value, addr) = self.get_zeropage_x_value();
                self.rla(value, addr);
                self.cycles += 2;
            }
            OPCODE_RLA_ABS => {
                let (value, addr) = self.get_absolute_value();
                self.rla(value, addr);
                self.cycles += 2;
            }
            OPCODE_RLA_ABSX => {
                let (value, addr) = self.get_absolute_x_value(false);
                self.rla(value, addr);
                self.cycles += 3;
            }
            OPCODE_RLA_ABSY => {
                let (value, addr) = self.get_absolute_y_value(false);
                self.rla(value, addr);
                self.cycles += 3;
            }
            OPCODE_RLA_INDX => {
                let (value, addr) = self.get_indirect_x_value();
                self.rla(value, addr);
                self.cycles += 2;
            }
            OPCODE_RLA_INDY => {
                let (value, addr) = self.get_indirect_y_value(false);
                self.rla(value, addr);
                self.cycles += 3;
            }
            OPCODE_RRA_ZP => {
                let (value, addr) = self.get_zeropage_value();
                self.rra(value, addr);
                self.cycles += 2;
            }
            OPCODE_RRA_ZPX => {
                let (value, addr) = self.get_zeropage_x_value();
                self.rra(value, addr);
                self.cycles += 2;
            }
            OPCODE_RRA_ABS => {
                let (value, addr) = self.get_absolute_value();
                self.rra(value, addr);
                self.cycles += 2;
            }
            OPCODE_RRA_ABSX => {
                let (value, addr) = self.get_absolute_x_value(false);
                self.rra(value, addr);
                self.cycles += 3;
            }
            OPCODE_RRA_ABSY => {
                let (value, addr) = self.get_absolute_y_value(false);
                self.rra(value, addr);
                self.cycles += 3;
            }
            OPCODE_RRA_INDX => {
                let (value, addr) = self.get_indirect_x_value();
                self.rra(value, addr);
                self.cycles += 2;
            }
            OPCODE_RRA_INDY => {
                let (value, addr) = self.get_indirect_y_value(false);
                self.rra(value, addr);
                self.cycles += 3;
            }
            OPCODE_SAX_ZP => {
                let (_, addr) = self.get_zeropage_value();
                self.sax(addr);
            }
            OPCODE_SAX_ZPY => {
                let (_, addr) = self.get_zeropage_y_value();
                self.sax(addr);
            }
            OPCODE_SAX_ABS => {
                let (_, addr) = self.get_absolute_value();
                self.sax(addr);
            }
            OPCODE_SAX_INDX => {
                let (_, addr) = self.get_indirect_x_value();
                self.sax(addr);
            }
            OPCODE_SBX_IMM => {
                let value = self.get_immediate_value();
                self.sbx(value);
            }
            OPCODE_SHA_ABSY => {
                let (_, addr) = self.get_absolute_y_value(false);
                self.sha(addr);
                self.cycles += 1;
            }
            OPCODE_SHA_INDY => {
                let (_, addr) = self.get_indirect_y_value(false);
                self.sha(addr);
                self.cycles += 1;
            }
            OPCODE_SHX_ABSY => {
                let (_, addr) = self.get_absolute_y_value(false);
                self.shx(addr);
                self.cycles += 1;
            }
            OPCODE_SHY_ABSX => {
                let (_, addr) = self.get_absolute_x_value(false);
                self.shy(addr);
                self.cycles += 1;
            }
            OPCODE_SLO_ZP => {
                let (value, addr) = self.get_zeropage_value();
                self.slo(value, addr);
                self.cycles += 2;
            }
            OPCODE_SLO_ZPX => {
                let (value, addr) = self.get_zeropage_x_value();
                self.slo(value, addr);
                self.cycles += 2;
            }
            OPCODE_SLO_ABS => {
                let (value, addr) = self.get_absolute_value();
                self.slo(value, addr);
                self.cycles += 2;
            }
            OPCODE_SLO_ABSX => {
                let (value, addr) = self.get_absolute_x_value(false);
                self.slo(value, addr);
                self.cycles += 3;
            }
            OPCODE_SLO_ABSY => {
                let (value, addr) = self.get_absolute_y_value(false);
                self.slo(value, addr);
                self.cycles += 3;
            }
            OPCODE_SLO_INDX => {
                let (value, addr) = self.get_indirect_x_value();
                self.slo(value, addr);
                self.cycles += 2;
            }
            OPCODE_SLO_INDY => {
                let (value, addr) = self.get_indirect_y_value(false);
                self.slo(value, addr);
                self.cycles += 3;
            }
            OPCODE_SRE_ZP => {
                let (value, addr) = self.get_zeropage_value();
                self.sre(value, addr);
                self.cycles += 2;
            }
            OPCODE_SRE_ZPX => {
                let (value, addr) = self.get_zeropage_x_value();
                self.sre(value, addr);
                self.cycles += 2;
            }
            OPCODE_SRE_ABS => {
                let (value, addr) = self.get_absolute_value();
                self.sre(value, addr);
                self.cycles += 2;
            }
            OPCODE_SRE_ABSX => {
                let (value, addr) = self.get_absolute_x_value(false);
                self.sre(value, addr);
                self.cycles += 3;
            }
            OPCODE_SRE_ABSY => {
                let (value, addr) = self.get_absolute_y_value(false);
                self.sre(value, addr);
                self.cycles += 3;
            }
            OPCODE_SRE_INDX => {
                let (value, addr) = self.get_indirect_x_value();
                self.sre(value, addr);
                self.cycles += 2;
            }
            OPCODE_SRE_INDY => {
                let (value, addr) = self.get_indirect_y_value(false);
                self.sre(value, addr);
                self.cycles += 3;
            }
            OPCODE_TAS_ABSY => {
                let (_, addr) = self.get_absolute_y_value(false);
                self.tas(addr);
                self.cycles += 1;
            }
            OPCODE_NOP1 | OPCODE_NOP2 | OPCODE_NOP3 | OPCODE_NOP4 | OPCODE_NOP5 | OPCODE_NOP6 => {
                // No operation with 2 cycles
                self.cycles += 2;
            }
            OPCODE_NOP1_IMM | OPCODE_NOP2_IMM | OPCODE_NOP3_IMM | OPCODE_NOP4_IMM
            | OPCODE_NOP5_IMM => {
                let _ = self.get_immediate_value(); // To increment PC. Operand Ignored
                                                    // No operation with 2 cycles
            }
            OPCODE_NOP1_ZP | OPCODE_NOP2_ZP | OPCODE_NOP3_ZP => {
                let (_, _) = self.get_zeropage_value(); // To increment PC. Operand Ignored
                                                        // No operation with 3 cycles
            }
            OPCODE_NOP1_ZPX | OPCODE_NOP2_ZPX | OPCODE_NOP3_ZPX | OPCODE_NOP4_ZPX
            | OPCODE_NOP5_ZPX | OPCODE_NOP6_ZPX => {
                let (_, _) = self.get_zeropage_x_value(); // To increment PC. Operand Ignored
                                                          // No operation with 4 cycles
            }
            OPCODE_NOP1_ABS => {
                let (_, _) = self.get_absolute_value(); // To increment PC. Operand Ignored
                                                        // No operation with 4 cycles
            }
            OPCODE_NOP1_ABSX | OPCODE_NOP2_ABSX | OPCODE_NOP3_ABSX | OPCODE_NOP4_ABSX
            | OPCODE_NOP5_ABSX | OPCODE_NOP6_ABSX => {
                let (_, _) = self.get_absolute_x_value(true); // To increment PC. Operand Ignored
                                                              // No operation with 4 cycles
            }
            OPCODE_JAM1 | OPCODE_JAM2 | OPCODE_JAM3 | OPCODE_JAM4 | OPCODE_JAM5 | OPCODE_JAM6
            | OPCODE_JAM7 | OPCODE_JAM8 | OPCODE_JAM9 | OPCODE_JAM10 | OPCODE_JAM11
            | OPCODE_JAM12 => self.jam(),

            // Unknown instruction
            _ => return Err(MyTickError::UnknownInstruction(opcode.to_string())),
        };
        Ok(())
    }
}

/// See docs of `Cpu` for explanations of each function
impl Cpu for MyCpu {
    type TickError = MyTickError;

    fn tick(&mut self, _ppu: &mut Ppu) -> Result<(), MyTickError> {
        if self.cycles == 0 {
            self.execute()?;
            self.set_flag(FLAG_UNUSED, true);
            self.pc = self.pc.wrapping_add(1);
        } else {
            // Busy with previous instruction
            self.cycles -= 1;
        }

        self.interrupt_request();

        Ok(())
    }

    fn ppu_memory_write(&mut self, _address: u16, _value: u8) {
        todo!()
    }
    fn ppu_read_chr_rom(&self, offset: u16) -> u8 {
        self.mapper.ppu_read(offset).unwrap()
    }

    fn non_maskable_interrupt(&mut self) {
        // Write pc to stack
        self.write_word(0x0100 + self.sp as u16, self.pc);
        self.sp = self.sp.wrapping_sub(2);

        // Push status register to stack
        self.set_flag(FLAG_BREAK_COMMAND, false);
        self.set_flag(FLAG_UNUSED, true);
        self.set_flag(FLAG_INTERRUPT_DISABLE, true);
        self.write(0x0100 + self.sp as u16, self.sr);
        self.sp = self.sp.wrapping_sub(1);

        // Get value for the new pc
        let addr = 0xFFFA;
        let lo = self.bus.read(addr) as u16;
        let hi = self.bus.read(addr + 1) as u16;
        self.pc = (hi << 8) | lo;

        self.cycles += 8;
    }
}

/// Implementing this trait allows automated tests to be run on your cpu.
/// The crate `tudelft-nes-test` contains all kinds of small and large scale
/// tests to find bugs in your cpu.
impl TestableCpu for MyCpu {
    type GetCpuError = MyGetCpuError;

    fn get_cpu(rom: &[u8]) -> Result<Self, MyGetCpuError> {
        let cartridge = Cartridge::new(rom).map_err(|e| MyGetCpuError::CartridgeError(e))?;

        let mapper =
            mapper::mapper_from_cartridge(cartridge).map_err(|e| MyGetCpuError::MapperError(e))?;

        let cpu = MyCpu {
            pc: 0,
            acc: 0,
            x: 0,
            y: 0,
            sr: 0b0010_0100, // Set unused flag to 1
            sp: 0xFD,        // Stack pointer starts at 0xFD
            bus: Bus::default(),
            cycles: 0,
            mapper,
        };

        Ok(cpu)
    }

    fn set_program_counter(&mut self, value: u16) {
        // TODO: this is just an simple implementation
        self.pc = value;
    }

    fn memory_read(&self, address: u16) -> u8 {
        // TODO: this is just an simple implementation
        self.read(address)
    }
}
