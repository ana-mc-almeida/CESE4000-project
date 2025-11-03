#[cfg(test)]
/// Unit Tests for Cartridge Module to validate cartridge creation from NES ROM files
mod cartridge_tests {
    use crate::cartridge::Cartridge;
    use crate::mapper::MAPPER_ID_NROM;
    use tudelft_nes_ppu::Mirroring;

    #[test]
    fn test_cartridge_creation_super_mario_bros() {
        let rom = include_bytes!("../../test_files/games/Super_mario_brothers.nes");
        let cartridge = Cartridge::new(rom).unwrap();
        assert_eq!(cartridge.prg_rom.len(), 0x2 * 16 * 1024);
        assert!(cartridge.chr_ram.is_none());
        assert!(cartridge.chr_rom.is_some());
        assert_eq!(cartridge.chr_rom.unwrap().len(), 0x1 * 8 * 1024);
        assert_eq!(cartridge.mirroring, Mirroring::Vertical);
        assert_eq!(cartridge.mapper_id, MAPPER_ID_NROM);
    }

    #[test]
    fn test_cartridge_creation_zelda() {
        let rom = include_bytes!("../../test_files/games/zelda.nes");
        let cartridge = Cartridge::new(rom).unwrap();
        assert_eq!(cartridge.prg_rom.len(), 0x8 * 16 * 1024);
        assert!(cartridge.chr_rom.is_none());
        assert!(cartridge.chr_ram.is_some());
        assert_eq!(cartridge.mirroring, Mirroring::Horizontal);
        assert_eq!(cartridge.mapper_id, 1);
    }
}
