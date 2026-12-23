//! A file's dates as Windows and DOS report them, and the records a game gets when it
//! looks for files or asks about an open one.
//!
//! In one copy for every runtime since 2026-12-22. Until then each filled these records
//! itself and most left the dates at zero: Drakan's quick load took that for "no quick
//! save", and Discworld Noir and Lands of Lore II, which list their saves by date, showed
//! them in the order of their names.
//!
//! All dates are by the clock the runtimes give the games, which is UTC.

use std::time::{SystemTime, UNIX_EPOCH};

const SECONDS_A_DAY: u64 = 86_400;
/// 1970-01-01 in Windows' count of 100 ns units since 1601.
const WINDOWS_1970: u64 = 116_444_736_000_000_000;
/// The attributes a game sees: of a folder, and of a file (not yet backed up).
const FOLDER: u8 = 0x10;
const FILE: u8 = 0x20;

/// A time as Windows' FILETIME. Before 1970 counts as 1970.
pub fn windows(time: SystemTime) -> u64 {
    time.duration_since(UNIX_EPOCH).map_or(0, |since| (since.as_nanos() / 100) as u64) + WINDOWS_1970
}

/// A time as DOS packs it: the time (two-second steps), then the date. DOS has the years
/// 1980 to 2107; a time outside them becomes its first or last moment.
pub fn dos(time: SystemTime) -> (u16, u16) {
    let seconds = time.duration_since(UNIX_EPOCH).map_or(0, |since| since.as_secs());
    let [year, month, day] = civil_date(seconds / SECONDS_A_DAY);
    let rest = (seconds % SECONDS_A_DAY) as u32;
    match year {
        ..=1979 => pack([1980, 1, 1, 0, 0, 0]),
        1980..=2107 => pack([year, month, day, rest / 3600, rest / 60 % 60, rest % 60]),
        _ => pack([2107, 12, 31, 23, 59, 58]),
    }
}

/// Year, month, day, hour, minute and second in DOS's two words, the time first.
fn pack([year, month, day, hour, minute, second]: [u32; 6]) -> (u16, u16) {
    ((hour << 11 | minute << 5 | second / 2) as u16, ((year - 1980) << 9 | month << 5 | day) as u16)
}

/// The year, month and day that lie `days` after 1970-01-01, by the civil calendar.
fn civil_date(days: u64) -> [u32; 3] {
    let z = days as i64 + 719_468;
    let era = z.div_euclid(146_097);
    let day = z - era * 146_097;
    let year_of_era = (day - day / 1460 + day / 36_524 - day / 146_096) / 365;
    let day_of_year = day - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_part = (5 * day_of_year + 2) / 153;
    let date = day_of_year - (153 * month_part + 2) / 5 + 1;
    let month = if month_part < 10 { month_part + 3 } else { month_part - 9 };
    let year = year_of_era + era * 400 + i64::from(month <= 2);
    [year as u32, month as u32, date as u32]
}

/// When a file was made, last read and last written.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub struct Dates {
    pub created: SystemTime,
    pub read: SystemTime,
    pub written: SystemTime,
}

impl Dates {
    /// The dates of a file on disk. One that the file system doesn't give counts as the
    /// last writing.
    pub fn of(metadata: &std::fs::Metadata) -> Dates {
        let written = metadata.modified().unwrap_or_else(|_| SystemTime::now());
        Dates { created: metadata.created().unwrap_or(written), read: metadata.accessed().unwrap_or(written), written }
    }

    /// The dates of a file that isn't on disk, such as one a mod made in memory: now.
    pub fn now() -> Dates {
        let now = SystemTime::now();
        Dates { created: now, read: now, written: now }
    }

    /// The dates of the file at `path`, or now if there is none.
    pub fn at(path: &std::path::Path) -> Dates {
        std::fs::metadata(path).map_or_else(|_| Dates::now(), |metadata| Dates::of(&metadata))
    }

