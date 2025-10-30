use tudelft_nes_ppu::Ppu;
//use crate::cpu::memory::Memory;

use crate::cpu::flags::{
    FLAG_BREAK_COMMAND, FLAG_DECIMAL_MODE, FLAG_INTERRUPT_DISABLE, FLAG_NEGATIVE, FLAG_OVERFLOW,
    FLAG_UNUSED, FLAG_ZERO,
};

use super::flags::FLAG_CARRY;
use super::MyCpu;
impl MyCpu {
    // pub fn read(&self, address: u16) -> u8 {
    //     self.read_mem(ppu,address)
    // }
    pub fn read(&mut self, ppu: &mut Ppu, address: u16) -> u8 {
        self.read_mem(ppu, address)
    }

    pub fn write(&mut self, ppu: &mut Ppu, address: u16, data: u8) {
        self.write_mem(ppu, address, data);
    }

    // pub fn write_word(&mut self, address: u16, data: u16) {
    //     let low = (data & 0xFF) as u8;
    //     let high = (data >> 8) as u8;
    //     self.write(address, low);
    //     self.write(address.wrapping_add(1), high);
    // }

    pub fn next_byte(&mut self, ppu: &mut Ppu) -> u8 {
        let byte = self.read(ppu, self.pc);
        self.pc = self.pc.wrapping_add(1);
        byte
    }

    fn fetch_word(&mut self, address: u16, ppu: &mut Ppu) -> u16 {
        let low = self.read(ppu, address) as u16;
        let high = self.read(ppu, address.wrapping_add(1)) as u16;
        (high << 8) | low // Little endian
    }

    fn next_word(&mut self, ppu: &mut Ppu) -> u16 {
        let word = self.fetch_word(self.pc, ppu);
        self.pc = self.pc.wrapping_add(2);
        word
    }

    fn branch_if_relative(&mut self, should_branch: bool, ppu: &mut Ppu) {
        let relative_offset = self.next_byte(ppu) as i8;

        if should_branch {
            let new_pc = self.pc.wrapping_add(relative_offset as i16 as u16);
            let extra = if (self.pc & 0xFF00) != (new_pc & 0xFF00) {
                1
            } else {
                0
            };
            self.pc = new_pc;
            self.cycles += 3 + extra;
        } else {
            self.cycles += 2;
        }
    }

    ///Stack Page  0x100 - 0x1FF
    ///SP default value is 0xFF and with every pull/pop it is incremented.
    ///First increment the SP to point to the last used memory and then read the value at address 0x100+SP
    ///SP now already points to the next empty slot.
    ///Use wrapping_add and wrapping_sub to achieve the wrapping behaviour of the stack
    pub fn stack_pull(&mut self) -> u8 {
        self.sp = self.sp.wrapping_add(1);
        let addr = 0x0100 + self.sp as u16;
        self.read_stack(addr)
    }

    ///Stack Page  0x100 - 0x1FF
    ///SP default value is 0xFF and with every push it is decremented.
    ///First push the value to address 0x100+SP and then decrement the SP so that it points to the next empty slot.
    ///Use wrapping_add and wrapping_sub to achieve the wrapping behaviour of the stack
    pub fn stack_push(&mut self, value: u8) {
        let addr = 0x0100 + self.sp as u16;
        self.write_stack(addr, value);
        self.sp = self.sp.wrapping_sub(1);
    }

    // Instruction implementations

    // Addressing mode value getters
    pub fn get_immediate_value(&mut self, ppu: &mut Ppu) -> u8 {
        self.cycles += 2;
        self.next_byte(ppu)
    }

    pub fn get_zeropage_value(&mut self, ppu: &mut Ppu) -> (u8, u16) {
        let address = self.next_byte(ppu) as u16;
        self.cycles += 3;
        (self.read(ppu, address), address)
    }

    pub fn get_zeropage_x_value(&mut self, ppu: &mut Ppu) -> (u8, u16) {
        let address = self.next_byte(ppu).wrapping_add(self.x) as u16;
        self.cycles += 4;
        (self.read(ppu, address), address)
    }

    pub fn get_zeropage_y_value(&mut self, ppu: &mut Ppu) -> (u8, u16) {
        let address = self.next_byte(ppu).wrapping_add(self.y) as u16;
        self.cycles += 4;
        (self.read(ppu, address), address)
    }

    pub fn get_absolute_value(&mut self, ppu: &mut Ppu) -> (u8, u16) {
        let address = self.next_word(ppu);
        self.cycles += 4;
        (self.read(ppu, address), address)
    }

    pub fn get_absolute_x_value(&mut self, page_check: bool, ppu: &mut Ppu) -> (u8, u16) {
        let base_address = self.next_word(ppu);
        let address = base_address.wrapping_add(self.x as u16);
        if page_check {
            self.cycles += if (base_address & 0xFF00) != (address & 0xFF00) {
                5
            } else {
                4
            };
        } else {
            self.cycles += 4;
        }

        (self.read(ppu, address), address)
    }

    pub fn get_absolute_y_value(&mut self, page_check: bool, ppu: &mut Ppu) -> (u8, u16) {
        let base_address = self.next_word(ppu);
        let address = base_address.wrapping_add(self.y as u16);
        if page_check {
            self.cycles += if (base_address & 0xFF00) != (address & 0xFF00) {
                5
            } else {
                4
            };
        } else {
            self.cycles += 4;
        }
        (self.read(ppu, address), address)
    }

