use crate::mapper::*;
use tudelft_nes_ppu::Mirroring;

// Internal registers for MMC1 state
struct Control {
    mirroring: u8, // 0: One-Screen Lower, 1: One-Screen Upper, 2: Vertical, 3: Horizontal
    mirroring: u8, // 0: One-Screen Lower, 1: One-Screen Upper, 2: Vertical, 3: Horizontal
    prg_rom_bank_mode: u8, // 0,1: 32KB mode; 2: 16KB fix first; 3: 16KB fix last
    chr_rom_bank_mode: u8, // 0: 8KB mode; 1: 4KB mode
}

impl Control {
    fn new() -> Self {
        Self {
            mirroring: 0,
            prg_rom_bank_mode: 3, // Defaults to mode 3 on power-up
            chr_rom_bank_mode: 0,
        }
    }

    fn update(&mut self, data: u8) {
        self.mirroring = data & 0b11;
        self.prg_rom_bank_mode = (data >> 2) & 0b11;
        self.chr_rom_bank_mode = (data >> 4) & 1;
    }
}

pub struct MMC1 {
    prg_rom: Vec<u8>,
    prg_ram: Vec<u8>,
    prg_banks: u8,
    chr_rom: Option<Vec<u8>>,
    chr_ram: Option<Vec<u8>>,


    control: Control,
    shift_register: u8,
    shift_counter: u8,

    chr_bank_0: u8,
    chr_bank_1: u8,
    prg_bank: u8,
}

impl MMC1 {
    pub fn new(prg_rom: Vec<u8>, chr_rom: Option<Vec<u8>>) -> Self {
        let prg_banks = (prg_rom.len() / 0x4000) as u8;

        let (chr_rom, chr_ram) = if chr_rom.is_some() {
            (chr_rom, None)
        } else {
            // MMC1 supports up to 8KB of CHR RAM
            (None, Some(vec![0; 0x2000]))
        };

        Self {
            prg_rom,
            prg_banks,
            prg_ram: vec![0; 0x8000],
            chr_rom,
            chr_ram,
            control: Control::new(),
            shift_register: 0,
            shift_counter: 0,
            chr_bank_0: 0,
            chr_bank_1: 0,
            prg_bank: 0,
        }
    }

    // Called when the shift register is full
    fn write_register(&mut self, addr: u16) {
        let value = self.shift_register;
        match addr {
            NROM_PRG_RAM_START..=0x7FFF => {
                let index = (addr - NROM_PRG_RAM_START) as usize;
                self.prg_ram[index] = value;

                //println!(
                //    "write_register Write to {:04X}: {:02X} | Memory around 0x6000: {:02X} {:02X} {:02X} {:02X}",
                //    addr,
                //    value,
                //    self.prg_ram[0x5FFF],
                //    self.prg_ram[0x6000],
                //    self.prg_ram[0x6001],
                //    self.prg_ram[0x6002]
                //);
            }
            0x8000..=0x9FFF => self.control.update(value),
            0xA000..=0xBFFF => self.chr_bank_0 = value & 0x1F,
            0xC000..=0xDFFF => self.chr_bank_1 = value & 0x1F,
            0xE000..=0xFFFF => self.prg_bank = value & 0x0F,
            _ => (),
        }
    }
}

const NROM_PRG_RAM_START: u16 = 0x6000;

