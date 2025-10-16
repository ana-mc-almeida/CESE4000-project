#[cfg(test)]
mod cpu_tests {
    use crate::cpu::flags::{self, *};
    use crate::MyCpu;

    #[test]
    fn test_set_flag() {
        let mut cpu = MyCpu::default();

        let flags = [
            FLAG_CARRY,
            FLAG_ZERO,
            FLAG_INTERRUPT_DISABLE,
            FLAG_DECIMAL_MODE,
            FLAG_BREAK_COMMAND,
            FLAG_UNUSED,
            FLAG_OVERFLOW,
            FLAG_NEGATIVE,
        ];

        for &flag in &flags {
            let original_sr = cpu.sr;

            cpu.set_flag(flag, true);
            assert_eq!(cpu.sr & flag, flag, "Failed to set flag {:08b}", flag);
            assert_eq!(
                cpu.sr & !flag,
                original_sr & !flag,
                "Other flags were modified when setting flag {:08b}",
                flag
            );

            cpu.set_flag(flag, false);
            let updated_sr = cpu.sr;
            assert_eq!(updated_sr & flag, 0, "Failed to clear flag {:08b}", flag);

            cpu.set_flag(flag, false);
            assert_eq!(
                cpu.sr, updated_sr,
                "Setting flag to the same value modified the status register"
            );
        }
    }
}

mod instruction_unittests {
    use tudelft_nes_ppu::Cpu;

    use crate::cpu::flags::{self, *};
    use crate::MyCpu;
    #[test]
    fn utest_rts() {
        // 1. Setup
        let mut cpu = MyCpu::default();
        cpu.sp = 0xF6;
        cpu.memory.write(0x8010, 0x60); // JSR opcode
        cpu.memory.write(0x1F8, 0x80);
        cpu.memory.write(0x1F7, 0x05);
        let expected_pc: u16 = 0x8006;
        let expected_cycles: u32 = 6;
        // 2. Execute -  call the function we want to test.
        cpu.rts();
        // 3. Assert
        // Verify that the Program Counter jumped to the target address.
        assert_eq!(cpu.pc, expected_pc, "PC should jump to the target address");
        // Verify that the stack pointer was decremented twice.
        assert_eq!(cpu.sp, 0xF8, "Stack pointer should be incremented by 2");
        assert_eq!(
            cpu.cycles, expected_cycles,
            "Cycles should be incremented by 6"
        )
    }

    #[test]
    fn utest_sec() {
        // 1. Setup
        let mut cpu = MyCpu::default();
        cpu.sr = 0b0101_0000;
        cpu.pc = 0x8006;
        cpu.cycles = 10;
        let expected_pc: u16 = 0x8006;
        let expected_cycles: u32 = 12;
        let expected_sr: u8 = 0b0101_0001;
        // 2. Execute -  call the function we want to test.
        cpu.sec();
        // 3. Assert
        // Verify that the Program Counter jumped to the target address.
        assert_eq!(
            cpu.pc, expected_pc,
            "PC should increment by instruction size"
        );
        // Verify that the stack pointer was decremented twice.
        assert_eq!(cpu.sr, expected_sr, "carry flag must be set");
        assert_eq!(
            cpu.cycles, expected_cycles,
            "Cycles should be incremented by 2"
        )
    }

    #[test]
    fn utest_sed() {
        // 1. Setup
        let mut cpu = MyCpu::default();
        cpu.sr = 0b0101_0110;
        cpu.pc = 0x8009;
        cpu.cycles = 12;
        let expected_pc: u16 = 0x8009;
        let expected_cycles: u32 = 14;
        let expected_sr_1: u8 = 0b0101_1110;
        // 2. Execute -  call the function we want to test.
        cpu.sed();
        // 3. Assert
        // Verify that the Program Counter jumped to the target address.
        assert_eq!(
            cpu.pc, expected_pc,
            "PC should increment by instruction size"
        );
        // Verify that the stack pointer was decremented twice.
        assert_eq!(cpu.sr, expected_sr_1, "carry flag must be set");
        assert_eq!(
            cpu.cycles, expected_cycles,
            "Cycles should be incremented by 2"
        );

        // 1. Setup
        let mut cpu = MyCpu::default();
        cpu.sr = 0b0101_1000;
        cpu.pc = 0x800A;
        cpu.cycles = 14;
        let expected_pc: u16 = 0x800A;
        let expected_cycles: u32 = 16;
        let expected_sr_2: u8 = 0b0101_1000;
        // 2. Execute -  call the function we want to test.
        cpu.sed();
        // 3. Assert
        // Verify that the Program Counter jumped to the target address.
        assert_eq!(
            cpu.pc, expected_pc,
            "PC should increment by instruction size"
        );
        // Verify that the stack pointer was decremented twice.
        assert_eq!(cpu.sr, expected_sr_2, "carry flag must be set");
        assert_eq!(
            cpu.cycles, expected_cycles,
            "Cycles should be incremented by 2"
        )
    }
    #[test]
    fn utest_sei() {
        // 1. Setup
        let mut cpu = MyCpu::default();
        cpu.sr = 0b0101_0010;
        cpu.pc = 0x8009; // PC already needs to point to next byte since the PC increment of opcode is handled in tick()
        cpu.cycles = 12;
        let expected_pc: u16 = 0x8009;
        let expected_cycles: u32 = 14;
        let expected_sr_1: u8 = 0b0101_0110;
        // 2. Execute -  call the function we want to test.
        cpu.sei();
        // 3. Assert
        // Verify that the Program Counter jumped to the target address.
        assert_eq!(
            cpu.pc, expected_pc,
            "PC should increment by instruction size"
        );
        // Verify that the stack pointer was decremented twice.
        assert_eq!(cpu.sr, expected_sr_1, "carry flag must be set");
        assert_eq!(
            cpu.cycles, expected_cycles,
            "Cycles should be incremented by 2"
        );

        // 1. Setup
        let mut cpu = MyCpu::default();
        cpu.sr = 0b0101_1100;
        cpu.pc = 0x800A;
        cpu.cycles = 14;
        let expected_pc: u16 = 0x800A;
        let expected_cycles: u32 = 16;
        let expected_sr_2: u8 = 0b0101_1100;
        // 2. Execute -  call the function we want to test.
        cpu.sei();
        // 3. Assert
        // Verify that the Program Counter jumped to the target address.
        assert_eq!(
            cpu.pc, expected_pc,
            "PC should increment by instruction size"
        );
        // Verify that the stack pointer was decremented twice.
        assert_eq!(cpu.sr, expected_sr_2, "carry flag must be set");
        assert_eq!(
            cpu.cycles, expected_cycles,
            "Cycles should be incremented by 2"
        )
    }

    #[test]
    fn utest_tax() {
        let mut cpu = MyCpu::default();
        cpu.pc = 0x800A;
        cpu.x = 0x65;
        cpu.cycles = 14;
        cpu.sr = 0b0101_0000;
        //Case 1 : Positive and non-zero
        cpu.acc = 0x56;
        let expected_pc: u16 = 0x800A;
        let expected_cycles: u32 = 16;
        let expected_x: u8 = 0x56;
        let expected_sr: u8 = 0b0101_0000;
        // 2. Execute -  call the function we want to test.
        cpu.tax();
        // 3. Assert
        assert_eq!(
            cpu.pc, expected_pc,
            "PC should increment by instruction size"
        );
        assert_eq!(cpu.sr, expected_sr);
        assert_eq!(
            cpu.cycles, expected_cycles,
            "Cycles should be incremented by instruction cycles"
        );
        assert_eq!(cpu.x, expected_x);

        //Case 2 : Zero
        cpu.acc = 0;
        let expected_pc: u16 = 0x800A;
        let expected_cycles: u32 = 18;
        let expected_x: u8 = 0;
        let expected_sr: u8 = 0b0101_0010;
        // 2. Execute -  call the function we want to test.
        cpu.tax();
        // 3. Assert
        assert_eq!(
            cpu.pc, expected_pc,
            "PC should increment by instruction size"
        );
        assert_eq!(cpu.sr, expected_sr);
        assert_eq!(
            cpu.cycles, expected_cycles,
            "Cycles should be incremented by instruction cycles"
        );
        assert_eq!(cpu.x, expected_x);
    }

