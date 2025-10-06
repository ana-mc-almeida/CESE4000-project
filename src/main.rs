use log::LevelFilter;
use thiserror::Error;
use tudelft_nes_ppu::{run_cpu, Cpu, Mirroring, Ppu};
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
    ram: [u8; 2048], // 2KB of RAM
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
            ram: [0; 2048],
        }
    }
}

/// Status Register Flags
const FLAG_CARRY: u8 = 0b0000_0001; // Bit 0 - C
const FLAG_ZERO: u8 = 0b0000_0010; // Bit 1 - Z
const FLAG_INTERRUPT_DISABLE: u8 = 0b0000_0100; // Bit 2 - I
const FLAG_DECIMAL_MODE: u8 = 0b0000_1000; // Bit 3 - D
const FLAG_BREAK_COMMAND: u8 = 0b0001_0000; // Bit 4 - B
const FLAG_UNUSED: u8 = 0b0010_0000; // Bit 5 - U
const FLAG_OVERFLOW: u8 = 0b0100_0000; // Bit 6 - V
const FLAG_NEGATIVE: u8 = 0b1000_0000; // Bit 7 - N

// Opcodes
// EOR - Exclusive-OR Memory with Accumulator
const OPCODE_EOR_IMM: u8 = 0x49; // Immediate
const OPCODE_EOR_ZP: u8 = 0x45; // Zero Page
const OPCODE_EOR_ZPX: u8 = 0x55; // Zero Page, X
const OPCODE_EOR_ABS: u8 = 0x4D; // Absolute
const OPCODE_EOR_ABSX: u8 = 0x5D; // Absolute, X
const OPCODE_EOR_ABSY: u8 = 0x59; // Absolute, Y
const OPCODE_EOR_INDX: u8 = 0x41; // (Indirect, X)
const OPCODE_EOR_INDY: u8 = 0x51; // (Indirect), Y
                                  // INC - Increment Memory by One
const OPCODE_INC_ZP: u8 = 0xE6; // Zero Page
const OPCODE_INC_ZPX: u8 = 0xF6; // Zero Page, X
const OPCODE_INC_ABS: u8 = 0xEE; // Absolute
const OPCODE_INC_ABSX: u8 = 0xFE; // Absolute, X
                                  // INX - Increment X Register by One
const OPCODE_INX: u8 = 0xE8; // Implied
                             // INY - Increment Y Register by One
const OPCODE_INY: u8 = 0xC8; // Implied
                             // JMP - Jump to New Location
const OPCODE_JMP_ABS: u8 = 0x4C; // Absolute
const OPCODE_JMP_IND: u8 = 0x6C; // Indirect
                                 // JSR - Jump to New Location Saving Return addressess
const OPCODE_JSR: u8 = 0x20; // Absolute
                             // LDA - Load Accumulator with Memory
const OPCODE_LDA_IMM: u8 = 0xA9; // Immediate
const OPCODE_LDA_ZP: u8 = 0xA5; // Zero Page
const OPCODE_LDA_ZPX: u8 = 0xB5; // Zero Page, X
const OPCODE_LDA_ABS: u8 = 0xAD; // Absolute
const OPCODE_LDA_ABSX: u8 = 0xBD; // Absolute, X
const OPCODE_LDA_ABSY: u8 = 0xB9; // Absolute, Y
const OPCODE_LDA_INDX: u8 = 0xA1; // (Indirect, X)
const OPCODE_LDA_INDY: u8 = 0xB1; // (Indirect), Y
                                  // LDX - Load X Register
const OPCODE_LDX_IMM: u8 = 0xA2; // Immediate
const OPCODE_LDX_ZP: u8 = 0xA6; // Zero Page
const OPCODE_LDX_ZPY: u8 = 0xB6; // Zero Page, Y
const OPCODE_LDX_ABS: u8 = 0xAE; // Absolute
const OPCODE_LDX_ABSY: u8 = 0xBE; // Absolute, Y
                                  // LDY - Load Y Register
const OPCODE_LDY_IMM: u8 = 0xA0; // Immediate
const OPCODE_LDY_ZP: u8 = 0xA4; // Zero Page
const OPCODE_LDY_ZPX: u8 = 0xB4; // Zero Page, X
const OPCODE_LDY_ABS: u8 = 0xAC; // Absolute
const OPCODE_LDY_ABSX: u8 = 0xBC; // Absolute, X
                                  // LSR - Shift One Bit Right (Memory or Accumulator)
