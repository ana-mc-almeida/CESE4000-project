use log::LevelFilter;
use thiserror::Error;
use tudelft_nes_ppu::{run_cpu, Cpu, Mirroring, Ppu};
use tudelft_nes_test::TestableCpu;

pub struct MyCpu {
    // Registers
    pc: u16, // Program Counter
    acc: u8, // Accumulator
    x: u8,   // X Register
    y: u8,   // Y Register
    sr: u8,  // Status Register
    sp: u8,  // Stack Pointer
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
        }
    }
}

/// Status Register Flags
const FLAG_CARRY: u8 = 0b0000_0001;
const FLAG_ZERO: u8 = 0b0000_0010;
const FLAG_INTERRUPT_DISABLE: u8 = 0b0000_0100;
const FLAG_DECIMAL_MODE: u8 = 0b0000_1000;
const FLAG_BREAK_COMMAND: u8 = 0b0001_0000;
const FLAG_UNUSED: u8 = 0b0010_0000;
const FLAG_OVERFLOW: u8 = 0b0100_0000;
const FLAG_NEGATIVE: u8 = 0b1000_0000;

impl MyCpu {
    fn next_byte(&mut self) -> u8 {
        let byte = self.memory_read(self.pc);
        self.pc = (self.pc + 1) % 0xffff; // wrapps in the 16bits range
        byte
    }

