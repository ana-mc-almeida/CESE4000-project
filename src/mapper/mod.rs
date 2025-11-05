use crate::cartridge::Cartridge;
pub use nrom::NRom;
use thiserror::Error;
use tudelft_nes_ppu::Mirroring;
mod mmc1;
mod mmc3;
mod nrom;
pub use mmc3::MMC3;

pub const MAPPER_ID_NROM: u8 = 0;
pub const MAPPER_ID_MMC1: u8 = 1;
pub const MAPPER_ID_MMC3: u8 = 4;

#[derive(Debug, Error)]
pub enum MapperError {
    #[error("Mapper of id {0} is not supported")]
    UnsupportedMapper(u8),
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

pub fn mapper_from_cartridge(cartridge: Cartridge) -> Result<Box<dyn Mapper>, MapperError> {
    log::info!("Mapper ID: {}", cartridge.header.mapper_id);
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
