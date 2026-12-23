//! Saves in the "lumkin" flash partition: two sectors used in turn, so a power cut can only spoil the newer one.
use crate::crc32;
use esp_bootloader_esp_idf::partitions::{PARTITION_TABLE_MAX_LEN, read_partition_table};
use esp_hal::{Blocking, flash::Flash, peripherals::FLASH};

const MAGIC: u32 = 0x4C4D_4B31;
const SECTOR: u32 = 4096;
/// Magic, number, the first 64 bytes of the save, a checksum over all those: exactly the slot as it was when a save had 64 bytes, so old
/// slots still load here and new ones still load there. The other 32 bytes follow and carry a checksum of their own, which the game looks at:
/// behind an old save the flash is blank, that checksum is wrong, and so nothing has been bought yet.
const WORDS: usize = 27; const OLD: usize = 19;
pub const SAVE_LEN: usize = 96;
const LOG: u32 = 256; // the play log follows the save in the same sector: magic, checksum, table
const LOG_MAGIC: u32 = 0x474F_4C31;

pub struct Store { flash: Option<Flash<'static, Blocking>>, base: Option<u32>, number: u32, slot: u32 }

impl Store {
    /// Finds the partition and the newest good save. Without the partition, saving is off: nothing else is ever written.
    pub fn new(flash: FLASH<'static>) -> (Store, Option<[u8; SAVE_LEN]>) {
        let mut s = Store { flash: Flash::new(flash, Default::default()).ok(), base: None, number: 0, slot: 1 };
        let Some(f) = s.flash.as_mut() else { return (s, None) };
        let mut table = [0u8; PARTITION_TABLE_MAX_LEN];
        if let Ok(t) = read_partition_table(f, &mut table) {
            s.base = t.iter().find(|p| p.raw_type() == 1 && p.label_as_str() == "lumkin" && p.len() >= 2 * SECTOR).map(|p| p.offset());
        }
        let mut best = None;
        for slot in 0..2 {
            if let Some((n, d)) = s.read(slot) { if best.is_none() || n > s.number { s.number = n; s.slot = slot; best = Some(d); } }
        }
        (s, best)
    }
    /// The play log kept beside the newest save, if it is whole.
    pub fn log(&mut self, log: &mut [u32]) -> bool {
        let (Some(f), Some(base)) = (self.flash.as_mut(), self.base) else { return false };
        let at = base + self.slot * SECTOR + LOG; let mut h = [0u32; 2];
        let ok = f.read(at, &mut h).is_ok() && h[0] == LOG_MAGIC && f.read(at + 8, log).is_ok() && h[1] == log.iter().fold(0, |c, v| crc32(c, &v.to_le_bytes()));
        if !ok { log.fill(0); }
        ok
    }
    pub fn ok(&self) -> bool { self.base.is_some() }
    fn read(&mut self, slot: u32) -> Option<(u32, [u8; SAVE_LEN])> {
        let mut w = [0u32; WORDS];
        self.flash.as_mut()?.read(self.base? + slot * SECTOR, &mut w).ok()?;
        if w[0] != MAGIC || w[OLD - 1] != sum(&w) { return None; }
        let mut d = [0; SAVE_LEN];
        for (o, v) in d.chunks_exact_mut(4).zip(w[2..OLD - 1].iter().chain(&w[OLD..])) { o.copy_from_slice(&v.to_le_bytes()); }
        Some((w[1], d))
    }
    /// Writes to the older slot and reads it back. Stops both cores for a sector erase (tens of milliseconds).
    /// The log goes in last: if it fails, the save is already good.
    pub fn save(&mut self, data: &[u8; SAVE_LEN], log: &[u32]) -> bool {
        let Some(base) = self.base else { return false };
        let (slot, number) = (self.slot ^ 1, self.number.wrapping_add(1));
        let mut w = [0u32; WORDS];
        w[0] = MAGIC; w[1] = number;
        let (old, new) = w.split_at_mut(OLD - 1);
        for (v, i) in old[2..].iter_mut().chain(&mut new[1..]).zip(data.chunks_exact(4)) { *v = u32::from_le_bytes([i[0], i[1], i[2], i[3]]); }
        w[OLD - 1] = sum(&w);
        let Some(f) = self.flash.as_mut() else { return false };
        let at = base + slot * SECTOR;
        // Safe: `at` is inside our own data partition, which holds no code or mapped data.
        if unsafe { f.erase(at, at + SECTOR).is_err() || f.write(at, &w).is_err() } || self.read(slot) != Some((number, *data)) { return false; }
        self.slot = slot; self.number = number;
        let h = [LOG_MAGIC, log.iter().fold(0, |c, v| crc32(c, &v.to_le_bytes()))];
        // Safe: still inside the sector that was just erased.
        if let Some(f) = self.flash.as_mut() { unsafe { let _ = f.write(at + LOG + 8, log); let _ = f.write(at + LOG, &h); } }
        true
    }
}
fn sum(w: &[u32; WORDS]) -> u32 { w[..OLD - 1].iter().fold(0, |c, v| crc32(c, &v.to_le_bytes())) }
