use cpu::MyCpu;
use log::LevelFilter;
use tudelft_nes_ppu::run_cpu;
use tudelft_nes_test::TestableCpu;
mod cartridge;
mod cpu;
mod mapper;
mod tests;

/**************************************************************************/
/*                  Main Function of the NES Emulator                     */
/*                      Running the Emulator                              */
/* To run the emulator update path of iNes file in line 18 in src/main.rs */
/* Run command cargo run path in terminal                                 */
/**************************************************************************/
fn main() {
    env_logger::builder().filter_level(LevelFilter::Info).init();

    let nes_path = std::env::args().nth(1).unwrap_or_else(|| {
        log::error!("Usage: <program> <nes_file>");
        std::process::exit(1);
    });
    let nes_bytes = std::fs::read(&nes_path).unwrap_or_else(|e| {
        log::error!("Failed to read NES file {}: {}", nes_path, e);
        std::process::exit(1);
    });

    let cpu = MyCpu::get_cpu(nes_bytes.as_slice()).expect("Failed to create CPU");

    let mirroring = cpu.get_mirroring();
    log::info!("running cpu");
    run_cpu(cpu, mirroring);
}
