use thiserror::Error;
use tudelft_nes_ppu::Mirroring;

mod tests;

#[derive(Debug, Error)]
pub enum MyCartridgeError {
    #[error("Invalid ROM: {0}")]
    InvalidRom(String),
}
pub struct CartridgeHeader {
    pub prg_rom_size: usize,
    pub chr_rom_size: usize,
    pub mapper_id: u8,
    pub mirroring: Mirroring,
    pub trainer_present: bool,
}
pub struct Cartridge {
    pub prg_rom: Vec<u8>,
    pub chr_rom: Option<Vec<u8>>,
    pub mirroring: Mirroring,
    pub header: CartridgeHeader,
}

impl Cartridge {
    /// This function parses the NES file header and returns a CartridgeHeader struct or an
    /// error if the header is invalid.
    fn parse_header(rom: &[u8]) -> Result<CartridgeHeader, MyCartridgeError> {
        if rom.len() < 16 {
            return Err(MyCartridgeError::InvalidRom(
                "ROM data is too short to contain a valid header".to_string(),
            ));
        }
        // NES
        if &rom[0..3] != b"NES" {
            return Err(MyCartridgeError::InvalidRom(
                "Invalid NES file signature".to_string(),
            ));
        }
        // 26 ASCII character that implied the end of a file on old computers
        if rom[3] != 26 {
            return Err(MyCartridgeError::InvalidRom(
                "Invalid NES file signature".to_string(),
            ));
        }
        //Trainer Present
        let trainer_present = (rom[6] & 0x04) != 0;
        // program ROM size
        let prg_rom_size = rom[4] as usize * 16 * 1024; // Size in 16KiB (16384 byte) units
        if prg_rom_size == 0 {
            return Err(MyCartridgeError::InvalidRom(
                "PRG ROM size cannot be zero".to_string(),
            ));
        }
        // character ROM size
        let chr_rom_size = rom[5] as usize * 8 * 1024; // Size in 8KiB (8192 byte) units
        let seventh_byte = rom[6]; // mirroring
        let mirroring = match seventh_byte & 0x01 {
            0 => Mirroring::Horizontal,
            1 => Mirroring::Vertical,
            _ => {
                return Err(MyCartridgeError::InvalidRom(
                    "Invalid mirroring flag".to_string(),
                ))
            }
        };
        // mapper ID
        let eighth_byte = rom[7];
        let mapper_id = (eighth_byte & 0xF0) | ((seventh_byte & 0xF0) >> 4);
        Ok(CartridgeHeader {
            chr_rom_size,
            mapper_id,
            mirroring,
            prg_rom_size,
            trainer_present,
        })
    }

    /// This function creates a new Cartridge instance from the provided ROM data.
    /// This function then calls parse_header to extract the header information and uses it to
    /// initialize the Cartridge fields. This function returns Cartridge struct which is used to create
    /// the appropriate Mapper.
    pub fn new(rom: &[u8]) -> Result<Self, MyCartridgeError> {
        let header = Self::parse_header(rom)?;
        let prog_rom_start = if header.trainer_present { 512 + 16 } else { 16 };
        let prog_rom_end = prog_rom_start + header.prg_rom_size;
        let prg_rom = rom[prog_rom_start..prog_rom_end].to_vec();

        // If chr_rom_size is 0, we use character RAM instead of ROM
        let chr_rom_start = prog_rom_end;
        let chr_rom_end = chr_rom_start + header.chr_rom_size;
        let chr_rom = if header.chr_rom_size == 0 {
            None
        } else {
            Some(rom[chr_rom_start..chr_rom_end].to_vec())
        };

        log::info!(
            "Cartridge created with: \nPRG ROM size: {} bytes, \nCHR ROM size: {} bytes, \nMapper ID: {}, \nMirroring: {:?}, \nTrainer Present: {}",
            header.prg_rom_size,
            header.chr_rom_size,
            header.mapper_id,
            header.mirroring,
            header.trainer_present
        );

        Ok(Cartridge {
            mirroring: header.mirroring,
            prg_rom,
            chr_rom,
            header,
        })
    }
}
