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

impl MyCpu {
    pub fn read_stack(&mut self, address: u16) -> u8 {
        self.ram[(address & 0x7FF) as usize]
    }

    pub fn write_stack(&mut self, address: u16, value: u8) {
        self.ram[(address & 0x7FF) as usize] = value;
    }

    pub fn read_mem(&mut self, ppu: &mut Ppu, address: u16) -> u8 {
        match address {
            OAM_DMA => {
                // FIXME
                println!(
                    "Reading from OAM DMA address {:04X} but not implemented",
                    address
                );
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
                        // FIXME: should not panic!
                        panic!("Read from PPU address {:04X} not supported here", address)
                    }
                }
            }
            CARTRIDGE_RAM_START..=CARTRIDGE_RAM_END => self.mapper.cpu_read(address),
            CARTRIDGE_ROM_START..=CARTRIDGE_ROM_END => {
                let test_success_address = 0x6000; // test success
                let test_failure_address = 0x6001; // test failure
                if address == test_success_address {
                    println!("Test succeeded read ");
                } else if address == test_failure_address {
                    println!("Test failed with read ");
                }
                self.mapper.cpu_read(address)
            }

            _ => {
                // TODO: this should throw an error
                println!("PPU Read from unhandled address: {:04X}", address);
                todo!()
            }
        }
    }

    pub fn read_mem_wo_ppu(&self, address: u16) -> u8 {
        match address {
            RAM_START..=RAM_END => self.ram[(address & 0x7FF) as usize],
            PPU_START..=PPU_END => {
                panic!("Read from PPU address {:04X} not supported here", address)
            }
            OAM_DMA => {
                // FIXME
                println!(
                    "Reading from OAM DMA address {:04X} but not implemented",
                    address
                );
                0
            }
            APU_IO_START..=APU_IO_END => 0,
            CARTRIDGE_ROM_START..=CARTRIDGE_ROM_END => self.mapper.cpu_read(address),
            CARTRIDGE_RAM_START..=CARTRIDGE_RAM_END => {
                let test_success_address = 0x6000; // address for test success
                let test_failure_address = 0x6001; // address for test failure
                if address == test_success_address {
                    println!("Test succeeded read wo ppu");
                } else if address == test_failure_address {
                    println!("Test failed with read wo ppu");
                }
                self.mapper.cpu_read(address)
            }

            _ => {
                // TODO: this should throw an error
                println!("PPU Read from unhandled address: {:04X}", address);
                todo!()
            }
        }
    }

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
                let test_success_address = 0x6000; // address for test success
                let test_failure_address = 0x6001; // address for test failure
                if address == test_success_address {
                    println!("Test succeeded with code: {}", data);
                } else if address == test_failure_address {
                    println!("Test failed with code: {}", data);
                }
                self.mapper.cpu_write(address, data);
            }
            _ => {
                println!("PPU Write to unhandled address: {:04X}", address);
                //todo!();
            }
        }
    }
}
