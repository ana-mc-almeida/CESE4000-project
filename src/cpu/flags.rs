use super::MyCpu;

pub const FLAG_CARRY: u8 = 0b0000_0001; // Bit 0 - C
pub const FLAG_ZERO: u8 = 0b0000_0010; // Bit 1 - Z
pub const FLAG_INTERRUPT_DISABLE: u8 = 0b0000_0100; // Bit 2 - I
pub const FLAG_DECIMAL_MODE: u8 = 0b0000_1000; // Bit 3 - D
pub const FLAG_BREAK_COMMAND: u8 = 0b0001_0000; // Bit 4 - B
pub const FLAG_UNUSED: u8 = 0b0010_0000; // Bit 5 - U
pub const FLAG_OVERFLOW: u8 = 0b0100_0000; // Bit 6 - V
pub const FLAG_NEGATIVE: u8 = 0b1000_0000; // Bit 7 - N

/// Helper Methods for setting and getting the CPU Status Register Flags
impl MyCpu {
    pub fn set_flag(&mut self, flag: u8, value: bool) {
        if value {
            // OR opperator -> sets the flag without changing other flags
            self.sr |= flag;
        } else {
            // AND with the inverse of the flag -> clears the flag without chanigng othe flags
            self.sr &= !flag;
        }
    }

    pub fn has_flag(&self, flag: u8) -> bool {
        self.sr & flag == flag
    }

    pub fn set_zero_flag(&mut self, value: u8) {
        if value == 0 {
            self.set_flag(FLAG_ZERO, true);
        } else {
            self.set_flag(FLAG_ZERO, false);
        }
    }

    pub fn set_negative_flag(&mut self, value: u8) {
        if value & 0b1000_0000 != 0 {
            self.set_flag(FLAG_NEGATIVE, true);
        } else {
            self.set_flag(FLAG_NEGATIVE, false);
        }
    }

    pub fn set_zero_and_negative_flags(&mut self, value: u8) {
        self.set_zero_flag(value);
        self.set_negative_flag(value);
    }

    pub fn get_carry_flag(&mut self) -> bool {
        self.sr & FLAG_CARRY == FLAG_CARRY
    }
}
