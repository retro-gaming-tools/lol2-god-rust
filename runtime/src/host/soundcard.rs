//! The sound card HMI's sound library believes it drives.
//!
//! The library (HMI's SOS, linked into Lands of Lore II) mixes the digital sound
//! itself, into a ring buffer that a "DMA driver" plays: the driver programs the
//! Sound Blaster's DSP and the DMA controller to play that buffer over and over.
//! The library's mixer runs from its own timer interrupt. Each time, it reads the
//! DMA controller's count register to find where the card's playhead is, and mixes
//! into the part the playhead has passed, which the card plays one turn later. The
//! driver is code the program loads from `HMIDRV.386` and calls through a far
//! pointer, with the function's number in EAX.
//!
//! Here the driver is the runtime's. After the library loaded the real file (its
//! description of the card, which the library reads, comes out of it), the far
//! pointer is turned to `digital`, which does what the driver did to the hardware:
//! it keeps the buffer's address and size, and from then on the playhead runs round
//! the ring at the sample rate, in time. The count register answers where it is, and
//! every round of the runtime takes the samples the playhead passed to the mixer,
//! before the library's timer handler overwrites them. "In time" is the program's timer:
//! when ticks come late and are made up, the playhead is where it was at each one's time
//! (`pc::run_timer`).

use crate::cpu::Cpu;
use std::time::{Duration, Instant};

/// Where the library's far call to the driver lands: a flat address no code has.
pub const DIGITAL_ENTRY: u32 = 0xefff_0000;
/// The library's table of driver structures (linked 0x19c5a0, and the program is
/// loaded 0xff0000 above where it was linked), one pointer per driver slot, and how
/// many slots there are.
const SLOT_TABLE: u32 = 0x0118_c5a0;
const SLOTS: u32 = 6;
/// Fields of the library's driver structure: the far pointer to the driver's entry,
/// the bits of a sample and the channels less one, as the driver's description gave.
const ENTRY: u32 = 0xe0;
const BITS: u32 = 0x90;
const CHANNELS: u32 = 0x94;
/// The most frames one round takes from the ring: what the playhead passed in the
/// time since the last round. After a long pause the rest is dropped.
const MOST_FRAMES_BEHIND: f64 = 0.25;
/// Sound put ahead of the playhead's first turn, so that late rounds don't leave the
/// mixer dry.
const HEAD_START_SECONDS: f64 = 0.06;

/// The driver's functions, in the order of its table (EAX).
const INIT: u32 = 0;
const RESET: u32 = 1;
const SET_RATE: u32 = 2;
const SET_MODE: u32 = 3;
const START: u32 = 4;
const STOP: u32 = 5;
const DESCRIBE: u32 = 8;

/// The DMA controllers' ports. Channels 0 to 3 are the first controller's (bytes),
/// 4 to 7 the second's (words); the count register of channel `n` is
/// `COUNT_PORTS[n]`. A write to a "clear flip-flop" port makes the next access the
/// register's low byte.
const COUNT_PORTS: [u16; 8] = [0x01, 0x03, 0x05, 0x07, 0xc2, 0xc6, 0xca, 0xce];
const CLEAR_FLIP_FLOP: [u16; 2] = [0x0c, 0xd8];

pub struct Card {
    /// The samples a second the library asked for.
    rate: u32,
    port: u32,
    dma: u32,
    irq: u8,
    /// The DMA buffer: where it is, and its length in bytes.
    buffer: u32,
    size: u32,
    bits: u32,
    channels: u32,
    running: bool,
    /// When the playhead was at the buffer's start, and the frames from there that
    /// have been taken to the mixer.
    started: Instant,
    taken: u64,
    /// The most frames the playhead was seen to have passed: it never goes back.
    passed: u64,
    /// The turns of the ring whose end has raised the card's interrupt.
    turns: u64,
    /// Whether the next read of a count register is its high byte.
    high_byte: bool,
    /// The MIDI driver's table of functions in guest memory, once made.
    midi_table: u32,
}

impl Default for Card {
    fn default() -> Card {
        Card {
            rate: 0,
            port: 0,
            dma: 0,
            irq: 0,
            buffer: 0,
            size: 0,
            bits: 8,
            channels: 1,
            running: false,
            started: Instant::now(),
            taken: 0,
            passed: 0,
            turns: 0,
            high_byte: false,
            midi_table: 0,
        }
    }
}

impl Card {
    /// The bytes of a frame: its channels of samples.
    fn frame_bytes(&self) -> u32 {
        (self.bits.max(8) / 8 * self.channels.max(1)).max(1)
    }