    #[test]
    fn utest_tay() {
        let mut cpu = MyCpu::default();
        cpu.pc = 0x800A;
        cpu.y = 0x65;
        cpu.cycles = 14;
        cpu.sr = 0b0101_0000;
        //Case 1 : Positive and non-zero
        cpu.acc = 0x56;
        let expected_pc: u16 = 0x800A;
        let expected_cycles: u32 = 16;
        let expected_y: u8 = 0x56;
        let expected_sr: u8 = 0b0101_0000;
        // 2. Execute -  call the function we want to test.
        cpu.tay();
        // 3. Assert
        assert_eq!(
            cpu.pc, expected_pc,
            "PC should increment by instruction size"
        );
        assert_eq!(cpu.sr, expected_sr);
        assert_eq!(
            cpu.cycles, expected_cycles,
            "Cycles should be incremented by instruction cycles"
        );
        assert_eq!(cpu.y, expected_y);

        //Case 2 : Zero
        cpu.acc = 0;
        let expected_pc: u16 = 0x800A;
        let expected_cycles: u32 = 18;
        let expected_y: u8 = 0;
        let expected_sr: u8 = 0b0101_0010;
        // 2. Execute -  call the function we want to test.
        cpu.tay();
        // 3. Assert
        assert_eq!(
            cpu.pc, expected_pc,
            "PC should increment by instruction size"
        );
        assert_eq!(cpu.sr, expected_sr);
        assert_eq!(
            cpu.cycles, expected_cycles,
            "Cycles should be incremented by instruction cycles"
        );
        assert_eq!(cpu.y, expected_y);
    }

    #[test]
    fn utest_tsx() {
        let mut cpu = MyCpu::default();
        cpu.pc = 0x800A;
        cpu.x = 0x65;
        cpu.cycles = 14;
        cpu.sr = 0b0101_0000;
        //Case 1
        cpu.sp = 0x8F;
        let expected_pc: u16 = 0x800A;
        let expected_cycles: u32 = 16;
        let expected_x: u8 = 0x8F;
        let expected_sr: u8 = 0b1101_0000;
        // 2. Execute -  call the function we want to test.
        cpu.tsx();
        // 3. Assert
        assert_eq!(
            cpu.pc, expected_pc,
            "PC should increment by instruction size"
        );
        assert_eq!(cpu.sr, expected_sr);
        assert_eq!(
            cpu.cycles, expected_cycles,
            "Cycles should be incremented by instruction cycles"
        );
        assert_eq!(cpu.x, expected_x);

        //Case 2 : Zero
        cpu.sp = 0x00;
        let expected_pc: u16 = 0x800A;
        let expected_cycles: u32 = 18;
        let expected_x: u8 = 0;
        let expected_sr: u8 = 0b0101_0010;
        // 2. Execute -  call the function we want to test.
        cpu.tsx();
        // 3. Assert
        assert_eq!(
            cpu.pc, expected_pc,
            "PC should increment by instruction size"
        );
        assert_eq!(cpu.sr, expected_sr);
        assert_eq!(
            cpu.cycles, expected_cycles,
            "Cycles should be incremented by instruction cycles"
        );
        assert_eq!(cpu.x, expected_x);
    }

    #[test]
    fn utest_txa() {
        let mut cpu = MyCpu::default();
        cpu.pc = 0x800A;
        cpu.acc = 0x65;
        cpu.cycles = 14;
        cpu.sr = 0b0101_0000;
        //Case 1
        cpu.x = 0x8F;
        let expected_pc: u16 = 0x800A;
        let expected_cycles: u32 = 16;
        let expected_acc: u8 = 0x8F;
        let expected_sr: u8 = 0b1101_0000;
        // 2. Execute -  call the function we want to test.
        cpu.txa();
        // 3. Assert
        assert_eq!(
            cpu.pc, expected_pc,
            "PC should increment by instruction size"
        );
        assert_eq!(cpu.sr, expected_sr);
        assert_eq!(
            cpu.cycles, expected_cycles,
            "Cycles should be incremented by instruction cycles"
        );
        assert_eq!(cpu.acc, expected_acc);

        //Case 2 : Zero
        cpu.x = 0x00;
        let expected_pc: u16 = 0x800A;
        let expected_cycles: u32 = 18;
        let expected_acc: u8 = 0;
        let expected_sr: u8 = 0b0101_0010;
        // 2. Execute -  call the function we want to test.
        cpu.txa();
        // 3. Assert
        assert_eq!(
            cpu.pc, expected_pc,
            "PC should increment by instruction size"
        );
        assert_eq!(cpu.sr, expected_sr);
        assert_eq!(
            cpu.cycles, expected_cycles,
            "Cycles should be incremented by instruction cycles"
        );
        assert_eq!(cpu.acc, expected_acc);
    }

    #[test]
    fn utest_txs() {
        let mut cpu = MyCpu::default();
        cpu.pc = 0x800A;
        cpu.sp = 0xFE;
        cpu.cycles = 14;
        cpu.x = 0xFD;
        let expected_pc: u16 = 0x800A;
        let expected_cycles: u32 = 16;
        let expected_sp: u8 = 0xFD;
        // 2. Execute -  call the function we want to test.
        cpu.txs();
        // 3. Assert
        assert_eq!(
            cpu.pc, expected_pc,
            "PC should increment by instruction size"
        );
        assert_eq!(
            cpu.cycles, expected_cycles,
            "Cycles should be incremented by instruction cycles"
        );
        assert_eq!(cpu.sp, expected_sp);
    }

    #[test]
    fn utest_tya() {
        let mut cpu = MyCpu::default();
        cpu.pc = 0x800A;
        cpu.acc = 0x65;
        cpu.cycles = 14;
        cpu.sr = 0b0101_0000;
        //Case 1
        cpu.y = 0x8F;
        let expected_pc: u16 = 0x800A;
        let expected_cycles: u32 = 16;
        let expected_acc: u8 = 0x8F;
        let expected_sr: u8 = 0b1101_0000;
        // 2. Execute -  call the function we want to test.
        cpu.tya();
        // 3. Assert
        assert_eq!(
            cpu.pc, expected_pc,
            "PC should increment by instruction size"
        );
        assert_eq!(cpu.sr, expected_sr);
        assert_eq!(
            cpu.cycles, expected_cycles,
            "Cycles should be incremented by instruction cycles"
        );
        assert_eq!(cpu.acc, expected_acc);

        //Case 2 : Zero
        cpu.y = 0x00;
        let expected_pc: u16 = 0x800A;
        let expected_cycles: u32 = 18;
        let expected_acc: u8 = 0;
        let expected_sr: u8 = 0b0101_0010;
        // 2. Execute -  call the function we want to test.
        cpu.tya();
        // 3. Assert
        assert_eq!(
            cpu.pc, expected_pc,
            "PC should increment by instruction size"
        );
        assert_eq!(cpu.sr, expected_sr);
        assert_eq!(
            cpu.cycles, expected_cycles,
            "Cycles should be incremented by instruction cycles"
        );
        assert_eq!(cpu.acc, expected_acc);
    }

