//! FM instrument files: AdLib's bank format, as HMI's FM driver reads it.
//!
//! Lands of Lore II has two, `MELODIC.BNK` (an instrument for each MIDI program) and
//! `DRUM.BNK` (one for each note of the drum channel). A header is followed by a list
//! of names and a list of records, both by the instrument's number. A record holds each
//! of the chip's settings in a byte of its own; the driver packs them into the chip's
//! registers. See the port's `docs/formats.md`.

/// The file's header.
mod header {
    pub const SIGNATURE: usize = 2;
    pub const TEXT: &[u8] = b"ADLIB-";
    /// How many instruments are in use, the number the driver packs by.
    pub const USED: usize = 8;
    /// Where the names and the records start.
    pub const NAMES: usize = 0x0c;
    pub const RECORDS: usize = 0x10;
    pub const LENGTH: usize = 0x1c;
}

/// An entry of the list of names.
mod name {
    /// The pitch a drum is played at, as a MIDI note.
    pub const KEY: usize = 2;
    pub const LENGTH: usize = 12;
}

/// An instrument's record: two operators' settings, and their waves at the end.
mod record {
    pub const MODULATOR: usize = 2;
    pub const CARRIER: usize = 15;
    pub const MODULATOR_WAVE: usize = 28;
    pub const CARRIER_WAVE: usize = 29;
    pub const LENGTH: usize = 30;
}

/// An operator's settings, from its start in the record.
mod operator {
    pub const LEVEL_SCALING: usize = 0;
    pub const MULTIPLE: usize = 1;
    /// Of the channel, and only the modulator's counts.
    pub const FEEDBACK: usize = 2;
    pub const ATTACK: usize = 3;
    pub const SUSTAIN: usize = 4;
    pub const HOLDS: usize = 5;
    pub const DECAY: usize = 6;
    pub const RELEASE: usize = 7;
    pub const LEVEL: usize = 8;
    pub const TREMOLO: usize = 9;
    pub const VIBRATO: usize = 10;
    pub const RATE_SCALING: usize = 11;
    /// Of the channel, and only the modulator's counts: 1 for two sounds side by side.
    pub const ADDITIVE: usize = 12;
}

/// The most instruments a bank has: a MIDI program or note each.
const MOST: usize = 128;
/// The instruments at the end of the used ones that the driver forgets to pack.
const NOT_PACKED: usize = 2;

/// An operator's registers (0x20, 0x40, 0x60, 0x80 and 0xe0).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Operator {
    pub flags: u8,
    pub level: u8,
    pub attack_decay: u8,
    pub sustain_release: u8,
    pub wave: u8,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Instrument {
    /// The pitch it is played at on the drum channel.
    pub key: u8,
    pub modulator: Operator,
    pub carrier: Operator,
    /// Register 0xc0, without the sides.
    pub feedback: u8,
}

impl Instrument {
    /// Both operators are heard, so both follow the note's loudness.
    pub fn additive(&self) -> bool {
        self.feedback & 1 != 0
    }

