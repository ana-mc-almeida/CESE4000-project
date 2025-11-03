use tudelft_nes_ppu::{Buttons, Ppu};

pub struct Joystick {
    button_states: Buttons,
    button_index: u8,
    strobe: bool, // True -> Strobe on -> Reset button index to A | False -> Strobe off -> Increment button index on read
}
#[allow(clippy::derivable_impls)]
impl Default for Joystick {
    fn default() -> Self {
        Self {
            button_states: Buttons::default(),
            button_index: 0,
            strobe: false,
        }
    }
}

impl Joystick {
    /// Function to update the state of joypad from PPU to struct Joystick
    pub fn update_state(&mut self, ppu: &Ppu) {
        self.button_states = ppu.get_joypad_state();
    }
    /// Function to write to the joystick register 0x4016
    pub fn write(&mut self, value: u8) {
        self.strobe = (value & 0x01) == 1;
        if self.strobe {
            self.button_index = 0;
        }
    }
    /// Function to read from the joystick register 0x4016
    pub fn read(&mut self) -> u8 {
        let button_value = self.button_states.get_by_index(self.button_index) as u8;
        if !self.strobe {
            if self.button_index == 7 {
                self.button_index = 8;
            } else {
                self.button_index += 1;
            }
        }
        button_value
    }
}

#[cfg(test)]
// Unit Tests for Joystick Module to validate joystick read and write operations
mod tests {
    use super::*;
    use tudelft_nes_ppu::Buttons;

    #[test]
    fn test_joystick_read() {
        let mut joystick = Joystick::default();
        let buttons_values = [
            false, // A
            true,  // B
            true,  // Select
            false, // Start
            true,  // Up
            true,  // Down
            false, // Left
            false, // Right
        ];
        joystick.button_states = Buttons {
            a: buttons_values[0],
            b: buttons_values[1],
            select: buttons_values[2],
            start: buttons_values[3],
            up: buttons_values[4],
            down: buttons_values[5],
            left: buttons_values[6],
            right: buttons_values[7],
        };

        for (_, &expected) in buttons_values.iter().enumerate() {
            let value = joystick.read();
            assert_eq!(value, expected as u8);
        }
    }

    #[test]
    fn test_joystick_write() {
        let mut joystick = Joystick::default();

        assert!(!joystick.strobe);

        joystick.write(0x01);
        assert!(joystick.strobe);
    }
}
