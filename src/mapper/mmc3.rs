use tudelft_nes_ppu::Mirroring;

use crate::mapper::Mapper;

const MMC3_RAM_SIZE: usize = 0x8000; // 32KB

const MMC3_PRG_BANK_SIZE: usize = 0x2000; // 8KB
const MMC3_CHR_BANK_SIZE: usize = 0x0400; // 1KB

pub struct MMC3 {
    n_prg_banks: u8,
    n_chr_banks: u8,

    prg_rom: Vec<u8>,
    chr_rom: Vec<u8>,

    target_register: u8,
    prg_bank_mode: bool,
    chr_inversion: bool,

    mirroring: Mirroring,

    registers: [u32; 8],
    chr_banks: [u32; 8],
    prg_banks: [u32; 4],

    irq_active: bool,
    irq_enable: bool,
    irq_counter: u16,
    irq_reload: u16,

    ram: [u8; MMC3_RAM_SIZE],
}

impl MMC3 {
    pub fn new(prg_rom: Vec<u8>, chr_rom: Vec<u8>) -> Self {
        let n_prg_banks = prg_rom.len() / MMC3_PRG_BANK_SIZE;
        let n_chr_banks = chr_rom.len() / MMC3_CHR_BANK_SIZE;

        let mut mapper = MMC3 {
            n_prg_banks: n_prg_banks as u8,
            n_chr_banks: n_chr_banks as u8,
            prg_rom,
            chr_rom,
            target_register: 0,
            prg_bank_mode: false,
            chr_inversion: false,
            mirroring: Mirroring::Horizontal,
            registers: [0; 8],
            chr_banks: [0; 8],
            prg_banks: [0; 4],
            irq_active: false,
            irq_enable: false,
            irq_counter: 0,
            irq_reload: 0,
            ram: [0; MMC3_RAM_SIZE],
        };

        // Initialize PRG banks
        mapper.prg_banks[2] = (n_prg_banks - 2) as u32;
        mapper.prg_banks[3] = (n_prg_banks - 1) as u32;

        mapper
    }
}

impl Mapper for MMC3 {
    fn cpu_read(&self, addr: u16) -> u8 {
        if addr > 0x6000 && addr <= 0x7FFF {
            return self.ram[(addr & 0x1FFF) as usize];
        }

        if addr >= 0x8000 && addr <= 0x9FFF {
            let mapped_addr = (self.prg_banks[0] as u16 + (addr & 0x1FFF)) as usize;
            return self.prg_rom[mapped_addr];
        }

        if addr >= 0xA000 && addr <= 0xBFFF {
            let mapped_addr = (self.prg_banks[1] as u16 + (addr & 0x1FFF)) as usize;
            return self.prg_rom[mapped_addr];
        }

        if addr >= 0xC000 && addr <= 0xDFFF {
            let mapped_addr = (self.prg_banks[2] as u16 + (addr & 0x1FFF)) as usize;
            return self.prg_rom[mapped_addr];
        }

        if addr >= 0xE000 && addr <= 0xFFFF {
            let mapped_addr = (self.prg_banks[3] as u16 + (addr & 0x1FFF)) as usize;
            return self.prg_rom[mapped_addr];
        }

        0
    }

