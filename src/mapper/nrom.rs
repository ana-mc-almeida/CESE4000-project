use crate::mapper::*;

use tudelft_nes_ppu::Mirroring;

// holds all the data for a loaded NES ROM
pub struct NRom {
    pub prg_banks: u8,
    pub prg_rom: Vec<u8>,
    pub chr_rom: Option<Vec<u8>>,
    pub chr_ram: Option<Vec<u8>>,
    /// PRG RAM mapped at $6000-$7FFF (8 KB)
    pub prg_ram: Vec<u8>,
    pub screen_mirroring: Mirroring,
}

impl NRom {
    pub fn new(prg_rom: Vec<u8>, chr_rom: Option<Vec<u8>>, screen_mirroring: Mirroring) -> Self {
        let banks = prg_rom.len() / 0x4000;

        match chr_rom {
            Some(ref chr) => Self {
                prg_banks: banks as u8,
                prg_rom,
                chr_rom: Some(chr.clone()),
                chr_ram: None,
                prg_ram: vec![0; 0x2000],
                screen_mirroring,
            },
            _ => Self {
                prg_banks: banks as u8,
                prg_rom,
                chr_rom: None,
                chr_ram: Some(vec![0; 0x2000]),
                prg_ram: vec![0; 0x2000],
                screen_mirroring,
            },
        }
    }
}

const NROM_PRG_ROM_START: u16 = 0x8000;
const NROM_PRG_ROM_END: u16 = 0xFFFF;

const NROM_PRG_RAM_START: u16 = 0x6000;
const NROM_PRG_RAM_END: u16 = 0x7FFF;

const NROM_CHR_ROM_START: u16 = 0x0000;
const NROM_CHR_ROM_END: u16 = 0x1FFF;

impl Mapper for NRom {
    fn cpu_read(&self, addr: u16) -> u8 {
        match addr {
            NROM_PRG_RAM_START..=NROM_PRG_RAM_END => {
                // Cartridge RAM area
                let index = (addr - NROM_PRG_RAM_START) as usize;
                return self.prg_ram[index];
            }
            NROM_PRG_ROM_START..=NROM_PRG_ROM_END => {
                let offset = match self.prg_banks {
                    1 => (addr - 0x8000) % 0x4000, // Mirror for NROM-128
                    2 => addr - 0x8000,            // Straight mapping for NROM-256
                    _ => unreachable!("Invalid PRG bank count"),
                };

                self.prg_rom[offset as usize]
            }
            _ => {
                // FIXME: should not panic!
                panic!("NROM: CPU read from invalid address: {:04X}", addr);
            }
        }
    }

    fn cpu_write(&mut self, _addr: u16, _data: u8) {
        // handle writes to cartridge RAM ($6000-$7FFF)
        match _addr {
            NROM_PRG_RAM_START..=NROM_PRG_RAM_END => {
                println!(
                    "Write to {:04X}: {:02X} | Memory around 0x6000: {:02X} {:02X} {:02X} {:02X}",
                    _addr,
                    _data,
                    self.prg_ram[0x5FFF],
                    self.prg_ram[0x6000],
                    self.prg_ram[0x6001],
                    self.prg_ram[0x6002]
                );
                let index = (_addr - NROM_PRG_RAM_START) as usize;
                self.prg_ram[index] = _data;
            }
            _ => {
                // Writes to PRG ROM are ignored for NROM
            }
        }
    }

    fn ppu_read(&self, addr: u16) -> u8 {
        match addr {
            NROM_CHR_ROM_START..=NROM_CHR_ROM_END => {
                if let Some(ref ram) = self.chr_ram {
                    return ram[addr as usize];
                } else {
                    return self.chr_rom.as_ref().unwrap()[addr as usize];
                }
            }
            _ => {
                // FIXME: should not panic!
                panic!("NROM: PPU read from invalid address: {:04X}", addr);
            }
        }
    }

    fn ppu_write(&mut self, addr: u16, data: u8) {
        match addr {
            NROM_CHR_ROM_START..=NROM_CHR_ROM_END => {
                // Only the RAM is writable
                if let Some(ref mut ram) = self.chr_ram {
                    ram[addr as usize] = data;
                }
            }
            _ => {}
        }
    }

    fn get_mirroring(&self) -> Mirroring {
        self.screen_mirroring
    }
}

#[cfg(test)]
mod nrom_tests {
    use super::*;