const OPCODE_LSR: u8 = 0x4A; // Accumulator
const OPCODE_LSR_ZP: u8 = 0x46; // Zero Page
const OPCODE_LSR_ZPX: u8 = 0x56; // Zero Page, X
const OPCODE_LSR_ABS: u8 = 0x4E; // Absolute
const OPCODE_LSR_ABSX: u8 = 0x5E; // Absolute, X
                                  // NOP - No Operation
const OPCODE_NOP: u8 = 0xEA; // Implied
                             // ORA - OR Memory with Accumulator
const OPCODE_ORA_IMM: u8 = 0x09; // Immediate
const OPCODE_ORA_ZP: u8 = 0x05; // Zero Page
const OPCODE_ORA_ZPX: u8 = 0x15; // Zero Page, X
const OPCODE_ORA_ABS: u8 = 0x0D; // Absolute
const OPCODE_ORA_ABSX: u8 = 0x1D; // Absolute, X
const OPCODE_ORA_ABSY: u8 = 0x19; // Absolute, Y
const OPCODE_ORA_INDX: u8 = 0x01; // (Indirect, X)
const OPCODE_ORA_INDY: u8 = 0x11; // (Indirect), Y
                                  // PHA - Push Accumulator on Stack
const OPCODE_PHA: u8 = 0x48; // Implied
                             // PHP - Push Processor Status on Stack
const OPCODE_PHP: u8 = 0x08; // Implied

#[derive(Debug, Error)]
pub enum MyCpuError {
    #[error("Uknwown instruction: {0}")]
    UnknownInstruction(String),
}

impl MyCpu {
    fn read(&self, address: u16) -> u8 {
        // TODO: this is just a simple implementation
        self.ram[address as usize]
    }

    fn write(&mut self, address: u16, data: u8) {
        // TODO: this is just a simple implementation
        self.ram[address as usize] = data;
    }

    fn next_byte(&mut self) -> u8 {
        let byte = self.read(self.pc);
        self.pc = self.pc.wrapping_add(1); // FIXME: not sure if it's ok to use the wrapping add
        byte
    }

    fn fetch_word(&self, address: u16) -> u16 {
        let low = self.read(address) as u16;
        let high = self.read(address.wrapping_add(1)) as u16;
        (high << 8) | low // Little endian
    }

    fn next_word(&mut self) -> u16 {
        let word = self.fetch_word(self.pc);
        self.pc = self.pc.wrapping_add(2);
        word
    }

    fn set_flag(&mut self, flag: u8, value: bool) {
        if value {
            // OR opperator -> sets the flag without changing other flags
            self.sr |= flag;
        } else {
            // AND with the inverse of the flag -> clears the flag without chanigng othe flags
            self.sr &= !flag;
        }
    }

    fn set_zero_flag(&mut self, value: u8) {
        if value == 0 {
            self.set_flag(FLAG_ZERO, true);
        } else {
            self.set_flag(FLAG_ZERO, false);
        }
    }

    fn set_negative_flag(&mut self, value: u8) {
        if value & 0b1000_0000 != 0 {
            self.set_flag(FLAG_NEGATIVE, true);
        } else {
            self.set_flag(FLAG_NEGATIVE, false);
        }
    }

    fn set_zero_and_negative_flags(&mut self, value: u8) {
        self.set_zero_flag(value);
        self.set_negative_flag(value);
    }

    // Instruction implementations
    
    // Addressing mode value getters
    fn get_immediate_value(&mut self) -> u8 {
        self.next_byte()
    }

    fn get_zeropage_value(&mut self) -> u8 {
        let address = self.next_byte() as u16;
        self.read(address)
    }

    fn get_zeropage_x_value(&mut self) -> u8 {
        let address = self.next_byte().wrapping_add(self.x) as u16;
        self.read(address)
    }

    fn get_absolute_value(&mut self) -> u8 {
        let address = self.next_word();
        self.read(address)
    }

    fn get_absolute_x_value(&mut self) -> u8 {
        let base_address = self.next_word();
        let address = base_address.wrapping_add(self.x as u16);
        self.read(address)
    }

    fn get_absolute_y_value(&mut self) -> u8 {
        let base_address = self.next_word();
        let address = base_address.wrapping_add(self.y as u16);
        self.read(address)
    }

    fn get_indirect_x_value(&mut self) -> u8 {
        let temporary_address = self.next_byte().wrapping_add(self.x);
        let address = self.fetch_word(temporary_address as u16);
        self.read(address)
    }

