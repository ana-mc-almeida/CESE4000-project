use std::error::Error;
use std::fmt;

#[derive(Debug, PartialEq)]
// for different mirroring modes for NES
pub enum Mirroring {
    VERTICAL,
    HORIZONTAL,
    FourScreen,
}

// holds all the data for a loaded NES ROM
pub struct NRom {
    pub prg_rom: Vec<u8>,
    pub chr_rom: Vec<u8>,
    pub mapper: u8, // 0 for NROM
    pub screen_mirroring: Mirroring,
}

// holds all the different error conditions
#[derive(Debug)]
pub enum NromError {
    InvalidPrgSize,
    InvalidChrSize,
    InvalidMapperType,
    OutOfBoundsAccess,
}

// allows errors to be printed as readable messages
impl fmt::Display for NromError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            NromError::InvalidPrgSize => write!(f, "Invalid PRG ROM size for NROM"),
            NromError::InvalidChrSize => write!(f, "Invalid CHR ROM size for NROM"),
            NromError::InvalidMapperType => write!(f, "Invalid mapper type (not NROM)"),
            NromError::OutOfBoundsAccess => write!(f, "Out of bounds memory access"),
        }
    }
}

//implements the standard error trait
impl Error for NromError {}

impl NRom {

    pub fn validate(&self) -> Result<(), NromError> {
        if self.mapper != 0 {
            return Err(NromError::InvalidMapperType);
        }
        if self.prg_rom.len() != 0x4000 && self.prg_rom.len() != 0x8000 {
            return Err(NromError::InvalidPrgSize);
        }
        if self.chr_rom.len() != 0x2000 {
            return Err(NromError::InvalidChrSize);
        }
        Ok(())
    }

    // defines a function to read a byte from ROM, given an address
     pub fn cpu_read(&self, addr: u16) -> Result<u8, NromError> {
        //error if the address is beyond the valid range
        if addr < 0x8000 || addr > 0xFFFF {
            return Err(NromError::OutOfBoundsAccess);
        }
        // calculates offset
        let mut offset = addr as usize - 0x8000;
        // handles mirroring for 16kb PRG ROMs
        if self.prg_rom.len() == 0x4000 && offset >= 0x4000 {
            offset %= 0x4000;
        }
        if offset >= self.prg_rom.len() {
            return Err(NromError::OutOfBoundsAccess);
        }
        // returns byte if all checks pass
        Ok(self.prg_rom[offset])
    }

    // defines a function to read a byte from the CHR ROM
    pub fn ppu_read(&self, addr: u16) -> Result<u8, NromError> {
        // error if outside range
        if addr >= 0x2000 {
            return Err(NromError::OutOfBoundsAccess);
        }
        // returns byte at given address if address is valid
        Ok(self.chr_rom[addr as usize])
    }
}

fn main() {
    println!("NROM module compiles!");
}