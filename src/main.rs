use cpu::MyCpu;
use log::LevelFilter;
use std::fs::read;
use tudelft_nes_ppu::run_cpu;
use tudelft_nes_test::TestableCpu;
mod cartridge;
mod cpu;
mod mapper;
mod tests;

/**************************************************************************/
/*                  Main Function of the NES Emulator                     */
/*                      Running the Emulator                              */
/* To run the emulator run the program and pass the path to a NES rom as  */ 
/* an argument.                                                           */
/* Example:                                                               */
/* cargo run . test_files/games/batman.nes                                */
/**************************************************************************/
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
    run_cpu(cpu, mirroring);
}
