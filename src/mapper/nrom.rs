use crate::mapper::*;

use thiserror::Error;
use tudelft_nes_ppu::Mirroring;

// holds all the data for a loaded NES ROM
pub struct NRom {
    pub prg_rom: Vec<u8>,
    pub chr_rom: Option<Vec<u8>>,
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
}

impl NRom {
    pub fn new(
        prg_rom: Vec<u8>,
        chr_rom: Option<Vec<u8>>,
        screen_mirroring: Mirroring,
        chr_ram: Option<[u8; 0x2000]>,
    ) -> Result<Self, NromError> {
        let nrom = NRom {
            prg_rom,
            chr_rom,
            screen_mirroring,
            chr_ram,
        };
        // nrom.validate()?;
        Ok(nrom)
    }

    fn validate(&self) -> Result<(), NromError> {
        if self.prg_rom.len() != 0x4000 && self.prg_rom.len() != 0x8000 {
            return Err(NromError::InvalidPrgSize);
        }
        if self.chr_rom.as_ref().unwrap().len() != 0x2000 {
            return Err(NromError::InvalidChrSize);
        }
        Ok(())
    }
}

impl Mapper for NRom {
    // defines a function to read a byte from ROM, given an address
    fn cpu_read(&self, addr: u16) -> Result<u8, MapperError> {
        //error if the address is beyond the valid range
        if addr < 0x8000 {
            return Err(MapperError::OutOfBoundsAccess(addr));
        }
        // calculates offset
        let mut offset = addr as usize - 0x8000;
        // handles mirroring for 16kb PRG ROMs
        if self.prg_rom.len() == 0x4000 && offset >= 0x4000 {
            offset %= 0x4000;
        }
        if offset >= self.prg_rom.len() {
            return Err(MapperError::OutOfBoundsAccess(addr));
        }
        // returns byte if all checks pass
        Ok(self.prg_rom[offset])
    }

    // defines a function to read a byte from the CHR ROM
    fn ppu_read(&self, addr: u16) -> Result<u8, MapperError> {
        if self.chr_rom.is_none() {
            return Ok(self.chr_ram.as_ref().unwrap()[addr as usize]);
        }

        // error if outside range
        if addr >= 0x2000 || self.chr_rom.is_none() {
            return Err(MapperError::OutOfBoundsAccess(addr));
        }

        // returns byte at given address if address is valid
        Ok(self.chr_rom.as_ref().unwrap()[addr as usize])
    }

    fn ppu_write(&self, _address: u16, _value: u8) -> u8 {
        todo!()
    }

    fn cpu_write(&mut self, _addr: u16, _value: u8) -> Result<(), MapperError> {
        todo!()
    }

    fn get_mirroring(&self) -> Mirroring {
        self.screen_mirroring
    }
}
