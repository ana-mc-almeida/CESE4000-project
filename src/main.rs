use std::io;
use std::io::Read;
use log::LevelFilter;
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
    let rom = include_bytes!(r"C:\Users\lenovo\group-10\test_files\Super_mario_brothers.nes");
    let mut cpu = MyCpu::get_cpu(rom).expect("Failed to create CPU");

    log::info!("running cpu");
    run_cpu(cpu, Mirroring::Horizontal);
}