    /// The frames the ring holds.
    fn ring_frames(&self) -> u64 {
        (self.size / self.frame_bytes()).max(1) as u64
    }

    /// The frames the playhead has passed since the start, `seconds` in.
    fn frames_passed(&self, seconds: f64) -> u64 {
        (seconds * self.rate as f64) as u64
    }

    /// The frames the playhead has passed at `time`.
    fn playhead(&mut self, time: Instant) -> u64 {
        let seconds = time.saturating_duration_since(self.started).as_secs_f64();
        self.passed = self.passed.max(self.frames_passed(seconds));
        self.passed
    }
}

/// Where the description of the card is in the driver's image: the offset its
/// `function` (8 for a digital driver, 0 for a MIDI one) returns in EDX. The image
/// starts with a near jump to a dispatcher, which adds the address of its table of
/// functions and calls one; that entry of the table is the code `mov edx, offset; ret`.
pub fn description_offset(image: &[u8], function: u32) -> Result<u32, String> {
    let dword = |at: usize| -> Option<u32> { image.get(at..at + 4).map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]])) };
    if image.first() != Some(&0xe9) {
        return Err(format!("the driver's image doesn't start with a jump (it starts {:02x?})", &image[..image.len().min(8)]));
    }
    let dispatcher = dword(1).ok_or("the driver's image is cut off")? as usize + 5;
    let window = image.get(dispatcher..(dispatcher + 0x40).min(image.len())).ok_or("the driver's dispatcher is outside its image")?;
    let add = window.windows(2).position(|pair| pair == [0x81, 0xc3]).ok_or("the driver's dispatcher doesn't add a table's address")?;
    let table = dword(dispatcher + add + 2).ok_or("the driver's image is cut off")? as usize;
    let entry = dword(table + function as usize * 4).ok_or("the driver's table is outside its image")? as usize;
    let code = image.get(entry..entry + 6).ok_or("the driver's description function is outside its image")?;
    if code[0] != 0xba || code[5] != 0xc3 {
        return Err(format!("the driver's function {function} isn't `mov edx, offset; ret` (it is {code:02x?})"));
    }
    Ok(u32::from_le_bytes([code[1], code[2], code[3], code[4]]))
}

/// What a DMA controller's count register holds when the playhead is `position`
/// bytes into a ring of `size` bytes: the transfers left, less one, in the channel's
/// units (`unit` bytes: 1 for the first controller's channels, 2 for the second's).
pub fn dma_count(size: u32, position: u32, unit: u32) -> u32 {
    let unit = unit.max(1);
    ((size.saturating_sub(position)) / unit).saturating_sub(1)
}

/// Makes the far pointer the library got from its driver loader (a dword offset and
/// a word selector) lead to the runtime's driver. Called with the pointer's address.
pub fn attach(cpu: &mut Cpu, entry: u32) {
    cpu.functions.insert(DIGITAL_ENTRY, digital);
    cpu.w32(entry, DIGITAL_ENTRY);
}

/// The library's driver structure for the driver in this runtime, if it has one.
fn driver_structure(cpu: &Cpu) -> Option<u32> {
    (0..SLOTS).map(|slot| cpu.r32(SLOT_TABLE + slot * 4)).find(|&at| at != 0 && cpu.r32(at + ENTRY) == DIGITAL_ENTRY)
}

