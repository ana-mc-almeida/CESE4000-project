use crate::mapper::*;
use std::error::Error;
use std::fmt;
use thiserror::Error;
use tudelft_nes_ppu::Mirroring;

// holds all the data for a loaded NES ROM
pub struct NRom {
    pub prg_rom: Vec<u8>,
    pub chr_rom: Option<Vec<u8>>,
    pub mapper: u8, // 0 for NROM
    pub screen_mirroring: Mirroring,
    pub chr_ram: Option<[u8; 0x2000]>, // Optional CHR RAM (8KB)
}

// holds all the different error conditions
#[derive(Debug, Error)]
pub enum NromError {
    #[error("Invalid PRG ROM size for NROM")]
    InvalidPrgSize,
    #[error("Invalid CHR ROM size for NROM")]
    InvalidChrSize,
    #[error("Invalid mapper type (not NROM)")]
    InvalidMapperType,
    #[error("Out of bounds memory access")]
    OutOfBoundsAccess,
}

impl NRom {
    pub fn validate(&self) -> Result<(), NromError> {
        if self.mapper != 0 {
            return Err(NromError::InvalidMapperType);
        }
        if self.prg_rom.len() != 0x4000 && self.prg_rom.len() != 0x8000 {
            return Err(NromError::InvalidPrgSize);
        }
        if self.chr_rom.as_ref().unwrap().len() != 0x2000 {
            return Err(NromError::InvalidChrSize);
        }
        Ok(())
    }
}

impl MapperTrait for NRom {
    fn new(
        prg_rom: Vec<u8>,
        chr_rom: Option<Vec<u8>>,
        screen_mirroring: Mirroring,
        mapper: u8,
        chr_ram: Option<[u8; 0x2000]>,
    ) -> Result<Self, MapperError> {
        let nrom = NRom {
            prg_rom,
            chr_rom,
            mapper,
            screen_mirroring,
            chr_ram,
        };
        nrom.validate().map_err(MapperError::NromError)?;
        Ok(nrom)
    }

    // defines a function to read a byte from ROM, given an address
    fn cpu_read(&self, addr: u16) -> Result<u8, MapperError> {
        //error if the address is beyond the valid range
        if addr < 0x8000 || addr > 0xFFFF {
            return Err(MapperError::NromError(NromError::OutOfBoundsAccess));
        }
        // calculates offset
        let mut offset = addr as usize - 0x8000;
        // handles mirroring for 16kb PRG ROMs
        if self.prg_rom.len() == 0x4000 && offset >= 0x4000 {
            offset %= 0x4000;
        }
        if offset >= self.prg_rom.len() {
            return Err(MapperError::NromError(NromError::OutOfBoundsAccess));
        }
        // returns byte if all checks pass
        Ok(self.prg_rom[offset])
    }

    // defines a function to read a byte from the CHR ROM
    fn ppu_read(&self, addr: u16) -> Result<u8, MapperError> {
        // error if outside range
        if addr >= 0x2000 {
            return Err(MapperError::NromError(NromError::OutOfBoundsAccess));
        }
        // returns byte at given address if address is valid
        Ok(self.chr_rom.as_ref().unwrap()[addr as usize])
    }

    // NROM boards have no registers to write to, so this function does nothing.
    fn cpu_write(&mut self, _addr: u16, _data: u8) -> Result<(), MapperError> {
        // NROM ignores all writes to the cartridge space.
        Ok(())
    }

    // NROM cartridges use CHR ROM (Read-Only Memory), so you cannot write to them.
    fn ppu_write(&mut self, addr: u16, data: u8) -> Result<(), MapperError> {
        // If the cartridge is one of the very rare NROMs with CHR RAM, write to it.
        if let Some(ref mut chr_ram) = self.chr_ram {
            if addr < 0x2000 {
                chr_ram[addr as usize] = data;
            }
        }
        // Otherwise, the write is ignored.
        Ok(())
    }
}
