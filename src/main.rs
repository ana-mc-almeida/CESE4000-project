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

    let mut cpu = MyCpu::get_cpu(buffer.as_slice()).expect("Failed to create CPU");
    cpu.reset();

    log::info!("running cpu");
    run_cpu(cpu, Mirroring::Horizontal);
}
