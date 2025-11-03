mod mmc1;
mod nrom;
pub use mmc1::MMC1;
pub use nrom::NRom;
mod mmc3;
pub use mmc3::MMC3;
use tudelft_nes_ppu::Mirroring; // for use in this file

use crate::cartridge::Cartridge;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum MapperError {
    #[error("Out of bounds memory access: {0}")]
    OutOfBoundsAccess(u16),
    #[error("Mapper of id {0} is not supported")]
    UnsupportedMapper(u8),
    #[error("Mapper validation failed: {0}")]
    ValidationFailed(String),
}

pub trait Mapper: Send {
    fn cpu_read(&self, addr: u16) -> u8;
    fn cpu_write(&mut self, addr: u16, data: u8);

    fn ppu_read(&self, addr: u16) -> u8;
    fn ppu_write(&mut self, addr: u16, data: u8);

    fn get_mirroring(&self) -> Mirroring;

    // Needed for IRQ
    fn irq_active(&self) -> bool {
        false
    }
    fn irq_clear(&mut self) {
        // Default implementation does nothing
    }
    fn scanline(&mut self) {
        // Default implementation does nothing
    }
}

pub const MAPPER_ID_NROM: u8 = 0;
pub const MAPPER_ID_MMC1: u8 = 1;
pub const MAPPER_ID_MMC3: u8 = 4;

pub fn mapper_from_cartridge(cartridge: Cartridge) -> Result<Box<dyn Mapper>, MapperError> {
    println!("Mapper ID: {}", cartridge.header.mapper_id);
    match cartridge.header.mapper_id {
        MAPPER_ID_NROM => Ok(Box::new(NRom::new(
            cartridge.prg_rom,
            cartridge.chr_rom,
            cartridge.mirroring,
        ))),
        MAPPER_ID_MMC1 => Ok(Box::new(mmc1::MMC1::new(
            cartridge.prg_rom,
            cartridge.chr_rom,
        ))),
        MAPPER_ID_MMC3 => Ok(Box::new(MMC3::new(
            cartridge.prg_rom,
            cartridge.chr_rom.unwrap(),
        ))),
        _ => Err(MapperError::UnsupportedMapper(cartridge.header.mapper_id)),
    }
}