    fn next_word(&mut self) -> u16 {
        let first = (self.next_byte() as u16) << 8;
        let second = self.next_byte() as u16;
        first | second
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

    fn has_flag(&self, flag: u8) -> bool {
        // AND opperator -> checks if the flag is set
        (self.sr & flag) != 0
    }

    fn get_immediate_value(&mut self) -> u8 {
        self.next_byte()
    }

    fn get_zeropage_value(&mut self, address_addition: u8) -> u8 {
        let address = self.next_byte().wrapping_add(address_addition) as u16;
        self.memory_read(address)
    }

    fn get_absolute_value(&mut self, address_addition: u8) -> u8 {
        let address = self.next_word().wrapping_add(address_addition as u16);
        self.memory_read(address)
    }

    fn get_indirect_value(&mut self, address_addition: u8) -> u8 {
        let pointer = self.next_byte().wrapping_add(address_addition);
        let addr_first_byte = self.memory_read(pointer as u16) as u16;
        let addr_second_byte = self.memory_read(pointer.wrapping_add(1) as u16) as u16;
        let address = (addr_second_byte << 8) | addr_first_byte;
        self.memory_read(address)
    }

    fn adc(&mut self, value: u8) {
        let carry: u16 = if self.has_flag(FLAG_CARRY) { 1 } else { 0 };
        let sum: u16 = self.acc as u16 + value as u16 + carry;

        let result = sum as u8; // only the 8 last bits

        self.set_flag(FLAG_ZERO, result == 0);
        // true if the sum is > 255
        self.set_flag(FLAG_CARRY, sum > 0xFF);
        // true if the negative bit (bit 7) is at 1
        self.set_flag(FLAG_NEGATIVE, (result & 0x80) != 0);
        // true if the sign bit of the result is different from the sign bit of the value
        self.set_flag(
            FLAG_OVERFLOW,
            (self.acc ^ result) & (value ^ result) & 0x80 != 0,
        );

        self.acc = result
    }

    fn and(&mut self, value: u8) {
        let result: u8 = self.acc & value;

        self.set_flag(FLAG_ZERO, result == 0);
        // true if the negative bit (bit 7) is at 1
        self.set_flag(FLAG_NEGATIVE, (result & 0x80) != 0);

        self.acc = result
    }

    // Helper methods for Read-Modify-Write instructions
    fn get_zeropage_address(&mut self, offset: u8) -> u16 {
        self.next_byte().wrapping_add(offset) as u16
    }

    fn get_absolute_address(&mut self, offset: u8) -> u16 {
        self.next_word().wrapping_add(offset as u16)
    }

    // JSR - Jump to Subroutine
    fn jsr(&mut self) {
        let target_address = self.next_word();
        let return_address = self.pc.wrapping_sub(1);
        // Push high byte, then low byte
        self.stack_push((return_address >> 8) as u8);
        self.stack_push(return_address as u8);
        self.pc = target_address;
    }

    // LDA - Load Accumulator
    fn lda(&mut self, value: u8) {
        self.acc = value;
        self.set_flag(FLAG_ZERO, self.acc == 0);
        self.set_flag(FLAG_NEGATIVE, (self.acc & 0x80) != 0);
    }

    // LDX - Load X Register
    fn ldx(&mut self, value: u8) {
        self.x = value;
        self.set_flag(FLAG_ZERO, self.x == 0);
        self.set_flag(FLAG_NEGATIVE, (self.x & 0x80) != 0);
    }

    // LDY - Load Y Register
    fn ldy(&mut self, value: u8) {
        self.y = value;
        self.set_flag(FLAG_ZERO, self.y == 0);
        self.set_flag(FLAG_NEGATIVE, (self.y & 0x80) != 0);
    }

    // LSR - Logical Shift Right
    fn lsr(&mut self, value: u8) -> u8 {
        self.set_flag(FLAG_CARRY, (value & 0x01) != 0);
        let result = value >> 1;
        self.set_flag(FLAG_ZERO, result == 0);
        self.set_flag(FLAG_NEGATIVE, false); // Bit 7 is always 0
        result
    }

    // ORA - Bitwise OR with Accumulator
    fn ora(&mut self, value: u8) {
        self.acc |= value;
        self.set_flag(FLAG_ZERO, self.acc == 0);
        self.set_flag(FLAG_NEGATIVE, (self.acc & 0x80) != 0);
    }

    // PHA - Push Accumulator
    fn pha(&mut self) {
        self.stack_push(self.acc);
    }

    // PHP - Push Processor Status
    fn php(&mut self) {
        // Break and Unused flags are set when pushed
        self.stack_push(self.sr | FLAG_BREAK_COMMAND | FLAG_UNUSED);
    }

    // PLA - Pull Accumulator
    fn pla(&mut self) {
        self.acc = self.stack_pull();
        self.set_flag(FLAG_ZERO, self.acc == 0);
        self.set_flag(FLAG_NEGATIVE, (self.acc & 0x80) != 0);
    }

    // PLP - Pull Processor Status
    fn plp(&mut self) {
        self.sr = self.stack_pull();
        // Break and Unused flags are ignored
        self.set_flag(FLAG_BREAK_COMMAND, false);
        self.set_flag(FLAG_UNUSED, false);
    }

    // ROL - Rotate Left
    fn rol(&mut self, value: u8) -> u8 {
        let old_carry = self.has_flag(FLAG_CARRY);
        self.set_flag(FLAG_CARRY, (value & 0x80) != 0);
        let mut result = value << 1;
        if old_carry {
            result |= 0x01;
        }
        self.set_flag(FLAG_ZERO, result == 0);
        self.set_flag(FLAG_NEGATIVE, (result & 0x80) != 0);
        result
    }

    // ROR - Rotate Right
    fn ror(&mut self, value: u8) -> u8 {
        let old_carry = self.has_flag(FLAG_CARRY);
        self.set_flag(FLAG_CARRY, (value & 0x01) != 0);
        let mut result = value >> 1;
        if old_carry {
            result |= 0x80;
        }
        self.set_flag(FLAG_ZERO, result == 0);
        self.set_flag(FLAG_NEGATIVE, (result & 0x80) != 0);
        result
    }

    // RTI - Return from Interrupt
    fn rti(&mut self) {
        self.sr = self.stack_pull();
        self.set_flag(FLAG_BREAK_COMMAND, false);
        self.set_flag(FLAG_UNUSED, false);
        // Pull PC (low, then high)
        let pcl = self.stack_pull() as u16;
        let pch = self.stack_pull() as u16;
        self.pc = (pch << 8) | pcl;
    }

}

#[derive(Debug, Error)]
pub enum MyTickError {
    #[error("Unknown Instruction: {0}")]
    UnknownInstruction(String),
}

// JSR
const OPCODE_JSR_ABSOLUTE: u8 = 0x20;

// LDA
const OPCODE_LDA_IMMEDIATE: u8 = 0xA9;
const OPCODE_LDA_ZEROPAGE: u8 = 0xA5;
const OPCODE_LDA_ZEROPAGE_X: u8 = 0xB5;
const OPCODE_LDA_ABSOLUTE: u8 = 0xAD;
const OPCODE_LDA_ABSOLUTE_X: u8 = 0xBD;
const OPCODE_LDA_ABSOLUTE_Y: u8 = 0xB9;
const OPCODE_LDA_INDIRECT_X: u8 = 0xA1;
const OPCODE_LDA_INDIRECT_Y: u8 = 0xB1;

// LDX
const OPCODE_LDX_IMMEDIATE: u8 = 0xA2;
const OPCODE_LDX_ZEROPAGE: u8 = 0xA6;
const OPCODE_LDX_ZEROPAGE_Y: u8 = 0xB6;
const OPCODE_LDX_ABSOLUTE: u8 = 0xAE;
const OPCODE_LDX_ABSOLUTE_Y: u8 = 0xBE;

// LDY
const OPCODE_LDY_IMMEDIATE: u8 = 0xA0;
const OPCODE_LDY_ZEROPAGE: u8 = 0xA4;
const OPCODE_LDY_ZEROPAGE_X: u8 = 0xB4;
const OPCODE_LDY_ABSOLUTE: u8 = 0xAC;
const OPCODE_LDY_ABSOLUTE_X: u8 = 0xBC;

// LSR
const OPCODE_LSR_ACCUMULATOR: u8 = 0x4A;
const OPCODE_LSR_ZEROPAGE: u8 = 0x46;
const OPCODE_LSR_ZEROPAGE_X: u8 = 0x56;
const OPCODE_LSR_ABSOLUTE: u8 = 0x4E;
const OPCODE_LSR_ABSOLUTE_X: u8 = 0x5E;

// NOP
const OPCODE_NOP: u8 = 0xEA;

// ORA
const OPCODE_ORA_IMMEDIATE: u8 = 0x09;
const OPCODE_ORA_ZEROPAGE: u8 = 0x05;
const OPCODE_ORA_ZEROPAGE_X: u8 = 0x15;
const OPCODE_ORA_ABSOLUTE: u8 = 0x0D;
const OPCODE_ORA_ABSOLUTE_X: u8 = 0x1D;
const OPCODE_ORA_ABSOLUTE_Y: u8 = 0x19;
const OPCODE_ORA_INDIRECT_X: u8 = 0x01;
const OPCODE_ORA_INDIRECT_Y: u8 = 0x11;

// STACK (PHA, PHP, PLA, PLP)
const OPCODE_PHA: u8 = 0x48;
const OPCODE_PHP: u8 = 0x08;
const OPCODE_PLA: u8 = 0x68;
const OPCODE_PLP: u8 = 0x28;

// ROL
const OPCODE_ROL_ACCUMULATOR: u8 = 0x2A;
const OPCODE_ROL_ZEROPAGE: u8 = 0x26;
const OPCODE_ROL_ZEROPAGE_X: u8 = 0x36;
const OPCODE_ROL_ABSOLUTE: u8 = 0x2E;
const OPCODE_ROL_ABSOLUTE_X: u8 = 0x3E;

// ROR
const OPCODE_ROR_ACCUMULATOR: u8 = 0x6A;
const OPCODE_ROR_ZEROPAGE: u8 = 0x66;
const OPCODE_ROR_ZEROPAGE_X: u8 = 0x76;
const OPCODE_ROR_ABSOLUTE: u8 = 0x6E;
const OPCODE_ROR_ABSOLUTE_X: u8 = 0x7E;

// RTI
const OPCODE_RTI: u8 = 0x40;


/// See docs of `Cpu` for explanations of each function
impl Cpu for MyCpu {
    type TickError = MyTickError;