    #[test]
    fn utest_stx_zeropage() {
        // 1. Setup
        let mut cpu = MyCpu::default();
        cpu.pc = 0x8011;
        cpu.cycles = 18;
        cpu.x = 0xDD;
        cpu.memory.write(0x8010, 0x86);
        cpu.memory.write(0x8011, 0x45);
        let expected_pc: u16 = 0x8012;
        let expected_cycles: u32 = 21;
        // 2. Execute -  call the function we want to test.
        cpu.stx_zeropage();
        // 3. Assert
        // Verify that the Program Counter jumped to the target address.
        assert_eq!(
            cpu.pc, expected_pc,
            "PC should be incremented according to instruction"
        );
        // Verify that the stack pointer was decremented twice.
        assert_eq!(
            cpu.x,
            cpu.memory.read(0x0045),
            "Should store the value of x in memory at the expected address"
        );
        assert_eq!(
            cpu.cycles, expected_cycles,
            "Cycles should be incremented according to instruction"
        )
    }

    #[test]
    fn utest_stx_yindexed() {
        // 1. Setup
        let mut cpu = MyCpu::default();
        cpu.pc = 0x8011;
        cpu.cycles = 18;
        cpu.x = 0x45;
        cpu.y = 0x29;
        cpu.memory.write(0x8010, 0x96);
        cpu.memory.write(0x8011, 0x80);
        let expected_pc: u16 = 0x8012;
        let expected_cycles: u32 = 22;
        // 2. Execute -  call the function we want to test.
        cpu.stx_zeropage_yindexed();
        // 3. Assert
        // Verify that the Program Counter jumped to the target address.
        assert_eq!(
            cpu.pc, expected_pc,
            "PC should be incremented according to instruction"
        );
        // Verify that the stack pointer was decremented twice.
        assert_eq!(
            cpu.x,
            cpu.memory.read(0x00A9),
            "Should store the value of x in memory at the expected address"
        );
        assert_eq!(
            cpu.cycles, expected_cycles,
            "Cycles should be incremented according to instruction"
        )
    }

    #[test]
    fn utest_stx_absolute() {
        // 1. Setup
        let mut cpu = MyCpu::default();
        cpu.pc = 0x8011;
        cpu.x = 0x56;
        cpu.cycles = 18;
        cpu.memory.write(0x8010, 0x8E);
        cpu.memory.write(0x8011, 0x80);
        cpu.memory.write(0x8012, 0x1F);
        let expected_pc: u16 = 0x8013;
        let expected_cycles: u32 = 22;
        // 2. Execute -  call the function we want to test.
        cpu.stx_absolute();
        // 3. Assert
        let expected_val = cpu.memory.read(0x1F80 & 0x07FF);
        // Verify that the Program Counter jumped to the target address.
        assert_eq!(
            cpu.pc, expected_pc,
            "PC should be incremented according to instruction"
        );
        // Verify that the stack pointer was decremented twice.
        assert_eq!(
            cpu.x, expected_val,
            "Should store the value of x in memory at the expected address"
        );
        assert_eq!(
            cpu.cycles, expected_cycles,
            "Cycles should be incremented according to instruction"
        )
    }

    #[test]
    fn utest_sty_zeropage() {
        // 1. Setup
        let mut cpu = MyCpu::default();
        cpu.pc = 0x8011;
        cpu.cycles = 18;
        cpu.y = 0x88;
        cpu.memory.write(0x8010, 0x84);
        cpu.memory.write(0x8011, 0x45);
        let expected_pc: u16 = 0x8012;
        let expected_cycles: u32 = 21;
        // 2. Execute -  call the function we want to test.
        cpu.sty_zeropage();
        // 3. Assert
        // Verify that the Program Counter jumped to the target address.
        assert_eq!(
            cpu.pc, expected_pc,
            "PC should be incremented according to instruction"
        );
        // Verify that the stack pointer was decremented twice.
        assert_eq!(
            cpu.y,
            cpu.memory.read(0x0045),
            "Should store the value of x in memory at the expected address"
        );
        assert_eq!(
            cpu.cycles, expected_cycles,
            "Cycles should be incremented according to instruction"
        )
    }

    #[test]
    fn utest_sty_xindexed() {
        // 1. Setup
        let mut cpu = MyCpu::default();
        cpu.pc = 0x8011;
        cpu.cycles = 18;
        cpu.y = 0x29;
        cpu.x = 0xFF;
        cpu.memory.write(0x8010, 0x94);
        cpu.memory.write(0x8011, 0x80);
        let expected_pc: u16 = 0x8012;
        let expected_cycles: u32 = 22;
        // 2. Execute -  call the function we want to test.
        cpu.sty_zeropage_xindexed();
        // 3. Assert
        // Verify that the Program Counter jumped to the target address.
        assert_eq!(
            cpu.pc, expected_pc,
            "PC should be incremented according to instruction"
        );
        // Verify that the stack pointer was decremented twice.
        assert_eq!(
            cpu.y,
            cpu.memory.read(0x007F),
            "Should store the value of x in memory at the expected address"
        );
        assert_eq!(
            cpu.cycles, expected_cycles,
            "Cycles should be incremented according to instruction"
        )
    }

    #[test]
    fn utest_sty_absolute() {
        // 1. Setup
        let mut cpu = MyCpu::default();
        cpu.pc = 0x8011;
        cpu.cycles = 18;
        cpu.memory.write(0x8010, 0x8C);
        cpu.memory.write(0x8011, 0x80);
        cpu.memory.write(0x8012, 0x1F);
        let expected_pc: u16 = 0x8013;
        let expected_cycles: u32 = 22;
        cpu.y = 0x29;
        // 2. Execute -  call the function we want to test.
        cpu.sty_absolute();
        // 3. Assert
        let expected_val = cpu.memory.read(0x1F80 & 0x07FF);
        // Verify that the Program Counter jumped to the target address.
        assert_eq!(
            cpu.pc, expected_pc,
            "PC should be incremented according to instruction"
        );
        // Verify that the stack pointer was decremented twice.
        assert_eq!(
            cpu.y, expected_val,
            "Should store the value of x in memory at the expected address"
        );
        assert_eq!(
            cpu.cycles, expected_cycles,
            "Cycles should be incremented according to instruction"
        )
    }

    #[test]
    fn utest_sta_zeropage() {
        // 1. Setup
        let mut cpu = MyCpu::default();
        cpu.pc = 0x8011;
        cpu.cycles = 18;
        cpu.acc = 0x98;
        cpu.memory.write(0x8010, 0x85);
        cpu.memory.write(0x8011, 0x80);
        let expected_pc: u16 = 0x8012;
        let expected_cycles: u32 = 21;
        // 2. Execute -  call the function we want to test.
        cpu.sta_zeropage();
        // 3. Assert
        let expected_val = cpu.memory.read(0x080);
        // Verify that the Program Counter jumped to the target address.
        assert_eq!(
            cpu.pc, expected_pc,
            "PC should be incremented according to instruction"
        );
        // Verify that the stack pointer was decremented twice.
        assert_eq!(
            cpu.acc, expected_val,
            "Should store the value of x in memory at the expected address"
        );
        assert_eq!(
            cpu.cycles, expected_cycles,
            "Cycles should be incremented according to instruction"
        )
    }

