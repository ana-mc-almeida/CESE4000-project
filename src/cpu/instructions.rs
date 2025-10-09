use crate::cpu::flags::{
    FLAG_BREAK_COMMAND, FLAG_DECIMAL_MODE, FLAG_INTERRUPT_DISABLE, FLAG_NEGATIVE, FLAG_OVERFLOW,
    FLAG_UNUSED, FLAG_ZERO,
};

use super::flags::FLAG_CARRY;
use super::MyCpu;
impl MyCpu {
    fn read(&self, address: u16) -> u8 {
        // TODO: this is just a simple implementation
        if address < 0x2000 {
            self.memory[(address & 0x7FF) as usize]
        } else {
            self.memory[address as usize]
        }
    }

    fn write(&mut self, address: u16, data: u8) {
        // TODO: this is just a simple implementation
        if address < 0x2000 {
            self.memory[(address & 0x7FF) as usize] = data;
        } else {
            self.memory[address as usize] = data;
        }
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

    fn branch_if_relative(&mut self, should_branch: bool) {
        let relative_offset = self.next_byte();
        self.cycles += 2;

        if should_branch {
            self.cycles += 1;
            self.pc = self.pc.wrapping_add(relative_offset as i8 as i16 as u16);
        } else {
            self.cycles += 2;
        }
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
    pub fn get_immediate_value(&mut self) -> u8 {
        self.next_byte()
    }

    pub fn get_zeropage_value(&mut self) -> (u8, u16) {
        let address = self.next_byte() as u16;
        (self.read(address), address)
    }

    pub fn get_zeropage_x_value(&mut self) -> (u8, u16) {
        let address = self.next_byte().wrapping_add(self.x) as u16;
        (self.read(address), address)
    }

    pub fn get_zeropage_y_value(&mut self) -> (u8, u16) {
        let address = self.next_byte().wrapping_add(self.y) as u16;
        (self.read(address), address)
    }

    pub fn get_absolute_value(&mut self) -> (u8, u16) {
        let address = self.next_word();
        (self.read(address), address)
    }

    pub fn get_absolute_x_value(&mut self) -> (u8, u16) {
        let base_address = self.next_word();
        let address = base_address.wrapping_add(self.x as u16);
        (self.read(address), address)
    }

    pub fn get_absolute_y_value(&mut self) -> (u8, u16) {
        let base_address = self.next_word();
        let address = base_address.wrapping_add(self.y as u16);
        (self.read(address), address)
    }

    pub fn get_indirect_x_value(&mut self) -> (u8, u16) {
        let temporary_address = self.next_byte().wrapping_add(self.x);
        let address = self.fetch_word(temporary_address as u16);
        (self.read(address), address)
    }

    pub fn get_indirect_y_value(&mut self) -> (u8, u16) {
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
    /// Return from Subroutine Instruction - Opcode 0x60 | Addressing Mode - Implied | Bytes - 1 | Cycles - 6
    /// Pull the address from stack and assign to pc.
    pub fn rts(&mut self) {
        let low_byte = self.stack_pull();
        let high_byte = self.stack_pull();
        let target_addr = u16::from_le_bytes([low_byte, high_byte]);
        self.cycles += 6;
        self.pc = target_addr + 1;
    }
    /// Set Carry Flag Instruction - Opcode 0x38 | Addressing Mode - Implied | Bytes - 1 | Cycles - 2
    /// Set the carry flag(bit 0) in Status Register to 1.
    pub fn sec(&mut self) {
        self.set_flag(FLAG_CARRY, true);
        self.cycles += 2;
    }
    /// Set Decimal Flag Instruction - Opcode 0xF8 | Addressing Mode - Implied | Bytes - 1 | Cycles - 2
    /// Set the decimal flag (bit 3) in Status Register to 1.
    pub fn sed(&mut self) {
        self.set_flag(FLAG_DECIMAL_MODE, true);
        self.cycles += 2;
    }
    /// Set Interrupt Disable Instruction - Opcode 0x78 | Addressing Mode - Implied | Bytes - 1 | Cycles - 2
    /// Set the Interrupt flag (bit 2) in Status Register to 1.
    pub fn sei(&mut self) {
        self.set_flag(FLAG_INTERRUPT_DISABLE, true);
        self.cycles += 2;
    }
    /// Transfer accumulator to X - Opcode 0xAA | Addressing Mode - Implied | Bytes - 1| Cycles - 2
    /// Transfer the value in accumulator to special register X and update status register if the value is negative or zero
    pub fn tax(&mut self) {
        self.x = self.acc;
        self.set_zero_and_negative_flags(self.x);
        self.cycles += 2;
    }
    /// Transfer accumulator to Y - Opcode 0xA8 | Addressing Mode - Implied | Bytes - 1| Cycles - 2
    /// Transfer the value in accumulator to special register Y and update status register if the value is negative or zero
    pub fn tay(&mut self) {
        self.y = self.acc;
        self.set_zero_and_negative_flags(self.y);
        self.cycles += 2;
    }
    /// Transfer stack pointer to X - Opcode 0xBA | Addressing Mode - Implied | Bytes - 1| Cycles - 2
    /// Transfer the value in stack pointer to special register X and update status register if the value is negative or zero
    pub fn tsx(&mut self) {
        self.x = self.sp;
        self.set_zero_and_negative_flags(self.x);
        self.cycles += 2;
    }
    /// Transfer  value in X to accumulator - Opcode 0x8A | Addressing Mode - Implied | Bytes - 1| Cycles - 2
    /// Transfer the value in special register X to accumulator and update status register if the value is negative or zero
    pub fn txa(&mut self) {
        self.acc = self.x;
        self.set_zero_and_negative_flags(self.acc);
        self.cycles += 2;
    }
    /// Transfer  value in X to stack pointer - Opcode 0x9A | Addressing Mode - Implied | Bytes - 1| Cycles - 2
    /// Transfer the value in special register X to stack pointer
    pub fn txs(&mut self) {
        self.sp = self.x;
        self.cycles += 2;
    }
    /// Transfer  value in Y to accumulator - Opcode 0x98 | Addressing Mode - Implied | Bytes - 1| Cycles - 2
    /// Transfer the value in special register Y to accumulator and update status register if the value is negative or zero
    pub fn tya(&mut self) {
        self.acc = self.y;
        self.set_zero_and_negative_flags(self.acc);
        self.cycles += 2;
    }
    /// Store value in X to Memory  - Opcode 0x86 | Addressing Mode - Zero Page | Bytes - 2| Cycles - 3
    /// Store the value in special register X to memory
    pub fn stx_zeropage(&mut self) {
        let (_, addr) = self.get_zeropage_value();
        self.write(addr, self.x);
        self.cycles += 3;
    }
    /// Store value in X to Memory  - Opcode 0x96 | Addressing Mode - Zero Page, Y indexed| Bytes - 2| Cycles - 4
    /// Store the value in special register X to memory
    pub fn stx_zeropage_yindexed(&mut self) {
        let (_, addr) = self.get_zeropage_y_value();
        self.write(addr, self.x);
        self.cycles += 4;
    }
    /// Store value in X to Memory  - Opcode 0x8E | Addressing Mode - Absolute | Bytes - 3| Cycles - 4
    /// Store the value in special register X to memory
    pub fn stx_absolute(&mut self) {
        let (_, addr) = self.get_absolute_value();
        self.write(addr, self.x);
        self.cycles += 4;
    }
    /// Store value in Y to Memory  - Opcode 0x84 | Addressing Mode - Zero Page | Bytes - 2| Cycles - 3
    /// Store the value in special register Y to memory
    pub fn sty_zeropage(&mut self) {
        let (_, addr) = self.get_zeropage_value();
        self.write(addr, self.y);
        self.cycles += 3;
    }
    /// Store value in Y to Memory  - Opcode 0x94 | Addressing Mode - Zero Page, X indexed| Bytes - 2| Cycles - 4
    /// Store the value in special register Y to memory
    pub fn sty_zeropage_xindexed(&mut self) {
        let (_, addr) = self.get_zeropage_x_value();
        self.write(addr as u16, self.y);
        self.cycles += 4;
    }
    /// Store value in Y to Memory  - Opcode 0x8C | Addressing Mode - Absolute | Bytes - 3| Cycles - 4
    /// Store the value in special register X to memory
    pub fn sty_absolute(&mut self) {
        let (_, addr) = self.get_absolute_value();
        self.write(addr, self.y);
        self.cycles += 4;
    }
    /// Store accumulator in Memory - Opcode 0x85 | Addressing Mode - Zeropage | Bytes - 2 | Cycles - 3
    /// Store the value in accumulator to the memory address prescribed by operands
    pub fn sta_zeropage(&mut self) {
        let (_, addr) = self.get_zeropage_value();
        self.write(addr, self.acc);
        self.cycles += 3;
    }
    /// Store accumulator in Memory - Opcode 0x95 | Addressing Mode - Zeropage X indexed | Bytes - 2 | Cycles - 4
    /// Store the value in accumulator to the memory address prescribed by operands
    pub fn sta_zeropage_xindexed(&mut self) {
        let (_, addr) = self.get_zeropage_x_value();
        self.write(addr, self.acc);
        self.cycles += 4;
    }
    /// Store accumulator in Memory - Opcode 0x8D | Addressing Mode - Absolute | Bytes - 3 | Cycles - 4
    /// Store the value in accumulator to the memory address prescribed by operands
    pub fn sta_absolute(&mut self) {
        let (_, addr) = self.get_absolute_value();
        self.write(addr, self.acc);
        self.cycles += 4;
    }
    /// Store accumulator in Memory - Opcode 0x9D | Addressing Mode - Absolute, X indexed | Bytes - 3 | Cycles - 5
    /// Store the value in accumulator to the memory address prescribed by operands
    pub fn sta_absolute_xindexed(&mut self) {
        let (_, addr) = self.get_absolute_x_value();
        self.write(addr, self.acc);
        self.cycles += 5;
    }
    /// Store accumulator in Memory - Opcode 0x99 | Addressing Mode - Absolute, Y indexed | Bytes - 3 | Cycles - 5
    /// Store the value in accumulator to the memory address prescribed by operands
    pub fn sta_absolute_yindexed(&mut self) {
        let (_, addr) = self.get_absolute_y_value();
        self.write(addr, self.acc);
        self.cycles += 5;
    }
    /// Store accumulator in Memory - Opcode 0x81 | Addressing Mode - Indirect(X) | Bytes - 2 | Cycles - 6
    /// Store the value in accumulator to the memory address prescribed by operands
    pub fn sta_indirect_x(&mut self) {
        let (_, addr) = self.get_indirect_x_value();
        self.write(addr, self.acc);
        self.cycles += 6;
    }
    /// Store accumulator in Memory - Opcode 0x91 | Addressing Mode - Indirect (Y) | Bytes - 2 | Cycles - 6
    /// Store the value in accumulator to the memory address prescribed by operands
    pub fn sta_indirect_y(&mut self) {
        let (_, addr) = self.get_indirect_y_value();
        self.write(addr, self.acc);
        self.cycles += 6;
    }
    /// Subtract Memory + Borrow Carry from Accumulator - Opcode 0xE9 | Addressing Mode - Immediate | Bytes - 2 | Cycles - 2
    /// Subtract from the accumulator the value prescribed by the operand and the carry if borrow is present.
    /// Equivalent to A+~M+C where ~M is the ones complement
    pub fn sbc_immediate(&mut self) {
        let imm: u8 = self.get_immediate_value();
        let carry: u8 = if self.get_carry_flag() { 1 } else { 0 };
        let result: u16 = self.acc as u16 + !imm as u16 + carry as u16;
        self.set_flag(FLAG_CARRY, result > 0xFF);
        let overflow = (self.acc ^ (result as u8)) & (!imm ^ (result as u8)) & 0x80 != 0;
        self.set_flag(FLAG_OVERFLOW, overflow);
        self.set_zero_and_negative_flags(result as u8);
        self.acc = result as u8;
        self.cycles += 2;
    }
    /// Subtract Memory + Borrow Carry from Accumulator - Opcode 0xE5 | Addressing Mode - Zeropage | Bytes - 2 | Cycles - 3
    /// Subtract from the accumulator the value from memory from the address and the carry if borrow is present.
    /// Equivalent to A+~M+C where ~M is the ones complement
    pub fn sbc_zeropage(&mut self) {
        let (operand, _) = self.get_zeropage_value();
        let carry: u8 = if self.get_carry_flag() { 1 } else { 0 };
        let result: u16 = self.acc as u16 + !operand as u16 + carry as u16;
        self.set_flag(FLAG_CARRY, result > 0xFF);
        let overflow = (self.acc ^ (result as u8)) & (!operand ^ (result as u8)) & 0x80 != 0;
        self.set_flag(FLAG_OVERFLOW, overflow);
        self.set_zero_and_negative_flags(result as u8);
        self.acc = result as u8;
        self.cycles += 3;
    }
    /// Subtract Memory + Borrow Carry from Accumulator - Opcode 0xF5 | Addressing Mode - Zeropage_xindexed | Bytes - 2 | Cycles - 4
    /// Subtract from the accumulator the value prescribed by the operand and the carry if borrow is present.
    /// Equivalent to A+~M+C where ~M is the ones complement
    pub fn sbc_zeropage_xindexed(&mut self) {
        let (operand, _) = self.get_zeropage_x_value();
        let carry: u8 = if self.get_carry_flag() { 1 } else { 0 };
        let result: u16 = self.acc as u16 + !operand as u16 + carry as u16;
        self.set_flag(FLAG_CARRY, result > 0xFF);
        let overflow = (self.acc ^ (result as u8)) & (!operand ^ (result as u8)) & 0x80 != 0;
        self.set_flag(FLAG_OVERFLOW, overflow);
        self.set_zero_and_negative_flags(result as u8);
        self.acc = result as u8;
        self.cycles += 4;
    }
    /// Subtract Memory + Borrow Carry from Accumulator - Opcode 0xED | Addressing Mode - Absolute | Bytes - 3 | Cycles - 4
    /// Subtract from the accumulator the value prescribed by the operand and the carry if borrow is present.
    /// Equivalent to A+~M+C where ~M is the ones complement
    pub fn sbc_absolute(&mut self) {
        let (operand, _) = self.get_absolute_value();
        let carry: u8 = if self.get_carry_flag() { 1 } else { 0 };
        let result: u16 = self.acc as u16 + !operand as u16 + carry as u16;
        self.set_flag(FLAG_CARRY, result > 0xFF);
        let overflow = (self.acc ^ (result as u8)) & (!operand ^ (result as u8)) & 0x80 != 0;
        self.set_flag(FLAG_OVERFLOW, overflow);
        self.set_zero_and_negative_flags(result as u8);
        self.acc = result as u8;
        self.cycles += 4;
    }
    /// Subtract Memory + Borrow Carry from Accumulator - Opcode 0xFD | Addressing Mode - Absolute X indexed | Bytes - 3 | Cycles - 4*
    /// Subtract from the accumulator the value prescribed by the operand and the carry if borrow is present.
    /// Equivalent to A+~M+C where ~M is the ones complement
    pub fn sbc_absolute_xindexed(&mut self) {
        let (operand, _) = self.get_absolute_x_value();
        let carry: u8 = if self.get_carry_flag() { 1 } else { 0 };
        let result: u16 = self.acc as u16 + !operand as u16 + carry as u16;
        self.set_flag(FLAG_CARRY, result > 0xFF);
        let overflow = (self.acc ^ (result as u8)) & (!operand ^ (result as u8)) & 0x80 != 0;
        self.set_flag(FLAG_OVERFLOW, overflow);
        self.set_zero_and_negative_flags(result as u8);
        self.acc = result as u8;
        self.cycles += 4;
    }
    /// Subtract Memory + Borrow Carry from Accumulator - Opcode 0xF9 | Addressing Mode - Absolute Y indexed | Bytes - 3 | Cycles - 4*
    /// Subtract from the accumulator the value prescribed by the operand and the carry if borrow is present.
    /// Equivalent to A+~M+C where ~M is the ones complement
    pub fn sbc_absolute_yindexed(&mut self) {
        let (operand, _) = self.get_absolute_y_value();
        let carry: u8 = if self.get_carry_flag() { 1 } else { 0 };
        let result: u16 = self.acc as u16 + !operand as u16 + carry as u16;
        self.set_flag(FLAG_CARRY, result > 0xFF);
        let overflow = (self.acc ^ (result as u8)) & (!operand ^ (result as u8)) & 0x80 != 0;
        self.set_flag(FLAG_OVERFLOW, overflow);
        self.set_zero_and_negative_flags(result as u8);
        self.acc = result as u8;
        self.cycles += 4;
    }
    /// Subtract Memory + Borrow Carry from Accumulator - Opcode 0xE1 | Addressing Mode - Indirect X | Bytes - 2 | Cycles - 6
    /// Subtract from the accumulator the value prescribed by the operand and the carry if borrow is present.
    /// Equivalent to A+~M+C where ~M is the ones complement
    pub fn sbc_indirect_x(&mut self) {
        let (operand, _) = self.get_indirect_x_value();
        let carry: u8 = if self.get_carry_flag() { 1 } else { 0 };
        let result: u16 = self.acc as u16 + !operand as u16 + carry as u16;
        self.set_flag(FLAG_CARRY, result > 0xFF);
        let overflow = (self.acc ^ (result as u8)) & (!operand ^ (result as u8)) & 0x80 != 0;
        self.set_flag(FLAG_OVERFLOW, overflow);
        self.set_zero_and_negative_flags(result as u8);
        self.acc = result as u8;
        self.cycles += 6;
    }
    /// Subtract Memory + Borrow Carry from Accumulator - Opcode 0xF1 | Addressing Mode - Indirect Y | Bytes - 2 | Cycles - 5*
    /// Subtract from the accumulator the value prescribed by the operand and the carry if borrow is present.
    /// Equivalent to A+~M+C where ~M is the ones complement
    pub fn sbc_indirect_y(&mut self) {
        let (operand, _) = self.get_indirect_y_value();
        let carry: u8 = if self.get_carry_flag() { 1 } else { 0 };
        let result: u16 = self.acc as u16 + !operand as u16 + carry as u16;
        self.set_flag(FLAG_CARRY, result > 0xFF);
        let overflow = (self.acc ^ (result as u8)) & (!operand ^ (result as u8)) & 0x80 != 0;
        self.set_flag(FLAG_OVERFLOW, overflow);
        self.set_zero_and_negative_flags(result as u8);
        self.acc = result as u8;
        self.cycles += 5;
    }

    /// Add Memory to Accumulator with Carry
    pub fn adc(&mut self, value: u8) {
        let carry: u16 = if self.has_flag(FLAG_CARRY) { 1 } else { 0 };

        let sum: u16 = self.acc as u16 + value as u16 + carry;

        let result = sum as u8; // only the 8 last bits

        self.set_zero_and_negative_flags(result);

        // true if the sum is > 255
        self.set_flag(FLAG_CARRY, sum > 0xFF);

        // true if the sign bit of the result is different from the sign bit of the value
        self.set_flag(
            FLAG_OVERFLOW,
            (self.acc ^ result) & (value ^ result) & 0x80 != 0,
        );

        self.acc = result
    }

    /// AND - AND Memory with Accumulator
    pub fn and(&mut self, value: u8) {
        let result: u8 = self.acc & value;
        self.set_zero_and_negative_flags(result);
        self.acc = result
    }

    // ASL - Shift Left One Bit (Memory or Accumulator)

    /// ASL - Shift Left One Bit - Accumulator | 0x0A | 1 byte | 2 cycles
    pub fn asl_accumulator(&mut self) {
        // Set the carry flag as the last bit on the left side
        self.set_flag(FLAG_CARRY, self.acc & 0x80 == 0x80);
        let value = self.acc << 1;
        self.set_zero_and_negative_flags(value);
        self.acc = value;
        self.cycles += 2;
    }

    /// ASL - Shift Left One Bit - Memory
    pub fn asl_memory(&mut self, value: u8, addr: u16, cycles: u32) {
        self.set_flag(FLAG_CARRY, value & 0x80 == 0x80);
        let result = value << 1;
        self.set_zero_and_negative_flags(result);
        self.write(addr, result);
        self.cycles += cycles;
    }

    /// BCC - Branch on Carry Clear
    pub fn bcc(&mut self) {
        let is_carry_clear = !self.has_flag(FLAG_CARRY);
        self.branch_if_relative(is_carry_clear);
    }

    /// BCS - Branch on Carry Set
    pub fn bcs(&mut self) {
        let is_carry_set = self.has_flag(FLAG_CARRY);
        self.branch_if_relative(is_carry_set);
    }

    /// BEQ - Branch on Result Zero
    pub fn beq(&mut self) {
        let is_result_zero = self.has_flag(FLAG_ZERO);
        self.branch_if_relative(is_result_zero);
    }

    /// BIT - Test Bits in Memory with Accumulator
    /// bits 7 and 6 of operand are transfered to bit 7 and 6 of SR (N,V);
    /// the zero-flag is set according to the result of the operand AND
    /// the accumulator (set, if the result is zero, unset otherwise).
    /// This allows a quick check of a few bits at once without affecting
    /// any of the registers, other than the status register (SR).
    pub fn bit(&mut self, value: u8) {
        let zero_flag_value = self.acc & value == 0;
        let negative_flag_value = 0x80 & value == 0x80;
        let overflow_flag_value = 0x70 & value == 0x70;

        self.set_flag(FLAG_ZERO, zero_flag_value);
        self.set_flag(FLAG_NEGATIVE, negative_flag_value);
        self.set_flag(FLAG_OVERFLOW, overflow_flag_value);
    }

    /// BMI - Branch on Result Minus
    pub fn bmi(&mut self) {
        let is_result_minus = self.has_flag(FLAG_NEGATIVE);
        self.branch_if_relative(is_result_minus);
    }

    /// BNE - Branch on Result not Zero
    pub fn bne(&mut self) {
        let is_result_zero = self.has_flag(FLAG_ZERO);
        self.branch_if_relative(!is_result_zero);
    }

    /// BLP - Branch on Result Plus
    pub fn blp(&mut self) {
        let is_result_negative = self.has_flag(FLAG_NEGATIVE);
        self.branch_if_relative(!is_result_negative);
    }

    /// BRK - Force Break
    /// BRK initiates a software interrupt similar to a hardware
    /// interrupt (IRQ). The return address pushed to the stack is
    /// PC+2, providing an extra byte of spacing for a break mark
    /// (identifying a reason for the break.)
    /// The status register will be pushed to the stack with the break
    /// flag set to 1. However, when retrieved during RTI or by a PLP
    /// instruction, the break flag will be ignored.
    /// The interrupt disable flag is not set automatically.
    pub fn brk(&mut self) {
        self.set_flag(FLAG_INTERRUPT_DISABLE, true);

        // Pushing pc to stack
        let low_byte = (self.pc + 2 & 0xFF) as u8;
        let high_byte = ((self.pc + 2 >> 8) & 0xFF) as u8;
        self.stack_push(high_byte);
        self.stack_push(low_byte);

        // Pushing sr to stack
        let sr_with_break = self.sr | FLAG_BREAK_COMMAND;
        self.stack_push(sr_with_break);

        // Setting pc to the IRQ vector address
        self.pc = self.fetch_word(0xFFFE);
        self.cycles += 7;
    }

    /// BVC - Branch on Overflow Clear
    pub fn bvc(&mut self) {
        let is_overflow_clear = !self.has_flag(FLAG_OVERFLOW);
        self.branch_if_relative(is_overflow_clear);
    }

    /// BVS - Branch on Overflow Set
    pub fn bvs(&mut self) {
        let is_overflow_set = self.has_flag(FLAG_OVERFLOW);
        self.branch_if_relative(is_overflow_set);
    }

    /// CLC - Clear Carry Flag
    pub fn clc(&mut self) {
        self.set_flag(FLAG_CARRY, false);
        self.cycles += 2;
    }
}
