#[cfg(test)]
mod tests {
    use crate::MyCpu;
    use log::LevelFilter;
    use tudelft_nes_test::{run_tests, TestSelector};

    /// This test fails in the template, since you didn't implement the cpu yet.
    // #[test]
    // fn test_all() {
    //     env_logger::builder().filter_level(LevelFilter::Info).init();
    //     let result = run_tests::<MyCpu>(TestSelector::OFFICIAL_INSTRS);
    //     assert!(result.is_ok(), "TEST FAILED: {}", result.unwrap_err());
    // }

    #[test]
    fn skip_test() {
        // This test is just here to avoid the "test without any tests" warning.
        assert!(true);
    }
}