/// The driver, as the library calls it through its far pointer: the function's
/// number is in EAX, and the arguments are in registers as the driver took them.
fn digital(cpu: &mut Cpu) {
    let function = cpu.eax & 0xffff;
    let status = if matches!(function, 6 | 7 | 9 | 10) {
        super::surface::Status::Ignored("the digital driver's call is answered at once and nothing is done")
    } else {
        super::surface::Status::Implemented
    };
    super::surface::reached("digital-driver", function as u64, || format!("function {function}"), status);
    match function {
        // The card's port, DMA channel and interrupt line. It answers 1 when its
        // reset found the card.
        INIT => {
            let card = &mut cpu.host.card;
            card.port = cpu.ebx & 0xffff;
            card.dma = cpu.ecx & 0xff;
            card.irq = ((cpu.ecx >> 8) & 0xff) as u8;
            println!("sound card: port {:#x}, DMA {}, interrupt {}", card.port, card.dma, card.irq);
            cpu.eax = 1;
        }
        RESET => cpu.eax = 1,
        SET_RATE => {
            cpu.host.card.rate = cpu.ebx;
            println!("sound card: {} samples a second", cpu.ebx);
        }
        // The DMA transfer's direction (BX 8: from memory to the card).
        SET_MODE => {}
        START => start(cpu),
        STOP => {
            cpu.host.card.running = false;
            super::audio::pcm_clear(cpu);
            println!("sound card: stopped after {} frames", cpu.host.card.taken);
        }
        DESCRIBE => {
            let image = cpu.bases[4].wrapping_add(cpu.edi);
            // The functions the table points at are within the first few KB.
            let bytes: Vec<u8> = (0..0x4000).map(|i| cpu.r8(image + i)).collect();
            match description_offset(&bytes, DESCRIBE) {
                Ok(offset) => cpu.edx = offset,
                Err(message) => panic!("{message}"),
            }
        }
        6 | 7 | 9 | 10 => {}
        other => panic!("the sound card's driver function {other} isn't known (ebx {:#x} ecx {:#x} edx {:#x} edi {:#x})", cpu.ebx, cpu.ecx, cpu.edx, cpu.edi),
    }
    // A far return: the return address, and the code selector the call pushed.
    cpu.returned_to = cpu.r32(cpu.esp);
    cpu.esp = cpu.esp.wrapping_add(8);
}

/// Starts the DMA buffer playing over and over: EDI is its address, ECX its length.
fn start(cpu: &mut Cpu) {
    let structure = driver_structure(cpu);
    let (channels, bits) = match structure {
        Some(at) => (cpu.r32(at + CHANNELS) + 1, cpu.r32(at + BITS)),
        None => (1, 8),
    };
    let time = super::pc::timer_time(cpu);
    let card = &mut cpu.host.card;
    card.buffer = cpu.edi;
    card.size = cpu.ecx;
    card.bits = bits;
    card.channels = channels;
    card.started = time;
    card.taken = 0;
    card.passed = 0;
    card.turns = 0;
    card.high_byte = false;
    card.running = true;
    println!(
        "sound card: playing the buffer at {:#x}, {} bytes ({} ms a turn), {} bits, {} channels, {} samples a second{}",
        card.buffer,
        card.size,
        card.ring_frames() * 1000 / card.rate.max(1) as u64,
        bits,
        channels,
        card.rate,
        if structure.is_some() { "" } else { " (the library's structure wasn't found)" }
    );
    // The library has filled the buffer with silence, which plays first.
    let (rate, silent) = (card.rate, (HEAD_START_SECONDS * card.rate as f64) as usize);
    super::audio::pcm_push(cpu, rate, vec![(0.0, 0.0); silent]);
}

/// The count register of the card's DMA channel, read as the controller's port
/// answers: the low byte, then the high byte. `None` for the other ports.
pub fn read(cpu: &mut Cpu, port: u16) -> Option<u32> {
    let time = super::pc::timer_time(cpu);
    let card = &mut cpu.host.card;
    if !card.running || COUNT_PORTS.get(card.dma as usize) != Some(&port) {
        return None;
    }
    let position = (card.playhead(time) % card.ring_frames()) as u32 * card.frame_bytes();
    let count = dma_count(card.size, position, if card.dma >= 4 { 2 } else { 1 });
    let byte = if card.high_byte { count >> 8 } else { count } & 0xff;
    card.high_byte = !card.high_byte;
    Some(byte)
}

/// A write the card's DMA controller answers: the "clear flip-flop" ports. False for
/// the others.
pub fn write(cpu: &mut Cpu, port: u16, _value: u32) -> bool {
    if CLEAR_FLIP_FLOP.contains(&port) {
        cpu.host.card.high_byte = false;
        return true;
    }
    // The library writes a count register back only when it found it out of range.
    cpu.host.card.running && COUNT_PORTS.get(cpu.host.card.dma as usize) == Some(&port)
}

/// The timer dropped `late`, a pause too long to make up, and goes on at `next`: the card
/// stood still for it too, so that sounds and the game's clock lose the same time.
pub fn skip(cpu: &mut Cpu, late: Duration, next: Instant) {
    let card = &mut cpu.host.card;
    card.started = (card.started + late).min(next);
}

/// The timer's ticks are made up after a pause of `late`. The mixer had nothing new during
/// one longer than the ring, and played on without: only the usual head start of what came
/// now stays, as all of it would stay behind as delay.
pub fn caught_up(cpu: &mut Cpu, late: Duration) {
    let card = &cpu.host.card;
    if card.running && card.frames_passed(late.as_secs_f64()) > card.ring_frames() {
        let most = (HEAD_START_SECONDS * card.rate as f64) as usize;
        super::audio::pcm_keep_newest(cpu, most);
    }
}