    #[test]
    fn utest_sta_zeropage_xindexed() {
        // 1. Setup
        let mut cpu = MyCpu::default();
        cpu.pc = 0x8011;
        cpu.cycles = 18;
        cpu.acc = 0x98;
        cpu.x = 0x89;
        cpu.memory.write(0x8010, 0x95);
        cpu.memory.write(0x8011, 0x80);
        let expected_pc: u16 = 0x8012;
        let expected_cycles: u32 = 22;
        // 2. Execute -  call the function we want to test.
        cpu.sta_zeropage_xindexed();
        // 3. Assert
        let expected_val = cpu.memory.read(0x009);
        // Verify that the Program Counter jumped to the target address.
        assert_eq!(
            cpu.pc, expected_pc,
            "PC should be incremented according to instruction"
        );
        // Verify that the stack pointer was decremented twice.
        assert_eq!(
            cpu.acc, expected_val,
            "Should store the value of x in memory at the expected address"
        );
        assert_eq!(
            cpu.cycles, expected_cycles,
            "Cycles should be incremented according to instruction"
        )
    }

    #[test]
    fn utest_sta_absolute() {
        // 1. Setup
        let mut cpu = MyCpu::default();
        cpu.pc = 0x8011;
        cpu.cycles = 18;
        cpu.acc = 0x98;
        cpu.memory.write(0x8010, 0x8D);
        cpu.memory.write(0x8011, 0x80);
        cpu.memory.write(0x8012, 0x02);
        let expected_pc: u16 = 0x8013;
        let expected_cycles: u32 = 22;
        // 2. Execute -  call the function we want to test.
        cpu.sta_absolute();
        // 3. Assert
        let expected_val = cpu.memory.read(0x0280);
        // Verify that the Program Counter jumped to the target address.
        assert_eq!(
            cpu.pc, expected_pc,
            "PC should be incremented according to instruction"
        );
        // Verify that the stack pointer was decremented twice.
        assert_eq!(
            cpu.acc, expected_val,
            "Should store the value of x in memory at the expected address"
        );
        assert_eq!(
            cpu.cycles, expected_cycles,
            "Cycles should be incremented according to instruction"
        )
    }

    #[test]
    fn utest_sta_absolute_xindexed() {
        // 1. Setup
        let mut cpu = MyCpu::default();
        cpu.pc = 0x8011;
        cpu.cycles = 18;
        cpu.acc = 0x98;
        cpu.x = 0x56;
        cpu.memory.write(0x8010, 0x9D);
        cpu.memory.write(0x8011, 0x80);
        cpu.memory.write(0x8012, 0x02);
        let expected_pc: u16 = 0x8013;
        let expected_cycles: u32 = 23;
        // 2. Execute -  call the function we want to test.
        cpu.sta_absolute_xindexed();
        // 3. Assert
        let expected_val = cpu.memory.read(0x02D6);
        // Verify that the Program Counter jumped to the target address.
        assert_eq!(
            cpu.pc, expected_pc,
            "PC should be incremented according to instruction"
        );
        // Verify that the stack pointer was decremented twice.
        assert_eq!(
            cpu.acc, expected_val,
            "Should store the value of x in memory at the expected address"
        );
        assert_eq!(
            cpu.cycles, expected_cycles,
            "Cycles should be incremented according to instruction"
        )
    }

    #[test]
    fn utest_sta_absolute_yindexed() {
        // 1. Setup
        let mut cpu = MyCpu::default();
        cpu.pc = 0x8011;
        cpu.cycles = 18;
        cpu.acc = 0x98;
        cpu.y = 0x53;
        cpu.memory.write(0x8010, 0x99);
        cpu.memory.write(0x8011, 0x80);
        cpu.memory.write(0x8012, 0x01);
        let expected_pc: u16 = 0x8013;
        let expected_cycles: u32 = 23;
        // 2. Execute -  call the function we want to test.
        cpu.sta_absolute_yindexed();
        // 3. Assert
        let expected_val = cpu.memory.read(0x01D3);
        // Verify that the Program Counter jumped to the target address.
        assert_eq!(
            cpu.pc, expected_pc,
            "PC should be incremented according to instruction"
        );
        // Verify that the stack pointer was decremented twice.
        assert_eq!(
            cpu.acc, expected_val,
            "Should store the value of x in memory at the expected address"
        );
        assert_eq!(
            cpu.cycles, expected_cycles,
            "Cycles should be incremented according to instruction"
        )
    }

    #[test]
    fn utest_sta_indirect_x() {
        // 1. Setup
        let mut cpu = MyCpu::default();
        cpu.pc = 0x8011;
        cpu.cycles = 18;
        cpu.acc = 0x98;
        cpu.x = 0x53;
        cpu.memory.write(0x8010, 0x81);
        cpu.memory.write(0x8011, 0x80);
        cpu.memory.write(0xD3, 0x34);
        cpu.memory.write(0xD4, 0x10);
        let expected_pc: u16 = 0x8012;
        let expected_cycles: u32 = 24;
        // 2. Execute -  call the function we want to test.
        cpu.sta_indirect_x();
        // 3. Assert
        let expected_val = cpu.memory.read(0x1034 & 0x7ff);
        // Verify that the Program Counter jumped to the target address.
        assert_eq!(
            cpu.pc, expected_pc,
            "PC should be incremented according to instruction"
        );
        // Verify that the stack pointer was decremented twice.
        assert_eq!(
            cpu.acc, expected_val,
            "Should store the value of x in memory at the expected address"
        );
        assert_eq!(
            cpu.cycles, expected_cycles,
            "Cycles should be incremented according to instruction"
        )
    }

    #[test]
    fn utest_sta_indirect_y() {
        // 1. Setup
        let mut cpu = MyCpu::default();
        cpu.pc = 0x8011;
        cpu.cycles = 18;
        cpu.acc = 0x98;
        cpu.y = 0x53;
        cpu.memory.write(0x8010, 0x91);
        cpu.memory.write(0x8011, 0x80);
        cpu.memory.write(0x080, 0x01);
        cpu.memory.write(0x081, 0x01);
        let expected_pc: u16 = 0x8012;
        let expected_cycles: u32 = 24;
        // 2. Execute -  call the function we want to test.
        cpu.sta_indirect_y();
        // 3. Assert
        let expected_val = cpu.memory.read(0x0154);
        // Verify that the Program Counter jumped to the target address.
        assert_eq!(
            cpu.pc, expected_pc,
            "PC should be incremented according to instruction"
        );
        // Verify that the stack pointer was decremented twice.
        assert_eq!(
            cpu.acc, expected_val,
            "Should store the value of x in memory at the expected address"
        );
        assert_eq!(
            cpu.cycles, expected_cycles,
            "Cycles should be incremented according to instruction"
        )
    }

    #[test]
    fn utest_sbc_immediate() {
        // 1. Setup
        let mut cpu = MyCpu::default();
        cpu.pc = 0x8011;
        cpu.cycles = 18;
        cpu.acc = 0x98;
        cpu.sr = 0b0101_0001;
        cpu.memory.write(0x8010, 0x91);
        cpu.memory.write(0x8011, 0x80);
        let expected_pc: u16 = 0x8012;
        let expected_cycles: u32 = 20;
        // 2. Execute -  call the function we want to test.
        cpu.sbc_immediate();
        // 3. Assert
        let expected_val = 0x18;
        // Verify that the Program Counter jumped to the target address.
        assert_eq!(
            cpu.pc, expected_pc,
            "PC should be incremented according to instruction"
        );
        // Verify that the stack pointer was decremented twice.
        assert_eq!(
            cpu.acc, expected_val,
            "Should store the value of x in memory at the expected address"
        );
        assert_eq!(
            cpu.cycles, expected_cycles,
            "Cycles should be incremented according to instruction"
        );

        // 1. Setup
        let mut cpu = MyCpu::default();
        cpu.pc = 0x8011;
        cpu.cycles = 18;
        cpu.acc = 0x98;
        cpu.sr = 0b0101_0000;
        cpu.memory.write(0x8010, 0x91);
        cpu.memory.write(0x8011, 0x98);
        let expected_pc: u16 = 0x8012;
        let expected_cycles: u32 = 20;
        // 2. Execute -  call the function we want to test.
        cpu.sbc_immediate();
        // 3. Assert
        let expected_val = 0xFF;
        // Verify that the Program Counter jumped to the target address.
        assert_eq!(
            cpu.pc, expected_pc,
            "PC should be incremented according to instruction"
        );
        // Verify that the stack pointer was decremented twice.
        assert_eq!(
            cpu.acc, expected_val,
            "Should store the value of x in memory at the expected address"
        );
        assert_eq!(
            cpu.cycles, expected_cycles,
            "Cycles should be incremented according to instruction"
        );
        assert_eq!(cpu.sr, 0b1001_0000);
    }

