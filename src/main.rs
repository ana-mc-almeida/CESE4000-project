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

    let nes_path = std::env::args()
        .nth(1)
        .expect("Usage: <program> <nes_file>");
    let nes_bytes = std::fs::read(&nes_path).unwrap_or_else(|e| {
        panic!("failed to read {}: {}", nes_path, e);
    });

    let cpu = MyCpu::get_cpu(nes_bytes.as_slice()).expect("Failed to create CPU");

    log::info!("running cpu");
    run_cpu(cpu, Mirroring::Horizontal);
}