    fn get_indirect_y_value(&mut self) -> u8 {
        let zero_page_address = self.next_byte();
        let base_address = self.fetch_word(zero_page_address as u16);
        let address = base_address.wrapping_add(self.y as u16);
        self.read(address)
    }

    // EOR - Exclusive-OR Memory with Accumulator
    fn eor_immediate(&mut self) {
        let value = self.get_immediate_value();
        self.acc ^= value;
        self.set_zero_and_negative_flags(self.acc);
    }

    fn eor_zeropage(&mut self) {
        let value = self.get_zeropage_value();
        self.acc ^= value;
        self.set_zero_and_negative_flags(self.acc);
    }

    fn eor_zeropage_x(&mut self) {
        let value = self.get_zeropage_x_value();
        self.acc ^= value;
        self.set_zero_and_negative_flags(self.acc);
    }

    fn eor_absolute(&mut self) {
        let value = self.get_absolute_value();
        self.acc ^= value;
        self.set_zero_and_negative_flags(self.acc);
    }

    fn eor_absolute_x(&mut self) {
        let value = self.get_absolute_x_value();
        self.acc ^= value;
        self.set_zero_and_negative_flags(self.acc);
    }

    fn eor_absolute_y(&mut self) {
        let value = self.get_absolute_y_value();
        self.acc ^= value;
        self.set_zero_and_negative_flags(self.acc);
    }

    fn eor_indirect_x(&mut self) {
        let value = self.get_indirect_x_value();
        self.acc ^= value;
        self.set_zero_and_negative_flags(self.acc);
    }

    fn eor_indirect_y(&mut self) {
        let value = self.get_indirect_y_value();
        self.acc ^= value;
        self.set_zero_and_negative_flags(self.acc);
    }

    // INC - Increment Memory by One
    fn inc_zeropage(&mut self) {
        let address = self.next_byte() as u16;
        let value = self.read(address);
        self.write(address, value.wrapping_add(1));
    }

    fn inc_zeropage_x(&mut self) {
        let address = self.next_byte().wrapping_add(self.x) as u16;
        let value = self.read(address);
        self.write(address, value.wrapping_add(1));
    }

    fn inc_absolute(&mut self) {
        let address = self.next_word();
        let value = self.read(address);
        self.write(address, value.wrapping_add(1));
    }

    fn inc_absolute_x(&mut self) {
        let base_address = self.next_word();
        let address = base_address.wrapping_add(self.x as u16);
        let value = self.read(address);
        self.write(address, value.wrapping_add(1));
    }

    // INX - Increment X Register by One
    fn inx(&mut self) {
        self.x = self.x.wrapping_add(1);
        self.set_zero_and_negative_flags(self.x);
    }

    // INY - Increment Y Register by One
    fn iny(&mut self) {
        self.y = self.y.wrapping_add(1);
        self.set_zero_and_negative_flags(self.y);
    }

    // JMP - Jump to New Location
    fn jmp_absolute(&mut self) {
        let address = self.next_word();
        self.pc = address;
    }

    fn jmp_indirect(&mut self) {
        let pointer = self.next_word();
        let address = self.fetch_word(pointer);
        self.pc = address;
    }

    // JSR - Jump to New Location Saving Return addressess
    fn jsr(&mut self) {
        todo!()
    }

    // LDA - Load Accumulator with Memory
    fn lda_immediate(&mut self) {
        let value = self.get_immediate_value();
        self.acc = value;
        self.set_zero_and_negative_flags(self.acc);
    }

    fn lda_zeropage(&mut self) {
        let value = self.get_zeropage_value();
        self.acc = value;
        self.set_zero_and_negative_flags(self.acc);
    }

    fn lda_zeropage_x(&mut self) {
        let value = self.get_zeropage_x_value();
        self.acc = value;
        self.set_zero_and_negative_flags(self.acc);
    }

    fn lda_absolute(&mut self) {
        let value = self.get_absolute_value();
        self.acc = value;
        self.set_zero_and_negative_flags(self.acc);
    }

    fn lda_absolute_x(&mut self) {
        let value = self.get_absolute_x_value();
        self.acc = value;
        self.set_zero_and_negative_flags(self.acc);
    }

    fn lda_absolute_y(&mut self) {
        let value = self.get_absolute_y_value();
        self.acc = value;
        self.set_zero_and_negative_flags(self.acc);
    }

    fn lda_indirect_x(&mut self) {
        let value = self.get_indirect_x_value();
        self.acc = value;
        self.set_zero_and_negative_flags(self.acc);
    }

