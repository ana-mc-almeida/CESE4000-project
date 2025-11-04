use crate::MyCpu;
use tudelft_nes_ppu::{Ppu, PpuRegister};

// MEMORY RANGES
const RAM_START: u16 = 0x0000;
const RAM_END: u16 = 0x1FFF;
const PPU_START: u16 = 0x2000;
const PPU_END: u16 = 0x3FFF;
const APU_IO_START: u16 = 0x4000;
const APU_IO_END: u16 = 0x4017;
const OAM_DMA: u16 = 0x4014;
const CARTRIDGE_RAM_START: u16 = 0x6000;
const CARTRIDGE_RAM_END: u16 = 0x7FFF;
const CARTRIDGE_ROM_START: u16 = 0x8000;
const CARTRIDGE_ROM_END: u16 = 0xFFFF;
const JOYSTICK_1: u16 = 0x4016;
const JOYSTICK_2: u16 = 0x4017; // tudelft_nes_ppu only allows one joystick

/// Read and Write Operation for the CPU Memory Map handled in this file
impl MyCpu {
    pub fn read_stack(&mut self, address: u16) -> u8 {
        self.ram[(address & 0x7FF) as usize]
    }
    pub fn write_stack(&mut self, address: u16, value: u8) {
        self.ram[(address & 0x7FF) as usize] = value;
    }
    /// Primary Read function for CPU Memory Map. Navigates to appropriate function calls based on address.
    pub fn read_mem(&mut self, ppu: &mut Ppu, address: u16) -> u8 {
        match address {
            OAM_DMA => {
                //Reading from OAM DMA address not implemented since transfers are handled via DMA"
                0
            }
            JOYSTICK_1 => {
                self.joystick.update_state(ppu);
                self.joystick.read()
            }
            JOYSTICK_2 => {
                // ignore because tudelft_nes_ppu only supports one joystick
                0
            }
            APU_IO_START..=APU_IO_END => 0,
            RAM_START..=RAM_END => self.ram[(address & 0x7FF) as usize],
            PPU_START..=PPU_END => {
                let code = (address - PPU_START) % 8;
                match code {
                    0 => ppu.read_ppu_register(PpuRegister::Controller, self),
                    1 => ppu.read_ppu_register(PpuRegister::Mask, self),
                    2 => ppu.read_ppu_register(PpuRegister::Status, self),
                    3 => ppu.read_ppu_register(PpuRegister::OamAddress, self),
                    4 => ppu.read_ppu_register(PpuRegister::OamData, self),
                    5 => ppu.read_ppu_register(PpuRegister::Scroll, self),
                    6 => ppu.read_ppu_register(PpuRegister::Address, self),
                    7 => ppu.read_ppu_register(PpuRegister::Data, self),
                    _ => {
                        log::warn!("Read from PPU address {:04X} not supported here", address);
                        0
                    }
                }
            }
            CARTRIDGE_RAM_START..=CARTRIDGE_RAM_END => self.mapper.cpu_read(address),
            CARTRIDGE_ROM_START..=CARTRIDGE_ROM_END => self.mapper.cpu_read(address),
            _ => {
                log::warn!("Read from unhandled address: {:04X}", address);
                0
            }
        }
    }
    /// Read function for CPU Memory Map when PPU instance not available. Navigates to appropriate function calls based
    /// on address. Can only read from RAM and Cartridge memory.
    pub fn read_mem_wo_ppu(&self, address: u16) -> u8 {
        match address {
            RAM_START..=RAM_END => self.ram[(address & 0x7FF) as usize],
            PPU_START..=PPU_END => {
                log::warn!("Read from PPU address {:04X} not supported here", address);
                0
            }
            OAM_DMA => {
                //Reading from OAM DMA address not implemented since transfers are handled via DMA"
                0
            }
            APU_IO_START..=APU_IO_END => 0,
            CARTRIDGE_ROM_START..=CARTRIDGE_ROM_END => self.mapper.cpu_read(address),
            CARTRIDGE_RAM_START..=CARTRIDGE_RAM_END => self.mapper.cpu_read(address),

            _ => {
                log::warn!("Read from unhandled address: {:04X}", address);
                0
            }
        }
    }
    #[allow(clippy::needless_range_loop)]
    /// Primary Write function for CPU Memory Map. Navigates to appropriate function calls based on address
    pub fn write_mem(&mut self, ppu: &mut Ppu, address: u16, data: u8) {
        match address {
            RAM_START..=RAM_END => self.ram[(address & 0x7FF) as usize] = data,
            PPU_START..=PPU_END => {
                let code = (address - PPU_START) % 8;
                match code {
                    0 => ppu.write_ppu_register(PpuRegister::Controller, data),
                    1 => ppu.write_ppu_register(PpuRegister::Mask, data),
                    2 => ppu.write_ppu_register(PpuRegister::Status, data),
                    3 => ppu.write_ppu_register(PpuRegister::OamAddress, data),
                    4 => ppu.write_ppu_register(PpuRegister::OamData, data),
                    5 => ppu.write_ppu_register(PpuRegister::Scroll, data),
                    6 => ppu.write_ppu_register(PpuRegister::Address, data),
                    7 => ppu.write_ppu_register(PpuRegister::Data, data),
                    _ => unreachable!(),
                }
            }
            OAM_DMA => {
                // Handle OAM DMA write
                let start_address = (data as u16) << 8;
                let mut buffer = [0u8; 256];
                for i in 0..256 {
                    buffer[i] = self.read_mem(ppu, start_address + i as u16);
                }
                self.cycles += 513;
                ppu.write_oam_dma(buffer);
            }
            JOYSTICK_1 => {
                // Writing to controller latch/strobe
                self.joystick.write(data);
            }
            JOYSTICK_2 => {
                // ignore because tudelft_nes_ppu only supports one joystick
            }
            APU_IO_START..APU_IO_END => {
                // ignore APU writes for now
            }
            CARTRIDGE_ROM_START..=CARTRIDGE_ROM_END => {
                self.mapper.cpu_write(address, data);
            }
            CARTRIDGE_RAM_START..=CARTRIDGE_RAM_END => {
                self.mapper.cpu_write(address, data);
            }
            _ => {
                log::warn!("Write to unhandled address: {:04X}", address);
            }
        }
    }
}