    /// As three FILETIMEs in the order of Windows' records.
    pub fn windows(&self) -> [u64; 3] {
        [self.created, self.read, self.written].map(windows)
    }
}

/// A file or folder that a search found. Sorts by its name.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub struct Found {
    pub name: String,
    pub folder: bool,
    pub size: u64,
    pub dates: Dates,
}

impl Found {
    /// The whole of Windows' WIN32_FIND_DATAA, whose names come after the record.
    pub const WINDOWS_SIZE: u32 = 320;
    /// Where the name begins in WIN32_FIND_DATAA.
    pub const WINDOWS_NAME: usize = 44;
    /// The whole of what DOS writes to the transfer area.
    pub const DOS_SIZE: u32 = 43;
    /// Where the name begins in DOS's record.
    pub const DOS_NAME: usize = 0x1e;

    pub fn new(name: String, metadata: &std::fs::Metadata) -> Found {
        Found { name, folder: metadata.is_dir(), size: metadata.len(), dates: Dates::of(metadata) }
    }

    fn attributes(&self) -> u8 {
        if self.folder { FOLDER } else { FILE }
    }

    /// Windows' WIN32_FIND_DATAA up to the name.
    pub fn windows_record(&self) -> [u8; Found::WINDOWS_NAME] {
        let mut record = [0; Found::WINDOWS_NAME];
        record[0] = self.attributes();
        put_dates(&mut record[4..28], &self.dates);
        put_size(&mut record[28..36], self.size);
        record
    }

    /// What DOS's `int 21h` AH=4Eh and 4Fh write to the transfer area, up to the name.
    pub fn dos_record(&self) -> [u8; Found::DOS_NAME] {
        let mut record = [0; Found::DOS_NAME];
        let (time, date) = dos(self.dates.written);
        record[0x15] = self.attributes();
        record[0x16..0x18].copy_from_slice(&time.to_le_bytes());
        record[0x18..0x1a].copy_from_slice(&date.to_le_bytes());
        record[0x1a..0x1e].copy_from_slice(&(self.size as u32).to_le_bytes());
        record
    }
}

/// Windows' BY_HANDLE_FILE_INFORMATION for an open file.
pub fn open_file_record(size: u64, dates: &Dates) -> [u8; 52] {
    let mut record = [0; 52];
    record[0] = FILE;
    put_dates(&mut record[4..28], dates);
    put_size(&mut record[32..40], size);
    record
}

fn put_dates(place: &mut [u8], dates: &Dates) {
    for (place, time) in place.chunks_exact_mut(8).zip(dates.windows()) {
        place.copy_from_slice(&time.to_le_bytes());
    }
}

