use log::LevelFilter;
use std::io::Read;
use std::{fs::read, io};
use tudelft_nes_ppu::{run_cpu, Mirroring};
use tudelft_nes_test::TestableCpu;

mod cpu;
mod mapper;
mod tests;
use cpu::MyCpu;
mod cartridge;

fn main() {
    env_logger::builder().filter_level(LevelFilter::Info).init();

    let rom_path = std::env::args().nth(1).unwrap_or_else(|| {
        eprintln!("Usage: nes-project <path-to-rom>");
        std::process::exit(1);
    });
    let rom = read(&rom_path).unwrap_or_else(|err| {
        eprintln!("Failed to read ROM '{}': {}", rom_path, err);
        std::process::exit(1);
    });
    let cpu = MyCpu::get_cpu(rom.as_slice()).expect("Failed to create CPU");
    let mirroring = cpu.get_mirroring();

    log::info!("running cpu");
    run_cpu(cpu, mirroring);
}