    #[test]
    fn utest_sbc_zeropage() {
        // 1. Setup
        let mut cpu = MyCpu::default();
        cpu.pc = 0x8011;
        cpu.cycles = 18;
        cpu.acc = 0x80;
        cpu.sr = 0b0000_0001;
        cpu.memory.write(0x8010, 0x91);
        cpu.memory.write(0x8011, 0x80);
        cpu.memory.write(0x80, 0x1);
        let expected_pc: u16 = 0x8012;
        let expected_cycles: u32 = 21;
        // 2. Execute -  call the function we want to test.
        cpu.sbc_zeropage();
        // 3. Assert
        let expected_val = 0x7F;
        // Verify that the Program Counter jumped to the target address.
        assert_eq!(
            cpu.pc, expected_pc,
            "PC should be incremented according to instruction"
        );
        // Verify that the stack pointer was decremented twice.
        assert_eq!(
            cpu.acc, expected_val,
            "Should store the value of x in memory at the expected address"
        );
        assert_eq!(
            cpu.cycles, expected_cycles,
            "Cycles should be incremented according to instruction"
        );
        assert_eq!(cpu.sr, 0b0100_0001);
    }

    #[test]
    fn utest_sbc_zeropage_xindexed() {
        // 1. Setup
        let mut cpu = MyCpu::default();
        cpu.pc = 0x8011;
        cpu.cycles = 18;
        cpu.acc = 0x34;
        cpu.x = 0x89;
        cpu.sr = 0b0000_0000;
        cpu.memory.write(0x8010, 0x91);
        cpu.memory.write(0x8011, 0x80);
        cpu.memory.write(0x09, 0x1);
        let expected_pc: u16 = 0x8012;
        let expected_cycles: u32 = 22;
        // 2. Execute -  call the function we want to test.
        cpu.sbc_zeropage_xindexed();
        // 3. Assert
        let expected_val = 0x32;
        // Verify that the Program Counter jumped to the target address.
        assert_eq!(
            cpu.pc, expected_pc,
            "PC should be incremented according to instruction"
        );
        // Verify that the stack pointer was decremented twice.
        assert_eq!(
            cpu.acc, expected_val,
            "Should store the value of x in memory at the expected address"
        );
        assert_eq!(
            cpu.cycles, expected_cycles,
            "Cycles should be incremented according to instruction"
        );
        assert_eq!(cpu.sr, 0b0000_0001);
    }

    #[test]
    fn utest_sbc_absolute() {
        // 1. Setup
        let mut cpu = MyCpu::default();
        cpu.pc = 0x8011;
        cpu.cycles = 18;
        cpu.acc = 0x10;
        cpu.sr = 0b0000_0001;
        cpu.memory.write(0x8010, 0x91);
        cpu.memory.write(0x8011, 0x56);
        cpu.memory.write(0x8012, 0x00);
        cpu.memory.write(0x0056, 0x90);
        let expected_pc: u16 = 0x8013;
        let expected_cycles: u32 = 22;
        // 2. Execute -  call the function we want to test.
        cpu.sbc_absolute();
        // 3. Assert
        let expected_val = 0x80;
        // Verify that the Program Counter jumped to the target address.
        assert_eq!(
            cpu.pc, expected_pc,
            "PC should be incremented according to instruction"
        );
        // Verify that the stack pointer was decremented twice.
        assert_eq!(
            cpu.acc, expected_val,
            "Should store the value of x in memory at the expected address"
        );
        assert_eq!(
            cpu.cycles, expected_cycles,
            "Cycles should be incremented according to instruction"
        );
        assert_eq!(cpu.sr, 0b1100_0000);
    }

    #[test]
    fn utest_sbc_absolute_xindexed() {
        // 1. Setup
        let mut cpu = MyCpu::default();
        cpu.pc = 0x8011;
        cpu.cycles = 18;
        cpu.acc = 0x10;
        cpu.sr = 0b0000_0001;
        cpu.x = 0x20;
        cpu.memory.write(0x8010, 0x91);
        cpu.memory.write(0x8011, 0x56);
        cpu.memory.write(0x8012, 0x00);
        cpu.memory.write(0x0076, 0x30);
        let expected_pc: u16 = 0x8013;
        let expected_cycles: u32 = 22;
        // 2. Execute -  call the function we want to test.
        cpu.sbc_absolute_xindexed();
        // 3. Assert
        let expected_val = 0xE0;
        // Verify that the Program Counter jumped to the target address.
        assert_eq!(
            cpu.pc, expected_pc,
            "PC should be incremented according to instruction"
        );
        // Verify that the stack pointer was decremented twice.
        assert_eq!(
            cpu.acc, expected_val,
            "Should store the value of x in memory at the expected address"
        );
        assert_eq!(
            cpu.cycles, expected_cycles,
            "Cycles should be incremented according to instruction"
        );
        assert_eq!(cpu.sr, 0b1000_0000);
    }

    #[test]
    fn utest_sbc_absolute_yindexed() {
        // 1. Setup
        let mut cpu = MyCpu::default();
        cpu.pc = 0x8011;
        cpu.cycles = 18;
        cpu.acc = 0xFE;
        cpu.sr = 0b0000_0001;
        cpu.y = 0x40;
        cpu.memory.write(0x8010, 0x91);
        cpu.memory.write(0x8011, 0xF0);
        cpu.memory.write(0x8012, 0x00);
        cpu.memory.write(0x0130, 0x36);
        let expected_pc: u16 = 0x8013;
        let expected_cycles: u32 = 22;
        // 2. Execute -  call the function we want to test.
        cpu.sbc_absolute_yindexed();
        // 3. Assert
        let expected_val = 0xC8;
        // Verify that the Program Counter jumped to the target address.
        assert_eq!(
            cpu.pc, expected_pc,
            "PC should be incremented according to instruction"
        );
        // Verify that the stack pointer was decremented twice.
        assert_eq!(
            cpu.acc, expected_val,
            "Should store the value of x in memory at the expected address"
        );
        assert_eq!(
            cpu.cycles, expected_cycles,
            "Cycles should be incremented according to instruction"
        );
        assert_eq!(cpu.sr, 0b1000_0001);
    }

