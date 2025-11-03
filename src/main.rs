use log::LevelFilter;
use std::io;
use std::io::Read;
use tudelft_nes_ppu::{run_cpu, Mirroring};
use tudelft_nes_test::TestableCpu;

mod cpu;
mod mapper;
mod tests;
use cpu::MyCpu;
mod cartridge;

fn main() {
    env_logger::builder().filter_level(LevelFilter::Info).init();

    let mut buffer = vec![];
    io::stdin().read(&mut buffer).unwrap();
    // let rom = include_bytes!(r"../test_files/games/Super_mario_brothers.nes");
    let rom = include_bytes!(r"../test_files/games/Dr_Mario.nes");
    // let rom = include_bytes!(r"../test_files/nestest.nes");
    // let rom = include_bytes!(r"../test_files/branch_timing/1.Branch_Basics.nes");
    // let rom = include_bytes!(r"../test_files/branch_timing/2.Backward_Branch.nes");
    // let rom = include_bytes!(r"../test_files/branch_timing/3.Forward_Branch.nes");
    // let rom = include_bytes!(r"../test_files/ppu/color_test.nes");
    // let rom = include_bytes!(r"../test_files/zelda.nes");
    // let rom = include_bytes!(r"../test_files/mmc1_a12.nes");
    let cpu = MyCpu::get_cpu(rom).expect("Failed to create CPU");
    let mirroring = cpu.get_mirroring();

    log::info!("running cpu");
    run_cpu(cpu, mirroring);
}