    #[test]
    fn test_nrom_creation_with_chr_rom() {
        let prg_rom = vec![0; 0x4000];
        let chr_rom = Some(vec![0; 0x2000]);
        let mirroring = Mirroring::Horizontal;

        let nrom = NRom::new(prg_rom, chr_rom, mirroring);
        assert_eq!(nrom.prg_banks, 1);
        assert!(nrom.chr_rom.is_some());
        assert!(nrom.chr_ram.is_none());
        assert_eq!(nrom.get_mirroring(), Mirroring::Horizontal);
        assert_eq!(nrom.prg_rom.len(), 0x4000);
        assert_eq!(nrom.chr_rom.as_ref().unwrap().len(), 0x2000);
    }

    #[test]
    fn test_nrom_creation_with_chr_ram() {
        let prg_rom = vec![0; 0x8000];
        let mirroring = Mirroring::Vertical;

        let nrom = NRom::new(prg_rom, None, mirroring);
        assert_eq!(nrom.prg_banks, 2);
        assert!(nrom.chr_rom.is_none());
        assert!(nrom.chr_ram.is_some());
        assert_eq!(nrom.chr_ram.as_ref().unwrap().len(), 0x2000);
        assert_eq!(nrom.get_mirroring(), Mirroring::Vertical);
    }

    #[test]
    fn test_cpu_read_16k_bank_mirroring() {
        // Create PRG-ROM with identifiable pattern
        let prg_rom: Vec<u8> = (0..0x4000).map(|i| (i & 0xFF) as u8).collect();
        let nrom = NRom::new(prg_rom, Some(vec![0; 0x2000]), Mirroring::Horizontal);

        // For 16 KB PRG, data should mirror at $C000–$FFFF
        let val1 = nrom.cpu_read(0x8000);
        let val2 = nrom.cpu_read(0xC000);

        assert_eq!(val1, val2);
    }

    #[test]
    fn test_cpu_read_32k_bank_no_mirroring() {
        let prg_rom: Vec<u8> = (0..0x8000).map(|i| (i & 0xFF) as u8).collect();
        let nrom = NRom::new(prg_rom, Some(vec![0; 0x2000]), Mirroring::Vertical);

        // $8000 should map to 0x00, $C000 should map to offset 0x4000
        assert_eq!(nrom.cpu_read(0x8000), 0x00);
        assert_eq!(nrom.cpu_read(0xC000), 0x00); // since pattern repeats every 256 bytes
        assert_eq!(nrom.cpu_read(0x8000 + 0x1234), (0x1234 & 0xFF) as u8);
    }

    #[test]
    fn test_ppu_read_chr_rom() {
        let mut chr_rom = vec![0; 0x2000];
        chr_rom[0x10] = 0xAB;
        let nrom = NRom::new(vec![0; 0x4000], Some(chr_rom), Mirroring::Horizontal);

        assert_eq!(nrom.ppu_read(0x10), 0xAB);
    }

    #[test]
    fn test_ppu_read_write_chr_ram() {
        let mut nrom = NRom::new(vec![0; 0x4000], None, Mirroring::Vertical);

        // Initially zeroed RAM
        assert_eq!(nrom.ppu_read(0x0100), 0x00);

        // Write value and read back
        nrom.ppu_write(0x0100, 0x55);
        assert_eq!(nrom.ppu_read(0x0100), 0x55);
    }

    #[test]
    fn test_cpu_write_no_effect() {
        let prg_rom = (0..0x4000).map(|i| i as u8).collect::<Vec<u8>>();
        let mut nrom = NRom::new(
            prg_rom.clone(),
            Some(vec![0; 0x2000]),
            Mirroring::Horizontal,
        );

        // Try to "write" to PRG-ROM area
        nrom.cpu_write(0x8000, 0xAA);

        // Ensure it didn’t modify PRG-ROM contents
        assert_eq!(nrom.cpu_read(0x8000), prg_rom[0]);
    }

    #[test]
    fn test_ppu_write_no_effect_on_chr_rom() {
        let mut chr_rom = vec![0x11; 0x2000];
        let mut nrom = NRom::new(
            vec![0; 0x4000],
            Some(chr_rom.clone()),
            Mirroring::Horizontal,
        );

        // Write attempt to CHR-ROM should not modify data
        nrom.ppu_write(0x0005, 0xEE);
        assert_eq!(nrom.ppu_read(0x0005), 0x11);
    }
}
