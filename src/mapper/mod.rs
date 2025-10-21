mod nrom;
pub use nrom::NRom; // for use in this file

use crate::cartridge::{Cartridge, CartridgeHeader};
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
    fn cpu_read(&self, addr: u16) -> Result<u8, MapperError>;
    fn ppu_read(&self, addr: u16) -> Result<u8, MapperError>;
}

pub const MAPPER_ID_NROM: u8 = 0;

pub fn mapper_from_cartridge(cartridge: Cartridge) -> Result<Box<dyn Mapper>, MapperError> {
    match cartridge.header.mapper_id {
        MAPPER_ID_NROM => Ok(Box::new(
            NRom::new(
                cartridge.prg_rom,
                cartridge.chr_rom,
                cartridge.mirroring,
                cartridge.chr_ram,
            )
            .map_err(|e| MapperError::ValidationFailed(e.to_string()))?,
        )),
        _ => Err(MapperError::UnsupportedMapper(cartridge.header.mapper_id)),
    }
}