impl Mapper for MMC1 {
    fn cpu_read(&self, addr: u16) -> u8 {
        match addr {
            NROM_PRG_RAM_START..=0x8000 => {
                //println!(
                //    "cpu_read MMC1 Read from {:04X} | Memory around 0x6000: {:02X} {:02X} {:02X} {:02X}",
                //    addr,
                //    self.prg_ram[0x5FFF],
                //    self.prg_ram[0x6000],
                //    self.prg_ram[0x6001],
                //    self.prg_ram[0x6002]
                //);
                // Cartridge RAM area
                let index = (addr - NROM_PRG_RAM_START) as usize;
                return self.prg_ram[index];
            }
            _ => (),
        }
        if addr < 0x8000 {
            return 0;
        }

        let bank_size_16k = 0x4000_u32;
        let prg_bank_mask = self.prg_banks - 1;

        let mapped_addr = match self.control.prg_rom_bank_mode {
            0 | 1 => {
                // 32KB mode, switchable bank at $8000
                let bank = (self.prg_bank & 0b1110) & prg_bank_mask;
                (bank as u32 * bank_size_16k) + (addr & 0x7FFF) as u32
            }
            2 => {
                // Fix first bank at $8000, switch 16KB bank at $C000
                if addr >= 0xC000 {
                    let bank = self.prg_bank & prg_bank_mask;
                    (bank as u32 * bank_size_16k) + (addr & 0x3FFF) as u32
                } else {
                    (addr & 0x3FFF) as u32 // First bank
                }
            }
            3 => {
                // Fix last bank at $C000, switch 16KB bank at $8000
                if addr < 0xC000 {
                    let bank = self.prg_bank & prg_bank_mask;
                    (bank as u32 * bank_size_16k) + (addr & 0x3FFF) as u32
                } else {
                    let last_bank = self.prg_banks - 1;
                    (last_bank as u32 * bank_size_16k) + (addr & 0x3FFF) as u32
                }
            }
            _ => unreachable!(),
        };

        self.prg_rom[mapped_addr as usize]
    }

    fn cpu_write(&mut self, addr: u16, data: u8) {
        match addr {
            NROM_PRG_RAM_START..=0x8000 => {
                let index = (addr - NROM_PRG_RAM_START) as usize;
                self.prg_ram[index] = data;

                //println!(
                //    "cpu_write MMC1 Write to {:04X}: {:02X} | Memory around 0x6000: {:02X} {:02X} {:02X} {:02X}",
                //    addr,
                //    data,
                //    self.prg_ram[0x5FFF],
                //    self.prg_ram[0x6000],
                //    self.prg_ram[0x6001],
                //    self.prg_ram[0x6002]
                //);
                return;
            }
            _ => (),
        }

        if addr < 0x8000 {
            return;
        }

        // Reset if bit 7 is set
        if data & 0x80 != 0 {
            self.shift_register = 0;
            self.shift_counter = 0;
            // On reset, control register bits 3 and 4 are set
            self.control.prg_rom_bank_mode = 3;
            return;
        }

        // Correctly shift the bit in
        self.shift_register = (self.shift_register >> 1) | ((data & 1) << 4);
        self.shift_counter += 1;

        if self.shift_counter == 5 {
            self.write_register(addr);
            self.shift_register = 0;
            self.shift_counter = 0;
        }
    }

    fn ppu_read(&self, addr: u16) -> u8 {
        if addr > 0x1FFF {
            return 0;
        }
        if addr > 0x1FFF {
            return 0;
        }

        let chr_data = self.chr_rom.as_ref().or(self.chr_ram.as_ref()).unwrap();
        let num_banks = (chr_data.len() / 0x1000).max(1); // Get number of 4KB banks
        let bank_size_4k = 0x1000_u32;

        let mapped_addr = if self.control.chr_rom_bank_mode == 0 {
            // 8KB mode
            let bank = self.chr_bank_0 & 0b11110;
            (bank as u32 * bank_size_4k) + addr as u32
        } else {
            // 4KB mode
        } else {
            // 4KB mode
            if addr < 0x1000 {
                let bank = self.chr_bank_0 as usize % num_banks;
                (bank as u32 * bank_size_4k) + addr as u32
            } else {
                let bank = self.chr_bank_1 as usize % num_banks;
                (bank as u32 * bank_size_4k) + (addr & 0x0FFF) as u32
            }
        };
        chr_data[mapped_addr as usize]
    }

    fn ppu_write(&mut self, addr: u16, data: u8) {
        if let Some(ref mut ram) = self.chr_ram {
            let num_banks = (ram.len() / 0x1000).max(1);
            if addr <= 0x1FFF {
                let bank_size_4k = 0x1000_u32;
                let mapped_addr = if self.control.chr_rom_bank_mode == 0 {
                    let bank = (self.chr_bank_0 & 0b11110) as usize % num_banks;
                    (bank as u32 * bank_size_4k) + addr as u32
                } else {
                    if addr < 0x1000 {
                        let bank = self.chr_bank_0 as usize % num_banks;
                        (bank as u32 * bank_size_4k) + addr as u32
                    } else {
                        let bank = self.chr_bank_1 as usize % num_banks;
                        (bank as u32 * bank_size_4k) + (addr & 0x0FFF) as u32
                    }
                };
                if (mapped_addr as usize) < ram.len() {
                    ram[mapped_addr as usize] = data;
                }
            }
        }
    }

