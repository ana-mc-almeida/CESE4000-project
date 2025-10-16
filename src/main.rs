use log::LevelFilter;
use tudelft_nes_ppu::{run_cpu, Mirroring};
mod cpu;
mod mapper;
mod tests;
use cpu::MyCpu;
mod cartridge;

fn main() {
    env_logger::builder().filter_level(LevelFilter::Info).init();

    let cpu = MyCpu::default();

    log::info!("running cpu");
    run_cpu(cpu, Mirroring::Horizontal);
}