    fn read(key: u8, bytes: &[u8], packed: bool) -> Instrument {
        let operator = |start: usize, wave: usize| {
            let at = |field: usize| bytes[start + field];
            let wave = bytes[wave];
            if packed {
                Operator {
                    flags: at(operator::TREMOLO) << 7
                        | at(operator::VIBRATO) << 6
                        | at(operator::HOLDS) << 5
                        | at(operator::RATE_SCALING) << 4
                        | at(operator::MULTIPLE),
                    level: at(operator::LEVEL_SCALING) << 6 | at(operator::LEVEL),
                    attack_decay: at(operator::ATTACK) << 4 | at(operator::DECAY),
                    sustain_release: at(operator::SUSTAIN) << 4 | at(operator::RELEASE),
                    wave,
                }
            } else {
                // The driver takes a register from the byte it would have packed it into.
                Operator {
                    flags: at(operator::TREMOLO),
                    level: at(operator::LEVEL_SCALING),
                    attack_decay: at(operator::ATTACK),
                    sustain_release: at(operator::SUSTAIN),
                    wave,
                }
            }
        };
        let additive = bytes[record::MODULATOR + operator::ADDITIVE];
        let feedback = if packed { bytes[record::MODULATOR + operator::FEEDBACK] << 1 } else { 0 };
        Instrument {
            key,
            modulator: operator(record::MODULATOR, record::MODULATOR_WAVE),
            carrier: operator(record::CARRIER, record::CARRIER_WAVE),
            feedback: (feedback | additive) & 0x0f,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Bank {
    pub instruments: Vec<Instrument>,
}

fn word(bytes: &[u8], at: usize) -> Option<usize> {
    Some(u16::from_le_bytes(bytes.get(at..at + 2)?.try_into().ok()?) as usize)
}

fn long(bytes: &[u8], at: usize) -> Option<usize> {
    Some(u32::from_le_bytes(bytes.get(at..at + 4)?.try_into().ok()?) as usize)
}

/// The header's places, checked: names, records, and how many instruments there are.
fn layout(bytes: &[u8]) -> Result<(usize, usize, usize), String> {
    if bytes.len() < header::LENGTH {
        return Err(format!("it has only {} bytes", bytes.len()));
    }
    if !bytes[header::SIGNATURE..].starts_with(header::TEXT) {
        return Err("it isn't an AdLib bank (no \"ADLIB-\")".to_string());
    }
    let place = |at| long(bytes, at).unwrap_or(0);
    let (names, records) = (place(header::NAMES), place(header::RECORDS));
    // The names come first and end where the records start: the count in the header
    // is one less than there are (127).
    let count = records.saturating_sub(names) / name::LENGTH;
    if names < header::LENGTH || count == 0 {
        return Err(format!("its lists are misplaced (names at {names:#x}, records at {records:#x})"));
    }
    Ok((names, records, count.min(MOST)))
}

/// The length of the bank a header belongs to, for reading it out of the game's memory,
/// where only its start is known.
pub fn length(start: &[u8]) -> Result<usize, String> {
    /// The most a header may ask for. The game's files have 5404 bytes.
    const LONGEST: usize = 0x1_0000;
    let (_, records, count) = layout(start)?;
    let length = records.saturating_add(count * record::LENGTH);
    if length > LONGEST {
        return Err(format!("its records are too far away ({records:#x})"));
    }
    Ok(length)
}

/// The start of a bank that `length` needs.
pub const START: usize = header::LENGTH;

pub fn parse(bytes: &[u8]) -> Result<Bank, String> {
    let (names, records, count) = layout(bytes)?;
    let used = word(bytes, header::USED).unwrap_or(0);
    let instruments = (0..count)
        .map(|number| {
            let key = *bytes.get(names + number * name::LENGTH + name::KEY)?;
            let start = records.checked_add(number * record::LENGTH)?;
            let record = bytes.get(start..start.checked_add(record::LENGTH)?)?;
            Some(Instrument::read(key, record, number + NOT_PACKED < used))
        })
        .collect::<Option<Vec<Instrument>>>()
        .ok_or_else(|| format!("it is cut off: {} bytes for {count} instruments", bytes.len()))?;
    Ok(Bank { instruments })
}

#[cfg(test)]
pub mod tests {
    use super::*;

    /// A bank file with these records, all of them used but one as in the game's.
    pub fn file(instruments: &[(u8, [u8; record::LENGTH])]) -> Vec<u8> {
        let count = instruments.len();
        let records = header::LENGTH + count * name::LENGTH;
        let mut bytes = vec![0, 0];
        bytes.extend(header::TEXT);
        bytes.extend((count as u16 - 1).to_le_bytes());
        bytes.extend((count as u16 - 1).to_le_bytes());
        bytes.extend((header::LENGTH as u32).to_le_bytes());
        bytes.extend((records as u32).to_le_bytes());
        bytes.resize(header::LENGTH, 0);
        for (number, (key, _)) in instruments.iter().enumerate() {
            bytes.extend((number as u16).to_le_bytes());
            bytes.push(*key);
            bytes.extend(b"TEST\0\0\0\0\0");
        }
        instruments.iter().for_each(|(_, record)| bytes.extend(record));
        bytes
    }

    /// A record with a different value in each setting.
    fn varied() -> [u8; record::LENGTH] {
        let mut bytes = [0; record::LENGTH];
        //                  scale mult fb attack sustain holds decay release level trem vib rate add
        bytes[2..15].copy_from_slice(&[2, 3, 5, 11, 6, 1, 4, 7, 26, 1, 0, 1, 1]);
        bytes[15..28].copy_from_slice(&[1, 14, 99, 15, 2, 0, 9, 8, 33, 0, 1, 0, 77]);
        bytes[28..].copy_from_slice(&[2, 5]);
        bytes
    }

    #[test]
    fn a_records_settings_are_packed_into_the_chips_registers() {
        let bank = parse(&file(&vec![(35, varied()); 6])).unwrap();
        assert_eq!(bank.instruments.len(), 6);
        let instrument = bank.instruments[0];
        assert_eq!(instrument.key, 35);
        assert_eq!(instrument.modulator, Operator { flags: 0xb3, level: 0x9a, attack_decay: 0xb4, sustain_release: 0x67, wave: 2 });
        assert_eq!(instrument.carrier, Operator { flags: 0x4e, level: 0x61, attack_decay: 0xf9, sustain_release: 0x28, wave: 5 });
        // The carrier's own bytes for the channel's two settings mean nothing.
        assert_eq!(instrument.feedback, 0x0b);
        assert!(instrument.additive());
    }

    /// The driver packs two fewer than the header counts, which is itself one fewer than
    /// there are: MIDI programs 126 to 128 keep single settings for registers.
    #[test]
    fn the_last_three_instruments_stay_unpacked() {
        let bank = parse(&file(&vec![(1, varied()); 128])).unwrap();
        assert_eq!(bank.instruments.len(), 128);
        assert_eq!(bank.instruments[124], bank.instruments[0]);
        for number in 125..128 {
            let instrument = bank.instruments[number];
            // An attack of 11 becomes a decay of 11, with no attack: it never sounds.
            assert_eq!(instrument.modulator, Operator { flags: 1, level: 2, attack_decay: 11, sustain_release: 6, wave: 2 });
            assert_eq!(instrument.carrier.attack_decay, 15);
            assert_eq!(instrument.feedback, 1);
        }
    }

    #[test]
    fn a_bank_cut_off_anywhere_is_an_error() {
        let whole = file(&vec![(1, varied()); 4]);
        assert_eq!(length(&whole[..START]), Ok(whole.len()));
        assert!(parse(&whole).is_ok());
        for end in 0..whole.len() {
            assert!(parse(&whole[..end]).is_err(), "{end} bytes");
        }
        assert!(parse(&whole[..20]).unwrap_err().contains("20 bytes"));
        assert!(parse(&whole[..whole.len() - 1]).unwrap_err().contains("cut off"));
    }

    #[test]
    fn a_corrupt_bank_is_an_error_that_says_what_is_wrong() {
        let whole = file(&vec![(1, varied()); 4]);
        let with = |at: usize, bytes: &[u8]| {
            let mut changed = whole.clone();
            changed[at..at + bytes.len()].copy_from_slice(bytes);
            changed
        };
        assert!(parse(&with(2, b"HDLIB-")).unwrap_err().contains("AdLib"));
        assert!(parse(&with(header::RECORDS, &[0; 4])).unwrap_err().contains("misplaced"));
        assert!(parse(&with(header::NAMES, &[0; 4])).unwrap_err().contains("misplaced"));
        assert!(length(&with(header::RECORDS, &[0xff; 4])).unwrap_err().contains("too far"));
        assert!(parse(&with(header::RECORDS, &[0xff; 4])).unwrap_err().contains("cut off"));
        // Settings beyond their range spoil the instrument, and nothing else.
        assert_eq!(parse(&vec![0xff; 6000]).unwrap_err(), "it isn't an AdLib bank (no \"ADLIB-\")");
        let mut wild = whole.clone();
        let records = wild.len() - 4 * record::LENGTH;
        wild[records..].fill(0xff);
        assert_eq!(parse(&wild).unwrap().instruments.len(), 4);
    }
}
