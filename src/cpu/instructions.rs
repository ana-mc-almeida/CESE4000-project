use super::flags::FLAG_CARRY;
use super::MyCpu;

impl MyCpu {
    fn read(&self, address: u16) -> u8 {
        // TODO: this is just a simple implementation
        self.memory[address as usize]
    }

    fn write(&mut self, address: u16, data: u8) {
        // TODO: this is just a simple implementation
        self.memory[address as usize] = data;
    }

    pub fn next_byte(&mut self) -> u8 {
        let byte = self.read(self.pc);
        self.pc = self.pc.wrapping_add(1);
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

    ///Stack Page  0x100 - 0x1FF
    ///SP default value is 0xFF and with every pull/pop it is incremented.
    ///First increment the SP to point to the last used memory and then read the value at address 0x100+SP
    ///SP now already points to the next empty slot.
    ///Use wrapping_add and wrapping_sub to achieve the wrapping behaviour of the stack
    fn stack_pull(&mut self) -> u8 {
        self.sp = self.sp.wrapping_add(1);
        let addr = 0x0100 + self.sp as u16;
        self.memory[addr as usize]
    }

    ///Stack Page  0x100 - 0x1FF
    ///SP default value is 0xFF and with every push it is decremented.
    ///First push the value to address 0x100+SP and then decrement the SP so that it points to the next empty slot.
    ///Use wrapping_add and wrapping_sub to achieve the wrapping behaviour of the stack
    fn stack_push(&mut self, value: u8) {
        let addr = 0x0100 + self.sp as u16;
        self.memory[addr as usize] = value;
        self.sp = self.sp.wrapping_sub(1);
    }

    // Instruction implementations

    // Addressing mode value getters
    fn get_immediate_value(&mut self) -> u8 {
        self.next_byte()
    }

    fn get_zeropage_value(&mut self) -> (u8, u16) {
        let address = self.next_byte() as u16;
        (self.read(address), address)
    }

    fn get_zeropage_x_value(&mut self) -> (u8, u16) {
        let address = self.next_byte().wrapping_add(self.x) as u16;
        (self.read(address), address)
    }

    fn get_zeropage_y_value(&mut self) -> (u8, u16) {
        let address = self.next_byte().wrapping_add(self.y) as u16;
        (self.read(address), address)
    }

    fn get_absolute_value(&mut self) -> (u8, u16) {
        let address = self.next_word();
        (self.read(address), address)
    }

    fn get_absolute_x_value(&mut self) -> (u8, u16) {
        let base_address = self.next_word();
        let address = base_address.wrapping_add(self.x as u16);
        (self.read(address), address)
    }

    fn get_absolute_y_value(&mut self) -> (u8, u16) {
        let base_address = self.next_word();
        let address = base_address.wrapping_add(self.y as u16);
        (self.read(address), address)
    }

    fn get_indirect_x_value(&mut self) -> (u8, u16) {
        let temporary_address = self.next_byte().wrapping_add(self.x);
        let address = self.fetch_word(temporary_address as u16);
        (self.read(address), address)
    }

    fn get_indirect_y_value(&mut self) -> (u8, u16) {
        let zero_page_address = self.next_byte();
        let base_address = self.fetch_word(zero_page_address as u16);
        let address = base_address.wrapping_add(self.y as u16);
        (self.read(address), address)
    }

    // EOR - Exclusive-OR Memory with Accumulator
    pub fn eor_immediate(&mut self) {
        let value = self.get_immediate_value();
        self.acc ^= value;
        self.set_zero_and_negative_flags(self.acc);
    }

    pub fn eor_zeropage(&mut self) {
        let (value, _) = self.get_zeropage_value();
        self.acc ^= value;
        self.set_zero_and_negative_flags(self.acc);
    }

    pub fn eor_zeropage_x(&mut self) {
        let (value, _) = self.get_zeropage_x_value();
        self.acc ^= value;
        self.set_zero_and_negative_flags(self.acc);
    }

    pub fn eor_absolute(&mut self) {
        let (value, _) = self.get_absolute_value();
        self.acc ^= value;
        self.set_zero_and_negative_flags(self.acc);
    }

    pub fn eor_absolute_x(&mut self) {
        let (value, _) = self.get_absolute_x_value();
        self.acc ^= value;
        self.set_zero_and_negative_flags(self.acc);
    }

    pub fn eor_absolute_y(&mut self) {
        let (value, _) = self.get_absolute_y_value();
        self.acc ^= value;
        self.set_zero_and_negative_flags(self.acc);
    }

    pub fn eor_indirect_x(&mut self) {
        let (value, _) = self.get_indirect_x_value();
        self.acc ^= value;
        self.set_zero_and_negative_flags(self.acc);
    }

    pub fn eor_indirect_y(&mut self) {
        let (value, _) = self.get_indirect_y_value();
        self.acc ^= value;
        self.set_zero_and_negative_flags(self.acc);
    }

    // INC - Increment Memory by One
    pub fn inc_zeropage(&mut self) {
        let (value, address) = self.get_zeropage_value();
        self.write(address, value.wrapping_add(1));
    }

    pub fn inc_zeropage_x(&mut self) {
        let (value, address) = self.get_zeropage_x_value();
        self.write(address, value.wrapping_add(1));
    }

    pub fn inc_absolute(&mut self) {
        let (value, address) = self.get_absolute_value();
        self.write(address, value.wrapping_add(1));
    }

    pub fn inc_absolute_x(&mut self) {
        let (value, address) = self.get_absolute_x_value();
        self.write(address, value.wrapping_add(1));
    }

    // INX - Increment X Register by One
    pub fn inx(&mut self) {
        self.x = self.x.wrapping_add(1);
        self.set_zero_and_negative_flags(self.x);
    }

    // INY - Increment Y Register by One
    pub fn iny(&mut self) {
        self.y = self.y.wrapping_add(1);
        self.set_zero_and_negative_flags(self.y);
    }

    // JMP - Jump to New Location
    pub fn jmp_absolute(&mut self) {
        let address = self.next_word();
        self.pc = address;
    }

    pub fn jmp_indirect(&mut self) {
        let pointer = self.next_word();
        let address = self.fetch_word(pointer);
        self.pc = address;
    }

    // JSR - Jump to New Location Saving Return addressess
    pub fn jsr(&mut self) {
        let address = self.next_word();
        let return_address = self.pc.wrapping_sub(1);
        let low_byte = (return_address & 0xFF) as u8;
        let high_byte = (return_address >> 8) as u8;
        self.stack_push(high_byte);
        self.stack_push(low_byte);
        self.pc = address;
    }

    // LDA - Load Accumulator with Memory
    pub fn lda_immediate(&mut self) {
        let value = self.get_immediate_value();
        self.acc = value;
        self.set_zero_and_negative_flags(self.acc);
    }

    pub fn lda_zeropage(&mut self) {
        let (value, _) = self.get_zeropage_value();
        self.acc = value;
        self.set_zero_and_negative_flags(self.acc);
    }

    pub fn lda_zeropage_x(&mut self) {
        let (value, _) = self.get_zeropage_x_value();
        self.acc = value;
        self.set_zero_and_negative_flags(self.acc);
    }

    pub fn lda_absolute(&mut self) {
        let (value, _) = self.get_absolute_value();
        self.acc = value;
        self.set_zero_and_negative_flags(self.acc);
    }

    pub fn lda_absolute_x(&mut self) {
        let (value, _) = self.get_absolute_x_value();
        self.acc = value;
        self.set_zero_and_negative_flags(self.acc);
    }

    pub fn lda_absolute_y(&mut self) {
        let (value, _) = self.get_absolute_y_value();
        self.acc = value;
        self.set_zero_and_negative_flags(self.acc);
    }

    pub fn lda_indirect_x(&mut self) {
        let (value, _) = self.get_indirect_x_value();
        self.acc = value;
        self.set_zero_and_negative_flags(self.acc);
    }

    pub fn lda_indirect_y(&mut self) {
        let (value, _) = self.get_indirect_y_value();
        self.acc = value;
        self.set_zero_and_negative_flags(self.acc);
    }

    // LDX - Load X Register
    pub fn ldx_immediate(&mut self) {
        let value = self.get_immediate_value();
        self.x = value;
        self.set_zero_and_negative_flags(self.x);
    }

    pub fn ldx_zeropage(&mut self) {
        let (value, _) = self.get_zeropage_value();
        self.x = value;
        self.set_zero_and_negative_flags(self.x);
    }

    pub fn ldx_zeropage_y(&mut self) {
        let (value, _) = self.get_zeropage_y_value();
        self.x = value;
        self.set_zero_and_negative_flags(self.x);
    }

    pub fn ldx_absolute(&mut self) {
        let (value, _) = self.get_absolute_value();
        self.x = value;
        self.set_zero_and_negative_flags(self.x);
    }

    pub fn ldx_absolute_y(&mut self) {
        let (value, _) = self.get_absolute_y_value();
        self.x = value;
        self.set_zero_and_negative_flags(self.x);
    }

    // LDY - Load Y Register
    pub fn ldy_immediate(&mut self) {
        let value = self.get_immediate_value();
        self.y = value;
        self.set_zero_and_negative_flags(self.y);
    }

    pub fn ldy_zeropage(&mut self) {
        let (value, _) = self.get_zeropage_value();
        self.y = value;
        self.set_zero_and_negative_flags(self.y);
    }

    pub fn ldy_zeropage_x(&mut self) {
        let (value, _) = self.get_zeropage_x_value();
        self.y = value;
        self.set_zero_and_negative_flags(self.y);
    }

    pub fn ldy_absolute(&mut self) {
        let (value, _) = self.get_absolute_value();
        self.y = value;
        self.set_zero_and_negative_flags(self.y);
    }

    pub fn ldy_absolute_x(&mut self) {
        let (value, _) = self.get_absolute_x_value();
        self.y = value;
        self.set_zero_and_negative_flags(self.y);
    }

    // LSR - Shift One Bit Right (Memory or Accumulator)
    pub fn lsr_accumulator(&mut self) {
        self.set_flag(FLAG_CARRY, self.acc & 0x01 != 0);
        self.acc >>= 1;
        self.set_zero_and_negative_flags(self.acc);
    }

    pub fn lsr_zeropage(&mut self) {
        let (mut value, address) = self.get_zeropage_value();
        self.set_flag(FLAG_CARRY, value & 0x01 != 0);
        value >>= 1;
        self.write(address, value);
        self.set_zero_and_negative_flags(value);
    }

    pub fn lsr_zeropage_x(&mut self) {
        let (mut value, address) = self.get_zeropage_x_value();
        self.set_flag(FLAG_CARRY, value & 0x01 != 0);
        value >>= 1;
        self.write(address, value);
        self.set_zero_and_negative_flags(value);
    }

    pub fn lsr_absolute(&mut self) {
        let (mut value, address) = self.get_absolute_value();
        self.set_flag(FLAG_CARRY, value & 0x01 != 0);
        value >>= 1;
        self.write(address, value);
        self.set_zero_and_negative_flags(value);
    }

    pub fn lsr_absolute_x(&mut self) {
        let (mut value, address) = self.get_absolute_x_value();
        self.set_flag(FLAG_CARRY, value & 0x01 != 0);
        value >>= 1;
        self.write(address, value);
        self.set_zero_and_negative_flags(value);
    }

    // ORA - OR Memory with Accumulator
    pub fn ora_immediate(&mut self) {
        let value = self.get_immediate_value();
        self.acc |= value;
        self.set_zero_and_negative_flags(self.acc);
    }

    pub fn ora_zeropage(&mut self) {
        let (value, _) = self.get_zeropage_value();
        self.acc |= value;
        self.set_zero_and_negative_flags(self.acc);
    }

    pub fn ora_zeropage_x(&mut self) {
        let (value, _) = self.get_zeropage_x_value();
        self.acc |= value;
        self.set_zero_and_negative_flags(self.acc);
    }

    pub fn ora_absolute(&mut self) {
        let (value, _) = self.get_absolute_value();
        self.acc |= value;
        self.set_zero_and_negative_flags(self.acc);
    }

    pub fn ora_absolute_x(&mut self) {
        let (value, _) = self.get_absolute_x_value();
        self.acc |= value;
        self.set_zero_and_negative_flags(self.acc);
    }

    pub fn ora_absolute_y(&mut self) {
        let (value, _) = self.get_absolute_y_value();
        self.acc |= value;
        self.set_zero_and_negative_flags(self.acc);
    }

    pub fn ora_indirect_x(&mut self) {
        let (value, _) = self.get_indirect_x_value();
        self.acc |= value;
        self.set_zero_and_negative_flags(self.acc);
    }

    pub fn ora_indirect_y(&mut self) {
        let (value, _) = self.get_indirect_y_value();
        self.acc |= value;
        self.set_zero_and_negative_flags(self.acc);
    }

    // PHA - Push Accumulator on Stack
    pub fn pha(&mut self) {
        self.stack_push(self.acc);
        self.set_zero_and_negative_flags(self.acc);
    }

    // PHP - Push Processor Status on Stack
    pub fn php(&mut self) {
        self.stack_push(self.sr);
        self.set_zero_and_negative_flags(self.sr);
    }
}
