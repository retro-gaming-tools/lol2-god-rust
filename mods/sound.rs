//! Sound: HMI's sound library (SOS), `LOLG.DAT` 1.30.
//!
//! The library drives a sound card through drivers it loads from files in the game
//! folder: `HMIDRV.386` holds one digital driver for each card, `HMIMDRV.386` one MIDI
//! driver for each. The library copies the one for the player's card into memory,
//! reads its description and calls it through a far pointer. The runtime's
//! `soundcard` plays the drivers' part (the card's DMA, in time, and the MIDI
//! synthesizer), so the library mixes as it did, and its sound is heard.
//!
//! The mods are the library's two driver loaders (names are the linked address plus
//! 0xff0000, where the program is loaded). The original runs and loads the file as
//! before; then the far pointer it made for the driver's entry (the loader's third
//! argument, offset 0 in the copy) is turned to the runtime's driver.

use crate::code::*;
use recomp_runtime::host::soundcard;
use recomp_runtime::Cpu;

/// The digital driver's loader, linked 0x13f33d.
pub fn f_0112f33d(cpu: &mut Cpu) {
    o_0112f33d(cpu);
    // The original has returned: its arguments are at the top of the stack, which
    // the caller pops. The third is where the driver's entry pointer is kept.
    if cpu.eax == 0 {
        let entry = cpu.r32(cpu.esp + 8);
        soundcard::attach(cpu, entry);
    }
}

/// The MIDI driver's loader, linked 0x1401a5, with the same arguments (the card's
/// number, the slot, and the pointer to the driver's entry third).
pub fn f_011301a5(cpu: &mut Cpu) {
    o_011301a5(cpu);
    if cpu.eax == 0 {
        let entry = cpu.r32(cpu.esp + 8);
        soundcard::attach_midi(cpu, entry);
    }
}
