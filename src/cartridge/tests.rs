#[cfg(test)]
mod cartridge_tests {
    use crate::cartridge::Cartridge;
    use crate::mapper::MAPPER_ID_NROM;
    use tudelft_nes_ppu::Mirroring;

    #[test]
    fn test_cartridge_creation() {
        let rom = include_bytes!("../../test_files/Super_mario_brothers.nes");
        let cartridge = Cartridge::new(rom).unwrap();
        assert_eq!(cartridge.prg_rom.len(), 0x2 * 16 * 1024);
        assert!(cartridge.chr_ram.is_none());
        assert!(cartridge.chr_rom.is_some());
        assert_eq!(cartridge.chr_rom.unwrap().len(), 0x1 * 8 * 1024);
        assert_eq!(cartridge.mirroring, Mirroring::Vertical);
        assert_eq!(cartridge.mapper_id, MAPPER_ID_NROM);
    }
}
