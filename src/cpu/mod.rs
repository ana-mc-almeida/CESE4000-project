mod errors;
mod flags;
mod instructions;
mod opcodes;
mod tests;

use crate::cpu::errors::*;
use crate::cpu::opcodes::*;
use tudelft_nes_ppu::{Cpu, Ppu};
use tudelft_nes_test::TestableCpu;

pub struct MyCpu {
    // Registers
    pc: u16, // program counter
    acc: u8, // accumulator
    x: u8,   // X register
    y: u8,   // Y register
    sr: u8,  // status register - flags
    sp: u8,  // stack pointer
    // Memory
    memory: [u8; 0x10000], // 10KB
    //Cycle count
    cycles: u32,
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
            memory: [0; 0x10000],
            cycles: Default::default(),
        }
    }
}

/// See docs of `Cpu` for explanations of each function
impl Cpu for MyCpu {
    type TickError = MyTickError;

    fn tick(&mut self, _ppu: &mut Ppu) -> Result<(), MyTickError> {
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
            }
            OPCODE_INC_ZPX => {
                self.inc_zeropage_x();
            }
            OPCODE_INC_ABS => {
                self.inc_absolute();
            }
            OPCODE_INC_ABSX => {
                self.inc_absolute_x();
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
            // JSR - Jump to New Location Saving Return addressess
            OPCODE_JSR => {
                self.jsr();
            }
            // LDA - Load Accumulator with Memory
            OPCODE_LDA_IMM => {
                self.lda_immediate();
            }
            OPCODE_LDA_ZP => {
                self.lda_zeropage();
            }
            OPCODE_LDA_ZPX => {
                self.lda_zeropage_x();
            }
            OPCODE_LDA_ABS => {
                self.lda_absolute();
            }
            OPCODE_LDA_ABSX => {
                self.lda_absolute_x();
            }
            OPCODE_LDA_ABSY => {
                self.lda_absolute_y();
            }
            OPCODE_LDA_INDX => {
                self.lda_indirect_x();
            }
            OPCODE_LDA_INDY => {
                self.lda_indirect_y();
            }
            // LDX - Load X Register
            OPCODE_LDX_IMM => {
                self.ldx_immediate();
            }
            OPCODE_LDX_ZP => {
                self.ldx_zeropage();
            }
            OPCODE_LDX_ZPY => {
                self.ldx_zeropage_y();
            }
            OPCODE_LDX_ABS => {
                self.ldx_absolute();
            }
            OPCODE_LDX_ABSY => {
                self.ldx_absolute_y();
            }
            // LDY - Load Y Register
            OPCODE_LDY_IMM => {
                self.ldy_immediate();
            }
            OPCODE_LDY_ZP => {
                self.ldy_zeropage();
            }
            OPCODE_LDY_ZPX => {
                self.ldy_zeropage_x();
            }
            OPCODE_LDY_ABS => {
                self.ldy_absolute();
            }
            OPCODE_LDY_ABSX => {
                self.ldy_absolute_x();
            }
            // LSR - Shift One Bit Right (Memory or Accumulator)
            OPCODE_LSR => {
                self.lsr_accumulator();
            }
            OPCODE_LSR_ZP => {
                self.lsr_zeropage();
            }
            OPCODE_LSR_ZPX => {
                self.lsr_zeropage_x();
            }
            OPCODE_LSR_ABS => {
                self.lsr_absolute();
            }
            OPCODE_LSR_ABSX => {
                self.lsr_absolute_x();
            }
            // NOP - No Operation
            OPCODE_NOP => {}
            // ORA - OR Memory with Accumulator
            OPCODE_ORA_IMM => {
                self.ora_immediate();
            }
            OPCODE_ORA_ZP => {
                self.ora_zeropage();
            }
            OPCODE_ORA_ZPX => {
                self.ora_zeropage_x();
            }
            OPCODE_ORA_ABS => {
                self.ora_absolute();
            }
            OPCODE_ORA_ABSX => {
                self.ora_absolute_x();
            }
            OPCODE_ORA_ABSY => {
                self.ora_absolute_y();
            }
            OPCODE_ORA_INDX => {
                self.ora_indirect_x();
            }
            OPCODE_ORA_INDY => {
                self.ora_indirect_y();
            }
            // PHA - Push Accumulator on Stack
            OPCODE_PHA => {
                self.pha();
            }
            // PHP - Push Processor Status on Stack
            OPCODE_PHP => {
                self.php();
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
            OPCODE_SBC_IMM => self.sbc_immediate(),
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
                let (value, _) = self.get_absolute_x_value();
                self.adc(value);
            }
            OPCODE_ADC_ABSOLUTE_Y => {
                let (value, _) = self.get_absolute_y_value();
                self.adc(value);
            }
            OPCODE_ADC_INDIRECT_X => {
                let (value, _) = self.get_indirect_x_value();
                self.adc(value);
            }
            OPCODE_ADC_INDIRECT_Y => {
                let (value, _) = self.get_indirect_y_value();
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
                let (value, _) = self.get_absolute_x_value();
                self.and(value);
            }
            OPCODE_AND_ABSOLUTE_Y => {
                let (value, _) = self.get_absolute_y_value();
                self.and(value);
            }
            OPCODE_AND_INDIRECT_X => {
                let (value, _) = self.get_indirect_x_value();
                self.and(value);
            }
            OPCODE_AND_INDIRECT_Y => {
                let (value, _) = self.get_indirect_y_value();
                self.and(value);
            }

            // ASL
            OPCODE_ASL_ACCUMULATOR => self.asl_accumulator(),
            OPCODE_ASL_ZEROPAGE => {
                let (value, addr) = self.get_zeropage_value();
                self.asl_memory(value, addr, 5);
            }
            OPCODE_ASL_ZEROPAGE_X => {
                let (value, addr) = self.get_zeropage_x_value();
                self.asl_memory(value, addr, 6);
            }
            OPCODE_ASL_ABSOLUTE => {
                let (value, addr) = self.get_absolute_value();
                self.asl_memory(value, addr, 6);
            }
            OPCODE_ASL_ABSOLUTE_X => {
                let (value, addr) = self.get_absolute_x_value();
                self.asl_memory(value, addr, 7);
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
                self.cycles += 3;
            }
            OPCODE_BIT_ABSOLUTE => {
                let (value, _) = self.get_absolute_value();
                self.bit(value);
                self.cycles += 4;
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

            // Unknown instruction
            _ => return Err(MyTickError::UnknownInstruction(opcode.to_string())),
        };

        Ok(())
    }

    fn ppu_read_chr_rom(&self, _offset: u16) -> u8 {
        todo!()
    }

    fn non_maskable_interrupt(&mut self) {
        todo!()
    }
}

/// Implementing this trait allows automated tests to be run on your cpu.
/// The crate `tudelft-nes-test` contains all kinds of small and large scale
/// tests to find bugs in your cpu.
impl TestableCpu for MyCpu {
    type GetCpuError = MyGetCpuError;

    fn get_cpu(_rom: &[u8]) -> Result<Self, MyGetCpuError> {
        // TODO: this is just an simple implementation
        Ok(MyCpu::default())
    }

    fn set_program_counter(&mut self, value: u16) {
        // TODO: this is just an simple implementation
        self.pc = value;
    }

    fn memory_read(&self, address: u16) -> u8 {
        // TODO: this is just an simple implementation
        self.memory[address as usize]
    }
}