/// Windows' two halves of a size, the upper one first.
fn put_size(place: &mut [u8], size: u64) {
    place[..4].copy_from_slice(&((size >> 32) as u32).to_le_bytes());
    place[4..].copy_from_slice(&(size as u32).to_le_bytes());
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    const DAY: u64 = SECONDS_A_DAY;

    fn at(seconds: u64) -> SystemTime {
        UNIX_EPOCH + Duration::from_secs(seconds)
    }

    fn dates(created: u64, read: u64, written: u64) -> Dates {
        Dates { created: at(created), read: at(read), written: at(written) }
    }

    fn word(record: &[u8], place: usize) -> u32 {
        u32::from(u16::from_le_bytes([record[place], record[place + 1]]))
    }

    fn quad(record: &[u8], place: usize) -> u64 {
        u64::from_le_bytes(record[place..place + 8].try_into().unwrap())
    }

    #[test]
    fn windows_counts_from_1601_and_dos_from_1980() {
        assert_eq!(windows(at(0)), 116_444_736_000_000_000);
        assert_eq!(windows(at(1)) - windows(at(0)), 10_000_000);
        assert_eq!(windows(UNIX_EPOCH - Duration::from_secs(5)), windows(at(0)));
        // 2000-02-29 13:07:42.
        assert_eq!(dos(at(11_016 * DAY + 13 * 3600 + 7 * 60 + 42)), (13 << 11 | 7 << 5 | 21, 20 << 9 | 2 << 5 | 29));
        assert_eq!([civil_date(0), civil_date(11_016), civil_date(20_454)], [[1970, 1, 1], [2000, 2, 29], [2026, 1, 1]]);
        // Outside DOS's years: its first moment and its last.
        assert_eq!(dos(at(0)), (0, 1 << 5 | 1));
        assert_eq!(dos(at(200 * 366 * DAY)), (23 << 11 | 59 << 5 | 29, 127 << 9 | 12 << 5 | 31));
    }

    #[test]
    fn a_found_file_has_its_dates_where_windows_and_dos_have_them() {
        let found = Found { name: "SAVE.1".to_string(), folder: false, size: 0x1_0002_0003, dates: dates(1000 * DAY, 3000 * DAY, 20_000 * DAY) };
        let record = found.windows_record();
        assert_eq!(record[..4], [0x20, 0, 0, 0]);
        assert_eq!([quad(&record, 4), quad(&record, 12), quad(&record, 20)], found.dates.windows());
        assert_eq!(quad(&record, 20), windows(at(20_000 * DAY)));
        assert_eq!((word(&record, 28), word(&record, 32), word(&record, 34)), (1, 3, 2));
        let record = found.dos_record();
        assert_eq!((record[0x15], word(&record, 0x1a), word(&record, 0x1c)), (0x20, 3, 2));
        assert_eq!((word(&record, 0x16) as u16, word(&record, 0x18) as u16), dos(at(20_000 * DAY)));
        let folder = Found { folder: true, ..found };
        assert_eq!((folder.windows_record()[0], folder.dos_record()[0x15]), (0x10, 0x10));
    }

    /// As Discworld Noir and Lands of Lore II list them. Names and ages disagree here.
    #[test]
    fn saves_sorted_by_the_reported_dates_are_newest_first_whatever_their_names() {
        let saves = [("1", 20_500 * DAY), ("10", 20_500 * DAY + 7200), ("2", 20_510 * DAY), ("3", 20_400 * DAY), ("9", 20_500 * DAY + 3600)];
        let found = saves.map(|(name, written)| Found { name: name.to_string(), folder: false, size: 1, dates: dates(0, 0, written) });
        let order = |age: &dyn Fn(&Found) -> u64| {
            let mut list: Vec<&Found> = found.iter().collect();
            list.sort_by_key(|save| std::cmp::Reverse(age(save)));
            list.iter().map(|save| save.name.clone()).collect::<Vec<_>>()
        };
        let newest_first = ["2", "10", "9", "1", "3"];
        assert_eq!(order(&|save| quad(&save.windows_record(), 20)), newest_first);
        assert_eq!(order(&|save| u64::from(word(&save.dos_record(), 0x18) << 16 | word(&save.dos_record(), 0x16))), newest_first);
    }

    #[test]
    fn an_open_file_reports_its_size_and_dates() {
        let record = open_file_record(0x2_0000_0005, &dates(1, 2, 3));
        assert_eq!((record[0], word(&record, 32), word(&record, 36)), (0x20, 2, 5));
        assert_eq!([4, 12, 20].map(|place| quad(&record, place)), [windows(at(1)), windows(at(2)), windows(at(3))]);
    }

    #[test]
    fn a_file_on_disk_gives_its_own_dates_and_a_missing_one_the_present() {
        let path = std::env::temp_dir().join(format!("file dates {}", std::process::id()));
        std::fs::write(&path, b"save").unwrap();
        let written = at(15_000 * DAY);
        std::fs::File::options().write(true).open(&path).unwrap().set_modified(written).unwrap();
        assert_eq!(Dates::at(&path).written, written);
        let found = Found::new("save".to_string(), &std::fs::metadata(&path).unwrap());
        assert_eq!((found.size, found.folder, found.dates.written), (4, false, written));
        std::fs::remove_file(&path).unwrap();
        assert!(Dates::at(&path).written > written);
    }
}