    fn tick(&mut self, _ppu: &mut Ppu) -> Result<(), MyTickError> {
        let opcode = self.next_byte();
        match opcode {
            // JSR
            OPCODE_JSR_ABSOLUTE => self.jsr(),

            // LDA
            OPCODE_LDA_IMMEDIATE => { let value = self.get_immediate_value(); self.lda(value); }
            OPCODE_LDA_ZEROPAGE => { let value = self.get_zeropage_value(0); self.lda(value); }
            OPCODE_LDA_ZEROPAGE_X => { let value = self.get_zeropage_value(self.x); self.lda(value); }
            OPCODE_LDA_ABSOLUTE => { let value = self.get_absolute_value(0); self.lda(value); }
            OPCODE_LDA_ABSOLUTE_X => { let value = self.get_absolute_value(self.x); self.lda(value); }
            OPCODE_LDA_ABSOLUTE_Y => { let value = self.get_absolute_value(self.y); self.lda(value); }
            OPCODE_LDA_INDIRECT_X => { let value = self.get_indirect_value(self.x); self.lda(value); }
            OPCODE_LDA_INDIRECT_Y => { let value = self.get_indirect_value(self.y); self.lda(value); }

            // LDX
            OPCODE_LDX_IMMEDIATE => { let value = self.get_immediate_value(); self.ldx(value); }
            OPCODE_LDX_ZEROPAGE => { let value = self.get_zeropage_value(0); self.ldx(value); }
            OPCODE_LDX_ZEROPAGE_Y => { let value = self.get_zeropage_value(self.y); self.ldx(value); }
            OPCODE_LDX_ABSOLUTE => { let value = self.get_absolute_value(0); self.ldx(value); }
            OPCODE_LDX_ABSOLUTE_Y => { let value = self.get_absolute_value(self.y); self.ldx(value); }

            // LDY
            OPCODE_LDY_IMMEDIATE => { let value = self.get_immediate_value(); self.ldy(value); }
            OPCODE_LDY_ZEROPAGE => { let value = self.get_zeropage_value(0); self.ldy(value); }
            OPCODE_LDY_ZEROPAGE_X => { let value = self.get_zeropage_value(self.x); self.ldy(value); }
            OPCODE_LDY_ABSOLUTE => { let value = self.get_absolute_value(0); self.ldy(value); }
            OPCODE_LDY_ABSOLUTE_X => { let value = self.get_absolute_value(self.x); self.ldy(value); }

            // LSR
            OPCODE_LSR_ACCUMULATOR => self.acc = self.lsr(self.acc),
            OPCODE_LSR_ZEROPAGE => {
                let addr = self.get_zeropage_address(0);
                let value = self.memory_read(addr);
                let result = self.lsr(value);
                self.memory_write(addr, result);
            }
            OPCODE_LSR_ZEROPAGE_X => {
                let addr = self.get_zeropage_address(self.x);
                let value = self.memory_read(addr);
                let result = self.lsr(value);
                self.memory_write(addr, result);
            }
            OPCODE_LSR_ABSOLUTE => {
                let addr = self.get_absolute_address(0);
                let value = self.memory_read(addr);
                let result = self.lsr(value);
                self.memory_write(addr, result);
            }
            OPCODE_LSR_ABSOLUTE_X => {
                let addr = self.get_absolute_address(self.x);
                let value = self.memory_read(addr);
                let result = self.lsr(value);
                self.memory_write(addr, result);
            }

            // NOP
            OPCODE_NOP => { /* No operation */ }

            // ORA
            OPCODE_ORA_IMMEDIATE => { let value = self.get_immediate_value(); self.ora(value); }
            OPCODE_ORA_ZEROPAGE => { let value = self.get_zeropage_value(0); self.ora(value); }
            OPCODE_ORA_ZEROPAGE_X => { let value = self.get_zeropage_value(self.x); self.ora(value); }
            OPCODE_ORA_ABSOLUTE => { let value = self.get_absolute_value(0); self.ora(value); }
            OPCODE_ORA_ABSOLUTE_X => { let value = self.get_absolute_value(self.x); self.ora(value); }
            OPCODE_ORA_ABSOLUTE_Y => { let value = self.get_absolute_value(self.y); self.ora(value); }
            OPCODE_ORA_INDIRECT_X => { let value = self.get_indirect_value(self.x); self.ora(value); }
            OPCODE_ORA_INDIRECT_Y => { let value = self.get_indirect_value(self.y); self.ora(value); }

            // STACK
            OPCODE_PHA => self.pha(),
            OPCODE_PHP => self.php(),
            OPCODE_PLA => self.pla(),
            OPCODE_PLP => self.plp(),

            // ROL
            OPCODE_ROL_ACCUMULATOR => self.acc = self.rol(self.acc),
            OPCODE_ROL_ZEROPAGE => {
                let addr = self.get_zeropage_address(0);
                let value = self.memory_read(addr);
                let result = self.rol(value);
                self.memory_write(addr, result);
            }
            OPCODE_ROL_ZEROPAGE_X => {
                let addr = self.get_zeropage_address(self.x);
                let value = self.memory_read(addr);
                let result = self.rol(value);
                self.memory_write(addr, result);
            }
            OPCODE_ROL_ABSOLUTE => {
                let addr = self.get_absolute_address(0);
                let value = self.memory_read(addr);
                let result = self.rol(value);
                self.memory_write(addr, result);
            }
            OPCODE_ROL_ABSOLUTE_X => {
                let addr = self.get_absolute_address(self.x);
                let value = self.memory_read(addr);
                let result = self.rol(value);
                self.memory_write(addr, result);
            }

            // ROR
            OPCODE_ROR_ACCUMULATOR => self.acc = self.ror(self.acc),
            OPCODE_ROR_ZEROPAGE => {
                let addr = self.get_zeropage_address(0);
                let value = self.memory_read(addr);
                let result = self.ror(value);
                self.memory_write(addr, result);
            }
            OPCODE_ROR_ZEROPAGE_X => {
                let addr = self.get_zeropage_address(self.x);
                let value = self.memory_read(addr);
                let result = self.ror(value);
                self.memory_write(addr, result);
            }
            OPCODE_ROR_ABSOLUTE => {
                let addr = self.get_absolute_address(0);
                let value = self.memory_read(addr);
                let result = self.ror(value);
                self.memory_write(addr, result);
            }
            OPCODE_ROR_ABSOLUTE_X => {
                let addr = self.get_absolute_address(self.x);
                let value = self.memory_read(addr);
                let result = self.ror(value);
                self.memory_write(addr, result);
            }

            // RTI
            OPCODE_RTI => self.rti(),

            _ => Err(MyTickError::UnknownInstruction(opcode.to_string())),
        }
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
        todo!()
    }

    fn set_program_counter(&mut self, _value: u16) {
        todo!()
    }

    fn memory_read(&self, _address: u16) -> u8 {
        todo!()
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
