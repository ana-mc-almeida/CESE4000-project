use crate::mapper::*;
use std::error::Error;
use std::fmt;
use thiserror::Error;
use tudelft_nes_ppu::Mirroring;

// MMC1 mapper struct with the same base fields as NROM
// plus new fields for the MMC1's internal state and registers.
pub struct Mmc1 {
    pub prg_rom: Vec<u8>,
    pub chr_rom: Option<Vec<u8>>,
    pub mapper: u8,
    pub screen_mirroring: Mirroring,
    pub chr_ram: Option<[u8; 0x2000]>,
    // Bonus - PRG RAM to save game progress ($6000-$7FFF)
    prg_ram: [u8; 0x2000], // 8KB of PRG RAM

    // Internal registers to track the MMC1's state.
    shift_register: u8, // temp storage for serial writes
    write_count: u8,    // number of bits written to shift register
    control: u8,
    chr_bank_0: u8, // first CHR bank (4KB or 8KB)
    chr_bank_1: u8, // second CHR bank (4KB, if in 4KB mode)
    prg_bank: u8,   // selected PRG bank
}

// holds all the different error conditions
#[derive(Debug, Error, PartialEq)]
pub enum Mmc1Error {
    #[error("Invalid PRG ROM size for MMC1 (must be a multiple of 16KB)")]
    InvalidPrgSize,
    #[error("Invalid CHR size for MMC1 (must be a multiple of 4KB if CHR ROM)")]
    InvalidChrSize,
    #[error("Invalid mapper type (expected 1 for MMC1)")]
    InvalidMapperType,
    #[error("Out of bounds memory access in MMC1")]
    OutOfBoundsAccess,
}

impl Mmc1 {
    // Internal `validate` function for MMC1-specific checks.
    fn validate(&self) -> Result<(), Mmc1Error> {
        if self.mapper != 1 {
            return Err(Mmc1Error::InvalidMapperType);
        }
        if self.prg_rom.is_empty() || self.prg_rom.len() % 16384 != 0 {
            return Err(Mmc1Error::InvalidPrgSize);
        }
        if let Some(ref chr) = self.chr_rom {
            if !chr.is_empty() && chr.len() % 4096 != 0 {
                return Err(Mmc1Error::InvalidChrSize);
            }
        }
        Ok(())
    }

    // Helper to get the current mirroring mode from the control register.
    fn get_mirroring_from_control(&self) -> Mirroring {
        match self.control & 0b11 {
            0 => Mirroring::SingleScreenLower,
            1 => Mirroring::SingleScreenUpper,
            2 => Mirroring::Vertical,
            3 => Mirroring::Horizontal,
            4 => Mirroring::FourScreen,
            // Default to a known mirroring mode if single-screen isn't supported in your enum
            _ => Mirroring::Horizontal,
        }
    }
}

// Implementation of MapperTrait for the Mmc1 struct.
impl MapperTrait for Mmc1 {
    fn new(
        prg_rom: Vec<u8>,
        chr_rom: Option<Vec<u8>>,
        screen_mirroring: Mirroring,
        mapper: u8,
        chr_ram: Option<[u8; 0x2000]>,
    ) -> Result<Self, MapperError> {
        let mmc1 = Mmc1 {
            prg_rom,
            chr_rom,
            mapper,
            screen_mirroring,
            chr_ram,
            prg_ram: [0; 0x2000],

            // Set MMC1 registers to their default power-on state.
            control: 0x0C, // Default: 16KB PRG mode, fix last bank.
            shift_register: 0,
            write_count: 0,
            chr_bank_0: 0,
            chr_bank_1: 0,
            prg_bank: 0,
        };
        // Validate and convert the error type to fit existing structure.
        mmc1.validate().map_err(MapperError::Mmc1Error)?;
        Ok(mmc1)
    }