/// A card that plays a ring of 16-bit stereo at 22050 Hz over DMA channel 5 since `started`.
#[cfg(test)]
pub fn test_card(cpu: &mut Cpu, started: Instant, buffer: u32, size: u32) {
    cpu.host.card = Card { rate: 22_050, dma: 5, irq: 5, buffer, size, bits: 16, channels: 2, running: true, started, ..Card::default() };
}

/// Runs the card's part at `time`, at the program's safe points and before each run of the
/// library's timer handler: the samples the playhead has passed since the last round go to
/// the mixer.
pub fn service(cpu: &mut Cpu, time: Instant) {
    if !cpu.host.card.running {
        return;
    }
    let card = &mut cpu.host.card;
    let passed = card.playhead(time);
    let ring = card.ring_frames();
    // After a long pause only the end of what passed is made.
    let furthest = ((MOST_FRAMES_BEHIND * card.rate as f64) as u64).min(ring);
    let from = card.taken.max(passed.saturating_sub(furthest));
    let (buffer, frame, rate, bits, channels, irq) = (card.buffer, card.frame_bytes(), card.rate, card.bits, card.channels, card.irq);
    if passed > from {
        let mut bytes = Vec::with_capacity(((passed - from) * frame as u64) as usize);
        for number in from..passed {
            let at = buffer + (number % ring) as u32 * frame;
            bytes.extend((0..frame).map(|i| cpu.r8(at + i)));
        }
        cpu.host.card.taken = passed;
        super::audio::pcm_push(cpu, rate, super::audio::decode_frames(channels, bits, &bytes));
    }
    // The card interrupts where the ring ends, once for each turn (one for all the
    // turns a pause let pass, as the library has only the last to mix).
    let turns = passed / ring;
    if turns > cpu.host.card.turns {
        cpu.host.card.turns = turns;
        // Only a program that installed a handler for the line hears it: Lands of Lore
        // II's library mixes from the timer's interrupt and installs none.
        super::pc::raise(cpu, irq);
    }
}

/// Where the library's far call to the MIDI driver lands, and the 27 functions the
/// driver's table offers (4 bytes apart, from `MIDI_FUNCTIONS`).
pub const MIDI_ENTRY: u32 = 0xefff_1000;
const MIDI_FUNCTIONS: u32 = 0xefff_2000;
const MIDI_TABLE_LENGTH: u32 = 27;
/// The table's functions, in its order, as HMI's FM drivers have them: the first sends
/// MIDI bytes to the card, then the card is opened (the port is the fourth argument) and
/// closed, and an instrument bank is handed over. The FM drivers have no others.
const SEND: u32 = 0;
const OPEN: u32 = 1;
const CLOSE: u32 = 2;
const CLOSE_TOO: u32 = 3;
const SET_BANK: u32 = 4;

/// Makes the far pointer the library got from its MIDI driver loader lead to the
/// runtime's driver.
pub fn attach_midi(cpu: &mut Cpu, entry: u32) {
    cpu.functions.insert(MIDI_ENTRY, midi);
    cpu.w32(entry, MIDI_ENTRY);
}

/// The MIDI driver, as the library calls it through its far pointer: function 0 says
/// where the card's description is, and function 1 where the table of the driver's
/// functions is. The library calls those later, through far pointers it copies.
fn midi(cpu: &mut Cpu) {
    let function = cpu.eax & 0xffff;
    match function {
        0 => {
            let image = cpu.bases[4].wrapping_add(cpu.edi);
            let bytes: Vec<u8> = (0..0x4000).map(|i| cpu.r8(image + i)).collect();
            match description_offset(&bytes, 0) {
                Ok(offset) => cpu.edx = offset,
                Err(message) => panic!("{message}"),
            }
        }
        1 => {
            if cpu.host.card.midi_table == 0 {
                let table = cpu.allocate(MIDI_TABLE_LENGTH * 8);
                for index in 0..MIDI_TABLE_LENGTH {
                    let address = MIDI_FUNCTIONS + index * 4;
                    cpu.functions.insert(address, MIDI_TABLE_FUNCTIONS[index as usize]);
                    cpu.w32(table + index * 8, address);
                    cpu.w32(table + index * 8 + 4, 0);
                }
                cpu.host.card.midi_table = table;
            }
            // The table's address, as the offset into the driver's data segment.
            cpu.edi = cpu.host.card.midi_table.wrapping_sub(cpu.bases[4]);
        }
        other => panic!("the MIDI driver's function {other} isn't known (ebx {:#x} ecx {:#x} edx {:#x} edi {:#x})", cpu.ebx, cpu.ecx, cpu.edx, cpu.edi),
    }
    cpu.returned_to = cpu.r32(cpu.esp);
    cpu.esp = cpu.esp.wrapping_add(8);
}