    fn get_mirroring(&self) -> Mirroring {
        match self.control.mirroring {
            0 => Mirroring::SingleScreenLower,
            1 => Mirroring::SingleScreenUpper,
            2 => Mirroring::Vertical,
            3 => Mirroring::Horizontal,
            _ => unreachable!(),
        }
    }
}

#[cfg(test)]
mod mmc1_tests {
    use super::*;

    #[test]
    fn test_mmc1_creation_with_chr_rom() {
        let prg_rom = vec![0; 0x8000]; // 32KB
        let chr_rom = Some(vec![0; 0x2000]); // 8KB

        let mmc1 = MMC1::new(prg_rom, chr_rom);
        assert_eq!(mmc1.prg_banks, 2);
        assert!(mmc1.chr_rom.is_some());
        assert!(mmc1.chr_ram.is_none());
        assert_eq!(mmc1.chr_rom.as_ref().unwrap().len(), 0x2000);
    }

    #[test]
    fn test_mmc1_creation_with_chr_ram() {
        let prg_rom = vec![0; 0x8000];

        let mmc1 = MMC1::new(prg_rom, None);
        assert_eq!(mmc1.prg_banks, 2);
        assert!(mmc1.chr_rom.is_none());
        assert!(mmc1.chr_ram.is_some());
        assert_eq!(mmc1.chr_ram.as_ref().unwrap().len(), 0x2000);
    }

    #[test]
    fn test_shift_register_reset_on_bit_7() {
        let prg_rom = vec![0; 0x8000];
        let mut mmc1 = MMC1::new(prg_rom, None);

        // Write a few bits
        mmc1.cpu_write(0x8000, 0x01);
        mmc1.cpu_write(0x8000, 0x00);

        // Reset with bit 7 set
        mmc1.cpu_write(0x8000, 0x80);

        assert_eq!(mmc1.shift_register, 0);
        assert_eq!(mmc1.shift_counter, 0);
        assert_eq!(mmc1.control.prg_rom_bank_mode, 3);
    }

    #[test]
    fn test_control_register_write() {
        let prg_rom = vec![0; 0x8000];
        let mut mmc1 = MMC1::new(prg_rom, None);

        // Write 5 bits to control register at $8000-$9FFF
        // Value: 0b00011 (horizontal mirroring, prg mode 0, chr 8KB mode)
        mmc1.cpu_write(0x8000, 0x01); // bit 0 = 1
        mmc1.cpu_write(0x8000, 0x01); // bit 1 = 1
        mmc1.cpu_write(0x8000, 0x00); // bit 2 = 0
        mmc1.cpu_write(0x8000, 0x00); // bit 3 = 0
        mmc1.cpu_write(0x8000, 0x00); // bit 4 = 0

        assert_eq!(mmc1.control.mirroring, 3); // Horizontal
        assert_eq!(mmc1.control.prg_rom_bank_mode, 0);
        assert_eq!(mmc1.control.chr_rom_bank_mode, 0);
        assert_eq!(mmc1.get_mirroring(), Mirroring::Horizontal);
    }

    #[test]
    fn test_chr_bank_0_write() {
        let prg_rom = vec![0; 0x8000];
        let mut mmc1 = MMC1::new(prg_rom, None);

        // Write to CHR bank 0 register ($A000-$BFFF)
        // Value: 0b00101 = 5
        mmc1.cpu_write(0xA000, 0x01);
        mmc1.cpu_write(0xA000, 0x00);
        mmc1.cpu_write(0xA000, 0x01);
        mmc1.cpu_write(0xA000, 0x00);
        mmc1.cpu_write(0xA000, 0x00);

        assert_eq!(mmc1.chr_bank_0, 5);
    }
}
