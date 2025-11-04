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
    let rom = include_bytes!(r"../test_files/games/Super_mario_brothers.nes");
    let cpu = MyCpu::get_cpu(rom).expect("Failed to create CPU");
    let mirroring = cpu.get_mirroring();
    log::info!("running cpu");
    run_cpu(cpu, mirroring);
}