    pub fn get_indirect_x_value(&mut self, ppu: &mut Ppu) -> (u8, u16) {
        let zeropage_add = self.next_byte(ppu).wrapping_add(self.x);
        let address_low = self.read(ppu, zeropage_add as u16) as u16;
        let address_high = self.read(ppu, zeropage_add.wrapping_add(1) as u16 & 0xFF) as u16;
        let address = (address_high << 8) | address_low;
        self.cycles += 6;
        (self.read(ppu, address), address)
    }

    pub fn get_indirect_y_value(&mut self, page_check: bool, ppu: &mut Ppu) -> (u8, u16) {
        let zero_page_address = self.next_byte(ppu);
        let address_low = self.read(ppu, zero_page_address as u16) as u16;
        let address_high = self.read(ppu, zero_page_address.wrapping_add(1) as u16 & 0x00FF) as u16;
        let base_address = (address_high << 8) | address_low;
        let address = base_address.wrapping_add(self.y as u16);
        if page_check {
            self.cycles += if (base_address & 0xFF00) != (address & 0xFF00) {
                6
            } else {
                5
            };
        } else {
            self.cycles += 5;
        }
        (self.read(ppu, address), address)
    }
    // EOR - Exclusive-OR Memory with Accumulator
    pub fn eor_immediate(&mut self, ppu: &mut Ppu) {
        let value = self.get_immediate_value(ppu);
        self.acc ^= value;
        self.set_zero_and_negative_flags(self.acc);
    }

    pub fn eor_zeropage(&mut self, ppu: &mut Ppu) {
        let (value, _) = self.get_zeropage_value(ppu);
        self.acc ^= value;
        self.set_zero_and_negative_flags(self.acc);
    }

    pub fn eor_zeropage_x(&mut self, ppu: &mut Ppu) {
        let (value, _) = self.get_zeropage_x_value(ppu);
        self.acc ^= value;
        self.set_zero_and_negative_flags(self.acc);
    }

    pub fn eor_absolute(&mut self, ppu: &mut Ppu) {
        let (value, _) = self.get_absolute_value(ppu);
        self.acc ^= value;
        self.set_zero_and_negative_flags(self.acc);
    }

    pub fn eor_absolute_x(&mut self, ppu: &mut Ppu) {
        let (value, _) = self.get_absolute_x_value(true, ppu);
        self.acc ^= value;
        self.set_zero_and_negative_flags(self.acc);
    }

    pub fn eor_absolute_y(&mut self, ppu: &mut Ppu) {
        let (value, _) = self.get_absolute_y_value(true, ppu);
        self.acc ^= value;
        self.set_zero_and_negative_flags(self.acc);
    }

    pub fn eor_indirect_x(&mut self, ppu: &mut Ppu) {
        let (value, _) = self.get_indirect_x_value(ppu);
        self.acc ^= value;
        self.set_zero_and_negative_flags(self.acc);
    }

    pub fn eor_indirect_y(&mut self, ppu: &mut Ppu) {
        let (value, _) = self.get_indirect_y_value(true, ppu);
        self.acc ^= value;
        self.set_zero_and_negative_flags(self.acc);
    }

    // INC - Increment Memory by One
    pub fn inc_zeropage(&mut self, ppu: &mut Ppu) {
        let (value, address) = self.get_zeropage_value(ppu);
        self.write(ppu, address, value.wrapping_add(1));
        self.set_zero_and_negative_flags(value.wrapping_add(1));
    }

    pub fn inc_zeropage_x(&mut self, ppu: &mut Ppu) {
        let (value, address) = self.get_zeropage_x_value(ppu);
        self.write(ppu, address, value.wrapping_add(1));
        self.set_zero_and_negative_flags(value.wrapping_add(1));
    }

    pub fn inc_absolute(&mut self, ppu: &mut Ppu) {
        let (value, address) = self.get_absolute_value(ppu);
        self.write(ppu, address, value.wrapping_add(1));
        self.set_zero_and_negative_flags(value.wrapping_add(1));
    }

    pub fn inc_absolute_x(&mut self, ppu: &mut Ppu) {
        let (value, address) = self.get_absolute_x_value(false, ppu);
        self.write(ppu, address, value.wrapping_add(1));
        self.set_zero_and_negative_flags(value.wrapping_add(1));
    }

    // INX - Increment X Register by One
    pub fn inx(&mut self) {
        self.x = self.x.wrapping_add(1);
        self.set_zero_and_negative_flags(self.x);
        self.cycles += 2;
    }

    // INY - Increment Y Register by One
    pub fn iny(&mut self) {
        self.y = self.y.wrapping_add(1);
        self.set_zero_and_negative_flags(self.y);
        self.cycles += 2;
    }

    // JMP - Jump to New Location
    pub fn jmp_absolute(&mut self, ppu: &mut Ppu) {
        let address = self.next_word(ppu);
        self.pc = address;
        self.cycles += 3;
    }

    pub fn jmp_indirect(&mut self, ppu: &mut Ppu) {
        let pointer = self.next_word(ppu);
        // If low byte is 0xFF, high byte has to wrap on same page - weird 6502 quirk!!
        let address_low = self.read(ppu, pointer);
        let high_addr = (pointer & 0xFF00) | ((pointer + 1) & 0x00FF);
        let address_high = self.read(ppu, high_addr);
        let address = ((address_high as u16) << 8) | (address_low as u16);
        self.pc = address;
        self.cycles += 5;
    }

    // Helper methods for Read-Modify-Write instructions
    pub fn get_zeropage_address(&mut self, offset: u8, ppu: &mut Ppu) -> u16 {
        self.next_byte(ppu).wrapping_add(offset) as u16
    }

    pub fn get_absolute_address(&mut self, offset: u8, ppu: &mut Ppu) -> u16 {
        self.next_word(ppu).wrapping_add(offset as u16)
    }