/// The bytes at the far pointer in a table function's first two arguments: its offset
/// and selector.
fn far_bytes(cpu: &mut Cpu, arguments: &[u32; 4], length: u32) -> Vec<u8> {
    let at = super::dos::selector_base(cpu, arguments[1] as u16).wrapping_add(arguments[0]);
    (0..length).map(|i| cpu.r8(at.wrapping_add(i))).collect()
}

/// One of the MIDI driver's table functions. The library calls it with a far call
/// and four arguments on the stack, takes them off itself, and reads EAX.
fn midi_function<const INDEX: u32>(cpu: &mut Cpu) {
    let arguments = [cpu.r32(cpu.esp + 8), cpu.r32(cpu.esp + 12), cpu.r32(cpu.esp + 16), cpu.r32(cpu.esp + 20)];
    if INDEX <= SET_BANK {
        super::surface::reached("midi-driver", INDEX as u64, || format!("function {INDEX}"), super::surface::Status::Implemented);
    }
    if INDEX == SEND {
        // Bytes to send (a far pointer: offset, selector), how many, and the card.
        let bytes = far_bytes(cpu, &arguments, arguments[2].min(0x1_0000));
        if std::env::var_os("RECOMP_TRACE").is_some() {
            println!("MIDI driver: send {bytes:02x?}");
        }
        super::midi::live_message(cpu, &bytes);
    } else if INDEX == OPEN {
        super::midi::live_open(cpu, super::fm_music::chosen());
    } else if INDEX == CLOSE || INDEX == CLOSE_TOO {
        super::midi::live_close(cpu);
    } else if INDEX == SET_BANK {
        // The bank's far pointer, with no length: the bank's header has it.
        if super::midi::wants_banks(cpu) {
            let start = far_bytes(cpu, &arguments, super::bnk::START as u32);
            let bank = super::bnk::length(&start).map(|length| far_bytes(cpu, &arguments, length as u32));
            super::midi::live_bank(cpu, bank);
        }
    } else {
        super::surface::reached(
            "midi-driver",
            INDEX as u64,
            || format!("function {INDEX}"),
            super::surface::Status::Ignored("the MIDI driver's call is answered 0 and nothing is done"),
        );
        println!("MIDI driver: function {INDEX} called with {:#x} {:#x} {:#x} {:#x}", arguments[0], arguments[1], arguments[2], arguments[3]);
    }
    cpu.eax = 0;
    cpu.returned_to = cpu.r32(cpu.esp);
    cpu.esp = cpu.esp.wrapping_add(8);
}

const MIDI_TABLE_FUNCTIONS: [crate::cpu::GuestFn; 27] = [
    midi_function::<0>, midi_function::<1>, midi_function::<2>, midi_function::<3>, midi_function::<4>,
    midi_function::<5>, midi_function::<6>, midi_function::<7>, midi_function::<8>, midi_function::<9>,
    midi_function::<10>, midi_function::<11>, midi_function::<12>, midi_function::<13>, midi_function::<14>,
    midi_function::<15>, midi_function::<16>, midi_function::<17>, midi_function::<18>, midi_function::<19>,
    midi_function::<20>, midi_function::<21>, midi_function::<22>, midi_function::<23>, midi_function::<24>,
    midi_function::<25>, midi_function::<26>,
];

#[cfg(test)]
mod tests {
    use super::*;

    /// A driver image shaped like the real ones: a jump at 0 to a dispatcher that
    /// adds the table's address, the table, and function 8's code.
    fn image(table: u32, describe: u32, offset: u32) -> Vec<u8> {
        let mut image = vec![0u8; 0x400];
        image[0] = 0xe9;
        // The jump's displacement is from the end of the 5-byte instruction.
        image[1..5].copy_from_slice(&(0x1c6u32 - 5).to_le_bytes());
        // At 0x1c6 (5 + 0x1c1): push ds; ...; add ebx, table
        image[0x1c6 + 6..0x1c6 + 8].copy_from_slice(&[0x81, 0xc3]);
        image[0x1c6 + 8..0x1c6 + 12].copy_from_slice(&table.to_le_bytes());
        let entry = table as usize + 8 * 4;
        image[entry..entry + 4].copy_from_slice(&describe.to_le_bytes());
        let code = describe as usize;
        image[code] = 0xba;
        image[code + 1..code + 5].copy_from_slice(&offset.to_le_bytes());
        image[code + 5] = 0xc3;
        image
    }

