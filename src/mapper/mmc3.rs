use tudelft_nes_ppu::Mirroring;

use crate::mapper::Mapper;

pub struct MMC3 {
    // Memory
    prg_rom: Vec<u8>,
    chr_rom: Vec<u8>,
    ram: [u8; 0x2000],

    // MMC3 Registers
    registers: [u32; 8],
    chr_bank_offsets: [u32; 8],
    prg_bank_offsets: [u32; 4],

    // State
    target_register: u8,
    prg_bank_mode: bool,
    chr_inversion: bool,

    // IRQ
    irq_active: bool,
    irq_enabled: bool,
    irq_update: bool,
    irq_counter: u16,
    irq_reload: u16,

    prg_rom_size: u32,
    chr_rom_size: u32,

    mirroring: Mirroring,
}

impl MMC3 {
    pub fn new(prg_rom: Vec<u8>, chr_rom: Vec<u8>) -> Self {
        let prg_bank_count = (prg_rom.len() / 0x2000) as u32;
        let chr_bank_count = (chr_rom.len() / 0x400) as u32;

        let mut mapper = MMC3 {
            prg_rom,
            chr_rom,
            ram: [0; 0x2000],
            registers: [0; 8],
            chr_bank_offsets: [0; 8],
            prg_bank_offsets: [0; 4],
            target_register: 0,
            prg_bank_mode: false,
            chr_inversion: false,
            irq_active: false,
            irq_enabled: false,
            irq_update: false,
            irq_counter: 0,
            prg_rom_size: prg_bank_count * 0x2000,
            chr_rom_size: chr_bank_count * 0x400,
            irq_reload: 0,
            mirroring: Mirroring::Horizontal,
        };

        // Initialize PRG bank offsets
        mapper.prg_bank_offsets[0] = 0;
        mapper.prg_bank_offsets[1] = 0x2000;
        mapper.prg_bank_offsets[2] = (prg_bank_count - 2) * 0x2000;
        mapper.prg_bank_offsets[3] = (prg_bank_count - 1) * 0x2000;

        mapper
    }
}

impl Mapper for MMC3 {
    fn cpu_read(&self, addr: u16) -> u8 {
        // RAM
        if addr >= 0x6000 && addr < 0x8000 {
            return self.ram[(addr - 0x6000) as usize];
        }

        let bank = match addr {
            0x8000..=0x9FFF => self.prg_bank_offsets[0],
            0xA000..=0xBFFF => self.prg_bank_offsets[1],
            0xC000..=0xDFFF => self.prg_bank_offsets[2],
            0xE000..=0xFFFF => self.prg_bank_offsets[3],
            _ => unreachable!(),
        };

        let mapped_addr = bank + (addr as u32 & 0x1FFF);

        self.prg_rom[(mapped_addr % self.prg_rom_size) as usize]
    }

    fn ppu_read(&self, addr: u16) -> u8 {
        let bank = match addr {
            0x0000..=0x03FF => self.chr_bank_offsets[0],
            0x0400..=0x07FF => self.chr_bank_offsets[1],
            0x0800..=0x0BFF => self.chr_bank_offsets[2],
            0x0C00..=0x0FFF => self.chr_bank_offsets[3],
            0x1000..=0x13FF => self.chr_bank_offsets[4],
            0x1400..=0x17FF => self.chr_bank_offsets[5],
            0x1800..=0x1BFF => self.chr_bank_offsets[6],
            0x1C00..=0x1FFF => self.chr_bank_offsets[7],
            _ => unreachable!(),
        };

        let mapped_addr = bank + (addr as u32 & 0x03FF);

        self.chr_rom[(mapped_addr % self.chr_rom_size) as usize]
    }

    fn cpu_write(&mut self, addr: u16, data: u8) {
        // RAM
        if addr >= 0x6000 && addr < 0x8000 {
            self.ram[(addr - 0x6000) as usize] = data;
            return;
        }

        if addr >= 0x8000 && addr <= 0x9FFF {
            if addr % 2 == 0 {
                // Bank select
                self.target_register = data & 0x07;
                self.prg_bank_mode = (data & 0x40) != 0;
                self.chr_inversion = (data & 0x80) != 0;
            } else {
                // Bank data
                self.registers[self.target_register as usize] = data as u32;

                if self.chr_inversion {
                    self.chr_bank_offsets[0] = self.registers[2] * 0x400;
                    self.chr_bank_offsets[1] = self.registers[3] * 0x400;
                    self.chr_bank_offsets[2] = self.registers[4] * 0x400;
                    self.chr_bank_offsets[3] = self.registers[5] * 0x400;
                    self.chr_bank_offsets[4] = (self.registers[0] & 0xFE) * 0x400;
                    self.chr_bank_offsets[5] = self.registers[0] * 0x400 + 0x400;
                    self.chr_bank_offsets[6] = (self.registers[1] & 0xFE) * 0x400;
                    self.chr_bank_offsets[7] = self.registers[1] * 0x400 + 0x400;
                } else {
                    self.chr_bank_offsets[0] = (self.registers[0] & 0xFE) * 0x400;
                    self.chr_bank_offsets[1] = self.registers[0] * 0x400 + 0x400;
                    self.chr_bank_offsets[2] = (self.registers[1] & 0xFE) * 0x400;
                    self.chr_bank_offsets[3] = self.registers[1] * 0x400 + 0x400;
                    self.chr_bank_offsets[4] = self.registers[2] * 0x400;
                    self.chr_bank_offsets[5] = self.registers[3] * 0x400;
                    self.chr_bank_offsets[6] = self.registers[4] * 0x400;
                    self.chr_bank_offsets[7] = self.registers[5] * 0x400;
                }

                let prg_bank_count = (self.prg_rom.len() / 0x2000) as u32;
                if self.prg_bank_mode {
                    self.prg_bank_offsets[2] = (self.registers[6] & 0x3F) * 0x2000;
                    self.prg_bank_offsets[0] = (prg_bank_count - 2) * 0x2000;
                } else {
                    self.prg_bank_offsets[0] = (self.registers[6] & 0x3F) * 0x2000;
                    self.prg_bank_offsets[2] = (prg_bank_count - 2) * 0x2000;
                }

                self.prg_bank_offsets[1] = (self.registers[7] & 0x3F) * 0x2000;
                self.prg_bank_offsets[3] = (prg_bank_count - 1) * 0x2000;
            }
        } else if addr >= 0xA000 && addr <= 0xBFFF {
            if addr % 2 == 0 {
                // Mirroring
                self.mirroring = if data & 0x01 == 0 {
                    Mirroring::Vertical
                } else {
                    Mirroring::Horizontal
                };
            } else {
                // PRG RAM protect (not implemented)
            }
        } else if addr >= 0xC000 && addr <= 0xDFFF {
            if addr % 2 == 0 {
                // IRQ latch
                self.irq_reload = data as u16;
            } else {
                // IRQ reload
                self.irq_update = true;
            }
        } else if addr >= 0xE000 && addr <= 0xFFFF {
            if addr % 2 == 0 {
                // IRQ disable
                self.irq_enabled = false;
                self.irq_active = false;
            } else {
                // IRQ enable
                self.irq_enabled = true;
            }
        }
    }

    fn ppu_write(&mut self, _addr: u16, _data: u8) {
        // NOOP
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

        if self.irq_counter == 0 && self.irq_enabled {
            self.irq_active = true;
        }
    }
}
