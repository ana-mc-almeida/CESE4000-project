mod mmc1;
mod nrom;
pub use nrom::NRom;
use tudelft_nes_ppu::Mirroring;

use crate::cartridge::Cartridge;
use thiserror::Error;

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
}

pub const MAPPER_ID_NROM: u8 = 0;
pub const MAPPER_ID_MMC1: u8 = 1;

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
        _ => Err(MapperError::UnsupportedMapper(cartridge.header.mapper_id)),
    }
}