    fn lda_indirect_y(&mut self) {
        let value = self.get_indirect_y_value();
        self.acc = value;
        self.set_zero_and_negative_flags(self.acc);
    }

    // LDX - Load X Register
    fn ldx_immediate(&mut self) {
        let value = self.get_immediate_value();
        self.x = value;
        self.set_zero_and_negative_flags(self.x);
    }

    fn ldx_zeropage(&mut self) {
        let value = self.get_zeropage_value();
        self.x = value;
        self.set_zero_and_negative_flags(self.x);
    }

    fn ldx_zeropage_y(&mut self) {
        let address = self.next_byte().wrapping_add(self.y) as u16; // TODO: check this
        let value = self.read(address);
        self.x = value;
        self.set_zero_and_negative_flags(self.x);
    }

    fn ldx_absolute(&mut self) {
        let value = self.get_absolute_value();
        self.x = value;
        self.set_zero_and_negative_flags(self.x);
    }

    fn ldx_absolute_y(&mut self) {
        let value = self.get_absolute_y_value();
        self.x = value;
        self.set_zero_and_negative_flags(self.x);
    }

    // LDY - Load Y Register
    fn ldy_immediate(&mut self) {
        let value = self.get_immediate_value();
        self.y = value;
        self.set_zero_and_negative_flags(self.y);
    }

    fn ldy_zeropage(&mut self) {
        let value = self.get_zeropage_value();
        self.y = value;
        self.set_zero_and_negative_flags(self.y);
    }

    fn ldy_zeropage_x(&mut self) {
        let value = self.get_zeropage_x_value();
        self.y = value;
        self.set_zero_and_negative_flags(self.y);
    }

    fn ldy_absolute(&mut self) {
        let value = self.get_absolute_value();
        self.y = value;
        self.set_zero_and_negative_flags(self.y);
    }

    fn ldy_absolute_x(&mut self) {
        let value = self.get_absolute_x_value();
        self.y = value;
        self.set_zero_and_negative_flags(self.y);
    }

    // ORA - OR Memory with Accumulator
    fn ora_immediate(&mut self) {
        let value = self.get_immediate_value();
        self.acc |= value;
        self.set_zero_and_negative_flags(self.acc);
    }

    fn ora_zeropage(&mut self) {
        let value = self.get_zeropage_value();
        self.acc |= value;
        self.set_zero_and_negative_flags(self.acc);
    }

    fn ora_zeropage_x(&mut self) {
        let value = self.get_zeropage_x_value();
        self.acc |= value;
        self.set_zero_and_negative_flags(self.acc);
    }

    fn ora_absolute(&mut self) {
        let value = self.get_absolute_value();
        self.acc |= value;
        self.set_zero_and_negative_flags(self.acc);
    }

    fn ora_absolute_x(&mut self) {
        let value = self.get_absolute_x_value();
        self.acc |= value;
        self.set_zero_and_negative_flags(self.acc);
    }

    fn ora_absolute_y(&mut self) {
        let value = self.get_absolute_y_value();
        self.acc |= value;
        self.set_zero_and_negative_flags(self.acc);
    }

    fn ora_indirect_x(&mut self) {
        let value = self.get_indirect_x_value();
        self.acc |= value;
        self.set_zero_and_negative_flags(self.acc);
    }

    fn ora_indirect_y(&mut self) {
        let value = self.get_indirect_y_value();
        self.acc |= value;
        self.set_zero_and_negative_flags(self.acc);
    }
}

#[derive(Debug, Error)]
pub enum MyTickError {
    #[error("Unknown Instruction: {0}")]
    UnknownInstruction(String),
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

#[derive(Debug, Error)]
pub enum MyGetCpuError {
    /// TODO: change this
    #[error("Unknown Error: {0}")]
    Unknown(String),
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
        self.ram[address as usize]
    }
}

fn main() {
    env_logger::builder().filter_level(LevelFilter::Info).init();

    let cpu = MyCpu::default();

    log::info!("running cpu");
    run_cpu(cpu, Mirroring::Horizontal);
}

#[cfg(test)]
mod tests {
    use crate::MyCpu;
    use log::LevelFilter;
    use tudelft_nes_test::{run_tests, TestSelector};

    /// This test fails in the template, since you didn't implement the cpu yet.
    #[test]
    fn test_all() {
        env_logger::builder().filter_level(LevelFilter::Info).init();
        let result = run_tests::<MyCpu>(TestSelector::DEFAULT);
        assert!(result.is_ok(), "TEST FAILED: {}", result.unwrap_err());
    }
}