    #[test]
    fn utest_sbc_indirect_x() {
        // 1. Setup
        let mut cpu = MyCpu::default();
        cpu.pc = 0x8011;
        cpu.cycles = 18;
        cpu.acc = 0xFF;
        cpu.sr = 0b0000_0001;
        cpu.x = 0x40;
        cpu.memory.write(0x8010, 0x91);
        cpu.memory.write(0x8011, 0xF0);
        cpu.memory.write(0x0030, 0x36);
        cpu.memory.write(0x0031, 0x00);
        cpu.memory.write(0x0036, 0x4);
        let expected_pc: u16 = 0x8012;
        let expected_cycles: u32 = 24;
        // 2. Execute -  call the function we want to test.
        cpu.sbc_indirect_x();
        // 3. Assert
        let expected_val = 0xFB;
        // Verify that the Program Counter jumped to the target address.
        assert_eq!(
            cpu.pc, expected_pc,
            "PC should be incremented according to instruction"
        );
        // Verify that the stack pointer was decremented twice.
        assert_eq!(
            cpu.acc, expected_val,
            "Should store the value of x in memory at the expected address"
        );
        assert_eq!(
            cpu.cycles, expected_cycles,
            "Cycles should be incremented according to instruction"
        );
        assert_eq!(cpu.sr, 0b1000_0001);
    }

