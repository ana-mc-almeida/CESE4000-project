#[cfg(test)]
mod tests {
    use crate::cpu::MyCpu;
    use log::LevelFilter;
    use tudelft_nes_test::{run_tests, TestSelector};

    fn initialize_logger() {
        let _ = env_logger::builder()
            .is_test(true)
            .filter_level(LevelFilter::Info)
            .try_init();
    }

    #[test]
    fn test_nestest() {
        initialize_logger();
        let result = run_tests::<MyCpu>(TestSelector::NESTEST);
        assert!(result.is_ok(), "TEST FAILED: {}", result.unwrap_err());
    }

    #[test]
    fn test_all_instrs() {
        initialize_logger();
        let result = run_tests::<MyCpu>(TestSelector::ALL_INSTRS);
        assert!(result.is_ok(), "TEST FAILED: {}", result.unwrap_err());
    }

    #[test]
    fn test_official_instrs() {
        initialize_logger();
        let result = run_tests::<MyCpu>(TestSelector::OFFICIAL_INSTRS);
        assert!(result.is_ok(), "TEST FAILED: {}", result.unwrap_err());
    }

    #[test]
    fn test_nrom_test() {
        initialize_logger();
        let result = run_tests::<MyCpu>(TestSelector::NROM_TEST);
        assert!(result.is_ok(), "TEST FAILED: {}", result.unwrap_err());
    }

    #[test]
    fn test_all() {
        initialize_logger();
        let result = run_tests::<MyCpu>(TestSelector::ALL);
        assert!(result.is_ok(), "TEST FAILED: {}", result.unwrap_err());
    }
}