    // JSR - Jump to Subroutine
    pub fn jsr(&mut self, ppu: &mut Ppu) {
        let target_address = self.next_word(ppu);
        let return_address = self.pc.wrapping_sub(1);
        // Push high byte, then low byte
        self.stack_push((return_address >> 8) as u8);
        self.stack_push(return_address as u8);
        self.pc = target_address;
        self.cycles += 6;
    }

    // LDA - Load Accumulator
    pub fn lda(&mut self, value: u8) {
        self.acc = value;
        self.set_flag(FLAG_ZERO, self.acc == 0);
        self.set_flag(FLAG_NEGATIVE, (self.acc & 0x80) != 0);
        // println!("LDA: acc = {value:b}")
    }

    // LDX - Load X Register
    pub fn ldx(&mut self, value: u8) {
        self.x = value;
        self.set_flag(FLAG_ZERO, self.x == 0);
        self.set_flag(FLAG_NEGATIVE, (self.x & 0x80) != 0);
    }

    // LDY - Load Y Register
    pub fn ldy(&mut self, value: u8) {
        self.y = value;
        self.set_flag(FLAG_ZERO, self.y == 0);
        self.set_flag(FLAG_NEGATIVE, (self.y & 0x80) != 0);
    }

    // LSR - Logical Shift Right
    pub fn lsr(&mut self, value: u8) -> u8 {
        self.set_flag(FLAG_CARRY, (value & 0x01) != 0);
        let result = value >> 1;
        self.set_flag(FLAG_ZERO, result == 0);
        self.set_flag(FLAG_NEGATIVE, false); // Bit 7 is always 0
        result
    }

    // ORA - Bitwise OR with Accumulator
    pub fn ora(&mut self, value: u8) {
        self.acc |= value;
        self.set_flag(FLAG_ZERO, self.acc == 0);
        self.set_flag(FLAG_NEGATIVE, (self.acc & 0x80) != 0);
    }

    // PHA - Push Accumulator
    pub fn pha(&mut self) {
        self.stack_push(self.acc);
        self.cycles += 3;
        let acc = self.acc;
        // println!("PHA: acc = {acc:b}");
    }

    // PHP - Push Processor Status
    pub fn php(&mut self) {
        // Break and Unused flags are set when pushed
        self.stack_push(self.sr | FLAG_BREAK_COMMAND | FLAG_UNUSED);
        self.cycles += 3;
    }

    // PLA - Pull Accumulator
    pub fn pla(&mut self) {
        self.acc = self.stack_pull();
        self.set_flag(FLAG_ZERO, self.acc == 0);
        self.set_flag(FLAG_NEGATIVE, (self.acc & 0x80) != 0);
        self.cycles += 4;
    }

    // PLP - Pull Processor Status
    pub fn plp(&mut self) {
        self.sr = self.stack_pull();
        // Break and Unused flags are ignored
        //self.set_flag(FLAG_BREAK_COMMAND, false);
        self.set_flag(FLAG_UNUSED, true);
        // self.sr &= 0xEF;
        // self.sr |= 0x20;
        self.cycles += 4;
        let status = self.sr;
        // println!("PLP: status = {status:b}")
    }