    #[test]
    fn utest_sbc_indirect_y() {
        // 1. Setup
        let mut cpu = MyCpu::default();
        cpu.pc = 0x8011;
        cpu.cycles = 18;
        cpu.acc = 0xFF;
        cpu.sr = 0b0000_0000;
        cpu.y = 0x40;
        cpu.memory.write(0x8010, 0x91);
        cpu.memory.write(0x8011, 0xF0);
        cpu.memory.write(0x00F0, 0x36);
        cpu.memory.write(0x00F1, 0x00);
        cpu.memory.write(0x0076, 0x4);
        let expected_pc: u16 = 0x8012;
        let expected_cycles: u32 = 23;
        // 2. Execute -  call the function we want to test.
        cpu.sbc_indirect_y();
        // 3. Assert
        let expected_val = 0xFA;
        // Verify that the Program Counter jumped to the target address.
        assert_eq!(
            cpu.pc, expected_pc,
            "PC should be incremented according to instruction"
        );
        // Verify that the stack pointer was decremented twice.
        assert_eq!(
            cpu.acc, expected_val,
            "Should store the value of x in memory at the expected address"
        );
        assert_eq!(
            cpu.cycles, expected_cycles,
            "Cycles should be incremented according to instruction"
        );
        assert_eq!(cpu.sr, 0b1000_0001);
    }
    #[test]
    pub fn utest_inc() {
        let mut cpu = MyCpu::default();
        cpu.pc = 0x8001; // Accumulator
        cpu.memory.write(0x8000, 0x49); // EOR immediate opcode
        cpu.memory.write(0x8001, 0x35);
        cpu.memory.write(0x35, 0xFF);
        cpu.inc_zeropage();
        assert_eq!(cpu.memory.read(0x35), 0x00);
        assert_eq!(cpu.sr, 0b0000_0010);

        cpu.pc = 0x8001;
        cpu.x = 0x3; // Accumulator
        cpu.memory.write(0x8000, 0x49); // EOR immediate opcode
        cpu.memory.write(0x8001, 0x35);
        cpu.memory.write(0x38, 0x7F);
        cpu.inc_zeropage_x();
        assert_eq!(cpu.memory.read(0x38), 0x80);
        assert_eq!(cpu.sr, 0b1000_0000);

        cpu.pc = 0x8001;
        cpu.x = 0x3; // Accumulator
        cpu.memory.write(0x8000, 0x49); // EOR immediate opcode
        cpu.memory.write(0x8001, 0x35);
        cpu.memory.write(0x8002, 0x00);
        cpu.memory.write(0x0035, 0x23);
        cpu.inc_absolute();
        assert_eq!(cpu.memory.read(0x35), 0x24);
        assert_eq!(cpu.sr, 0b0000_0000);

        cpu.pc = 0x8001;
        cpu.x = 0x5; // Accumulator
        cpu.sr = 0b0000_0010;
        cpu.memory.write(0x8000, 0x49); // EOR immediate opcode
        cpu.memory.write(0x8001, 0x35);
        cpu.memory.write(0x8002, 0x00);
        cpu.memory.write(0x003A, 0x00);
        cpu.inc_absolute_x();
        assert_eq!(cpu.memory.read(0x3A), 0x01);
        assert_eq!(cpu.sr, 0b0000_0000);
    }
    #[test]
    pub fn utest_cld() {
        let mut cpu = MyCpu::default();
        cpu.sr = 0x7F;
        cpu.cld();
        assert_eq!(cpu.sr, 0x77);
        cpu.cld();
        assert_eq!(cpu.sr, 0x77);
    }
    #[test]
    pub fn utest_cli() {
        let mut cpu = MyCpu::default();
        cpu.sr = 0x76;
        cpu.cli();
        assert_eq!(cpu.sr, 0x72);
        cpu.cli();
        assert_eq!(cpu.sr, 0x72);
    }
    #[test]
    pub fn utest_clv() {
        let mut cpu = MyCpu::default();
        cpu.sr = 0x76;
        cpu.clv();
        assert_eq!(cpu.sr, 0x36);
        cpu.clv();
        assert_eq!(cpu.sr, 0x36);
    }
    #[test]
    pub fn utest_dex() {
        let mut cpu = MyCpu::default();
        cpu.sr = 0x74;
        cpu.x = 0x00;
        cpu.dex();
        assert_eq!(cpu.sr, 0xF4);
        assert_eq!(cpu.x, 0xFF);
        cpu.x = 0x01;
        cpu.dex();
        assert_eq!(cpu.sr, 0x76);
        assert_eq!(cpu.x, 0x00);
        cpu.x = 0x51;
        cpu.dex();
        assert_eq!(cpu.sr, 0x74);
        assert_eq!(cpu.x, 0x50);
    }
    #[test]
    pub fn utest_dey() {
        let mut cpu = MyCpu::default();
        cpu.sr = 0x74;
        cpu.y = 0x00;
        cpu.dey();
        assert_eq!(cpu.sr, 0xF4);
        assert_eq!(cpu.y, 0xFF);
        cpu.y = 0x01;
        cpu.dey();
        assert_eq!(cpu.sr, 0x76);
        assert_eq!(cpu.y, 0x00);
        cpu.y = 0x51;
        cpu.dey();
        assert_eq!(cpu.sr, 0x74);
        assert_eq!(cpu.y, 0x50);
    }
    #[test]
    pub fn utest_cmp() {
        let mut cpu = MyCpu::default();
        let mut test_inp = 0xFF;
        cpu.sr = 0x75;
        cpu.acc = 0x1A;
        cpu.cmp(test_inp);
        assert_eq!(cpu.sr, 0x74);
        assert_eq!(cpu.acc, 0x1A);
        test_inp = 0x1A;
        cpu.cmp(test_inp);
        assert_eq!(cpu.sr, 0x77);
        assert_eq!(cpu.acc, 0x1A);
        test_inp = 0x1B;
        cpu.cmp(test_inp);
        assert_eq!(cpu.sr, 0xF4);
        assert_eq!(cpu.acc, 0x1A);
    }
    #[test]
    pub fn utest_cpx() {
        let mut cpu = MyCpu::default();
        let mut test_inp = 0xFF;
        cpu.sr = 0x75;
        cpu.x = 0x1A;
        cpu.cpx(test_inp);
        assert_eq!(cpu.sr, 0x74);
        assert_eq!(cpu.x, 0x1A);
        test_inp = 0x1A;
        cpu.cpx(test_inp);
        assert_eq!(cpu.sr, 0x77);
        assert_eq!(cpu.x, 0x1A);
        test_inp = 0x1B;
        cpu.cpx(test_inp);
        assert_eq!(cpu.sr, 0xF4);
        assert_eq!(cpu.x, 0x1A);
    }
    #[test]
    pub fn utest_cpy() {
        let mut cpu = MyCpu::default();
        let mut test_inp = 0xFF;
        cpu.sr = 0x75;
        cpu.y = 0x1A;
        cpu.cpy(test_inp);
        assert_eq!(cpu.sr, 0x74);
        assert_eq!(cpu.y, 0x1A);
        test_inp = 0x1A;
        cpu.cpy(test_inp);
        assert_eq!(cpu.sr, 0x77);
        assert_eq!(cpu.y, 0x1A);
        test_inp = 0x1B;
        cpu.cpy(test_inp);
        assert_eq!(cpu.sr, 0xF4);
        assert_eq!(cpu.y, 0x1A);
    }
    #[test]
    pub fn utest_dec() {
        let mut cpu = MyCpu::default();
        let test_val: u8 = 0x00;
        let test_addr: u16 = 0x0056;
        cpu.write(test_addr, test_val);
        cpu.dec(test_val, test_addr);
        assert_eq!(cpu.read(test_addr), 0xFF);
        assert_eq!(cpu.sr, 0x80);

        let test_val: u8 = 0x01;
        let test_addr: u16 = 0x0056;
        cpu.write(test_addr, test_val);
        cpu.dec(test_val, test_addr);
        assert_eq!(cpu.read(test_addr), 0x00);
        assert_eq!(cpu.sr, 0x02);

        let test_val: u8 = 0x49;
        let test_addr: u16 = 0x0056;
        cpu.write(test_addr, test_val);
        cpu.dec(test_val, test_addr);
        assert_eq!(cpu.read(test_addr), 0x48);
        assert_eq!(cpu.sr, 0x00);
    }
    #[test]
    pub fn utest_alr()
    {
        let mut cpu = MyCpu::default();
        let test_val: u8 = 0xFF;
        cpu.sr = 0x00;
        cpu.pc = 0x8002;
        cpu.write(cpu.pc, test_val);
        cpu.acc =0x01;
        cpu.alr();
        assert_eq!(cpu.acc, 0x00);
        assert_eq!(cpu.sr, 0x03);
        cpu.pc = 0x8002;
        cpu.write(cpu.pc, test_val);
        cpu.acc =0x80;
        cpu.alr();
        assert_eq!(cpu.acc, 0x40);
        assert_eq!(cpu.sr, 0x00);
    }
    #[test]
    pub fn utest_anc()
    {
        let mut cpu = MyCpu::default();
        let test_val: u8 = 0x80;
        cpu.sr = 0x00;
        cpu.pc = 0x8002;
        cpu.write(cpu.pc, test_val);
        cpu.acc =0xFF;
        cpu.anc();
        assert_eq!(cpu.acc, 0x80);
        assert_eq!(cpu.sr, 0x81);
        cpu.pc = 0x8002;
        cpu.write(cpu.pc, 0x01);
        cpu.acc =0x01;
        cpu.anc();
        assert_eq!(cpu.acc, 0x01);
        assert_eq!(cpu.sr, 0x00);
    }
    #[test]
    pub fn utest_ane()
    {
        let mut cpu = MyCpu::default();
        let test_val: u8 = 0xFF;
        cpu.sr = 0x00;
        cpu.pc = 0x8002;
        cpu.write(cpu.pc, test_val);
        cpu.acc =0x00;
        cpu.x = 0x00;
        cpu.ane();
        assert_eq!(cpu.acc, 0x00);
        assert_eq!(cpu.sr, 0x02);
        cpu.pc = 0x8002;
        cpu.write(cpu.pc, 0x80);
        cpu.acc =0xFF;
        cpu.x = 0xFF;
        cpu.ane();
        assert_eq!(cpu.acc, 0x80);
        assert_eq!(cpu.sr, 0x80);
    }
    #[test]
    pub fn utest_arr()
    {
        let mut cpu = MyCpu::default();
        let test_val: u8 = 0xFF;
        cpu.sr = 0x01;
        cpu.pc = 0x8002;
        cpu.write(cpu.pc, test_val);
        cpu.acc =0xFF;
        cpu.arr();
        assert_eq!(cpu.acc, 0xFF);
        assert_eq!(cpu.sr, 0x81);
        cpu.pc = 0x8002;
        cpu.write(cpu.pc, 0x00);
        cpu.acc =0x01;
        cpu.sr = 0x00;
        cpu.arr();
        assert_eq!(cpu.acc, 0x00);
        assert_eq!(cpu.sr, 0x02);
    }
    #[test]
    pub fn utest_dcp()
    {
        let mut cpu = MyCpu::default();
        let mut test_val: u8 = 0x05;
        let test_add: u16 = 0x10;
        cpu.sr = 0x00;
        cpu.acc =0x01;
        cpu.dcp(test_val,test_add);
        assert_eq!(cpu.read(test_add), 0x04);
        assert_eq!(cpu.sr, 0x80);
        cpu.acc =0x7F;
        cpu.sr = 0x00;
        test_val = 0x80;
        cpu.dcp(test_val,test_add);
        assert_eq!(cpu.read(test_add), 0x7F);
        assert_eq!(cpu.sr, 0x03);
    }
     #[test]
    pub fn utest_isc()
    {
        let mut cpu = MyCpu::default();
        let mut test_val: u8 = 0xFF;
        let test_add: u16 = 0x10;
        cpu.sr = 0x00;
        cpu.acc =0x00;
        cpu.isc(test_val,test_add);
        assert_eq!(cpu.read(test_add), 0x00);
        assert_eq!(cpu.acc, 0xFF);
        assert_eq!(cpu.sr, 0x80);
        cpu.acc =0x01;
        cpu.sr = 0x01;
        test_val = 0x00;
        cpu.isc(test_val,test_add);
        assert_eq!(cpu.read(test_add), 0x01);
        assert_eq!(cpu.acc, 0x00);
        assert_eq!(cpu.sr, 0x03);
    }
    #[test]
    pub fn utest_las()
    {
        let mut cpu = MyCpu::default();
        let mut test_val: u8 = 0xFF;
        cpu.sr = 0x00;
        cpu.sp =0x00;
        cpu.las(test_val);
        assert_eq!(cpu.sp, 0x00);
        assert_eq!(cpu.acc, 0x00);
        assert_eq!(cpu.x, 0x00);
        assert_eq!(cpu.sr, 0x02);
        cpu.sp = 0x80;
        test_val = 0xFF;
        cpu.las(test_val);
        assert_eq!(cpu.sp, 0x80);
        assert_eq!(cpu.acc, 0x80);
        assert_eq!(cpu.x, 0x80);
        assert_eq!(cpu.sr, 0x80);
    }
    #[test]
    pub fn utest_lax()
    {
        let mut cpu = MyCpu::default();
        let mut test_val: u8 = 0xFF;
        cpu.sr = 0x00;
        cpu.acc =0x00;
        cpu.x = 0x00;
        cpu.lax(test_val);
        assert_eq!(cpu.acc, 0xFF);
        assert_eq!(cpu.x, 0xFF);
        assert_eq!(cpu.sr, 0x80);
        test_val = 0x00;
        cpu.lax(test_val);
        assert_eq!(cpu.acc, 0x00);
        assert_eq!(cpu.x, 0x00);
        assert_eq!(cpu.sr, 0x02);
    }
    #[test]
    pub fn utest_lxa()
    {
        let mut cpu = MyCpu::default();
        let mut test_val: u8 = 0xFF;
        cpu.sr = 0x00;
        cpu.acc =0x00;
        cpu.x = 0x00;
        cpu.lxa(test_val);
        assert_eq!(cpu.acc, 0x00);
        assert_eq!(cpu.x, 0x00);
        assert_eq!(cpu.sr, 0x02);
        test_val = 0x80;
        cpu.acc = 0xFF;
        cpu.lxa(test_val);
        assert_eq!(cpu.acc, 0x80);
        assert_eq!(cpu.x, 0x80);
        assert_eq!(cpu.sr, 0x80);
    }
    #[test]
    pub fn utest_rla()
    {
        let mut cpu = MyCpu::default();
        let mut test_val: u8 = 0x00;
        let test_add: u16 = 0x10;
        cpu.sr = 0x00;
        cpu.acc =0x00;
        cpu.rla(test_val, test_add);
        assert_eq!(cpu.read(test_add),0x00);
        assert_eq!(cpu.acc, 0x00);
        assert_eq!(cpu.sr, 0x02);
        test_val = 0x80;
        cpu.acc = 0xFF;
        cpu.rla(test_val, test_add);
        assert_eq!(cpu.read(test_add),0x00);
        assert_eq!(cpu.acc, 0x00);
        assert_eq!(cpu.sr, 0x03);
        test_val = 0x70;
        cpu.acc = 0xFF;
        cpu.rla(test_val, test_add);
        assert_eq!(cpu.read(test_add),0xE1);
        assert_eq!(cpu.acc, 0xE1);
        assert_eq!(cpu.sr, 0x80);
    }
    #[test]
    pub fn utest_rra()
    {
        let mut cpu = MyCpu::default();
        let mut test_val: u8 = 0x00;
        let test_add: u16 = 0x10;
        cpu.sr = 0x00;
        cpu.acc =0x00;
        cpu.rra(test_val, test_add);
        assert_eq!(cpu.read(test_add),0x00);
        assert_eq!(cpu.acc, 0x00);
        assert_eq!(cpu.sr, 0x02);
        cpu.sr = 0x01;
        test_val = 0x01;
        cpu.acc = 0x80;
        cpu.rra(test_val, test_add);
        assert_eq!(cpu.read(test_add),0x80);
        assert_eq!(cpu.acc, 0x01);
        assert_eq!(cpu.sr, 0x41);
        test_val = 0x70;
        cpu.acc = 0xFF;
        cpu.rra(test_val, test_add);
        assert_eq!(cpu.read(test_add),0xB8);
        assert_eq!(cpu.acc, 0xB7);
        assert_eq!(cpu.sr, 0x81);
        
    }
    #[test]
    pub fn utest_sax()
    {
        let mut cpu = MyCpu::default();
        let test_add: u16 = 0x10;
        cpu.x = 0xFF;
        cpu.acc =0x00;
        cpu.sax(test_add);
        assert_eq!(cpu.read(test_add),0x00);
        assert_eq!(cpu.acc, 0x00);
        assert_eq!(cpu.x, 0xFF);
        cpu.x = 0xFF;
        cpu.acc =0x80;
        cpu.sax(test_add);
        assert_eq!(cpu.read(test_add),0x80);
        assert_eq!(cpu.acc, 0x80);
        assert_eq!(cpu.x, 0xFF);
    }
    #[test]
    pub fn utest_sbx()
    {
        let mut cpu = MyCpu::default();
        let mut test_val: u8 = 0x00;
        cpu.sr = 0x01;
        cpu.acc =0x01;
        cpu.x = 0x01;
        cpu.sbx(test_val);
        assert_eq!(cpu.sr, 0x01);
        assert_eq!(cpu.x, 0x01);
        cpu.x = 0xF0;
        cpu.acc =0xFF;
        test_val = 0x0F;
        cpu.sbx(test_val);
        assert_eq!(cpu.sr, 0x81);
        assert_eq!(cpu.x, 0xE1);
    }
    #[test]
    pub fn utest_sha()
    {
        let mut cpu = MyCpu::default();
        let mut test_add: u16 = 0x1210;
        cpu.acc =0x01;
        cpu.x = 0x01;
        cpu.sha(test_add);
        assert_eq!(cpu.read(test_add), 0x01);
        cpu.x = 0xF0;
        cpu.acc =0xFF;
        test_add = 0x000F;
        cpu.sha(test_add);
        assert_eq!(cpu.read(test_add), 0x00);
    }
    #[test]
    pub fn utest_shx()
    {
        let mut cpu = MyCpu::default();
        let mut test_add: u16 = 0x1210;
        cpu.x = 0x01;
        cpu.shx(test_add);
        assert_eq!(cpu.read(test_add), 0x01);
        cpu.x = 0xF0;
        test_add = 0x400F;
        cpu.shx(test_add);
        assert_eq!(cpu.read(test_add), 0x40);
    }
    #[test]


