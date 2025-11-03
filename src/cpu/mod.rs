mod errors;
mod flags;
mod instructions;
mod joystick;
mod memory;
mod opcodes;
mod tests;
use crate::cartridge::Cartridge;
use crate::cpu::errors::{MyGetCpuError, MyTickError};
use crate::cpu::flags::{FLAG_BREAK_COMMAND, FLAG_INTERRUPT_DISABLE, FLAG_UNUSED};
use crate::cpu::joystick::Joystick;
use crate::cpu::opcodes::*;
use crate::mapper::{self, *};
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
    ram: [u8; 0x800],
    joystick: Joystick,
    pub mapper: Box<dyn Mapper>,
    //Cycle count
    cycles: u32,

    is_jammed: bool,
}

impl Default for MyCpu {
    fn default() -> Self {
        let dummy_mapper = mapper::NRom::new(vec![], Some(vec![]), Mirroring::Horizontal);
        Self::new(Box::new(dummy_mapper))
    }
}

impl MyCpu {
    fn new(mapper: Box<dyn Mapper>) -> Self {
        Self {
            pc: Default::default(),
            acc: Default::default(),
            x: Default::default(),
            y: Default::default(),
            sr: Default::default(),
            sp: Default::default(),
            ram: [0; 0x800],
            joystick: Joystick::default(),
            cycles: Default::default(),
            mapper: mapper, //Box::new(NRom {
            //     prg_rom: vec![],
            //     chr_rom: Some(vec![]),
            //     screen_mirroring: Mirroring::Horizontal,
            //     chr_ram: None,
            // }),
            is_jammed: false,
        }
    }
    pub fn reset(&mut self) {
        let low = self.mapper.cpu_read(RESET_LOW);
        let high = self.mapper.cpu_read(RESET_HIGH);
        self.pc = (high as u16) << 8 | low as u16;
        self.sp = 0xFD;
        self.cycles = 7;
        self.sr = 0x24;
        self.acc = 0x00;
        self.x = 0x00;
        self.y = 0x00;
        self.is_jammed = false;
        log::info!("CPU Reset: PC set to {:04X}", self.pc);
    }

    fn interrupt_request(&mut self, ppu: &mut Ppu) {
        if !self.has_flag(FLAG_INTERRUPT_DISABLE) {
            // Write pc to stack
            self.write(ppu, 0x0100 + self.sp as u16, (self.pc >> 8) as u8);
            self.sp = self.sp.wrapping_sub(1);
            self.write(ppu, 0x0100 + self.sp as u16, self.pc as u8);
            self.sp = self.sp.wrapping_sub(1);

            // Push status register to stack
            self.set_flag(FLAG_BREAK_COMMAND, false);
            self.set_flag(FLAG_UNUSED, true);
            self.set_flag(FLAG_INTERRUPT_DISABLE, true);
            self.write(ppu, 0x0100 + self.sp as u16, self.sr);
            self.sp = self.sp.wrapping_sub(1);

            // Set pc to IRQ vector
            let addr = 0xFFFE;
            let lo = self.read(ppu, addr) as u16;
            let hi = self.read(ppu, addr + 1) as u16;
            self.pc = (hi << 8) | lo;

            self.cycles += 7;
        }
    }

    // fn return_from_interrupt(&mut self) {
    //     self.sp = self.sp.wrapping_add(1);
    //     self.sr = self.read(0x0100 + self.sp as u16);
    //     self.sr &= !(FLAG_BREAK_COMMAND | FLAG_UNUSED); // Clear B and U flags

    //     self.sp = self.sp.wrapping_add(1);
    //     self.pc = self.read(0x0100 + self.sp as u16) as u16;
    //     self.sp = self.sp.wrapping_add(1);
    //     self.pc |= (self.read(0x0100 + self.sp as u16) as u16) << 8;
    // }