    // The cpu_read function translates CPU addresses to PRG ROM banks based on MMC1's banking mode.
    fn cpu_read(&self, addr: u16) -> Result<u8, MapperError> {
        match addr {
            0x6000..=0x7FFF => Ok(self.prg_ram[(addr - 0x6000) as usize]),
            0x8000..=0xFFFF => {
                let prg_mode = (self.control >> 2) & 0b11;
                let bank_size = 16384;
                let num_banks = self.prg_rom.len() / bank_size;

                let mapped_addr = match prg_mode {
                    // Mode 0 & 1: 32KB switching
                    0 | 1 => {
                        let bank = (self.prg_bank & 0b11110) as usize; // Use top 4 bits, ignore LSB
                        let base = bank * bank_size;
                        base + (addr as usize & 0x7FFF) // 32KB mask
                    }
                    // Mode 2: Fix first bank at $8000, switch bank at $C000
                    2 => {
                        if addr < 0xC000 {
                            addr as usize & 0x3FFF // First bank
                        } else {
                            let bank = self.prg_bank as usize % num_banks;
                            (bank * bank_size) + (addr as usize & 0x3FFF)
                        }
                    }
                    // Mode 3: Fix last bank at $C000, switch bank at $8000
                    3 => {
                        if addr < 0xC000 {
                            let bank = self.prg_bank as usize % num_banks;
                            (bank * bank_size) + (addr as usize & 0x3FFF)
                        } else {
                            let last_bank = num_banks - 1;
                            (last_bank * bank_size) + (addr as usize & 0x3FFF)
                        }
                    }
                    _ => unreachable!(),
                };
                Ok(self.prg_rom[mapped_addr])
            }
            _ => Err(MapperError::Mmc1Error(Mmc1Error::OutOfBoundsAccess)),
        }
    }

    // The ppu_read function now implements CHR bank-switching.
    fn ppu_read(&self, addr: u16) -> Result<u8, MapperError> {
        if addr >= 0x2000 {
            return Err(MapperError::Mmc1Error(Mmc1Error::OutOfBoundsAccess));
        }

        // If CHR RAM is present, read from it
        if let Some(ref chr_ram) = self.chr_ram {
            return Ok(chr_ram[addr as usize]);
        }
        // Otherwise, read from CHR ROM (as before)
        let rom = self
            .chr_rom
            .as_ref()
            .ok_or(MapperError::Mmc1Error(Mmc1Error::OutOfBoundsAccess))?;

        // Determine CHR banking mode from control register
        let chr_mode = (self.control >> 4) & 1;
        let rom = self.chr_rom.as_ref().unwrap(); // Assuming CHR is always present for now

        // Calculate the mapped address based on banking mode
        let mapped_addr = if chr_mode == 0 {
            // 8KB mode
            let bank = (self.chr_bank_0 & 0b11110) as usize; // Use top 4 bits
            (bank * 4096) + addr as usize
        } else {
            // 4KB mode
            if addr < 0x1000 {
                let bank = self.chr_bank_0 as usize;
                (bank * 4096) + (addr as usize & 0x0FFF)
            } else {
                let bank = self.chr_bank_1 as usize;
                (bank * 4096) + (addr as usize & 0x0FFF)
            }
        };
        Ok(rom[mapped_addr])
    }

    // To handle the serial write logic.
    fn cpu_write(&mut self, addr: u16, data: u8) -> Result<(), MapperError> {
        match addr {
            // first checks where the write is happening
            0x6000..=0x7FFF => {
                // Write to PRG RAM
                self.prg_ram[(addr - 0x6000) as usize] = data;
            }
            0x8000..=0xFFFF => {
                // If reset bit is set, reset the shift register
                if (data & 0x80) != 0 {
                    self.write_count = 0;
                    self.shift_register = 0;
                    self.control |= 0x0C;
                    return Ok(());
                }

                // Shift LSB of data into the shift register
                // done 5 times to build a 5-bit value
                self.shift_register = (self.shift_register >> 1) | ((data & 1) << 4);
                self.write_count += 1;

                // After 5 writes, latch the value into one of the MMC1's registers
                if self.write_count == 5 {
                    let target_reg = (addr >> 13) & 0b11;
                    match target_reg {
                        0 => {
                            // Control Register
                            self.control = self.shift_register;
                            self.screen_mirroring = self.get_mirroring_from_control();
                        }
                        1 => self.chr_bank_0 = self.shift_register, // CHR Bank 0
                        2 => self.chr_bank_1 = self.shift_register, // CHR Bank 1
                        3 => self.prg_bank = self.shift_register,   // PRG Bank
                        _ => unreachable!(),
                    }
                    // Reset for next write sequence
                    self.write_count = 0;
                    self.shift_register = 0;
                }
            }
            _ => {} // Writes outside cartridge space are ignored by the mapper
        }
        Ok(())
    }

    // This handles writes to CHR RAM, if present.
    fn ppu_write(&mut self, addr: u16, data: u8) -> Result<(), MapperError> {
        if addr >= 0x2000 {
            return Err(MapperError::Mmc1Error(Mmc1Error::OutOfBoundsAccess));
        }
        if let Some(ref mut chr_ram) = self.chr_ram {
            chr_ram[addr as usize] = data;
        }
        // If it's CHR ROM, the write is simply ignored.
        Ok(())
    }
}