    pub fn utest_shy()
    {
        let mut cpu = MyCpu::default();
        let mut test_add: u16 = 0x1210;
        cpu.y = 0x01;
        cpu.shy(test_add);
        assert_eq!(cpu.read(test_add), 0x01);
        cpu.y = 0xF0;
        test_add = 0x400F;
        cpu.shy(test_add);
        assert_eq!(cpu.read(test_add), 0x40);
    }
    #[test]
    pub fn utest_slo()
    {
        let mut cpu = MyCpu::default();
        let test_add: u16 = 0x10;
        let mut test_val = 0x00;
        cpu.acc = 0x00;
        cpu.slo(test_val, test_add);
        assert_eq!(cpu.read(test_add), 0x00);
        assert_eq!(cpu.acc, 0x00);
        assert_eq!(cpu.sr, 0x02);
        test_val = 0x80;
        cpu.acc = 0x00;
        cpu.slo(test_val, test_add);
        assert_eq!(cpu.read(test_add), 0x00);
        assert_eq!(cpu.acc, 0x00);
        assert_eq!(cpu.sr, 0x03);
        test_val = 0xF0;
        cpu.acc = 0x04;
        cpu.slo(test_val, test_add);
        assert_eq!(cpu.read(test_add), 0xE0);
        assert_eq!(cpu.acc, 0xE4);
        assert_eq!(cpu.sr, 0x81);
    }
    #[test]
    pub fn utest_sre()
    {
        let mut cpu = MyCpu::default();
        let test_add: u16 = 0x10;
        let mut test_val = 0x00;
        cpu.acc = 0x00;
        cpu.sre(test_val, test_add);
        assert_eq!(cpu.read(test_add), 0x00);
        assert_eq!(cpu.acc, 0x00);
        assert_eq!(cpu.sr, 0x02);
        test_val = 0x81;
        cpu.acc = 0xFF;
        cpu.sre(test_val, test_add);
        assert_eq!(cpu.read(test_add), 0x40);
        assert_eq!(cpu.acc, 0xBF);
        assert_eq!(cpu.sr, 0x81);
        test_val = 0xFF;
        cpu.acc = 0x7F;
        cpu.sre(test_val, test_add);
        assert_eq!(cpu.read(test_add), 0x7F);
        assert_eq!(cpu.acc, 0x00);
        assert_eq!(cpu.sr, 0x03);
    }
     #[test]
    pub fn utest_tas()
    {
        let mut cpu = MyCpu::default();
        let mut test_add: u16 = 0x10;
        cpu.acc = 0x00;
        cpu.x = 0xFF;
        cpu.tas( test_add);
        assert_eq!(cpu.read(test_add), 0x00);
        assert_eq!(cpu.sp, 0x00);
        test_add = 0x1381;
        cpu.acc = 0x80;
        cpu.x = 0x86;
        cpu.tas(test_add);
        assert_eq!(cpu.read(test_add), 0x00);
        assert_eq!(cpu.sp, 0x80);
    }
    #[test]
    #[should_panic(expected = "CPU Froze! Reset required.")]
    pub fn utest_jam()
    {
        let mut cpu = MyCpu::default();
        cpu.jam();
    }
}
