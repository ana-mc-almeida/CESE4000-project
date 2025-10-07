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
