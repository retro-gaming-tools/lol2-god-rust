//! Glide: the loader every Glide stub calls, `LOLG.DAT` 1.30 at linked 0x13c224.
//!
//! The program calls each Glide 2 function through a stub of its own, a 5-byte
//! `call` to this loader (the stubs start at linked 0x14f5d4, one after
//! another). On first use the original loaded `GLIDE2X.OVL`, the Voodoo driver,
//! through its DOS extender, looked up the function's name in it, and rewrote
//! the stub into a jump there. The names are in a table of pointers (linked
//! 0x14f860), in the stubs' order, in upper case, such as `_GRDRAWTRIANGLE@12`.
//!
//! Here the runtime's Glide does the work instead, on every call: the stub
//! names the function, and the call goes on as if the program had called the
//! function itself, with its arguments and return address. Where the stubs and
//! the names are is found once, in memory, as in Extreme Assault's port.
//!
//! The loader's own first instructions are `pop eax; sub eax,5; pusha; mov edi,eax`
//! and it ends with `popa; jmp eax`, so a stub's `call` is a plain call to the
//! Glide function once the return address is the program's.
//!
//! The last name, `_CONVERTANDDOWNLOADRLE@64`, isn't Glide's: it's an export
//! Westwood added to its own `GLIDE2X.OVL`, and the runtime has no function of
//! that name yet.

use recomp_runtime::host::glide;
use recomp_runtime::Cpu;
use std::sync::Mutex;

const STUB_SIZE: u32 = 5;
const CALL: u8 = 0xe8;
/// The first name in the table, which no other string starts with.
const FIRST_NAME: &[u8] = b"_GRAADRAWLINE@8\0";
/// The loader, after the LE loader moved the program's objects to 0x1000000.
const LOADER: u32 = 0x0112_c224;

/// The first stub and the table of names, once found.
static FOUND: Mutex<Option<(u32, u32)>> = Mutex::new(None);

pub fn f_0112c224(cpu: &mut Cpu) {
    call_glide(cpu);
}

/// Whether the 5 bytes at `at` are a `call` to the loader.
fn calls(cpu: &Cpu, at: u32) -> bool {
    cpu.r8(at) == CALL && at.wrapping_add(STUB_SIZE).wrapping_add(cpu.r32(at + 1)) == LOADER
}

/// The first stub and the name table, found from a stub.
fn find(cpu: &Cpu, stub: u32) -> (u32, u32) {
    let mut first = stub;
    while calls(cpu, first - STUB_SIZE) {
        first -= STUB_SIZE;
    }
    // The name table points at the first name, which sits in the program's data.
    let start = stub & 0xff00_0000;
    let end = start + 0x0100_0000;
    let mut name = None;
    let mut at = start;
    while at < end - FIRST_NAME.len() as u32 && name.is_none() {
        if cpu.r8(at) == FIRST_NAME[0] && (0..FIRST_NAME.len()).all(|i| cpu.r8(at + i as u32) == FIRST_NAME[i]) {
            name = Some(at);
        }
        at += 1;
    }
    let name = name.expect("Glide's names weren't found in the program");
    let mut table = start;
    while cpu.r32(table) != name {
        table += 4;
        assert!(table < end, "Glide's table of names wasn't found in the program");
    }
    (first, table)
}

fn call_glide(cpu: &mut Cpu) {
    let stub = cpu.pop() - STUB_SIZE;
    let known = *FOUND.lock().unwrap();
    let (first, table) = known.unwrap_or_else(|| {
        let found = find(cpu, stub);
        *FOUND.lock().unwrap() = Some(found);
        found
    });
    let index = (stub - first) / STUB_SIZE;
    let name = cpu.string(cpu.r32(table + index * 4));
    match glide::find_ignoring_case(&name) {
        Some(function) => {
            if cpu.trace {
                let arguments: Vec<String> = (1..=6).map(|i| format!("{:x}", cpu.r32(cpu.esp + i * 4))).collect();
                println!("glide {name} {}", arguments.join(" "));
            }
            function(cpu)
        }
        None => panic!("the runtime doesn't have Glide's {name} yet"),
    }
}