    #[test]
    fn the_description_is_where_function_eight_says() {
        assert_eq!(description_offset(&image(0x10f, 0x350, 0x85), 8), Ok(0x85));
        assert_eq!(description_offset(&image(0x120, 0x300, 0x1234), 8), Ok(0x1234));
        // A MIDI driver's description is its function 0, the first of the table.
        let mut midi = image(0x10f, 0x350, 0x40);
        midi.copy_within(0x10f + 32..0x10f + 36, 0x10f);
        assert_eq!(description_offset(&midi, 0), Ok(0x40));
    }

    #[test]
    fn an_image_that_isnt_a_driver_is_an_error_that_says_so() {
        let mut other = image(0x10f, 0x350, 0x85);
        other[0] = 0x90;
        assert!(description_offset(&other, 8).unwrap_err().contains("doesn't start with a jump"));
        let mut no_table = image(0x10f, 0x350, 0x85);
        no_table[0x1c6 + 6] = 0x90;
        assert!(description_offset(&no_table, 8).unwrap_err().contains("table's address"));
        let mut no_code = image(0x10f, 0x350, 0x85);
        no_code[0x350] = 0x90;
        assert!(description_offset(&no_code, 8).unwrap_err().contains("function 8"));
        assert!(description_offset(&[0xe9, 0xff, 0xff, 0x00, 0x00], 8).is_err());
        assert!(description_offset(&[], 8).is_err());
    }

    #[test]
    fn a_dma_buffers_samples_become_frames() {
        use super::super::audio::decode_frames;
        // 8-bit samples are unsigned, around 128; a mono sample plays on both sides.
        assert_eq!(decode_frames(1, 8, &[128, 255, 0]), vec![(0.0, 0.0), (127.0 / 128.0, 127.0 / 128.0), (-1.0, -1.0)]);
        // 16-bit stereo: left then right, signed, little-endian.
        let bytes = [0x00, 0x40, 0x00, 0xc0, 0xff, 0x7f, 0x00, 0x80];
        assert_eq!(decode_frames(2, 16, &bytes), vec![(0.5, -0.5), (32767.0 / 32768.0, -1.0)]);
        // A frame the buffer ends in the middle of isn't played.
        assert_eq!(decode_frames(2, 16, &bytes[..6]).len(), 1);
        assert_eq!(decode_frames(2, 8, &[1, 2, 3]).len(), 1);
        assert!(decode_frames(1, 8, &[]).is_empty());
    }

    #[test]
    fn the_count_register_counts_down_the_ring() {
        // At the start of a 4096-byte ring, 4095 transfers are left less one for the
        // first controller's bytes, and 2047 for the second's words.
        assert_eq!(dma_count(4096, 0, 1), 4095);
        assert_eq!(dma_count(4096, 0, 2), 2047);
        // Half way round.
        assert_eq!(dma_count(4096, 2048, 1), 2047);
        assert_eq!(dma_count(4096, 2048, 2), 1023);
        // The last byte left.
        assert_eq!(dma_count(4096, 4095, 1), 0);
        // Never below zero, whatever the position.
        assert_eq!(dma_count(4096, 4096, 1), 0);
        assert_eq!(dma_count(4096, 9000, 2), 0);
    }

    #[test]
    fn the_ring_holds_whole_frames_and_the_playhead_runs_round_it() {
        let mut card = Card::default();
        card.rate = 22_050;
        card.size = 4096;
        card.bits = 16;
        card.channels = 2;
        // Four bytes a frame: 1024 frames in the ring.
        assert_eq!(card.frame_bytes(), 4);
        assert_eq!(card.ring_frames(), 1024);
        // A second in, the playhead has passed 22,050 frames: 21 turns and 546 frames.
        assert_eq!(card.frames_passed(1.0), 22_050);
        assert_eq!(22_050 % card.ring_frames(), 546);
        // An 8-bit mono ring: a byte a frame.
        card.bits = 8;
        card.channels = 1;
        assert_eq!(card.frame_bytes(), 1);
        assert_eq!(card.ring_frames(), 4096);
    }
}