    // ROL - Rotate Left
    pub fn rol(&mut self, value: u8) -> u8 {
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
    pub fn ror(&mut self, value: u8) -> u8 {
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
    pub fn rti(&mut self) {
        self.sr = self.stack_pull();
        self.sr &= 0xEF;
        self.sr |= 0x20;
        // Pull PC (low, then high)
        let pcl = self.stack_pull() as u16;
        let pch = self.stack_pull() as u16;
        self.pc = (pch << 8) | pcl;
        self.cycles += 6;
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
    pub fn stx_zeropage(&mut self, ppu: &mut Ppu) {
        let (_, addr) = self.get_zeropage_value(ppu);
        self.write(ppu, addr, self.x);
    }
    /// Store value in X to Memory  - Opcode 0x96 | Addressing Mode - Zero Page, Y indexed| Bytes - 2| Cycles - 4
    /// Store the value in special register X to memory
    pub fn stx_zeropage_yindexed(&mut self, ppu: &mut Ppu) {
        let (_, addr) = self.get_zeropage_y_value(ppu);
        self.write(ppu, addr, self.x);
    }
    /// Store value in X to Memory  - Opcode 0x8E | Addressing Mode - Absolute | Bytes - 3| Cycles - 4
    /// Store the value in special register X to memory
    pub fn stx_absolute(&mut self, ppu: &mut Ppu) {
        let (_, addr) = self.get_absolute_value(ppu);
        self.write(ppu, addr, self.x);
    }
    /// Store value in Y to Memory  - Opcode 0x84 | Addressing Mode - Zero Page | Bytes - 2| Cycles - 3
    /// Store the value in special register Y to memory
    pub fn sty_zeropage(&mut self, ppu: &mut Ppu) {
        let (_, addr) = self.get_zeropage_value(ppu);
        self.write(ppu, addr, self.y);
    }
    /// Store value in Y to Memory  - Opcode 0x94 | Addressing Mode - Zero Page, X indexed| Bytes - 2| Cycles - 4
    /// Store the value in special register Y to memory
    pub fn sty_zeropage_xindexed(&mut self, ppu: &mut Ppu) {
        let (_, addr) = self.get_zeropage_x_value(ppu);
        self.write(ppu, addr as u16, self.y);
    }
    /// Store value in Y to Memory  - Opcode 0x8C | Addressing Mode - Absolute | Bytes - 3| Cycles - 4
    /// Store the value in special register X to memory
    pub fn sty_absolute(&mut self, ppu: &mut Ppu) {
        let (_, addr) = self.get_absolute_value(ppu);
        self.write(ppu, addr, self.y);
    }
    /// Store accumulator in Memory - Opcode 0x85 | Addressing Mode - Zeropage | Bytes - 2 | Cycles - 3
    /// Store the value in accumulator to the memory address prescribed by operands
    pub fn sta_zeropage(&mut self, ppu: &mut Ppu) {
        let (_, addr) = self.get_zeropage_value(ppu);
        self.write(ppu, addr, self.acc);
    }
    /// Store accumulator in Memory - Opcode 0x95 | Addressing Mode - Zeropage X indexed | Bytes - 2 | Cycles - 4
    /// Store the value in accumulator to the memory address prescribed by operands
    pub fn sta_zeropage_xindexed(&mut self, ppu: &mut Ppu) {
        let (_, addr) = self.get_zeropage_x_value(ppu);
        self.write(ppu, addr, self.acc);
    }
    /// Store accumulator in Memory - Opcode 0x8D | Addressing Mode - Absolute | Bytes - 3 | Cycles - 4
    /// Store the value in accumulator to the memory address prescribed by operands
    pub fn sta_absolute(&mut self, ppu: &mut Ppu) {
        let address = self.next_word(ppu);
        self.cycles += 4;
        self.write(ppu, address, self.acc);
    }
    /// Store accumulator in Memory - Opcode 0x9D | Addressing Mode - Absolute, X indexed | Bytes - 3 | Cycles - 5
    /// Store the value in accumulator to the memory address prescribed by operands
    pub fn sta_absolute_xindexed(&mut self, ppu: &mut Ppu) {
        let (_, addr) = self.get_absolute_x_value(false, ppu);
        self.write(ppu, addr, self.acc);
        self.cycles += 1;
    }
    /// Store accumulator in Memory - Opcode 0x99 | Addressing Mode - Absolute, Y indexed | Bytes - 3 | Cycles - 5
    /// Store the value in accumulator to the memory address prescribed by operands
    pub fn sta_absolute_yindexed(&mut self, ppu: &mut Ppu) {
        let (_, addr) = self.get_absolute_y_value(false, ppu);
        self.cycles += 1;
        self.write(ppu, addr, self.acc);
    }
    /// Store accumulator in Memory - Opcode 0x81 | Addressing Mode - Indirect(X) | Bytes - 2 | Cycles - 6
    /// Store the value in accumulator to the memory address prescribed by operands
    pub fn sta_indirect_x(&mut self, ppu: &mut Ppu) {
        let (_, addr) = self.get_indirect_x_value(ppu);
        self.write(ppu, addr, self.acc);
    }
    /// Store accumulator in Memory - Opcode 0x91 | Addressing Mode - Indirect (Y) | Bytes - 2 | Cycles - 6
    /// Store the value in accumulator to the memory address prescribed by operands
    pub fn sta_indirect_y(&mut self, ppu: &mut Ppu) {
        let (_, addr) = self.get_indirect_y_value(false, ppu);
        self.write(ppu, addr, self.acc);
        self.cycles += 1;
    }
    /// Subtract Memory + Borrow Carry from Accumulator - Opcode 0xE9 | Addressing Mode - Immediate | Bytes - 2 | Cycles - 2
    /// Subtract from the accumulator the value prescribed by the operand and the carry if borrow is present.
    /// Equivalent to A+~M+C where ~M is the ones complement
    pub fn sbc_immediate(&mut self, ppu: &mut Ppu) {
        let imm: u8 = self.get_immediate_value(ppu);
        let carry: u8 = if self.get_carry_flag() { 1 } else { 0 };
        let result: u16 = self.acc as u16 + !imm as u16 + carry as u16;
        self.set_flag(FLAG_CARRY, result > 0xFF);
        let overflow = (self.acc ^ (result as u8)) & (!imm ^ (result as u8)) & 0x80 != 0;
        self.set_flag(FLAG_OVERFLOW, overflow);
        self.set_zero_and_negative_flags(result as u8);
        self.acc = result as u8;
    }
    /// Subtract Memory + Borrow Carry from Accumulator - Opcode 0xE5 | Addressing Mode - Zeropage | Bytes - 2 | Cycles - 3
    /// Subtract from the accumulator the value from memory from the address and the carry if borrow is present.
    /// Equivalent to A+~M+C where ~M is the ones complement
    pub fn sbc_zeropage(&mut self, ppu: &mut Ppu) {
        let (operand, _) = self.get_zeropage_value(ppu);
        let carry: u8 = if self.get_carry_flag() { 1 } else { 0 };
        let result: u16 = self.acc as u16 + !operand as u16 + carry as u16;
        self.set_flag(FLAG_CARRY, result > 0xFF);
        let overflow = (self.acc ^ (result as u8)) & (!operand ^ (result as u8)) & 0x80 != 0;
        self.set_flag(FLAG_OVERFLOW, overflow);
        self.set_zero_and_negative_flags(result as u8);
        self.acc = result as u8;
    }
    /// Subtract Memory + Borrow Carry from Accumulator - Opcode 0xF5 | Addressing Mode - Zeropage_xindexed | Bytes - 2 | Cycles - 4
    /// Subtract from the accumulator the value prescribed by the operand and the carry if borrow is present.
    /// Equivalent to A+~M+C where ~M is the ones complement
    pub fn sbc_zeropage_xindexed(&mut self, ppu: &mut Ppu) {
        let (operand, _) = self.get_zeropage_x_value(ppu);
        let carry: u8 = if self.get_carry_flag() { 1 } else { 0 };
        let result: u16 = self.acc as u16 + !operand as u16 + carry as u16;
        self.set_flag(FLAG_CARRY, result > 0xFF);
        let overflow = (self.acc ^ (result as u8)) & (!operand ^ (result as u8)) & 0x80 != 0;
        self.set_flag(FLAG_OVERFLOW, overflow);
        self.set_zero_and_negative_flags(result as u8);
        self.acc = result as u8;
    }
    /// Subtract Memory + Borrow Carry from Accumulator - Opcode 0xED | Addressing Mode - Absolute | Bytes - 3 | Cycles - 4
    /// Subtract from the accumulator the value prescribed by the operand and the carry if borrow is present.
    /// Equivalent to A+~M+C where ~M is the ones complement
    pub fn sbc_absolute(&mut self, ppu: &mut Ppu) {
        let (operand, _) = self.get_absolute_value(ppu);
        let carry: u8 = if self.get_carry_flag() { 1 } else { 0 };
        let result: u16 = self.acc as u16 + !operand as u16 + carry as u16;
        self.set_flag(FLAG_CARRY, result > 0xFF);
        let overflow = (self.acc ^ (result as u8)) & (!operand ^ (result as u8)) & 0x80 != 0;
        self.set_flag(FLAG_OVERFLOW, overflow);
        self.set_zero_and_negative_flags(result as u8);
        self.acc = result as u8;
    }
    /// Subtract Memory + Borrow Carry from Accumulator - Opcode 0xFD | Addressing Mode - Absolute X indexed | Bytes - 3 | Cycles - 4*
    /// Subtract from the accumulator the value prescribed by the operand and the carry if borrow is present.
    /// Equivalent to A+~M+C where ~M is the ones complement
    pub fn sbc_absolute_xindexed(&mut self, ppu: &mut Ppu) {
        let (operand, _) = self.get_absolute_x_value(true, ppu);
        let carry: u8 = if self.get_carry_flag() { 1 } else { 0 };
        let result: u16 = self.acc as u16 + !operand as u16 + carry as u16;
        self.set_flag(FLAG_CARRY, result > 0xFF);
        let overflow = (self.acc ^ (result as u8)) & (!operand ^ (result as u8)) & 0x80 != 0;
        self.set_flag(FLAG_OVERFLOW, overflow);
        self.set_zero_and_negative_flags(result as u8);
        self.acc = result as u8;
    }
    /// Subtract Memory + Borrow Carry from Accumulator - Opcode 0xF9 | Addressing Mode - Absolute Y indexed | Bytes - 3 | Cycles - 4*
    /// Subtract from the accumulator the value prescribed by the operand and the carry if borrow is present.
    /// Equivalent to A+~M+C where ~M is the ones complement
    pub fn sbc_absolute_yindexed(&mut self, ppu: &mut Ppu) {
        let (operand, _) = self.get_absolute_y_value(true, ppu);
        let carry: u8 = if self.get_carry_flag() { 1 } else { 0 };
        let result: u16 = self.acc as u16 + !operand as u16 + carry as u16;
        self.set_flag(FLAG_CARRY, result > 0xFF);
        let overflow = (self.acc ^ (result as u8)) & (!operand ^ (result as u8)) & 0x80 != 0;
        self.set_flag(FLAG_OVERFLOW, overflow);
        self.set_zero_and_negative_flags(result as u8);
        self.acc = result as u8;
    }
    /// Subtract Memory + Borrow Carry from Accumulator - Opcode 0xE1 | Addressing Mode - Indirect X | Bytes - 2 | Cycles - 6
    /// Subtract from the accumulator the value prescribed by the operand and the carry if borrow is present.
    /// Equivalent to A+~M+C where ~M is the ones complement
    pub fn sbc_indirect_x(&mut self, ppu: &mut Ppu) {
        let (operand, _) = self.get_indirect_x_value(ppu);
        let carry: u8 = if self.get_carry_flag() { 1 } else { 0 };
        let result: u16 = self.acc as u16 + !operand as u16 + carry as u16;
        self.set_flag(FLAG_CARRY, result > 0xFF);
        let overflow = (self.acc ^ (result as u8)) & (!operand ^ (result as u8)) & 0x80 != 0;
        self.set_flag(FLAG_OVERFLOW, overflow);
        self.set_zero_and_negative_flags(result as u8);
        self.acc = result as u8;
    }
    /// Subtract Memory + Borrow Carry from Accumulator - Opcode 0xF1 | Addressing Mode - Indirect Y | Bytes - 2 | Cycles - 5*
    /// Subtract from the accumulator the value prescribed by the operand and the carry if borrow is present.
    /// Equivalent to A+~M+C where ~M is the ones complement
    pub fn sbc_indirect_y(&mut self, ppu: &mut Ppu) {
        let (operand, _) = self.get_indirect_y_value(true, ppu);
        let carry: u8 = if self.get_carry_flag() { 1 } else { 0 };
        let result: u16 = self.acc as u16 + !operand as u16 + carry as u16;
        self.set_flag(FLAG_CARRY, result > 0xFF);
        let overflow = (self.acc ^ (result as u8)) & (!operand ^ (result as u8)) & 0x80 != 0;
        self.set_flag(FLAG_OVERFLOW, overflow);
        self.set_zero_and_negative_flags(result as u8);
        self.acc = result as u8;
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
    pub fn asl_memory(&mut self, value: u8, addr: u16, cycles: u32, ppu: &mut Ppu) {
        self.set_flag(FLAG_CARRY, value & 0x80 == 0x80);
        let result = value << 1;
        self.set_zero_and_negative_flags(result);
        self.write(ppu, addr, result);
        self.cycles += cycles;
    }

    /// BCC - Branch on Carry Clear
    pub fn bcc(&mut self, ppu: &mut Ppu) {
        let is_carry_clear = !self.has_flag(FLAG_CARRY);
        self.branch_if_relative(is_carry_clear, ppu);
    }

    /// BCS - Branch on Carry Set
    pub fn bcs(&mut self, ppu: &mut Ppu) {
        let is_carry_set = self.has_flag(FLAG_CARRY);
        self.branch_if_relative(is_carry_set, ppu);
    }

    /// BEQ - Branch on Result Zero
    pub fn beq(&mut self, ppu: &mut Ppu) {
        let is_result_zero = self.has_flag(FLAG_ZERO);
        self.branch_if_relative(is_result_zero, ppu);
    }

    /// BIT - Test Bits in Memory with Accumulator
    /// bits 7 and 6 of operand are transfered to bit 7 and 6 of SR (N,V);
    /// the zero-flag is set according to the result of the operand AND
    /// the accumulator (set, if the result is zero, unset otherwise).
    /// This allows a quick check of a few bits at once without affecting
    /// any of the registers, other than the status register (SR).
    pub fn bit(&mut self, value: u8) {
        let zero_flag_value = (self.acc & value) == 0;
        let negative_flag_value = (0x80 & value) == 0x80;
        let overflow_flag_value = (0x40 & value) == 0x40;

        self.set_flag(FLAG_ZERO, zero_flag_value);
        self.set_flag(FLAG_NEGATIVE, negative_flag_value);
        self.set_flag(FLAG_OVERFLOW, overflow_flag_value);
    }

    /// BMI - Branch on Result Minus
    pub fn bmi(&mut self, ppu: &mut Ppu) {
        let is_result_minus = self.has_flag(FLAG_NEGATIVE);
        self.branch_if_relative(is_result_minus, ppu);
    }

    /// BNE - Branch on Result not Zero
    pub fn bne(&mut self, ppu: &mut Ppu) {
        let is_result_zero = self.has_flag(FLAG_ZERO);
        self.branch_if_relative(!is_result_zero, ppu);
        let should_branch = !is_result_zero;
        // println!("BNE: should_branch = {should_branch}")
    }

    /// BLP - Branch on Result Plus
    pub fn blp(&mut self, ppu: &mut Ppu) {
        let is_result_negative = self.has_flag(FLAG_NEGATIVE);
        self.branch_if_relative(!is_result_negative, ppu);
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
    pub fn brk(&mut self, ppu: &mut Ppu) {
        let pc_to_push = self.pc.wrapping_add(1);

        let low_byte = (pc_to_push & 0xFF) as u8;
        let high_byte = ((pc_to_push >> 8) & 0xFF) as u8;
        self.stack_push(high_byte);
        self.stack_push(low_byte);

        self.set_flag(FLAG_BREAK_COMMAND, true);
        let status = self.sr | FLAG_UNUSED;
        self.stack_push(status);
        self.set_flag(FLAG_BREAK_COMMAND, false);

        let actual_status = self.sr;

        let next_word = self.fetch_word(0xFFFE, ppu);
        // println!("BRK: saved_status = {status:b}, actual_status = {actual_status:b},  next_word = {next_word:b}");
        self.pc = next_word;

        self.cycles += 7;
    }

    /// BVC - Branch on Overflow Clear
    pub fn bvc(&mut self, ppu: &mut Ppu) {
        let is_overflow_clear = !self.has_flag(FLAG_OVERFLOW);
        self.branch_if_relative(is_overflow_clear, ppu);
    }

    /// BVS - Branch on Overflow Set
    pub fn bvs(&mut self, ppu: &mut Ppu) {
        let is_overflow_set = self.has_flag(FLAG_OVERFLOW);
        self.branch_if_relative(is_overflow_set, ppu);
    }

    /// CLC - Clear Carry Flag
    pub fn clc(&mut self) {
        self.set_flag(FLAG_CARRY, false);
        self.cycles += 2;
    }

    /// Clear Decimal Flag - Opcode 0xD8 | Addressing Mode - Implied | Bytes - 1 | Cycles - 2
    /// Clear the bit 3 in SR Register
    pub fn cld(&mut self) {
        self.set_flag(FLAG_DECIMAL_MODE, false);
        self.cycles += 2;
    }

    /// Clear Interrupt Disable Flag - Opcode 0x58 | Addressing Mode - Implied | Bytes - 1 | Cycles - 2
    /// Clear the bit 2 in SR Register
    pub fn cli(&mut self) {
        self.set_flag(FLAG_INTERRUPT_DISABLE, false);
        self.cycles += 2;
    }

    /// Clear Overflow Flag - Opcode 0xB8 | Addressing Mode - Implied | Bytes - 1 | Cycles - 2
    /// Clear the bit 6 in SR Register
    pub fn clv(&mut self) {
        self.set_flag(FLAG_OVERFLOW, false);
        self.cycles += 2;
    }
    /// Compare Accumulator - Opcode 0xC9, 0xC5, 0xD5, 0xCD, 0xDD, 0xD9, 0xC1, 0xD1 |
    /// Addressing Mode - Immediate, Zeropage, Zeropage X, Absolute, Absolute X, Absolute Y, Indirect X, Indirect Y |
    /// Bytes - 2,2,2,3,3,3,2,2 | Cycles - 2,3,4,4,4,4*,4*,6,5*
    /// All the cmp opcodes are mapped to this function with value extracted from addressing mode as input
    /// Compare value in Memory to X register and update Z, N, C bits in SR Register
    pub fn cmp(&mut self, value: u8) {
        self.set_flag(FLAG_CARRY, self.acc >= value);
        self.set_flag(FLAG_ZERO, self.acc == value);
        self.set_flag(FLAG_NEGATIVE, self.acc.wrapping_sub(value) & 0x80 == 0x80);
        let status = self.sr;
        let acc = self.acc;
        // println!("CMP: acc = {acc:x} | value = {value:x} | status = {status:b}");
    }

    /// Compare X register - Opcode 0xE0,0xE4,0xEC | Addressing Mode - Immediate, Zeropage, Absolute | Bytes - 2,2,3 | Cycles - 2,3,4
    /// All the cpx opcodes are mapped to this function with value extracted from addressing mode as input
    /// Compare value in Memory to X register and update Z, N, C bits in SR Register
    pub fn cpx(&mut self, value: u8) {
        self.set_flag(FLAG_CARRY, self.x >= value);
        self.set_flag(FLAG_ZERO, self.x == value);
        self.set_flag(FLAG_NEGATIVE, (self.x.wrapping_sub(value)) & 0x80 == 0x80);
    }
    /// Compare Y register - Opcode 0xC0,0xC4,0xCC | Addressing Mode - Immediate, Zeropage, Absolute | Bytes - 2,2,3 | Cycles - 2,3,4
    /// All the cpy opcodes are mapped to this function with value extracted from addressing mode as input
    /// Compare value in Memory to Y register and update Z, N, C bits in SR Register
    pub fn cpy(&mut self, value: u8) {
        self.set_flag(FLAG_CARRY, self.y >= value);
        self.set_flag(FLAG_ZERO, self.y == value);
        self.set_flag(FLAG_NEGATIVE, (self.y.wrapping_sub(value)) & 0x80 == 0x80);
    }
    /// Decrement Memory by One - Opcode 0xC6,0xD6,0xCE,0xDE | Addressing Mode - Zeropage, Zeropage X, Absolute, Absolute X | Bytes - 2,2,3,3 | Cycles - 5,6,6,7
    /// All the dec opcodes are mapped to this function with value and address extracted from addressing mode as imput arguments
    /// Decrement value in Memory and update Z, N bits in SR Register
    pub fn dec(&mut self, value: u8, address: u16, ppu: &mut Ppu) {
        let data: u8 = value.wrapping_sub(1);
        self.write(ppu, address, data);
        self.set_flag(FLAG_ZERO, data == 0x00);
        self.set_flag(FLAG_NEGATIVE, data & 0x80 == 0x80);
    }
    /// Decrement X register by One - Opcode 0xCA | Addressing Mode - Implied | Bytes - 1 | Cycles - 2
    /// Decrement value in X register and update Z, N bits in SR Register
    pub fn dex(&mut self) {
        self.x = self.x.wrapping_sub(1);
        self.set_flag(FLAG_ZERO, self.x == 0x00);
        self.set_flag(FLAG_NEGATIVE, self.x & 0x80 == 0x80);
        self.cycles += 2;
    }
    /// Decrement Y register by One - Opcode 0x88 | Addressing Mode - Implied | Bytes - 1 | Cycles - 2
    /// Decrement value in Y register and update Z, N bits in SR Register
    pub fn dey(&mut self) {
        self.y = self.y.wrapping_sub(1);
        self.set_flag(FLAG_ZERO, self.y == 0x00);
        self.set_flag(FLAG_NEGATIVE, self.y & 0x80 == 0x80);
        self.cycles += 2;
    }
    /// Unofficial Opcode Implementation
    pub fn alr(&mut self, ppu: &mut Ppu) {
        let value = self.get_immediate_value(ppu);
        let result = self.acc & value;
        self.set_flag(FLAG_CARRY, result & 0x01 == 0x01);
        self.acc = result >> 1;
        self.set_flag(FLAG_NEGATIVE, self.acc & 0x80 == 0x80);
        self.set_flag(FLAG_ZERO, self.acc == 0x00);
    }
    pub fn anc(&mut self, ppu: &mut Ppu) {
        let value = self.get_immediate_value(ppu);
        self.acc = self.acc & value;
        self.set_flag(FLAG_CARRY, self.acc & 0x80 == 0x80);
        self.set_flag(FLAG_NEGATIVE, self.acc & 0x80 == 0x80);
        self.set_flag(FLAG_ZERO, self.acc == 0x00);
    }
    /// ANE - Highly unstable and real implementation involves OR with a constant that is
    /// hardware dependent - Practical approximation of this instruction is implemented which is
    ///  Acc = X & Operand
    pub fn ane(&mut self, ppu: &mut Ppu) {
        let value = self.get_immediate_value(ppu);
        self.acc = self.x & value;
        self.set_flag(FLAG_NEGATIVE, self.acc & 0x80 == 0x80);
        self.set_flag(FLAG_ZERO, self.acc == 0x00);
    }
    pub fn arr(&mut self, ppu: &mut Ppu) {
        let value = self.get_immediate_value(ppu);
        let temp = self.acc & value;
        let old_carry = self.has_flag(FLAG_CARRY);
        self.set_flag(FLAG_CARRY, (temp & 0x01) != 0);
        let mut rotated = temp >> 1;
        if old_carry {
            rotated |= 0x80;
        }
        self.acc = rotated;
        self.set_zero_and_negative_flags(self.acc);
        self.set_flag(FLAG_CARRY, self.acc & 0x40 != 0x00);
        self.set_flag(
            FLAG_OVERFLOW,
            ((self.acc >> 6) ^ (self.acc >> 5)) & 0x01 != 0x00,
        );
    }
    pub fn dcp(&mut self, value: u8, addr: u16, ppu: &mut Ppu) {
        let data: u8 = value.wrapping_sub(1);
        self.write(ppu, addr, data);
        self.set_flag(FLAG_CARRY, self.acc >= data);
        self.set_flag(FLAG_ZERO, self.acc.wrapping_sub(data) == 0x00);
        self.set_flag(FLAG_NEGATIVE, self.acc.wrapping_sub(data) & 0x80 == 0x80);
    }
    pub fn isc(&mut self, value: u8, address: u16, ppu: &mut Ppu) {
        let data = value.wrapping_add(1);
        self.write(ppu, address, data);
        let carry: u8 = if self.get_carry_flag() { 1 } else { 0 };
        let result: u16 = self.acc as u16 + !data as u16 + carry as u16;
        self.set_flag(FLAG_CARRY, result > 0xFF);
        let overflow = (self.acc ^ (result as u8)) & (!data ^ (result as u8)) & 0x80 != 0;
        self.set_flag(FLAG_OVERFLOW, overflow);
        self.set_zero_and_negative_flags(result as u8);
        self.acc = result as u8;
    }
    pub fn las(&mut self, value: u8) {
        let result = self.sp & value;
        self.acc = result;
        self.x = result;
        self.sp = result;
        self.set_zero_and_negative_flags(result);
    }
    pub fn lax(&mut self, value: u8) {
        self.acc = value;
        self.x = value;
        self.set_zero_and_negative_flags(value);
    }
    pub fn lxa(&mut self, value: u8) {
        let magic_const: u8 = 0x00;
        let result = (self.acc | magic_const) & value;
        self.acc = result;
        self.x = result;
        self.set_flag(FLAG_NEGATIVE, result & 0x80 == 0x80);
        self.set_flag(FLAG_ZERO, result == 0x00);
    }

    pub fn rla(&mut self, value: u8, addr: u16, ppu: &mut Ppu) {
        let old_carry = self.has_flag(FLAG_CARRY);
        self.set_flag(FLAG_CARRY, (value & 0x80) != 0);
        let mut result = value << 1;
        if old_carry {
            result |= 0x01;
        }
        self.write(ppu, addr, result);
        self.acc = self.acc & result;
        self.set_zero_and_negative_flags(self.acc);
    }

    pub fn rra(&mut self, value: u8, addr: u16, ppu: &mut Ppu) {
        let old_carry = self.has_flag(FLAG_CARRY);
        self.set_flag(FLAG_CARRY, (value & 0x01) != 0);
        let mut rotated = value >> 1;
        if old_carry {
            rotated |= 0x80;
        }
        self.write(ppu, addr, rotated);
        let carry: u16 = if self.has_flag(FLAG_CARRY) { 1 } else { 0 };
        let sum: u16 = self.acc as u16 + rotated as u16 + carry;
        let result = sum as u8; // only the 8 last bits
        self.set_zero_and_negative_flags(result);
        // true if the sum is > 255
        self.set_flag(FLAG_CARRY, sum > 0xFF);
        // true if the sign bit of the result is different from the sign bit of the value
        self.set_flag(
            FLAG_OVERFLOW,
            (self.acc ^ result) & (rotated ^ result) & 0x80 != 0,
        );

        self.acc = result;
    }
    pub fn sax(&mut self, addr: u16, ppu: &mut Ppu) {
        let result = self.acc & self.x;
        self.write(ppu, addr, result);
    }
    pub fn sbx(&mut self, value: u8) {
        let temp = self.acc & self.x;
        let result = temp.wrapping_sub(value);
        self.set_flag(FLAG_CARRY, temp >= value);
        self.set_zero_and_negative_flags(result);
        self.x = result;
    }
    pub fn sha(&mut self, addr: u16, ppu: &mut Ppu) {
        let high_byte = (addr >> 8) as u8 + 0x01;
        let temp = self.acc & self.x & high_byte;
        self.write(ppu, addr, temp);
    }
    pub fn shx(&mut self, addr: u16, ppu: &mut Ppu) {
        let high_byte = (addr >> 8) as u8 + 0x01;
        let temp = self.x & high_byte;
        self.write(ppu, addr, temp);
    }
    pub fn shy(&mut self, addr: u16, ppu: &mut Ppu) {
        let high_byte = (addr >> 8) as u8 + 0x01;
        let temp = self.y & high_byte;
        self.write(ppu, addr, temp);
    }
    pub fn slo(&mut self, value: u8, addr: u16, ppu: &mut Ppu) {
        self.set_flag(FLAG_CARRY, value & 0x80 == 0x80);
        let result = value << 1;
        self.write(ppu, addr, result);
        self.acc = self.acc | result;
        self.set_zero_and_negative_flags(self.acc);
    }
    pub fn sre(&mut self, value: u8, addr: u16, ppu: &mut Ppu) {
        self.set_flag(FLAG_CARRY, value & 0x01 == 0x01);
        let result = value >> 1;
        self.write(ppu, addr, result);
        self.acc ^= result;
        self.set_zero_and_negative_flags(self.acc);
    }
    pub fn tas(&mut self, addr: u16, ppu: &mut Ppu) {
        self.sp = self.acc & self.x;
        let high_plus = (addr >> 8) as u8 + 0x01;
        let temp = self.acc & self.x & high_plus;
        self.write(ppu, addr, temp);
    }

    pub fn jam(&mut self) {
        println!("CPU Is Jammed! Please restart");
        self.is_jammed = true;
    }
}
