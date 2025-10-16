mod nrom;
pub use nrom::NRom; // for use in this file
use tudelft_nes_ppu::Mirroring;

use thiserror::Error;

#[derive(Debug, Error)]
pub enum MapperError {
    #[error("Unsupported mapper: {0}")]
    UnsupportedMapper(u8),
    #[error("NROM mapper error: {0}")]
    NromError(#[from] nrom::NromError),
    // TBD MMC1 error
}

pub trait MapperTrait: Send {
    fn new(
        prg_rom: Vec<u8>,
        chr_rom: Option<Vec<u8>>,
        screen_mirroring: Mirroring,
        mapper: u8,
        chr_ram: Option<[u8; 0x2000]>, // Optional CHR RAM (8KB)
    ) -> Result<Self, MapperError>
    where
        Self: Sized;
    fn cpu_read(&self, addr: u16) -> Result<u8, MapperError>;
    fn ppu_read(&self, addr: u16) -> Result<u8, MapperError>;
}

pub struct Mapper;

impl Mapper {
    pub fn new(
        prg_rom: Vec<u8>,
        chr_rom: Option<Vec<u8>>,
        mirroring: Mirroring,
        mapper_id: u8,
        chr_ram: Option<[u8; 0x2000]>,
    ) -> Result<Box<dyn MapperTrait>, MapperError> {
        match mapper_id {
            0 => {
                let nrom = NRom::new(prg_rom, chr_rom, mirroring, mapper_id, chr_ram)?;
                Ok(Box::new(nrom))
            }
            // match for mmc1 here later
            _ => Err(MapperError::UnsupportedMapper(mapper_id)),
        }
    }
}