    fn cpu_write(&mut self, addr: u16, data: u8) {
        if addr >= 0x6000 && addr <= 0x7FFF {
            self.ram[(addr & 0x1FFF) as usize] = data;
            return;
        }

        if addr >= 0x8000 && addr <= 0x9FFF {
            if (addr & 0x0001) == 0 {
                self.target_register = data & 0x07;
                self.prg_bank_mode = (data & 0x40) != 0;
                self.chr_inversion = (data & 0x80) != 0;
            } else {
                self.registers[self.target_register as usize] = data as u32;

                if self.chr_inversion {
                    self.chr_banks[0] = self.registers[2] * 0x0400;
                    self.chr_banks[1] = self.registers[3] * 0x0400;
                    self.chr_banks[2] = self.registers[4] * 0x0400;
                    self.chr_banks[3] = self.registers[5] * 0x0400;
                    self.chr_banks[4] = (self.registers[0] & 0xFE) * 0x0400;
                    self.chr_banks[5] = self.registers[0] * 0x0400 + 0x0400;
                    self.chr_banks[6] = (self.registers[1] & 0xFE) * 0x0400;
                    self.chr_banks[7] = self.registers[1] * 0x0400 + 0x0400;
                } else {
                    self.chr_banks[0] = (self.registers[0] & 0xFE) * 0x0400;
                    self.chr_banks[1] = self.registers[0] * 0x0400 + 0x0400;
                    self.chr_banks[2] = (self.registers[1] & 0xFE) * 0x0400;
                    self.chr_banks[3] = self.registers[1] * 0x0400 + 0x0400;
                    self.chr_banks[4] = self.registers[2] * 0x0400;
                    self.chr_banks[5] = self.registers[3] * 0x0400;
                    self.chr_banks[6] = self.registers[4] * 0x0400;
                    self.chr_banks[7] = self.registers[5] * 0x0400;
                }

                if self.prg_bank_mode {
                    self.prg_banks[2] = (self.registers[6] & 0x3F) * 0x2000;
                    self.prg_banks[0] = (self.n_prg_banks * 2 - 2) as u32 * 0x2000;
                } else {
                    self.prg_banks[0] = (self.registers[6] & 0x3F) * 0x2000;
                    self.prg_banks[2] = (self.n_prg_banks * 2 - 2) as u32 * 0x2000;
                }

                self.prg_banks[1] = (self.registers[7] & 0x3F) * 0x2000;
                self.prg_banks[3] = (self.n_prg_banks * 2 - 1) as u32 * 0x2000;
            }
        }

        if addr >= 0xA000 && addr <= 0xBFFF {
            if (addr & 0x0001) == 0 {
                if (data & 0x01) == 0 {
                    self.mirroring = Mirroring::Vertical;
                } else {
                    self.mirroring = Mirroring::Horizontal;
                }
            }
        }

        if addr >= 0xC000 && addr <= 0xDFFF {
            if (addr & 0x0001) == 0 {
                self.irq_reload = data as u16;
            } else {
                self.irq_counter = 0;
            }
        }

        if addr >= 0xE000 && addr <= 0xFFFF {
            if (addr & 0x0001) == 0 {
                self.irq_enable = false;
                self.irq_active = false;
            } else {
                self.irq_enable = true;
            }
        }
    }

    fn ppu_read(&self, addr: u16) -> u8 {
        let bank = match addr {
            0x0000..=0x03FF => 0,
            0x0400..=0x07FF => 1,
            0x0800..=0x0BFF => 2,
            0x0C00..=0x0FFF => 3,
            0x1000..=0x13FF => 4,
            0x1400..=0x17FF => 5,
            0x1800..=0x1BFF => 6,
            0x1C00..=0x1FFF => 7,
            _ => return 0,
        };

        let mapped_addr = (self.chr_banks[bank] as u16 + (addr & 0x03FF)) as usize;
        self.chr_rom[mapped_addr]
    }

    fn ppu_write(&mut self, _addr: u16, _data: u8) {
        // NOOP - MMC3 typically uses CHR ROM which is not writable
    }

    fn get_mirroring(&self) -> Mirroring {
        self.mirroring
    }

    fn irq_active(&self) -> bool {
        self.irq_active
    }

    fn irq_clear(&mut self) {
        self.irq_active = false;
    }

    fn scanline(&mut self) {
        if self.irq_counter == 0 {
            self.irq_counter = self.irq_reload;
        } else {
            self.irq_counter -= 1;
        }

        if self.irq_counter == 0 && self.irq_enable {
            self.irq_active = true;
        }
    }
}