    fn execute(&mut self, ppu: &mut Ppu) -> Result<(), MyTickError> {
        let opcode = self.next_byte(ppu);
        //println!("Executing opcode: {:02X} at PC: {:04X}", opcode, self.pc);
        match opcode {
            // EOR - Exclusive-OR Memory with Accumulator
            OPCODE_EOR_IMM => {
                self.eor_immediate(ppu);
            }
            OPCODE_EOR_ZP => {
                self.eor_zeropage(ppu);
            }
            OPCODE_EOR_ZPX => {
                self.eor_zeropage_x(ppu);
            }
            OPCODE_EOR_ABS => {
                self.eor_absolute(ppu);
            }
            OPCODE_EOR_ABSX => {
                self.eor_absolute_x(ppu);
            }
            OPCODE_EOR_ABSY => {
                self.eor_absolute_y(ppu);
            }
            OPCODE_EOR_INDX => {
                self.eor_indirect_x(ppu);
            }
            OPCODE_EOR_INDY => {
                self.eor_indirect_y(ppu);
            }
            // INC - Increment Memory by One
            OPCODE_INC_ZP => {
                self.inc_zeropage(ppu);
                self.cycles += 2;
            }
            OPCODE_INC_ZPX => {
                self.inc_zeropage_x(ppu);
                self.cycles += 2;
            }
            OPCODE_INC_ABS => {
                self.inc_absolute(ppu);
                self.cycles += 2;
            }
            OPCODE_INC_ABSX => {
                self.inc_absolute_x(ppu);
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
                self.jmp_absolute(ppu);
            }
            OPCODE_JMP_IND => {
                self.jmp_indirect(ppu);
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
            OPCODE_STX_ZP => self.stx_zeropage(ppu),
            OPCODE_STX_ZPY => self.stx_zeropage_yindexed(ppu),
            OPCODE_STX_ABS => self.stx_absolute(ppu),
            OPCODE_STY_ZP => self.sty_zeropage(ppu),
            OPCODE_STY_ZPX => self.sty_zeropage_xindexed(ppu),
            OPCODE_STY_ABS => self.sty_absolute(ppu),
            OPCODE_STA_ZP => self.sta_zeropage(ppu),
            OPCODE_STA_ZPX => self.sta_zeropage_xindexed(ppu),
            OPCODE_STA_ABS => self.sta_absolute(ppu),
            OPCODE_STA_ABSX => self.sta_absolute_xindexed(ppu),
            OPCODE_STA_ABSY => self.sta_absolute_yindexed(ppu),
            OPCODE_STA_INDX => self.sta_indirect_x(ppu),
            OPCODE_STA_INDY => self.sta_indirect_y(ppu),
            OPCODE_SBC_IMM | OPCODE_USBC_IMM => self.sbc_immediate(ppu),
            OPCODE_SBC_ZP => self.sbc_zeropage(ppu),
            OPCODE_SBC_ZPX => self.sbc_zeropage_xindexed(ppu),
            OPCODE_SBC_ABS => self.sbc_absolute(ppu),
            OPCODE_SBC_ABSX => self.sbc_absolute_xindexed(ppu),
            OPCODE_SBC_ABSY => self.sbc_absolute_yindexed(ppu),
            OPCODE_SBC_INDX => self.sbc_indirect_x(ppu),
            OPCODE_SBC_INDY => self.sbc_indirect_y(ppu),

            // ADC
            OPCODE_ADC_IMMEDIATE => {
                let value = self.get_immediate_value(ppu);
                self.adc(value);
            }
            OPCODE_ADC_ZEROPAGE => {
                let (value, _) = self.get_zeropage_value(ppu);
                self.adc(value);
            }
            OPCODE_ADC_ZEROPAGE_X => {
                let (value, _) = self.get_zeropage_x_value(ppu);
                self.adc(value);
            }
            OPCODE_ADC_ABSOLUTE => {
                let (value, _) = self.get_absolute_value(ppu);
                self.adc(value);
            }
            OPCODE_ADC_ABSOLUTE_X => {
                let (value, _) = self.get_absolute_x_value(true, ppu);
                self.adc(value);
            }
            OPCODE_ADC_ABSOLUTE_Y => {
                let (value, _) = self.get_absolute_y_value(true, ppu);
                self.adc(value);
            }
            OPCODE_ADC_INDIRECT_X => {
                let (value, _) = self.get_indirect_x_value(ppu);
                self.adc(value);
            }
            OPCODE_ADC_INDIRECT_Y => {
                let (value, _) = self.get_indirect_y_value(true, ppu);
                self.adc(value);
            }

            // AND
            OPCODE_AND_IMMEDIATE => {
                let value = self.get_immediate_value(ppu);
                self.and(value);
            }
            OPCODE_AND_ZEROPAGE => {
                let (value, _) = self.get_zeropage_value(ppu);
                self.and(value);
            }
            OPCODE_AND_ZEROPAGE_X => {
                let (value, _) = self.get_zeropage_x_value(ppu);
                self.and(value);
            }
            OPCODE_AND_ABSOLUTE => {
                let (value, _) = self.get_absolute_value(ppu);
                self.and(value);
            }
            OPCODE_AND_ABSOLUTE_X => {
                let (value, _) = self.get_absolute_x_value(true, ppu);
                self.and(value);
            }
            OPCODE_AND_ABSOLUTE_Y => {
                let (value, _) = self.get_absolute_y_value(true, ppu);
                self.and(value);
            }
            OPCODE_AND_INDIRECT_X => {
                let (value, _) = self.get_indirect_x_value(ppu);
                self.and(value);
            }
            OPCODE_AND_INDIRECT_Y => {
                let (value, _) = self.get_indirect_y_value(true, ppu);
                self.and(value);
            }

            // ASL
            OPCODE_ASL_ACCUMULATOR => self.asl_accumulator(),
            OPCODE_ASL_ZEROPAGE => {
                let (value, addr) = self.get_zeropage_value(ppu);
                self.asl_memory(value, addr, 2, ppu);
            }
            OPCODE_ASL_ZEROPAGE_X => {
                let (value, addr) = self.get_zeropage_x_value(ppu);
                self.asl_memory(value, addr, 2, ppu);
            }
            OPCODE_ASL_ABSOLUTE => {
                let (value, addr) = self.get_absolute_value(ppu);
                self.asl_memory(value, addr, 2, ppu);
            }
            OPCODE_ASL_ABSOLUTE_X => {
                let (value, addr) = self.get_absolute_x_value(false, ppu);
                self.asl_memory(value, addr, 3, ppu);
            }

            // BCC
            OPCODE_BCC_RELATIVE => self.bcc(ppu),

            // BCS
            OPCODE_BCS_RELATIVE => self.bcs(ppu),

            // BEQ
            OPCODE_BEQ_RELATIVE => self.beq(ppu),

            // BIT
            OPCODE_BIT_ZEROPAGE => {
                let (value, _) = self.get_zeropage_value(ppu);
                self.bit(value);
            }
            OPCODE_BIT_ABSOLUTE => {
                let (value, _) = self.get_absolute_value(ppu);
                self.bit(value);
            }

            // BMI
            OPCODE_BMI_RELATIVE => self.bmi(ppu),

            // BNE
            OPCODE_BNE_RELATIVE => self.bne(ppu),

            // BPL
            OPCODE_BPL_RELATIVE => self.blp(ppu),

            // BRK
            OPCODE_BRK_IMPLIED => self.brk(ppu),

            // BVC
            OPCODE_BVC_RELATIVE => self.bvc(ppu),

            // BVS
            OPCODE_BVS_RELATIVE => self.bvs(ppu),

            // CLC
            OPCODE_CLC_IMPLIED => self.clc(),

            // JSR
            OPCODE_JSR_ABSOLUTE => self.jsr(ppu),

            // LDA
            OPCODE_LDA_IMMEDIATE => {
                let value = self.get_immediate_value(ppu);
                self.lda(value);
            }
            OPCODE_LDA_ZEROPAGE => {
                let (value, _) = self.get_zeropage_value(ppu);
                self.lda(value);
            }
            OPCODE_LDA_ZEROPAGE_X => {
                let (value, _) = self.get_zeropage_x_value(ppu);
                self.lda(value);
            }
            OPCODE_LDA_ABSOLUTE => {
                let (value, _) = self.get_absolute_value(ppu);
                self.lda(value);
            }
            OPCODE_LDA_ABSOLUTE_X => {
                let (value, _) = self.get_absolute_x_value(true, ppu);
                self.lda(value);
            }
            OPCODE_LDA_ABSOLUTE_Y => {
                let (value, _) = self.get_absolute_y_value(true, ppu);
                self.lda(value);
            }
            OPCODE_LDA_INDIRECT_X => {
                let (value, _) = self.get_indirect_x_value(ppu);
                self.lda(value);
            }
            OPCODE_LDA_INDIRECT_Y => {
                let (value, _) = self.get_indirect_y_value(true, ppu);
                self.lda(value);
            }

            // LDX
            OPCODE_LDX_IMMEDIATE => {
                let value = self.get_immediate_value(ppu);
                self.ldx(value);
            }
            OPCODE_LDX_ZEROPAGE => {
                let (value, _) = self.get_zeropage_value(ppu);
                self.ldx(value);
            }
            OPCODE_LDX_ZEROPAGE_Y => {
                let (value, _) = self.get_zeropage_y_value(ppu);
                self.ldx(value);
            }
            OPCODE_LDX_ABSOLUTE => {
                let (value, _) = self.get_absolute_value(ppu);
                self.ldx(value);
            }
            OPCODE_LDX_ABSOLUTE_Y => {
                let (value, _) = self.get_absolute_y_value(true, ppu);
                self.ldx(value);
            }

            // LDY
            OPCODE_LDY_IMMEDIATE => {
                let value = self.get_immediate_value(ppu);
                self.ldy(value);
            }
            OPCODE_LDY_ZEROPAGE => {
                let (value, _) = self.get_zeropage_value(ppu);
                self.ldy(value);
            }
            OPCODE_LDY_ZEROPAGE_X => {
                let (value, _) = self.get_zeropage_x_value(ppu);
                self.ldy(value);
            }
            OPCODE_LDY_ABSOLUTE => {
                let (value, _) = self.get_absolute_value(ppu);
                self.ldy(value);
            }
            OPCODE_LDY_ABSOLUTE_X => {
                let (value, _) = self.get_absolute_x_value(true, ppu);
                self.ldy(value);
            }

            // LSR
            OPCODE_LSR_ACCUMULATOR => {
                self.acc = self.lsr(self.acc);
                self.cycles += 2;
            }
            OPCODE_LSR_ZEROPAGE => {
                let addr = self.get_zeropage_address(0, ppu);
                let value = self.memory_read(addr);
                let result = self.lsr(value);
                self.write(ppu, addr, result);
                self.cycles += 5;
            }
            OPCODE_LSR_ZEROPAGE_X => {
                let addr = self.get_zeropage_address(self.x, ppu);
                let value = self.memory_read(addr);
                let result = self.lsr(value);
                self.write(ppu, addr, result);
                self.cycles += 6;
            }
            OPCODE_LSR_ABSOLUTE => {
                let addr = self.get_absolute_address(0, ppu);
                let value = self.memory_read(addr);
                let result = self.lsr(value);
                self.write(ppu, addr, result);
                self.cycles += 6;
            }
            OPCODE_LSR_ABSOLUTE_X => {
                let addr = self.get_absolute_address(self.x, ppu);
                let value = self.memory_read(addr);
                let result = self.lsr(value);
                self.write(ppu, addr, result);
                self.cycles += 7;
            }

            // NOP
            OPCODE_NOP => {
                /* No operation */
                self.cycles += 2;
            }

            // ORA
            OPCODE_ORA_IMMEDIATE => {
                let value = self.get_immediate_value(ppu);
                self.ora(value);
            }
            OPCODE_ORA_ZEROPAGE => {
                let (value, _) = self.get_zeropage_value(ppu);
                self.ora(value);
            }
            OPCODE_ORA_ZEROPAGE_X => {
                let (value, _) = self.get_zeropage_x_value(ppu);
                self.ora(value);
            }
            OPCODE_ORA_ABSOLUTE => {
                let (value, _) = self.get_absolute_value(ppu);
                self.ora(value);
            }
            OPCODE_ORA_ABSOLUTE_X => {
                let (value, _) = self.get_absolute_x_value(true, ppu);
                self.ora(value);
            }
            OPCODE_ORA_ABSOLUTE_Y => {
                let (value, _) = self.get_absolute_y_value(true, ppu);
                self.ora(value);
            }
            OPCODE_ORA_INDIRECT_X => {
                let (value, _) = self.get_indirect_x_value(ppu);
                self.ora(value);
            }
            OPCODE_ORA_INDIRECT_Y => {
                let (value, _) = self.get_indirect_y_value(true, ppu);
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
                let addr = self.get_zeropage_address(0, ppu);
                let value = self.memory_read(addr);
                let result = self.rol(value);
                self.cycles += 5;
                self.write(ppu, addr, result);
            }
            OPCODE_ROL_ZEROPAGE_X => {
                let addr = self.get_zeropage_address(self.x, ppu);
                let value = self.memory_read(addr);
                let result = self.rol(value);
                self.write(ppu, addr, result);
                self.cycles += 6;
            }
            OPCODE_ROL_ABSOLUTE => {
                let addr = self.get_absolute_address(0, ppu);
                let value = self.memory_read(addr);
                let result = self.rol(value);
                self.write(ppu, addr, result);
                self.cycles += 6;
            }
            OPCODE_ROL_ABSOLUTE_X => {
                let addr = self.get_absolute_address(self.x, ppu);
                let value = self.memory_read(addr);
                let result = self.rol(value);
                self.write(ppu, addr, result);
                self.cycles += 7;
            }

            // ROR
            OPCODE_ROR_ACCUMULATOR => {
                self.acc = self.ror(self.acc);
                self.cycles += 2;
            }
            OPCODE_ROR_ZEROPAGE => {
                let addr = self.get_zeropage_address(0, ppu);
                let value = self.memory_read(addr);
                let result = self.ror(value);
                self.cycles += 5;
                self.write(ppu, addr, result);
            }
            OPCODE_ROR_ZEROPAGE_X => {
                let addr = self.get_zeropage_address(self.x, ppu);
                let value = self.memory_read(addr);
                let result = self.ror(value);
                self.write(ppu, addr, result);
                self.cycles += 6;
            }
            OPCODE_ROR_ABSOLUTE => {
                let addr = self.get_absolute_address(0, ppu);
                let value = self.memory_read(addr);
                let result = self.ror(value);
                self.write(ppu, addr, result);
                self.cycles += 6;
            }
            OPCODE_ROR_ABSOLUTE_X => {
                let addr = self.get_absolute_address(self.x, ppu);
                let value = self.memory_read(addr);
                let result = self.ror(value);
                self.write(ppu, addr, result);
                self.cycles += 7;
            }

            // RTI
            OPCODE_RTI => self.rti(),

            OPCODE_CLD => self.cld(),
            OPCODE_CLI => self.cli(),
            OPCODE_CLV => self.clv(),

            OPCODE_CMP_IMM => {
                let value = self.get_immediate_value(ppu);
                self.cmp(value);
            }
            OPCODE_CMP_ZP => {
                let (value, _) = self.get_zeropage_value(ppu);
                self.cmp(value);
            }
            OPCODE_CMP_ZPX => {
                let (value, _) = self.get_zeropage_x_value(ppu);
                self.cmp(value);
            }
            OPCODE_CMP_ABS => {
                let (value, _) = self.get_absolute_value(ppu);
                self.cmp(value);
            }
            OPCODE_CMP_ABSX => {
                let (value, _) = self.get_absolute_x_value(true, ppu);
                self.cmp(value);
            }
            OPCODE_CMP_ABSY => {
                let (value, _) = self.get_absolute_y_value(true, ppu);
                self.cmp(value);
            }
            OPCODE_CMP_INDX => {
                let (value, _) = self.get_indirect_x_value(ppu);
                self.cmp(value);
            }
            OPCODE_CMP_INDY => {
                let (value, _) = self.get_indirect_y_value(true, ppu);
                self.cmp(value);
            }
            OPCODE_CPX_IMM => {
                let value = self.get_immediate_value(ppu);
                self.cpx(value);
            }
            OPCODE_CPX_ZP => {
                let (value, _) = self.get_zeropage_value(ppu);
                self.cpx(value);
            }
            OPCODE_CPX_ABS => {
                let (value, _) = self.get_absolute_value(ppu);
                self.cpx(value);
            }
            OPCODE_CPY_IMM => {
                let value = self.get_immediate_value(ppu);
                self.cpy(value);
            }
            OPCODE_CPY_ZP => {
                let (value, _) = self.get_zeropage_value(ppu);
                self.cpy(value);
            }
            OPCODE_CPY_ABS => {
                let (value, _) = self.get_absolute_value(ppu);
                self.cpy(value);
            }
            OPCODE_DEC_ZP => {
                let (value, addr) = self.get_zeropage_value(ppu);
                self.dec(value, addr, ppu);
                self.cycles += 2;
            }
            OPCODE_DEC_ZPX => {
                let (value, addr) = self.get_zeropage_x_value(ppu);
                self.dec(value, addr, ppu);
                self.cycles += 2;
            }
            OPCODE_DEC_ABS => {
                let (value, addr) = self.get_absolute_value(ppu);
                self.dec(value, addr, ppu);
                self.cycles += 2;
            }
            OPCODE_DEC_ABSX => {
                let (value, addr) = self.get_absolute_x_value(false, ppu);
                self.dec(value, addr, ppu);
                self.cycles += 3;
            }
            OPCODE_DEX => self.dex(),
            OPCODE_DEY => self.dey(),
            OPCODE_ALR_IMM => self.alr(ppu),
            OPCODE_ANC2_IMM | OPCODE_ANC_IMM => self.anc(ppu),
            OPCODE_ANE_IMM => self.ane(ppu),
            OPCODE_ARR_IMM => self.arr(ppu),
            OPCODE_DCP_ZP => {
                let (value, addr) = self.get_zeropage_value(ppu);
                self.dcp(value, addr, ppu);
                self.cycles += 2;
            }
            OPCODE_DCP_ZPX => {
                let (value, addr) = self.get_zeropage_x_value(ppu);
                self.dcp(value, addr, ppu);
                self.cycles += 2;
            }
            OPCODE_DCP_ABS => {
                let (value, addr) = self.get_absolute_value(ppu);
                self.dcp(value, addr, ppu);
                self.cycles += 2;
            }
            OPCODE_DCP_ABSX => {
                let (value, addr) = self.get_absolute_x_value(false, ppu);
                self.dcp(value, addr, ppu);
                self.cycles += 3;
            }
            OPCODE_DCP_ABSY => {
                let (value, addr) = self.get_absolute_y_value(false, ppu);
                self.dcp(value, addr, ppu);
                self.cycles += 3;
            }
            OPCODE_DCP_INDX => {
                let (value, addr) = self.get_indirect_x_value(ppu);
                self.dcp(value, addr, ppu);
                self.cycles += 2;
            }
            OPCODE_DCP_INDY => {
                let (value, addr) = self.get_indirect_y_value(false, ppu);
                self.dcp(value, addr, ppu);
                self.cycles += 3;
            }
            OPCODE_ISC_ZP => {
                let (value, addr) = self.get_zeropage_value(ppu);
                self.isc(value, addr, ppu);
                self.cycles += 2;
            }
            OPCODE_ISC_ZPX => {
                let (value, addr) = self.get_zeropage_x_value(ppu);
                self.isc(value, addr, ppu);
                self.cycles += 2;
            }
            OPCODE_ISC_ABS => {
                let (value, addr) = self.get_absolute_value(ppu);
                self.isc(value, addr, ppu);
                self.cycles += 2;
            }
            OPCODE_ISC_ABSX => {
                let (value, addr) = self.get_absolute_x_value(false, ppu);
                self.isc(value, addr, ppu);
                self.cycles += 3;
            }
            OPCODE_ISC_ABSY => {
                let (value, addr) = self.get_absolute_y_value(false, ppu);
                self.isc(value, addr, ppu);
                self.cycles += 3;
            }
            OPCODE_ISC_INDX => {
                let (value, addr) = self.get_indirect_x_value(ppu);
                self.isc(value, addr, ppu);
                self.cycles += 2;
            }
            OPCODE_ISC_INDY => {
                let (value, addr) = self.get_indirect_y_value(false, ppu);
                self.isc(value, addr, ppu);
                self.cycles += 3;
            }
            OPCODE_LAS_ABSY => {
                let (value, _) = self.get_absolute_y_value(true, ppu);
                self.las(value);
            }
            OPCODE_LAX_ZP => {
                let (value, _) = self.get_zeropage_value(ppu);
                self.lax(value);
            }
            OPCODE_LAX_ZPY => {
                let (value, _) = self.get_zeropage_y_value(ppu);
                self.lax(value);
            }
            OPCODE_LAX_ABS => {
                let (value, _) = self.get_absolute_value(ppu);
                self.lax(value);
            }
            OPCODE_LAX_ABSY => {
                let (value, _) = self.get_absolute_y_value(true, ppu);
                self.lax(value);
            }
            OPCODE_LAX_INDX => {
                let (value, _) = self.get_indirect_x_value(ppu);
                self.lax(value);
            }
            OPCODE_LAX_INDY => {
                let (value, _) = self.get_indirect_y_value(true, ppu);
                self.lax(value);
            }
            OPCODE_LXA_IMM => {
                let value = self.get_immediate_value(ppu);
                self.lxa(value);
            }
            OPCODE_RLA_ZP => {
                let (value, addr) = self.get_zeropage_value(ppu);
                self.rla(value, addr, ppu);
                self.cycles += 2;
            }
            OPCODE_RLA_ZPX => {
                let (value, addr) = self.get_zeropage_x_value(ppu);
                self.rla(value, addr, ppu);
                self.cycles += 2;
            }
            OPCODE_RLA_ABS => {
                let (value, addr) = self.get_absolute_value(ppu);
                self.rla(value, addr, ppu);
                self.cycles += 2;
            }
            OPCODE_RLA_ABSX => {
                let (value, addr) = self.get_absolute_x_value(false, ppu);
                self.rla(value, addr, ppu);
                self.cycles += 3;
            }
            OPCODE_RLA_ABSY => {
                let (value, addr) = self.get_absolute_y_value(false, ppu);
                self.rla(value, addr, ppu);
                self.cycles += 3;
            }
            OPCODE_RLA_INDX => {
                let (value, addr) = self.get_indirect_x_value(ppu);
                self.rla(value, addr, ppu);
                self.cycles += 2;
            }
            OPCODE_RLA_INDY => {
                let (value, addr) = self.get_indirect_y_value(false, ppu);
                self.rla(value, addr, ppu);
                self.cycles += 3;
            }
            OPCODE_RRA_ZP => {
                let (value, addr) = self.get_zeropage_value(ppu);
                self.rra(value, addr, ppu);
                self.cycles += 2;
            }
            OPCODE_RRA_ZPX => {
                let (value, addr) = self.get_zeropage_x_value(ppu);
                self.rra(value, addr, ppu);
                self.cycles += 2;
            }
            OPCODE_RRA_ABS => {
                let (value, addr) = self.get_absolute_value(ppu);
                self.rra(value, addr, ppu);
                self.cycles += 2;
            }
            OPCODE_RRA_ABSX => {
                let (value, addr) = self.get_absolute_x_value(false, ppu);
                self.rra(value, addr, ppu);
                self.cycles += 3;
            }
            OPCODE_RRA_ABSY => {
                let (value, addr) = self.get_absolute_y_value(false, ppu);
                self.rra(value, addr, ppu);
                self.cycles += 3;
            }
            OPCODE_RRA_INDX => {
                let (value, addr) = self.get_indirect_x_value(ppu);
                self.rra(value, addr, ppu);
                self.cycles += 2;
            }
            OPCODE_RRA_INDY => {
                let (value, addr) = self.get_indirect_y_value(false, ppu);
                self.rra(value, addr, ppu);
                self.cycles += 3;
            }
            OPCODE_SAX_ZP => {
                let (_, addr) = self.get_zeropage_value(ppu);
                self.sax(addr, ppu);
            }
            OPCODE_SAX_ZPY => {
                let (_, addr) = self.get_zeropage_y_value(ppu);
                self.sax(addr, ppu);
            }
            OPCODE_SAX_ABS => {
                let (_, addr) = self.get_absolute_value(ppu);
                self.sax(addr, ppu);
            }
            OPCODE_SAX_INDX => {
                let (_, addr) = self.get_indirect_x_value(ppu);
                self.sax(addr, ppu);
            }
            OPCODE_SBX_IMM => {
                let value = self.get_immediate_value(ppu);
                self.sbx(value);
            }
            OPCODE_SHA_ABSY => {
                let (_, addr) = self.get_absolute_y_value(false, ppu);
                self.sha(addr, ppu);
                self.cycles += 1;
            }
            OPCODE_SHA_INDY => {
                let (_, addr) = self.get_indirect_y_value(false, ppu);
                self.sha(addr, ppu);
                self.cycles += 1;
            }
            OPCODE_SHX_ABSY => {
                let (_, addr) = self.get_absolute_y_value(false, ppu);
                self.shx(addr, ppu);
                self.cycles += 1;
            }
            OPCODE_SHY_ABSX => {
                let (_, addr) = self.get_absolute_x_value(false, ppu);
                self.shy(addr, ppu);
                self.cycles += 1;
            }
            OPCODE_SLO_ZP => {
                let (value, addr) = self.get_zeropage_value(ppu);
                self.slo(value, addr, ppu);
                self.cycles += 2;
            }
            OPCODE_SLO_ZPX => {
                let (value, addr) = self.get_zeropage_x_value(ppu);
                self.slo(value, addr, ppu);
                self.cycles += 2;
            }
            OPCODE_SLO_ABS => {
                let (value, addr) = self.get_absolute_value(ppu);
                self.slo(value, addr, ppu);
                self.cycles += 2;
            }
            OPCODE_SLO_ABSX => {
                let (value, addr) = self.get_absolute_x_value(false, ppu);
                self.slo(value, addr, ppu);
                self.cycles += 3;
            }
            OPCODE_SLO_ABSY => {
                let (value, addr) = self.get_absolute_y_value(false, ppu);
                self.slo(value, addr, ppu);
                self.cycles += 3;
            }
            OPCODE_SLO_INDX => {
                let (value, addr) = self.get_indirect_x_value(ppu);
                self.slo(value, addr, ppu);
                self.cycles += 2;
            }
            OPCODE_SLO_INDY => {
                let (value, addr) = self.get_indirect_y_value(false, ppu);
                self.slo(value, addr, ppu);
                self.cycles += 3;
            }
            OPCODE_SRE_ZP => {
                let (value, addr) = self.get_zeropage_value(ppu);
                self.sre(value, addr, ppu);
                self.cycles += 2;
            }
            OPCODE_SRE_ZPX => {
                let (value, addr) = self.get_zeropage_x_value(ppu);
                self.sre(value, addr, ppu);
                self.cycles += 2;
            }
            OPCODE_SRE_ABS => {
                let (value, addr) = self.get_absolute_value(ppu);
                self.sre(value, addr, ppu);
                self.cycles += 2;
            }
            OPCODE_SRE_ABSX => {
                let (value, addr) = self.get_absolute_x_value(false, ppu);
                self.sre(value, addr, ppu);
                self.cycles += 3;
            }
            OPCODE_SRE_ABSY => {
                let (value, addr) = self.get_absolute_y_value(false, ppu);
                self.sre(value, addr, ppu);
                self.cycles += 3;
            }
            OPCODE_SRE_INDX => {
                let (value, addr) = self.get_indirect_x_value(ppu);
                self.sre(value, addr, ppu);
                self.cycles += 2;
            }
            OPCODE_SRE_INDY => {
                let (value, addr) = self.get_indirect_y_value(false, ppu);
                self.sre(value, addr, ppu);
                self.cycles += 3;
            }
            OPCODE_TAS_ABSY => {
                let (_, addr) = self.get_absolute_y_value(false, ppu);
                self.tas(addr, ppu);
                self.cycles += 1;
            }
            OPCODE_NOP1 | OPCODE_NOP2 | OPCODE_NOP3 | OPCODE_NOP4 | OPCODE_NOP5 | OPCODE_NOP6 => {
                // No operation with 2 cycles
                self.cycles += 2;
            }
            OPCODE_NOP1_IMM | OPCODE_NOP2_IMM | OPCODE_NOP3_IMM | OPCODE_NOP4_IMM
            | OPCODE_NOP5_IMM => {
                let _ = self.get_immediate_value(ppu); // To increment PC. Operand Ignored
                                                       // No operation with 2 cycles
            }
            OPCODE_NOP1_ZP | OPCODE_NOP2_ZP | OPCODE_NOP3_ZP => {
                let (_, _) = self.get_zeropage_value(ppu); // To increment PC. Operand Ignored
                                                           // No operation with 3 cycles
            }
            OPCODE_NOP1_ZPX | OPCODE_NOP2_ZPX | OPCODE_NOP3_ZPX | OPCODE_NOP4_ZPX
            | OPCODE_NOP5_ZPX | OPCODE_NOP6_ZPX => {
                let (_, _) = self.get_zeropage_x_value(ppu); // To increment PC. Operand Ignored
                                                             // No operation with 4 cycles
            }
            OPCODE_NOP1_ABS => {
                let (_, _) = self.get_absolute_value(ppu); // To increment PC. Operand Ignored
                                                           // No operation with 4 cycles
            }
            OPCODE_NOP1_ABSX | OPCODE_NOP2_ABSX | OPCODE_NOP3_ABSX | OPCODE_NOP4_ABSX
            | OPCODE_NOP5_ABSX | OPCODE_NOP6_ABSX => {
                let (_, _) = self.get_absolute_x_value(true, ppu); // To increment PC. Operand Ignored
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

    pub fn get_mirroring(&self) -> Mirroring {
        self.mapper.get_mirroring()
    }
}

/// See docs of `Cpu` for explanations of each function
impl Cpu for MyCpu {
    type TickError = MyTickError;

    fn tick(&mut self, ppu: &mut Ppu) -> Result<(), MyTickError> {
        if self.is_jammed {
            return Ok(());
        }

        if self.cycles == 0 {
            self.execute(ppu)?;
            self.set_flag(FLAG_UNUSED, true);
        } else {
            // Busy with previous instruction
            self.cycles -= 1;
        }

        if self.mapper.irq_active() {
            self.mapper.irq_clear();
            self.interrupt_request(ppu);
        }

        Ok(())
    }

    fn ppu_read_chr_rom(&self, addr: u16) -> u8 {
        self.mapper.ppu_read(addr)
    }

    fn ppu_memory_write(&mut self, addr: u16, data: u8) {
        self.mapper.ppu_write(addr, data);
    }

    fn non_maskable_interrupt(&mut self) {
        // Write pc to stack
        let high_byte = (self.pc >> 8) as u8;
        let low_byte = (self.pc & 0xFF) as u8;
        self.stack_push(high_byte);
        self.stack_push(low_byte);

        // Push status register to stack
        self.set_flag(FLAG_BREAK_COMMAND, false);
        self.set_flag(FLAG_UNUSED, true);
        self.set_flag(FLAG_INTERRUPT_DISABLE, true);
        self.stack_push(self.sr);

        // Get value for the new pc
        let addr = 0xFFFA;
        let lo = self.mapper.cpu_read(addr) as u16;
        let hi = self.mapper.cpu_read(addr + 1) as u16;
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

        //let mut bus: Rc<RefCell<Bus>> = Rc::new(RefCell::new(Bus::new(mapper)));
        let mut cpu = MyCpu::new(mapper);
        cpu.reset();
        Ok(cpu)
    }

    fn set_program_counter(&mut self, value: u16) {
        // TODO: this is just an simple implementation
        self.pc = value;
    }

    fn memory_read(&self, address: u16) -> u8 {
        // TODO: this is just an simple implementation
        //self.(address)
        self.read_mem_wo_ppu(address)
    }
}
