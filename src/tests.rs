#[cfg(test)]
mod tests {
    use crate::cpu::MyCpu;
    use log::LevelFilter;
    use tudelft_nes_ppu::{run_cpu, Mirroring};
    use tudelft_nes_test::{run_tests, TestSelector, TestableCpu};

    // pub fn run_cpu_for_file(file_path: &str) {
    //     let rom = std::fs::read(file_path).unwrap_or_else(|e| {
    //         panic!("failed to read {}: {}", file_path, e);
    //     });

    //     let cpu = MyCpu::get_cpu(&rom).expect("Failed to create CPU");
    //     let mirroring = cpu.get_mirroring();

    //     log::info!("running cpu");
    //     run_cpu(cpu, mirroring);
    // }

    // #[test]
    // fn test_nestest() {
    //     env_logger::builder().filter_level(LevelFilter::Info).init();
    //     let result = run_tests::<MyCpu>(TestSelector::NESTEST);
    //     assert!(
    //         result.is_err_and(|e| e.contains("Jam Instruction encountered. Please reset the CPU.")),
    //         "TEST PASSED unexpectedly"
    //     );
    // }

    // #[test]
    // fn test_all_instrs() {
    //     env_logger::builder().filter_level(LevelFilter::Info).init();
    //     let result = run_tests::<MyCpu>(TestSelector::ALL_INSTRS);
    //     assert!(result.is_ok(), "TEST FAILED: {}", result.unwrap_err());
    // }

    #[test]
    fn test_official_instrs() {
        env_logger::builder().filter_level(LevelFilter::Info).init();
        let result = run_tests::<MyCpu>(TestSelector::OFFICIAL_INSTRS);
        assert!(result.is_ok(), "TEST FAILED: {}", result.unwrap_err());
    }

    // #[test]
    // fn test_nrom_test() {
    //     env_logger::builder().filter_level(LevelFilter::Info).init();
    //     let result = run_tests::<MyCpu>(TestSelector::NROM_TEST);
    //     assert!(result.is_ok(), "TEST FAILED: {}", result.unwrap_err());
    // }

    // #[test]
    // fn test_all() {
    //     env_logger::builder().filter_level(LevelFilter::Info).init();
    //     let result = run_tests::<MyCpu>(TestSelector::ALL);
    //     assert!(result.is_ok(), "TEST FAILED: {}", result.unwrap_err());
    // }

    // #[test]
    // fn test_cpu_branch_timing_tests() {
    //     // call run_cpu_for_file for all the files inside the branch_timing folder
    //     let test_files = vec![
    //         "../test_files/branch_timing/1.Branch_Basics.nes",
    //         "../test_files/branch_timing/2.Backward_Branch.nes",
    //         "../test_files/branch_timing/3.Forward_Branch.nes",
    //     ];

    //     run_tests::<MyCpu>(test_files, TestSelector::All);
    // }
}
