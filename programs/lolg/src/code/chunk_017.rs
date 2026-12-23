#![allow(warnings)]
use recomp_runtime::Cpu;
use super::*;

pub fn f_01137787(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1137787); }
 let mut pc: u32 = 0x1137787;
 loop { match pc {
 0x1137787 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x118cc24u32)); }
  if !cpu.cf { pc = 0x11377c5; continue; }
  pc = 0x113778f; continue;
 }
 0x113778f => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); Cpu::set_high8(&mut cpu.eax, v); }
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.esi)); Cpu::set_high8(&mut cpu.ebx, v); }
  { let v: u32 = (cpu.eax as u16) as u32; cpu.eax = v; }
  { let v = cpu.r16(0x118cc40u32); cpu.imul16(v); }
  { let v: u32 = cpu.edx.wrapping_add(cpu.edx); cpu.edx = v; }
  { let v: u32 = (cpu.edx as u16) as i16 as i32 as u32; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)).wrapping_add(cpu.edx); cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = (cpu.ebx as u16) as u32; cpu.eax = v; }
  { let v = cpu.r16(0x118cc44u32); cpu.imul16(v); }
  { let v: u32 = cpu.edx.wrapping_add(cpu.edx); cpu.edx = v; }
  { let v: u32 = (cpu.edx as u16) as i16 as i32 as u32; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)).wrapping_add(cpu.edx); cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x8u32); cpu.edi = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x2u32); cpu.esi = v; }
  { cpu.sub32(cpu.edi, cpu.r32(0x118cc14u32)); }
  if (cpu.cf || cpu.zf) { cpu.poll(); pc = 0x1137787; continue; }
  pc = 0x11377c5; continue;
 }
 0x11377c5 => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_011377c6(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11377c6); }
 let mut pc: u32 = 0x11377c6;
 loop { match pc {
 0x11377c6 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x118cc24u32)); }
  if !cpu.cf { pc = 0x113780f; continue; }
  pc = 0x11377ce; continue;
 }
 0x11377ce => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); Cpu::set_high8(&mut cpu.eax, v); }
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.esi)); Cpu::set_high8(&mut cpu.ebx, v); }
  { let v: u32 = cpu.eax ^ 0x8000u32; cpu.eax = v; }
  { let v: u32 = cpu.ebx ^ 0x8000u32; cpu.ebx = v; }
  { let v: u32 = (cpu.eax as u16) as u32; cpu.eax = v; }
  { let v = cpu.r16(0x118cc40u32); cpu.imul16(v); }
  { let v: u32 = cpu.edx.wrapping_add(cpu.edx); cpu.edx = v; }
  { let v: u32 = (cpu.edx as u16) as i16 as i32 as u32; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)).wrapping_add(cpu.edx); cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = (cpu.ebx as u16) as u32; cpu.eax = v; }
  { let v = cpu.r16(0x118cc44u32); cpu.imul16(v); }
  { let v: u32 = cpu.edx.wrapping_add(cpu.edx); cpu.edx = v; }
  { let v: u32 = (cpu.edx as u16) as i16 as i32 as u32; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)).wrapping_add(cpu.edx); cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x8u32); cpu.edi = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x2u32); cpu.esi = v; }
  { cpu.sub32(cpu.edi, cpu.r32(0x118cc14u32)); }
  if (cpu.cf || cpu.zf) { cpu.poll(); pc = 0x11377c6; continue; }
  pc = 0x113780f; continue;
 }
 0x113780f => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01137810(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1137810); }
 let mut pc: u32 = 0x1137810;
 loop { match pc {
 0x1137810 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x118cc24u32)); }
  if !cpu.cf { pc = 0x1137850; continue; }
  pc = 0x1137818; continue;
 }
 0x1137818 => {
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.esi)); Cpu::set_low16(&mut cpu.eax, v); }
  { let v: u16 = cpu.r16(0x2u32.wrapping_add(cpu.esi)); Cpu::set_low16(&mut cpu.ebx, v); }
  { let v: u32 = (cpu.eax as u16) as u32; cpu.eax = v; }
  { let v = cpu.r16(0x118cc40u32); cpu.imul16(v); }
  { let v: u32 = cpu.edx.wrapping_add(cpu.edx); cpu.edx = v; }
  { let v: u32 = (cpu.edx as u16) as i16 as i32 as u32; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)).wrapping_add(cpu.edx); cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = (cpu.ebx as u16) as u32; cpu.eax = v; }
  { let v = cpu.r16(0x118cc44u32); cpu.imul16(v); }
  { let v: u32 = cpu.edx.wrapping_add(cpu.edx); cpu.edx = v; }
  { let v: u32 = (cpu.edx as u16) as i16 as i32 as u32; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)).wrapping_add(cpu.edx); cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x8u32); cpu.edi = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x4u32); cpu.esi = v; }
  { cpu.sub32(cpu.edi, cpu.r32(0x118cc14u32)); }
  if (cpu.cf || cpu.zf) { cpu.poll(); pc = 0x1137810; continue; }
  pc = 0x1137850; continue;
 }
 0x1137850 => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01137851(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1137851); }
 let mut pc: u32 = 0x1137851;
 loop { match pc {
 0x1137851 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x118cc24u32)); }
  if !cpu.cf { pc = 0x113789c; continue; }
  pc = 0x1137859; continue;
 }
 0x1137859 => {
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.esi)); Cpu::set_low16(&mut cpu.eax, v); }
  { let v: u16 = cpu.r16(0x2u32.wrapping_add(cpu.esi)); Cpu::set_low16(&mut cpu.ebx, v); }
  { let v: u32 = cpu.eax ^ 0x8000u32; cpu.eax = v; }
  { let v: u32 = cpu.ebx ^ 0x8000u32; cpu.ebx = v; }
  { let v: u32 = (cpu.eax as u16) as u32; cpu.eax = v; }
  { let v = cpu.r16(0x118cc40u32); cpu.imul16(v); }
  { let v: u32 = cpu.edx.wrapping_add(cpu.edx); cpu.edx = v; }
  { let v: u32 = (cpu.edx as u16) as i16 as i32 as u32; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)).wrapping_add(cpu.edx); cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = (cpu.ebx as u16) as u32; cpu.eax = v; }
  { let v = cpu.r16(0x118cc44u32); cpu.imul16(v); }
  { let v: u32 = cpu.edx.wrapping_add(cpu.edx); cpu.edx = v; }
  { let v: u32 = (cpu.edx as u16) as i16 as i32 as u32; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)).wrapping_add(cpu.edx); cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x8u32); cpu.edi = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x4u32); cpu.esi = v; }
  { cpu.sub32(cpu.edi, cpu.r32(0x118cc14u32)); }
  if (cpu.cf || cpu.zf) { cpu.poll(); pc = 0x1137851; continue; }
  pc = 0x113789c; continue;
 }
 0x113789c => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0113789d(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x113789d); }
 let mut pc: u32 = 0x113789d;
 loop { match pc {
 0x113789d => {
  { cpu.sub32(cpu.esi, cpu.r32(0x118cc24u32)); }
  if !cpu.cf { pc = 0x11378cf; continue; }
  pc = 0x11378a5; continue;
 }
 0x11378a5 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); Cpu::set_high8(&mut cpu.eax, v); }
  { let v: u32 = (cpu.eax as u16) as u32; cpu.eax = v; }
  { let v = cpu.r16(0x118cc40u32); cpu.imul16(v); }
  { let v: u32 = cpu.edx.wrapping_add(cpu.edx); cpu.edx = v; }
  { let v: u32 = (cpu.edx as u16) as i16 as i32 as u32; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)).wrapping_add(cpu.edx); cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x4u32); cpu.edi = v; }
  { let v: u32 = cpu.add32(cpu.ecx, cpu.r32(0x118cc28u32)); cpu.ecx = v; }
  { let v: u32 = cpu.adc32(cpu.esi, cpu.r32(0x118cc2cu32)); cpu.esi = v; }
  { cpu.sub32(cpu.edi, cpu.r32(0x118cc14u32)); }
  if (cpu.cf || cpu.zf) { cpu.poll(); pc = 0x113789d; continue; }
  pc = 0x11378cf; continue;
 }
 0x11378cf => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_011378d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11378d0); }
 let mut pc: u32 = 0x11378d0;
 loop { match pc {
 0x11378d0 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x118cc24u32)); }
  if !cpu.cf { pc = 0x1137907; continue; }
  pc = 0x11378d8; continue;
 }
 0x11378d8 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); Cpu::set_high8(&mut cpu.eax, v); }
  { let v: u32 = cpu.eax ^ 0x8000u32; cpu.eax = v; }
  { let v: u32 = (cpu.eax as u16) as u32; cpu.eax = v; }
  { let v = cpu.r16(0x118cc40u32); cpu.imul16(v); }
  { let v: u32 = cpu.edx.wrapping_add(cpu.edx); cpu.edx = v; }
  { let v: u32 = (cpu.edx as u16) as i16 as i32 as u32; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)).wrapping_add(cpu.edx); cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x4u32); cpu.edi = v; }
  { let v: u32 = cpu.add32(cpu.ecx, cpu.r32(0x118cc28u32)); cpu.ecx = v; }
  { let v: u32 = cpu.adc32(cpu.esi, cpu.r32(0x118cc2cu32)); cpu.esi = v; }
  { cpu.sub32(cpu.edi, cpu.r32(0x118cc14u32)); }
  if (cpu.cf || cpu.zf) { cpu.poll(); pc = 0x11378d0; continue; }
  pc = 0x1137907; continue;
 }
 0x1137907 => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01137908(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1137908); }
 let mut pc: u32 = 0x1137908;
 loop { match pc {
 0x1137908 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x118cc24u32)); }
  if !cpu.cf { pc = 0x1137940; continue; }
  pc = 0x1137910; continue;
 }
 0x1137910 => {
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.esi)); Cpu::set_low16(&mut cpu.eax, v); }
  { let v: u32 = (cpu.eax as u16) as u32; cpu.eax = v; }
  { let v = cpu.r16(0x118cc40u32); cpu.imul16(v); }
  { let v: u32 = cpu.edx.wrapping_add(cpu.edx); cpu.edx = v; }
  { let v: u32 = (cpu.edx as u16) as i16 as i32 as u32; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)).wrapping_add(cpu.edx); cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x4u32); cpu.edi = v; }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  { let v: u32 = cpu.add32(cpu.ecx, cpu.r32(0x118cc28u32)); cpu.ecx = v; }
  { let v: u32 = cpu.adc32(cpu.ebp, cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.r32(0x118cc2cu32.wrapping_add(cpu.ebp.wrapping_mul(4)))); cpu.esi = v; }
  { cpu.sub32(cpu.edi, cpu.r32(0x118cc14u32)); }
  if (cpu.cf || cpu.zf) { cpu.poll(); pc = 0x1137908; continue; }
  pc = 0x1137940; continue;
 }
 0x1137940 => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01137941(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1137941); }
 let mut pc: u32 = 0x1137941;
 loop { match pc {
 0x1137941 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x118cc24u32)); }
  if !cpu.cf { pc = 0x113797e; continue; }
  pc = 0x1137949; continue;
 }
 0x1137949 => {
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.esi)); Cpu::set_low16(&mut cpu.eax, v); }
  { let v: u32 = cpu.eax ^ 0x8000u32; cpu.eax = v; }
  { let v: u32 = (cpu.eax as u16) as u32; cpu.eax = v; }
  { let v = cpu.r16(0x118cc40u32); cpu.imul16(v); }
  { let v: u32 = cpu.edx.wrapping_add(cpu.edx); cpu.edx = v; }
  { let v: u32 = (cpu.edx as u16) as i16 as i32 as u32; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)).wrapping_add(cpu.edx); cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x4u32); cpu.edi = v; }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  { let v: u32 = cpu.add32(cpu.ecx, cpu.r32(0x118cc28u32)); cpu.ecx = v; }
  { let v: u32 = cpu.adc32(cpu.ebp, cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.r32(0x118cc2cu32.wrapping_add(cpu.ebp.wrapping_mul(4)))); cpu.esi = v; }
  { cpu.sub32(cpu.edi, cpu.r32(0x118cc14u32)); }
  if (cpu.cf || cpu.zf) { cpu.poll(); pc = 0x1137941; continue; }
  pc = 0x113797e; continue;
 }
 0x113797e => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0113797f(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x113797f); }
 let mut pc: u32 = 0x113797f;
 loop { match pc {
 0x113797f => {
  { cpu.sub32(cpu.esi, cpu.r32(0x118cc24u32)); }
  if !cpu.cf { pc = 0x11379c5; continue; }
  pc = 0x1137987; continue;
 }
 0x1137987 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); Cpu::set_high8(&mut cpu.eax, v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = (cpu.eax as u16) as u32; cpu.eax = v; }
  { let v = cpu.r16(0x118cc40u32); cpu.imul16(v); }
  { let v: u32 = cpu.edx.wrapping_add(cpu.edx); cpu.edx = v; }
  { let v: u32 = (cpu.edx as u16) as i16 as i32 as u32; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)).wrapping_add(cpu.edx); cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = (cpu.ebx as u16) as u32; cpu.eax = v; }
  { let v = cpu.r16(0x118cc44u32); cpu.imul16(v); }
  { let v: u32 = cpu.edx.wrapping_add(cpu.edx); cpu.edx = v; }
  { let v: u32 = (cpu.edx as u16) as i16 as i32 as u32; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)).wrapping_add(cpu.edx); cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x8u32); cpu.edi = v; }
  { let v: u32 = cpu.add32(cpu.ecx, cpu.r32(0x118cc28u32)); cpu.ecx = v; }
  { let v: u32 = cpu.adc32(cpu.esi, cpu.r32(0x118cc2cu32)); cpu.esi = v; }
  { cpu.sub32(cpu.edi, cpu.r32(0x118cc14u32)); }
  if (cpu.cf || cpu.zf) { cpu.poll(); pc = 0x113797f; continue; }
  pc = 0x11379c5; continue;
 }
 0x11379c5 => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_011379c6(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11379c6); }
 let mut pc: u32 = 0x11379c6;
 loop { match pc {
 0x11379c6 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x118cc24u32)); }
  if !cpu.cf { pc = 0x1137a11; continue; }
  pc = 0x11379ce; continue;
 }
 0x11379ce => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); Cpu::set_high8(&mut cpu.eax, v); }
  { let v: u32 = cpu.eax ^ 0x8000u32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = (cpu.eax as u16) as u32; cpu.eax = v; }
  { let v = cpu.r16(0x118cc40u32); cpu.imul16(v); }
  { let v: u32 = cpu.edx.wrapping_add(cpu.edx); cpu.edx = v; }
  { let v: u32 = (cpu.edx as u16) as i16 as i32 as u32; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)).wrapping_add(cpu.edx); cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = (cpu.ebx as u16) as u32; cpu.eax = v; }
  { let v = cpu.r16(0x118cc44u32); cpu.imul16(v); }
  { let v: u32 = cpu.edx.wrapping_add(cpu.edx); cpu.edx = v; }
  { let v: u32 = (cpu.edx as u16) as i16 as i32 as u32; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)).wrapping_add(cpu.edx); cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x8u32); cpu.edi = v; }
  { let v: u32 = cpu.add32(cpu.ecx, cpu.r32(0x118cc28u32)); cpu.ecx = v; }
  { let v: u32 = cpu.adc32(cpu.esi, cpu.r32(0x118cc2cu32)); cpu.esi = v; }
  { cpu.sub32(cpu.edi, cpu.r32(0x118cc14u32)); }
  if (cpu.cf || cpu.zf) { cpu.poll(); pc = 0x11379c6; continue; }
  pc = 0x1137a11; continue;
 }
 0x1137a11 => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01137a12(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1137a12); }
 let mut pc: u32 = 0x1137a12;
 loop { match pc {
 0x1137a12 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x118cc24u32)); }
  if !cpu.cf { pc = 0x1137a5e; continue; }
  pc = 0x1137a1a; continue;
 }
 0x1137a1a => {
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.esi)); Cpu::set_low16(&mut cpu.eax, v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = (cpu.eax as u16) as u32; cpu.eax = v; }
  { let v = cpu.r16(0x118cc40u32); cpu.imul16(v); }
  { let v: u32 = cpu.edx.wrapping_add(cpu.edx); cpu.edx = v; }
  { let v: u32 = (cpu.edx as u16) as i16 as i32 as u32; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)).wrapping_add(cpu.edx); cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = (cpu.ebx as u16) as u32; cpu.eax = v; }
  { let v = cpu.r16(0x118cc44u32); cpu.imul16(v); }
  { let v: u32 = cpu.edx.wrapping_add(cpu.edx); cpu.edx = v; }
  { let v: u32 = (cpu.edx as u16) as i16 as i32 as u32; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)).wrapping_add(cpu.edx); cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x8u32); cpu.edi = v; }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  { let v: u32 = cpu.add32(cpu.ecx, cpu.r32(0x118cc28u32)); cpu.ecx = v; }
  { let v: u32 = cpu.adc32(cpu.ebp, cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.r32(0x118cc2cu32.wrapping_add(cpu.ebp.wrapping_mul(4)))); cpu.esi = v; }
  { cpu.sub32(cpu.edi, cpu.r32(0x118cc14u32)); }
  if (cpu.cf || cpu.zf) { cpu.poll(); pc = 0x1137a12; continue; }
  pc = 0x1137a5e; continue;
 }
 0x1137a5e => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01137a5f(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1137a5f); }
 let mut pc: u32 = 0x1137a5f;
 loop { match pc {
 0x1137a5f => {
  { cpu.sub32(cpu.esi, cpu.r32(0x118cc24u32)); }
  if !cpu.cf { pc = 0x1137ab0; continue; }
  pc = 0x1137a67; continue;
 }
 0x1137a67 => {
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.esi)); Cpu::set_low16(&mut cpu.eax, v); }
  { let v: u32 = cpu.eax ^ 0x8000u32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = (cpu.eax as u16) as u32; cpu.eax = v; }
  { let v = cpu.r16(0x118cc40u32); cpu.imul16(v); }
  { let v: u32 = cpu.edx.wrapping_add(cpu.edx); cpu.edx = v; }
  { let v: u32 = (cpu.edx as u16) as i16 as i32 as u32; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)).wrapping_add(cpu.edx); cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = (cpu.ebx as u16) as u32; cpu.eax = v; }
  { let v = cpu.r16(0x118cc44u32); cpu.imul16(v); }
  { let v: u32 = cpu.edx.wrapping_add(cpu.edx); cpu.edx = v; }
  { let v: u32 = (cpu.edx as u16) as i16 as i32 as u32; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)).wrapping_add(cpu.edx); cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x8u32); cpu.edi = v; }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  { let v: u32 = cpu.add32(cpu.ecx, cpu.r32(0x118cc28u32)); cpu.ecx = v; }
  { let v: u32 = cpu.adc32(cpu.ebp, cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.r32(0x118cc2cu32.wrapping_add(cpu.ebp.wrapping_mul(4)))); cpu.esi = v; }
  { cpu.sub32(cpu.edi, cpu.r32(0x118cc14u32)); }
  if (cpu.cf || cpu.zf) { cpu.poll(); pc = 0x1137a5f; continue; }
  pc = 0x1137ab0; continue;
 }
 0x1137ab0 => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01137ab1(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1137ab1); }
 let mut pc: u32 = 0x1137ab1;
 loop { match pc {
 0x1137ab1 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x118cc24u32)); }
  if !cpu.cf { pc = 0x1137aeb; continue; }
  pc = 0x1137ab9; continue;
 }
 0x1137ab9 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); Cpu::set_high8(&mut cpu.eax, v); }
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.esi)); Cpu::set_high8(&mut cpu.ebx, v); }
  { let v: u32 = (cpu.eax as u16) as u32; cpu.eax = v; }
  { let v = cpu.r16(0x118cc40u32); cpu.imul16(v); }
  { let v: u32 = cpu.edx.wrapping_add(cpu.edx); cpu.edx = v; }
  { let v: u32 = (cpu.edx as u16) as i16 as i32 as u32; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)).wrapping_add(cpu.edx); cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x4u32); cpu.edi = v; }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  { let v: u32 = cpu.add32(cpu.ecx, cpu.r32(0x118cc28u32)); cpu.ecx = v; }
  { let v: u32 = cpu.adc32(cpu.ebp, cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.r32(0x118cc2cu32.wrapping_add(cpu.ebp.wrapping_mul(4)))); cpu.esi = v; }
  { cpu.sub32(cpu.edi, cpu.r32(0x118cc14u32)); }
  if (cpu.cf || cpu.zf) { cpu.poll(); pc = 0x1137ab1; continue; }
  pc = 0x1137aeb; continue;
 }
 0x1137aeb => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01137aec(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1137aec); }
 let mut pc: u32 = 0x1137aec;
 loop { match pc {
 0x1137aec => {
  { cpu.sub32(cpu.esi, cpu.r32(0x118cc24u32)); }
  if !cpu.cf { pc = 0x1137b31; continue; }
  pc = 0x1137af4; continue;
 }
 0x1137af4 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); Cpu::set_high8(&mut cpu.eax, v); }
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.esi)); Cpu::set_high8(&mut cpu.ebx, v); }
  { let v: u32 = cpu.eax ^ 0x8000u32; cpu.eax = v; }
  { let v: u32 = cpu.ebx ^ 0x8000u32; cpu.ebx = v; }
  { let v: u32 = (cpu.eax as u16) as u32; cpu.eax = v; }
  { let v = cpu.r16(0x118cc40u32); cpu.imul16(v); }
  { let v: u32 = cpu.edx.wrapping_add(cpu.edx); cpu.edx = v; }
  { let v: u32 = (cpu.edx as u16) as i16 as i32 as u32; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)).wrapping_add(cpu.edx); cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x4u32); cpu.edi = v; }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  { let v: u32 = cpu.add32(cpu.ecx, cpu.r32(0x118cc28u32)); cpu.ecx = v; }
  { let v: u32 = cpu.adc32(cpu.ebp, cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.r32(0x118cc2cu32.wrapping_add(cpu.ebp.wrapping_mul(4)))); cpu.esi = v; }
  { cpu.sub32(cpu.edi, cpu.r32(0x118cc14u32)); }
  if (cpu.cf || cpu.zf) { cpu.poll(); pc = 0x1137aec; continue; }
  pc = 0x1137b31; continue;
 }
 0x1137b31 => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01137b32(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1137b32); }
 let mut pc: u32 = 0x1137b32;
 loop { match pc {
 0x1137b32 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x118cc24u32)); }
  if !cpu.cf { pc = 0x1137b6e; continue; }
  pc = 0x1137b3a; continue;
 }
 0x1137b3a => {
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.esi)); Cpu::set_low16(&mut cpu.eax, v); }
  { let v: u16 = cpu.r16(0x2u32.wrapping_add(cpu.esi)); Cpu::set_low16(&mut cpu.ebx, v); }
  { let v: u32 = (cpu.eax as u16) as u32; cpu.eax = v; }
  { let v = cpu.r16(0x118cc40u32); cpu.imul16(v); }
  { let v: u32 = cpu.edx.wrapping_add(cpu.edx); cpu.edx = v; }
  { let v: u32 = (cpu.edx as u16) as i16 as i32 as u32; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)).wrapping_add(cpu.edx); cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x4u32); cpu.edi = v; }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  { let v: u32 = cpu.add32(cpu.ecx, cpu.r32(0x118cc28u32)); cpu.ecx = v; }
  { let v: u32 = cpu.adc32(cpu.ebp, cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.r32(0x118cc2cu32.wrapping_add(cpu.ebp.wrapping_mul(4)))); cpu.esi = v; }
  { cpu.sub32(cpu.edi, cpu.r32(0x118cc14u32)); }
  if (cpu.cf || cpu.zf) { cpu.poll(); pc = 0x1137b32; continue; }
  pc = 0x1137b6e; continue;
 }
 0x1137b6e => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01137b6f(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1137b6f); }
 let mut pc: u32 = 0x1137b6f;
 loop { match pc {
 0x1137b6f => {
  { cpu.sub32(cpu.esi, cpu.r32(0x118cc24u32)); }
  if !cpu.cf { pc = 0x1137bb6; continue; }
  pc = 0x1137b77; continue;
 }
 0x1137b77 => {
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.esi)); Cpu::set_low16(&mut cpu.eax, v); }
  { let v: u16 = cpu.r16(0x2u32.wrapping_add(cpu.esi)); Cpu::set_low16(&mut cpu.ebx, v); }
  { let v: u32 = cpu.eax ^ 0x8000u32; cpu.eax = v; }
  { let v: u32 = cpu.ebx ^ 0x8000u32; cpu.ebx = v; }
  { let v: u32 = (cpu.eax as u16) as u32; cpu.eax = v; }
  { let v = cpu.r16(0x118cc40u32); cpu.imul16(v); }
  { let v: u32 = cpu.edx.wrapping_add(cpu.edx); cpu.edx = v; }
  { let v: u32 = (cpu.edx as u16) as i16 as i32 as u32; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)).wrapping_add(cpu.edx); cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x4u32); cpu.edi = v; }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  { let v: u32 = cpu.add32(cpu.ecx, cpu.r32(0x118cc28u32)); cpu.ecx = v; }
  { let v: u32 = cpu.adc32(cpu.ebp, cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.r32(0x118cc2cu32.wrapping_add(cpu.ebp.wrapping_mul(4)))); cpu.esi = v; }
  { cpu.sub32(cpu.edi, cpu.r32(0x118cc14u32)); }
  if (cpu.cf || cpu.zf) { cpu.poll(); pc = 0x1137b6f; continue; }
  pc = 0x1137bb6; continue;
 }
 0x1137bb6 => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01137bb7(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1137bb7); }
 let mut pc: u32 = 0x1137bb7;
 loop { match pc {
 0x1137bb7 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x118cc24u32)); }
  if !cpu.cf { pc = 0x1137c03; continue; }
  pc = 0x1137bbf; continue;
 }
 0x1137bbf => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); Cpu::set_high8(&mut cpu.eax, v); }
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.esi)); Cpu::set_high8(&mut cpu.ebx, v); }
  { let v: u32 = (cpu.eax as u16) as u32; cpu.eax = v; }
  { let v = cpu.r16(0x118cc40u32); cpu.imul16(v); }
  { let v: u32 = cpu.edx.wrapping_add(cpu.edx); cpu.edx = v; }
  { let v: u32 = (cpu.edx as u16) as i16 as i32 as u32; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)).wrapping_add(cpu.edx); cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = (cpu.ebx as u16) as u32; cpu.eax = v; }
  { let v = cpu.r16(0x118cc44u32); cpu.imul16(v); }
  { let v: u32 = cpu.edx.wrapping_add(cpu.edx); cpu.edx = v; }
  { let v: u32 = (cpu.edx as u16) as i16 as i32 as u32; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)).wrapping_add(cpu.edx); cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x8u32); cpu.edi = v; }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  { let v: u32 = cpu.add32(cpu.ecx, cpu.r32(0x118cc28u32)); cpu.ecx = v; }
  { let v: u32 = cpu.adc32(cpu.ebp, cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.r32(0x118cc2cu32.wrapping_add(cpu.ebp.wrapping_mul(4)))); cpu.esi = v; }
  { cpu.sub32(cpu.edi, cpu.r32(0x118cc14u32)); }
  if (cpu.cf || cpu.zf) { cpu.poll(); pc = 0x1137bb7; continue; }
  pc = 0x1137c03; continue;
 }
 0x1137c03 => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01137c04(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1137c04); }
 let mut pc: u32 = 0x1137c04;
 loop { match pc {
 0x1137c04 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x118cc24u32)); }
  if !cpu.cf { pc = 0x1137c5b; continue; }
  pc = 0x1137c0c; continue;
 }
 0x1137c0c => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); Cpu::set_high8(&mut cpu.eax, v); }
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.esi)); Cpu::set_high8(&mut cpu.ebx, v); }
  { let v: u32 = cpu.eax ^ 0x8000u32; cpu.eax = v; }
  { let v: u32 = cpu.ebx ^ 0x8000u32; cpu.ebx = v; }
  { let v: u32 = (cpu.eax as u16) as u32; cpu.eax = v; }
  { let v = cpu.r16(0x118cc40u32); cpu.imul16(v); }
  { let v: u32 = cpu.edx.wrapping_add(cpu.edx); cpu.edx = v; }
  { let v: u32 = (cpu.edx as u16) as i16 as i32 as u32; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)).wrapping_add(cpu.edx); cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = (cpu.ebx as u16) as u32; cpu.eax = v; }
  { let v = cpu.r16(0x118cc44u32); cpu.imul16(v); }
  { let v: u32 = cpu.edx.wrapping_add(cpu.edx); cpu.edx = v; }
  { let v: u32 = (cpu.edx as u16) as i16 as i32 as u32; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)).wrapping_add(cpu.edx); cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x8u32); cpu.edi = v; }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  { let v: u32 = cpu.add32(cpu.ecx, cpu.r32(0x118cc28u32)); cpu.ecx = v; }
  { let v: u32 = cpu.adc32(cpu.ebp, cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.r32(0x118cc2cu32.wrapping_add(cpu.ebp.wrapping_mul(4)))); cpu.esi = v; }
  { cpu.sub32(cpu.edi, cpu.r32(0x118cc14u32)); }
  if (cpu.cf || cpu.zf) { cpu.poll(); pc = 0x1137c04; continue; }
  pc = 0x1137c5b; continue;
 }
 0x1137c5b => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01137c5c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1137c5c); }
 let mut pc: u32 = 0x1137c5c;
 loop { match pc {
 0x1137c5c => {
  { cpu.sub32(cpu.esi, cpu.r32(0x118cc24u32)); }
  if !cpu.cf { pc = 0x1137caa; continue; }
  pc = 0x1137c64; continue;
 }
 0x1137c64 => {
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.esi)); Cpu::set_low16(&mut cpu.eax, v); }
  { let v: u16 = cpu.r16(0x2u32.wrapping_add(cpu.esi)); Cpu::set_low16(&mut cpu.ebx, v); }
  { let v: u32 = (cpu.eax as u16) as u32; cpu.eax = v; }
  { let v = cpu.r16(0x118cc40u32); cpu.imul16(v); }
  { let v: u32 = cpu.edx.wrapping_add(cpu.edx); cpu.edx = v; }
  { let v: u32 = (cpu.edx as u16) as i16 as i32 as u32; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)).wrapping_add(cpu.edx); cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = (cpu.ebx as u16) as u32; cpu.eax = v; }
  { let v = cpu.r16(0x118cc44u32); cpu.imul16(v); }
  { let v: u32 = cpu.edx.wrapping_add(cpu.edx); cpu.edx = v; }
  { let v: u32 = (cpu.edx as u16) as i16 as i32 as u32; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)).wrapping_add(cpu.edx); cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x8u32); cpu.edi = v; }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  { let v: u32 = cpu.add32(cpu.ecx, cpu.r32(0x118cc28u32)); cpu.ecx = v; }
  { let v: u32 = cpu.adc32(cpu.ebp, cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.r32(0x118cc2cu32.wrapping_add(cpu.ebp.wrapping_mul(4)))); cpu.esi = v; }
  { cpu.sub32(cpu.edi, cpu.r32(0x118cc14u32)); }
  if (cpu.cf || cpu.zf) { cpu.poll(); pc = 0x1137c5c; continue; }
  pc = 0x1137caa; continue;
 }
 0x1137caa => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01137cab(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1137cab); }
 let mut pc: u32 = 0x1137cab;
 loop { match pc {
 0x1137cab => {
  { cpu.sub32(cpu.esi, cpu.r32(0x118cc24u32)); }
  if !cpu.cf { pc = 0x1137d04; continue; }
  pc = 0x1137cb3; continue;
 }
 0x1137cb3 => {
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.esi)); Cpu::set_low16(&mut cpu.eax, v); }
  { let v: u16 = cpu.r16(0x2u32.wrapping_add(cpu.esi)); Cpu::set_low16(&mut cpu.ebx, v); }
  { let v: u32 = cpu.eax ^ 0x8000u32; cpu.eax = v; }
  { let v: u32 = cpu.ebx ^ 0x8000u32; cpu.ebx = v; }
  { let v: u32 = (cpu.eax as u16) as u32; cpu.eax = v; }
  { let v = cpu.r16(0x118cc40u32); cpu.imul16(v); }
  { let v: u32 = cpu.edx.wrapping_add(cpu.edx); cpu.edx = v; }
  { let v: u32 = (cpu.edx as u16) as i16 as i32 as u32; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)).wrapping_add(cpu.edx); cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = (cpu.ebx as u16) as u32; cpu.eax = v; }
  { let v = cpu.r16(0x118cc44u32); cpu.imul16(v); }
  { let v: u32 = cpu.edx.wrapping_add(cpu.edx); cpu.edx = v; }
  { let v: u32 = (cpu.edx as u16) as i16 as i32 as u32; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)).wrapping_add(cpu.edx); cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x8u32); cpu.edi = v; }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  { let v: u32 = cpu.add32(cpu.ecx, cpu.r32(0x118cc28u32)); cpu.ecx = v; }
  { let v: u32 = cpu.adc32(cpu.ebp, cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.r32(0x118cc2cu32.wrapping_add(cpu.ebp.wrapping_mul(4)))); cpu.esi = v; }
  { cpu.sub32(cpu.edi, cpu.r32(0x118cc14u32)); }
  if (cpu.cf || cpu.zf) { cpu.poll(); pc = 0x1137cab; continue; }
  pc = 0x1137d04; continue;
 }
 0x1137d04 => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01137d05(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1137d05); }
 let mut pc: u32 = 0x1137d05;
 loop { match pc {
 0x1137d05 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x118cc24u32)); }
  if !cpu.cf { pc = 0x1137d22; continue; }
  pc = 0x1137d0d; continue;
 }
 0x1137d0d => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); Cpu::set_high8(&mut cpu.eax, v); }
  { let v: u32 = (cpu.eax as u16) as i16 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x4u32); cpu.edi = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x1u32); cpu.esi = v; }
  { cpu.sub32(cpu.edi, cpu.r32(0x118cc14u32)); }
  if (cpu.cf || cpu.zf) { cpu.poll(); pc = 0x1137d05; continue; }
  pc = 0x1137d22; continue;
 }
 0x1137d22 => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01137d23(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1137d23); }
 let mut pc: u32 = 0x1137d23;
 loop { match pc {
 0x1137d23 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x118cc24u32)); }
  if !cpu.cf { pc = 0x1137d45; continue; }
  pc = 0x1137d2b; continue;
 }
 0x1137d2b => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); Cpu::set_high8(&mut cpu.eax, v); }
  { let v: u32 = cpu.eax ^ 0x8000u32; cpu.eax = v; }
  { let v: u32 = (cpu.eax as u16) as i16 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x4u32); cpu.edi = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x1u32); cpu.esi = v; }
  { cpu.sub32(cpu.edi, cpu.r32(0x118cc14u32)); }
  if (cpu.cf || cpu.zf) { cpu.poll(); pc = 0x1137d23; continue; }
  pc = 0x1137d45; continue;
 }
 0x1137d45 => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01137d46(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1137d46); }
 let mut pc: u32 = 0x1137d46;
 loop { match pc {
 0x1137d46 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x118cc24u32)); }
  if !cpu.cf { pc = 0x1137d64; continue; }
  pc = 0x1137d4e; continue;
 }
 0x1137d4e => {
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.esi)); Cpu::set_low16(&mut cpu.eax, v); }
  { let v: u32 = (cpu.eax as u16) as i16 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x4u32); cpu.edi = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x2u32); cpu.esi = v; }
  { cpu.sub32(cpu.edi, cpu.r32(0x118cc14u32)); }
  if (cpu.cf || cpu.zf) { cpu.poll(); pc = 0x1137d46; continue; }
  pc = 0x1137d64; continue;
 }
 0x1137d64 => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01137d65(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1137d65); }
 let mut pc: u32 = 0x1137d65;
 loop { match pc {
 0x1137d65 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x118cc24u32)); }
  if !cpu.cf { pc = 0x1137d88; continue; }
  pc = 0x1137d6d; continue;
 }
 0x1137d6d => {
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.esi)); Cpu::set_low16(&mut cpu.eax, v); }
  { let v: u32 = cpu.eax ^ 0x8000u32; cpu.eax = v; }
  { let v: u32 = (cpu.eax as u16) as i16 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x4u32); cpu.edi = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x2u32); cpu.esi = v; }
  { cpu.sub32(cpu.edi, cpu.r32(0x118cc14u32)); }
  if (cpu.cf || cpu.zf) { cpu.poll(); pc = 0x1137d65; continue; }
  pc = 0x1137d88; continue;
 }
 0x1137d88 => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01137d89(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1137d89); }
 let mut pc: u32 = 0x1137d89;
 loop { match pc {
 0x1137d89 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x118cc24u32)); }
  if !cpu.cf { pc = 0x1137da9; continue; }
  pc = 0x1137d91; continue;
 }
 0x1137d91 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); Cpu::set_high8(&mut cpu.eax, v); }
  { let v: u32 = (cpu.eax as u16) as i16 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)).wrapping_add(cpu.eax); cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x8u32); cpu.edi = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x1u32); cpu.esi = v; }
  { cpu.sub32(cpu.edi, cpu.r32(0x118cc14u32)); }
  if (cpu.cf || cpu.zf) { cpu.poll(); pc = 0x1137d89; continue; }
  pc = 0x1137da9; continue;
 }
 0x1137da9 => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01137daa(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1137daa); }
 let mut pc: u32 = 0x1137daa;
 loop { match pc {
 0x1137daa => {
  { cpu.sub32(cpu.esi, cpu.r32(0x118cc24u32)); }
  if !cpu.cf { pc = 0x1137dcf; continue; }
  pc = 0x1137db2; continue;
 }
 0x1137db2 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); Cpu::set_high8(&mut cpu.eax, v); }
  { let v: u32 = cpu.eax ^ 0x8000u32; cpu.eax = v; }
  { let v: u32 = (cpu.eax as u16) as i16 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)).wrapping_add(cpu.eax); cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x8u32); cpu.edi = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x1u32); cpu.esi = v; }
  { cpu.sub32(cpu.edi, cpu.r32(0x118cc14u32)); }
  if (cpu.cf || cpu.zf) { cpu.poll(); pc = 0x1137daa; continue; }
  pc = 0x1137dcf; continue;
 }
 0x1137dcf => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01137dd0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1137dd0); }
 let mut pc: u32 = 0x1137dd0;
 loop { match pc {
 0x1137dd0 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x118cc24u32)); }
  if !cpu.cf { pc = 0x1137df1; continue; }
  pc = 0x1137dd8; continue;
 }
 0x1137dd8 => {
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.esi)); Cpu::set_low16(&mut cpu.eax, v); }
  { let v: u32 = (cpu.eax as u16) as i16 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)).wrapping_add(cpu.eax); cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x8u32); cpu.edi = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x2u32); cpu.esi = v; }
  { cpu.sub32(cpu.edi, cpu.r32(0x118cc14u32)); }
  if (cpu.cf || cpu.zf) { cpu.poll(); pc = 0x1137dd0; continue; }
  pc = 0x1137df1; continue;
 }
 0x1137df1 => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01137df2(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1137df2); }
 let mut pc: u32 = 0x1137df2;
 loop { match pc {
 0x1137df2 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x118cc24u32)); }
  if !cpu.cf { pc = 0x1137e18; continue; }
  pc = 0x1137dfa; continue;
 }
 0x1137dfa => {
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.esi)); Cpu::set_low16(&mut cpu.eax, v); }
  { let v: u32 = cpu.eax ^ 0x8000u32; cpu.eax = v; }
  { let v: u32 = (cpu.eax as u16) as i16 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)).wrapping_add(cpu.eax); cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x8u32); cpu.edi = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x2u32); cpu.esi = v; }
  { cpu.sub32(cpu.edi, cpu.r32(0x118cc14u32)); }
  if (cpu.cf || cpu.zf) { cpu.poll(); pc = 0x1137df2; continue; }
  pc = 0x1137e18; continue;
 }
 0x1137e18 => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01137e19(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1137e19); }
 let mut pc: u32 = 0x1137e19;
 loop { match pc {
 0x1137e19 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x118cc24u32)); }
  if !cpu.cf { pc = 0x1137e39; continue; }
  pc = 0x1137e21; continue;
 }
 0x1137e21 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); Cpu::set_high8(&mut cpu.ebx, v); }
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.esi)); Cpu::set_high8(&mut cpu.eax, v); }
  { let v: u32 = (cpu.eax as u16) as i16 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x4u32); cpu.edi = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x2u32); cpu.esi = v; }
  { cpu.sub32(cpu.edi, cpu.r32(0x118cc14u32)); }
  if (cpu.cf || cpu.zf) { cpu.poll(); pc = 0x1137e19; continue; }
  pc = 0x1137e39; continue;
 }
 0x1137e39 => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01137e3a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1137e3a); }
 let mut pc: u32 = 0x1137e3a;
 loop { match pc {
 0x1137e3a => {
  { cpu.sub32(cpu.esi, cpu.r32(0x118cc24u32)); }
  if !cpu.cf { pc = 0x1137e65; continue; }
  pc = 0x1137e42; continue;
 }
 0x1137e42 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); Cpu::set_high8(&mut cpu.ebx, v); }
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.esi)); Cpu::set_high8(&mut cpu.eax, v); }
  { let v: u32 = cpu.eax ^ 0x8000u32; cpu.eax = v; }
  { let v: u32 = cpu.ebx ^ 0x8000u32; cpu.ebx = v; }
  { let v: u32 = (cpu.eax as u16) as i16 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x4u32); cpu.edi = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x2u32); cpu.esi = v; }
  { cpu.sub32(cpu.edi, cpu.r32(0x118cc14u32)); }
  if (cpu.cf || cpu.zf) { cpu.poll(); pc = 0x1137e3a; continue; }
  pc = 0x1137e65; continue;
 }
 0x1137e65 => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01137e66(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1137e66); }
 let mut pc: u32 = 0x1137e66;
 loop { match pc {
 0x1137e66 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x118cc24u32)); }
  if !cpu.cf { pc = 0x1137e88; continue; }
  pc = 0x1137e6e; continue;
 }
 0x1137e6e => {
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.esi)); Cpu::set_low16(&mut cpu.ebx, v); }
  { let v: u16 = cpu.r16(0x2u32.wrapping_add(cpu.esi)); Cpu::set_low16(&mut cpu.eax, v); }
  { let v: u32 = (cpu.eax as u16) as i16 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x4u32); cpu.edi = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x4u32); cpu.esi = v; }
  { cpu.sub32(cpu.edi, cpu.r32(0x118cc14u32)); }
  if (cpu.cf || cpu.zf) { cpu.poll(); pc = 0x1137e66; continue; }
  pc = 0x1137e88; continue;
 }
 0x1137e88 => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01137e89(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1137e89); }
 let mut pc: u32 = 0x1137e89;
 loop { match pc {
 0x1137e89 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x118cc24u32)); }
  if !cpu.cf { pc = 0x1137eb6; continue; }
  pc = 0x1137e91; continue;
 }
 0x1137e91 => {
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.esi)); Cpu::set_low16(&mut cpu.ebx, v); }
  { let v: u16 = cpu.r16(0x2u32.wrapping_add(cpu.esi)); Cpu::set_low16(&mut cpu.eax, v); }
  { let v: u32 = cpu.eax ^ 0x8000u32; cpu.eax = v; }
  { let v: u32 = cpu.ebx ^ 0x8000u32; cpu.ebx = v; }
  { let v: u32 = (cpu.eax as u16) as i16 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x4u32); cpu.edi = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x4u32); cpu.esi = v; }
  { cpu.sub32(cpu.edi, cpu.r32(0x118cc14u32)); }
  if (cpu.cf || cpu.zf) { cpu.poll(); pc = 0x1137e89; continue; }
  pc = 0x1137eb6; continue;
 }
 0x1137eb6 => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01137eb7(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1137eb7); }
 let mut pc: u32 = 0x1137eb7;
 loop { match pc {
 0x1137eb7 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x118cc24u32)); }
  if !cpu.cf { pc = 0x1137edd; continue; }
  pc = 0x1137ebf; continue;
 }
 0x1137ebf => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); Cpu::set_high8(&mut cpu.ebx, v); }
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.esi)); Cpu::set_high8(&mut cpu.eax, v); }
  { let v: u32 = (cpu.eax as u16) as i16 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = (cpu.ebx as u16) as i16 as i32 as u32; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)).wrapping_add(cpu.ebx); cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x8u32); cpu.edi = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x2u32); cpu.esi = v; }
  { cpu.sub32(cpu.edi, cpu.r32(0x118cc14u32)); }
  if (cpu.cf || cpu.zf) { cpu.poll(); pc = 0x1137eb7; continue; }
  pc = 0x1137edd; continue;
 }
 0x1137edd => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01137ede(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1137ede); }
 let mut pc: u32 = 0x1137ede;
 loop { match pc {
 0x1137ede => {
  { cpu.sub32(cpu.esi, cpu.r32(0x118cc24u32)); }
  if !cpu.cf { pc = 0x1137f0f; continue; }
  pc = 0x1137ee6; continue;
 }
 0x1137ee6 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); Cpu::set_high8(&mut cpu.ebx, v); }
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.esi)); Cpu::set_high8(&mut cpu.eax, v); }
  { let v: u32 = cpu.eax ^ 0x8000u32; cpu.eax = v; }
  { let v: u32 = cpu.ebx ^ 0x8000u32; cpu.ebx = v; }
  { let v: u32 = (cpu.eax as u16) as i16 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = (cpu.ebx as u16) as i16 as i32 as u32; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)).wrapping_add(cpu.ebx); cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x8u32); cpu.edi = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x2u32); cpu.esi = v; }
  { cpu.sub32(cpu.edi, cpu.r32(0x118cc14u32)); }
  if (cpu.cf || cpu.zf) { cpu.poll(); pc = 0x1137ede; continue; }
  pc = 0x1137f0f; continue;
 }
 0x1137f0f => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01137f10(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1137f10); }
 let mut pc: u32 = 0x1137f10;
 loop { match pc {
 0x1137f10 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x118cc24u32)); }
  if !cpu.cf { pc = 0x1137f38; continue; }
  pc = 0x1137f18; continue;
 }
 0x1137f18 => {
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.esi)); Cpu::set_low16(&mut cpu.ebx, v); }
  { let v: u16 = cpu.r16(0x2u32.wrapping_add(cpu.esi)); Cpu::set_low16(&mut cpu.eax, v); }
  { let v: u32 = (cpu.eax as u16) as i16 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = (cpu.ebx as u16) as i16 as i32 as u32; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)).wrapping_add(cpu.ebx); cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x8u32); cpu.edi = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x4u32); cpu.esi = v; }
  { cpu.sub32(cpu.edi, cpu.r32(0x118cc14u32)); }
  if (cpu.cf || cpu.zf) { cpu.poll(); pc = 0x1137f10; continue; }
  pc = 0x1137f38; continue;
 }
 0x1137f38 => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01137f39(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1137f39); }
 let mut pc: u32 = 0x1137f39;
 loop { match pc {
 0x1137f39 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x118cc24u32)); }
  if !cpu.cf { pc = 0x1137f6c; continue; }
  pc = 0x1137f41; continue;
 }
 0x1137f41 => {
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.esi)); Cpu::set_low16(&mut cpu.ebx, v); }
  { let v: u16 = cpu.r16(0x2u32.wrapping_add(cpu.esi)); Cpu::set_low16(&mut cpu.eax, v); }
  { let v: u32 = cpu.eax ^ 0x8000u32; cpu.eax = v; }
  { let v: u32 = cpu.ebx ^ 0x8000u32; cpu.ebx = v; }
  { let v: u32 = (cpu.eax as u16) as i16 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = (cpu.ebx as u16) as i16 as i32 as u32; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)).wrapping_add(cpu.ebx); cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x8u32); cpu.edi = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x4u32); cpu.esi = v; }
  { cpu.sub32(cpu.edi, cpu.r32(0x118cc14u32)); }
  if (cpu.cf || cpu.zf) { cpu.poll(); pc = 0x1137f39; continue; }
  pc = 0x1137f6c; continue;
 }
 0x1137f6c => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01137f6d(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1137f6d); }
 let mut pc: u32 = 0x1137f6d;
 loop { match pc {
 0x1137f6d => {
  { cpu.sub32(cpu.esi, cpu.r32(0x118cc24u32)); }
  if !cpu.cf { pc = 0x1137f93; continue; }
  pc = 0x1137f75; continue;
 }
 0x1137f75 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); Cpu::set_high8(&mut cpu.eax, v); }
  { let v: u32 = (cpu.eax as u16) as i16 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x4u32); cpu.edi = v; }
  { let v: u32 = cpu.add32(cpu.ecx, cpu.r32(0x118cc28u32)); cpu.ecx = v; }
  { let v: u32 = cpu.adc32(cpu.esi, cpu.r32(0x118cc2cu32)); cpu.esi = v; }
  { cpu.sub32(cpu.edi, cpu.r32(0x118cc14u32)); }
  if (cpu.cf || cpu.zf) { cpu.poll(); pc = 0x1137f6d; continue; }
  pc = 0x1137f93; continue;
 }
 0x1137f93 => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01137f94(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1137f94); }
 let mut pc: u32 = 0x1137f94;
 loop { match pc {
 0x1137f94 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x118cc24u32)); }
  if !cpu.cf { pc = 0x1137fbf; continue; }
  pc = 0x1137f9c; continue;
 }
 0x1137f9c => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); Cpu::set_high8(&mut cpu.eax, v); }
  { let v: u32 = cpu.eax ^ 0x8000u32; cpu.eax = v; }
  { let v: u32 = (cpu.eax as u16) as i16 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x4u32); cpu.edi = v; }
  { let v: u32 = cpu.add32(cpu.ecx, cpu.r32(0x118cc28u32)); cpu.ecx = v; }
  { let v: u32 = cpu.adc32(cpu.esi, cpu.r32(0x118cc2cu32)); cpu.esi = v; }
  { cpu.sub32(cpu.edi, cpu.r32(0x118cc14u32)); }
  if (cpu.cf || cpu.zf) { cpu.poll(); pc = 0x1137f94; continue; }
  pc = 0x1137fbf; continue;
 }
 0x1137fbf => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01137fc0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1137fc0); }
 let mut pc: u32 = 0x1137fc0;
 loop { match pc {
 0x1137fc0 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x118cc24u32)); }
  if !cpu.cf { pc = 0x1137fec; continue; }
  pc = 0x1137fc8; continue;
 }
 0x1137fc8 => {
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.esi)); Cpu::set_low16(&mut cpu.eax, v); }
  { let v: u32 = (cpu.eax as u16) as i16 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x4u32); cpu.edi = v; }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  { let v: u32 = cpu.add32(cpu.ecx, cpu.r32(0x118cc28u32)); cpu.ecx = v; }
  { let v: u32 = cpu.adc32(cpu.ebp, cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.r32(0x118cc2cu32.wrapping_add(cpu.ebp.wrapping_mul(4)))); cpu.esi = v; }
  { cpu.sub32(cpu.edi, cpu.r32(0x118cc14u32)); }
  if (cpu.cf || cpu.zf) { cpu.poll(); pc = 0x1137fc0; continue; }
  pc = 0x1137fec; continue;
 }
 0x1137fec => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01137fed(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1137fed); }
 let mut pc: u32 = 0x1137fed;
 loop { match pc {
 0x1137fed => {
  { cpu.sub32(cpu.esi, cpu.r32(0x118cc24u32)); }
  if !cpu.cf { pc = 0x113801e; continue; }
  pc = 0x1137ff5; continue;
 }
 0x1137ff5 => {
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.esi)); Cpu::set_low16(&mut cpu.eax, v); }
  { let v: u32 = cpu.eax ^ 0x8000u32; cpu.eax = v; }
  { let v: u32 = (cpu.eax as u16) as i16 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x4u32); cpu.edi = v; }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  { let v: u32 = cpu.add32(cpu.ecx, cpu.r32(0x118cc28u32)); cpu.ecx = v; }
  { let v: u32 = cpu.adc32(cpu.ebp, cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.r32(0x118cc2cu32.wrapping_add(cpu.ebp.wrapping_mul(4)))); cpu.esi = v; }
  { cpu.sub32(cpu.edi, cpu.r32(0x118cc14u32)); }
  if (cpu.cf || cpu.zf) { cpu.poll(); pc = 0x1137fed; continue; }
  pc = 0x113801e; continue;
 }
 0x113801e => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0113801f(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x113801f); }
 let mut pc: u32 = 0x113801f;
 loop { match pc {
 0x113801f => {
  { cpu.sub32(cpu.esi, cpu.r32(0x118cc24u32)); }
  if !cpu.cf { pc = 0x1138048; continue; }
  pc = 0x1138027; continue;
 }
 0x1138027 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); Cpu::set_high8(&mut cpu.eax, v); }
  { let v: u32 = (cpu.eax as u16) as i16 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)).wrapping_add(cpu.eax); cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x8u32); cpu.edi = v; }
  { let v: u32 = cpu.add32(cpu.ecx, cpu.r32(0x118cc28u32)); cpu.ecx = v; }
  { let v: u32 = cpu.adc32(cpu.esi, cpu.r32(0x118cc2cu32)); cpu.esi = v; }
  { cpu.sub32(cpu.edi, cpu.r32(0x118cc14u32)); }
  if (cpu.cf || cpu.zf) { cpu.poll(); pc = 0x113801f; continue; }
  pc = 0x1138048; continue;
 }
 0x1138048 => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01138049(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1138049); }
 let mut pc: u32 = 0x1138049;
 loop { match pc {
 0x1138049 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x118cc24u32)); }
  if !cpu.cf { pc = 0x1138077; continue; }
  pc = 0x1138051; continue;
 }
 0x1138051 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); Cpu::set_high8(&mut cpu.eax, v); }
  { let v: u32 = cpu.eax ^ 0x8000u32; cpu.eax = v; }
  { let v: u32 = (cpu.eax as u16) as i16 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)).wrapping_add(cpu.eax); cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x8u32); cpu.edi = v; }
  { let v: u32 = cpu.add32(cpu.ecx, cpu.r32(0x118cc28u32)); cpu.ecx = v; }
  { let v: u32 = cpu.adc32(cpu.esi, cpu.r32(0x118cc2cu32)); cpu.esi = v; }
  { cpu.sub32(cpu.edi, cpu.r32(0x118cc14u32)); }
  if (cpu.cf || cpu.zf) { cpu.poll(); pc = 0x1138049; continue; }
  pc = 0x1138077; continue;
 }
 0x1138077 => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01138078(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1138078); }
 let mut pc: u32 = 0x1138078;
 loop { match pc {
 0x1138078 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x118cc24u32)); }
  if !cpu.cf { pc = 0x11380a7; continue; }
  pc = 0x1138080; continue;
 }
 0x1138080 => {
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.esi)); Cpu::set_low16(&mut cpu.eax, v); }
  { let v: u32 = (cpu.eax as u16) as i16 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)).wrapping_add(cpu.eax); cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x8u32); cpu.edi = v; }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  { let v: u32 = cpu.add32(cpu.ecx, cpu.r32(0x118cc28u32)); cpu.ecx = v; }
  { let v: u32 = cpu.adc32(cpu.ebp, cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.r32(0x118cc2cu32.wrapping_add(cpu.ebp.wrapping_mul(4)))); cpu.esi = v; }
  { cpu.sub32(cpu.edi, cpu.r32(0x118cc14u32)); }
  if (cpu.cf || cpu.zf) { cpu.poll(); pc = 0x1138078; continue; }
  pc = 0x11380a7; continue;
 }
 0x11380a7 => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_011380a8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11380a8); }
 let mut pc: u32 = 0x11380a8;
 loop { match pc {
 0x11380a8 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x118cc24u32)); }
  if !cpu.cf { pc = 0x11380dc; continue; }
  pc = 0x11380b0; continue;
 }
 0x11380b0 => {
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.esi)); Cpu::set_low16(&mut cpu.eax, v); }
  { let v: u32 = cpu.eax ^ 0x8000u32; cpu.eax = v; }
  { let v: u32 = (cpu.eax as u16) as i16 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)).wrapping_add(cpu.eax); cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x8u32); cpu.edi = v; }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  { let v: u32 = cpu.add32(cpu.ecx, cpu.r32(0x118cc28u32)); cpu.ecx = v; }
  { let v: u32 = cpu.adc32(cpu.ebp, cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.r32(0x118cc2cu32.wrapping_add(cpu.ebp.wrapping_mul(4)))); cpu.esi = v; }
  { cpu.sub32(cpu.edi, cpu.r32(0x118cc14u32)); }
  if (cpu.cf || cpu.zf) { cpu.poll(); pc = 0x11380a8; continue; }
  pc = 0x11380dc; continue;
 }
 0x11380dc => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_011380dd(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11380dd); }
 let mut pc: u32 = 0x11380dd;
 loop { match pc {
 0x11380dd => {
  { cpu.sub32(cpu.esi, cpu.r32(0x118cc24u32)); }
  if !cpu.cf { pc = 0x113810b; continue; }
  pc = 0x11380e5; continue;
 }
 0x11380e5 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); Cpu::set_high8(&mut cpu.ebx, v); }
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.esi)); Cpu::set_high8(&mut cpu.eax, v); }
  { let v: u32 = (cpu.eax as u16) as i16 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x4u32); cpu.edi = v; }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  { let v: u32 = cpu.add32(cpu.ecx, cpu.r32(0x118cc28u32)); cpu.ecx = v; }
  { let v: u32 = cpu.adc32(cpu.ebp, cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.r32(0x118cc2cu32.wrapping_add(cpu.ebp.wrapping_mul(4)))); cpu.esi = v; }
  { cpu.sub32(cpu.edi, cpu.r32(0x118cc14u32)); }
  if (cpu.cf || cpu.zf) { cpu.poll(); pc = 0x11380dd; continue; }
  pc = 0x113810b; continue;
 }
 0x113810b => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0113810c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x113810c); }
 let mut pc: u32 = 0x113810c;
 loop { match pc {
 0x113810c => {
  { cpu.sub32(cpu.esi, cpu.r32(0x118cc24u32)); }
  if !cpu.cf { pc = 0x1138145; continue; }
  pc = 0x1138114; continue;
 }
 0x1138114 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); Cpu::set_high8(&mut cpu.ebx, v); }
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.esi)); Cpu::set_high8(&mut cpu.eax, v); }
  { let v: u32 = cpu.eax ^ 0x8000u32; cpu.eax = v; }
  { let v: u32 = cpu.ebx ^ 0x8000u32; cpu.ebx = v; }
  { let v: u32 = (cpu.eax as u16) as i16 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x4u32); cpu.edi = v; }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  { let v: u32 = cpu.add32(cpu.ecx, cpu.r32(0x118cc28u32)); cpu.ecx = v; }
  { let v: u32 = cpu.adc32(cpu.ebp, cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.r32(0x118cc2cu32.wrapping_add(cpu.ebp.wrapping_mul(4)))); cpu.esi = v; }
  { cpu.sub32(cpu.edi, cpu.r32(0x118cc14u32)); }
  if (cpu.cf || cpu.zf) { cpu.poll(); pc = 0x113810c; continue; }
  pc = 0x1138145; continue;
 }
 0x1138145 => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01138146(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1138146); }
 let mut pc: u32 = 0x1138146;
 loop { match pc {
 0x1138146 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x118cc24u32)); }
  if !cpu.cf { pc = 0x1138176; continue; }
  pc = 0x113814e; continue;
 }
 0x113814e => {
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.esi)); Cpu::set_low16(&mut cpu.ebx, v); }
  { let v: u16 = cpu.r16(0x2u32.wrapping_add(cpu.esi)); Cpu::set_low16(&mut cpu.eax, v); }
  { let v: u32 = (cpu.eax as u16) as i16 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x4u32); cpu.edi = v; }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  { let v: u32 = cpu.add32(cpu.ecx, cpu.r32(0x118cc28u32)); cpu.ecx = v; }
  { let v: u32 = cpu.adc32(cpu.ebp, cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.r32(0x118cc2cu32.wrapping_add(cpu.ebp.wrapping_mul(4)))); cpu.esi = v; }
  { cpu.sub32(cpu.edi, cpu.r32(0x118cc14u32)); }
  if (cpu.cf || cpu.zf) { cpu.poll(); pc = 0x1138146; continue; }
  pc = 0x1138176; continue;
 }
 0x1138176 => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01138177(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1138177); }
 let mut pc: u32 = 0x1138177;
 loop { match pc {
 0x1138177 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x118cc24u32)); }
  if !cpu.cf { pc = 0x11381b2; continue; }
  pc = 0x113817f; continue;
 }
 0x113817f => {
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.esi)); Cpu::set_low16(&mut cpu.ebx, v); }
  { let v: u16 = cpu.r16(0x2u32.wrapping_add(cpu.esi)); Cpu::set_low16(&mut cpu.eax, v); }
  { let v: u32 = cpu.eax ^ 0x8000u32; cpu.eax = v; }
  { let v: u32 = cpu.ebx ^ 0x8000u32; cpu.ebx = v; }
  { let v: u32 = (cpu.eax as u16) as i16 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x4u32); cpu.edi = v; }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  { let v: u32 = cpu.add32(cpu.ecx, cpu.r32(0x118cc28u32)); cpu.ecx = v; }
  { let v: u32 = cpu.adc32(cpu.ebp, cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.r32(0x118cc2cu32.wrapping_add(cpu.ebp.wrapping_mul(4)))); cpu.esi = v; }
  { cpu.sub32(cpu.edi, cpu.r32(0x118cc14u32)); }
  if (cpu.cf || cpu.zf) { cpu.poll(); pc = 0x1138177; continue; }
  pc = 0x11381b2; continue;
 }
 0x11381b2 => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_011381b3(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11381b3); }
 let mut pc: u32 = 0x11381b3;
 loop { match pc {
 0x11381b3 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x118cc24u32)); }
  if !cpu.cf { pc = 0x11381e7; continue; }
  pc = 0x11381bb; continue;
 }
 0x11381bb => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); Cpu::set_high8(&mut cpu.ebx, v); }
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.esi)); Cpu::set_high8(&mut cpu.eax, v); }
  { let v: u32 = (cpu.eax as u16) as i16 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = (cpu.ebx as u16) as i16 as i32 as u32; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)).wrapping_add(cpu.ebx); cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x8u32); cpu.edi = v; }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  { let v: u32 = cpu.add32(cpu.ecx, cpu.r32(0x118cc28u32)); cpu.ecx = v; }
  { let v: u32 = cpu.adc32(cpu.ebp, cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.r32(0x118cc2cu32.wrapping_add(cpu.ebp.wrapping_mul(4)))); cpu.esi = v; }
  { cpu.sub32(cpu.edi, cpu.r32(0x118cc14u32)); }
  if (cpu.cf || cpu.zf) { cpu.poll(); pc = 0x11381b3; continue; }
  pc = 0x11381e7; continue;
 }
 0x11381e7 => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_011381e8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11381e8); }
 let mut pc: u32 = 0x11381e8;
 loop { match pc {
 0x11381e8 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x118cc24u32)); }
  if !cpu.cf { pc = 0x1138227; continue; }
  pc = 0x11381f0; continue;
 }
 0x11381f0 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); Cpu::set_high8(&mut cpu.ebx, v); }
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.esi)); Cpu::set_high8(&mut cpu.eax, v); }
  { let v: u32 = cpu.eax ^ 0x8000u32; cpu.eax = v; }
  { let v: u32 = cpu.ebx ^ 0x8000u32; cpu.ebx = v; }
  { let v: u32 = (cpu.eax as u16) as i16 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = (cpu.ebx as u16) as i16 as i32 as u32; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)).wrapping_add(cpu.ebx); cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x8u32); cpu.edi = v; }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  { let v: u32 = cpu.add32(cpu.ecx, cpu.r32(0x118cc28u32)); cpu.ecx = v; }
  { let v: u32 = cpu.adc32(cpu.ebp, cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.r32(0x118cc2cu32.wrapping_add(cpu.ebp.wrapping_mul(4)))); cpu.esi = v; }
  { cpu.sub32(cpu.edi, cpu.r32(0x118cc14u32)); }
  if (cpu.cf || cpu.zf) { cpu.poll(); pc = 0x11381e8; continue; }
  pc = 0x1138227; continue;
 }
 0x1138227 => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01138228(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1138228); }
 let mut pc: u32 = 0x1138228;
 loop { match pc {
 0x1138228 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x118cc24u32)); }
  if !cpu.cf { pc = 0x113825e; continue; }
  pc = 0x1138230; continue;
 }
 0x1138230 => {
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.esi)); Cpu::set_low16(&mut cpu.ebx, v); }
  { let v: u16 = cpu.r16(0x2u32.wrapping_add(cpu.esi)); Cpu::set_low16(&mut cpu.eax, v); }
  { let v: u32 = (cpu.eax as u16) as i16 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = (cpu.ebx as u16) as i16 as i32 as u32; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)).wrapping_add(cpu.ebx); cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x8u32); cpu.edi = v; }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  { let v: u32 = cpu.add32(cpu.ecx, cpu.r32(0x118cc28u32)); cpu.ecx = v; }
  { let v: u32 = cpu.adc32(cpu.ebp, cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.r32(0x118cc2cu32.wrapping_add(cpu.ebp.wrapping_mul(4)))); cpu.esi = v; }
  { cpu.sub32(cpu.edi, cpu.r32(0x118cc14u32)); }
  if (cpu.cf || cpu.zf) { cpu.poll(); pc = 0x1138228; continue; }
  pc = 0x113825e; continue;
 }
 0x113825e => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0113825f(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x113825f); }
 let mut pc: u32 = 0x113825f;
 loop { match pc {
 0x113825f => {
  { cpu.sub32(cpu.esi, cpu.r32(0x118cc24u32)); }
  if !cpu.cf { pc = 0x11382a0; continue; }
  pc = 0x1138267; continue;
 }
 0x1138267 => {
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.esi)); Cpu::set_low16(&mut cpu.ebx, v); }
  { let v: u16 = cpu.r16(0x2u32.wrapping_add(cpu.esi)); Cpu::set_low16(&mut cpu.eax, v); }
  { let v: u32 = cpu.eax ^ 0x8000u32; cpu.eax = v; }
  { let v: u32 = cpu.ebx ^ 0x8000u32; cpu.ebx = v; }
  { let v: u32 = (cpu.eax as u16) as i16 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = (cpu.ebx as u16) as i16 as i32 as u32; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)).wrapping_add(cpu.ebx); cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x8u32); cpu.edi = v; }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  { let v: u32 = cpu.add32(cpu.ecx, cpu.r32(0x118cc28u32)); cpu.ecx = v; }
  { let v: u32 = cpu.adc32(cpu.ebp, cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.r32(0x118cc2cu32.wrapping_add(cpu.ebp.wrapping_mul(4)))); cpu.esi = v; }
  { cpu.sub32(cpu.edi, cpu.r32(0x118cc14u32)); }
  if (cpu.cf || cpu.zf) { cpu.poll(); pc = 0x113825f; continue; }
  pc = 0x11382a0; continue;
 }
 0x11382a0 => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_011382a1(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11382a1); }
 let mut pc: u32 = 0x11382a1;
 loop { match pc {
 0x11382a1 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x118cc24u32)); }
  if !cpu.cf { pc = 0x11382ca; continue; }
  pc = 0x11382a9; continue;
 }
 0x11382a9 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); Cpu::set_high8(&mut cpu.eax, v); }
  { let v: u32 = (cpu.eax as u16) as u32; cpu.eax = v; }
  { let v = cpu.r16(0x118cc40u32); cpu.imul16(v); }
  { let v: u32 = cpu.edx.wrapping_add(cpu.edx); cpu.edx = v; }
  { let v: u32 = (cpu.edx as u16) as i16 as i32 as u32; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)).wrapping_add(cpu.edx); cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x4u32); cpu.edi = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x1u32); cpu.esi = v; }
  { cpu.sub32(cpu.edi, cpu.r32(0x118cc14u32)); }
  if (cpu.cf || cpu.zf) { cpu.poll(); pc = 0x11382a1; continue; }
  pc = 0x11382ca; continue;
 }
 0x11382ca => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_011382cb(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11382cb); }
 let mut pc: u32 = 0x11382cb;
 loop { match pc {
 0x11382cb => {
  { cpu.sub32(cpu.esi, cpu.r32(0x118cc24u32)); }
  if !cpu.cf { pc = 0x11382f9; continue; }
  pc = 0x11382d3; continue;
 }
 0x11382d3 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); Cpu::set_high8(&mut cpu.eax, v); }
  { let v: u32 = cpu.eax ^ 0x8000u32; cpu.eax = v; }
  { let v: u32 = (cpu.eax as u16) as u32; cpu.eax = v; }
  { let v = cpu.r16(0x118cc40u32); cpu.imul16(v); }
  { let v: u32 = cpu.edx.wrapping_add(cpu.edx); cpu.edx = v; }
  { let v: u32 = (cpu.edx as u16) as i16 as i32 as u32; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)).wrapping_add(cpu.edx); cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x4u32); cpu.edi = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x1u32); cpu.esi = v; }
  { cpu.sub32(cpu.edi, cpu.r32(0x118cc14u32)); }
  if (cpu.cf || cpu.zf) { cpu.poll(); pc = 0x11382cb; continue; }
  pc = 0x11382f9; continue;
 }
 0x11382f9 => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_011382fa(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11382fa); }
 let mut pc: u32 = 0x11382fa;
 loop { match pc {
 0x11382fa => {
  { cpu.sub32(cpu.esi, cpu.r32(0x118cc24u32)); }
  if !cpu.cf { pc = 0x1138324; continue; }
  pc = 0x1138302; continue;
 }
 0x1138302 => {
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.esi)); Cpu::set_low16(&mut cpu.eax, v); }
  { let v: u32 = (cpu.eax as u16) as u32; cpu.eax = v; }
  { let v = cpu.r16(0x118cc40u32); cpu.imul16(v); }
  { let v: u32 = cpu.edx.wrapping_add(cpu.edx); cpu.edx = v; }
  { let v: u32 = (cpu.edx as u16) as i16 as i32 as u32; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)).wrapping_add(cpu.edx); cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x4u32); cpu.edi = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x2u32); cpu.esi = v; }
  { cpu.sub32(cpu.edi, cpu.r32(0x118cc14u32)); }
  if (cpu.cf || cpu.zf) { cpu.poll(); pc = 0x11382fa; continue; }
  pc = 0x1138324; continue;
 }
 0x1138324 => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01138325(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1138325); }
 let mut pc: u32 = 0x1138325;
 loop { match pc {
 0x1138325 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x118cc24u32)); }
  if !cpu.cf { pc = 0x1138354; continue; }
  pc = 0x113832d; continue;
 }
 0x113832d => {
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.esi)); Cpu::set_low16(&mut cpu.eax, v); }
  { let v: u32 = cpu.eax ^ 0x8000u32; cpu.eax = v; }
  { let v: u32 = (cpu.eax as u16) as u32; cpu.eax = v; }
  { let v = cpu.r16(0x118cc40u32); cpu.imul16(v); }
  { let v: u32 = cpu.edx.wrapping_add(cpu.edx); cpu.edx = v; }
  { let v: u32 = (cpu.edx as u16) as i16 as i32 as u32; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)).wrapping_add(cpu.edx); cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x4u32); cpu.edi = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x2u32); cpu.esi = v; }
  { cpu.sub32(cpu.edi, cpu.r32(0x118cc14u32)); }
  if (cpu.cf || cpu.zf) { cpu.poll(); pc = 0x1138325; continue; }
  pc = 0x1138354; continue;
 }
 0x1138354 => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01138355(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1138355); }
 let mut pc: u32 = 0x1138355;
 loop { match pc {
 0x1138355 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x118cc24u32)); }
  if !cpu.cf { pc = 0x1138392; continue; }
  pc = 0x113835d; continue;
 }
 0x113835d => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); Cpu::set_high8(&mut cpu.eax, v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = (cpu.eax as u16) as u32; cpu.eax = v; }
  { let v = cpu.r16(0x118cc40u32); cpu.imul16(v); }
  { let v: u32 = cpu.edx.wrapping_add(cpu.edx); cpu.edx = v; }
  { let v: u32 = (cpu.edx as u16) as i16 as i32 as u32; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)).wrapping_add(cpu.edx); cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = (cpu.ebx as u16) as u32; cpu.eax = v; }
  { let v = cpu.r16(0x118cc44u32); cpu.imul16(v); }
  { let v: u32 = cpu.edx.wrapping_add(cpu.edx); cpu.edx = v; }
  { let v: u32 = (cpu.edx as u16) as i16 as i32 as u32; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)).wrapping_add(cpu.edx); cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x8u32); cpu.edi = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x1u32); cpu.esi = v; }
  { cpu.sub32(cpu.edi, cpu.r32(0x118cc14u32)); }
  if (cpu.cf || cpu.zf) { cpu.poll(); pc = 0x1138355; continue; }
  pc = 0x1138392; continue;
 }
 0x1138392 => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01138393(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1138393); }
 let mut pc: u32 = 0x1138393;
 loop { match pc {
 0x1138393 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x118cc24u32)); }
  if !cpu.cf { pc = 0x11383d5; continue; }
  pc = 0x113839b; continue;
 }
 0x113839b => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); Cpu::set_high8(&mut cpu.eax, v); }
  { let v: u32 = cpu.eax ^ 0x8000u32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = (cpu.eax as u16) as u32; cpu.eax = v; }
  { let v = cpu.r16(0x118cc40u32); cpu.imul16(v); }
  { let v: u32 = cpu.edx.wrapping_add(cpu.edx); cpu.edx = v; }
  { let v: u32 = (cpu.edx as u16) as i16 as i32 as u32; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)).wrapping_add(cpu.edx); cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = (cpu.ebx as u16) as u32; cpu.eax = v; }
  { let v = cpu.r16(0x118cc44u32); cpu.imul16(v); }
  { let v: u32 = cpu.edx.wrapping_add(cpu.edx); cpu.edx = v; }
  { let v: u32 = (cpu.edx as u16) as i16 as i32 as u32; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)).wrapping_add(cpu.edx); cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x8u32); cpu.edi = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x1u32); cpu.esi = v; }
  { cpu.sub32(cpu.edi, cpu.r32(0x118cc14u32)); }
  if (cpu.cf || cpu.zf) { cpu.poll(); pc = 0x1138393; continue; }
  pc = 0x11383d5; continue;
 }
 0x11383d5 => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_011383d6(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11383d6); }
 let mut pc: u32 = 0x11383d6;
 loop { match pc {
 0x11383d6 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x118cc24u32)); }
  if !cpu.cf { pc = 0x1138414; continue; }
  pc = 0x11383de; continue;
 }
 0x11383de => {
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.esi)); Cpu::set_low16(&mut cpu.eax, v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = (cpu.eax as u16) as u32; cpu.eax = v; }
  { let v = cpu.r16(0x118cc40u32); cpu.imul16(v); }
  { let v: u32 = cpu.edx.wrapping_add(cpu.edx); cpu.edx = v; }
  { let v: u32 = (cpu.edx as u16) as i16 as i32 as u32; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)).wrapping_add(cpu.edx); cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = (cpu.ebx as u16) as u32; cpu.eax = v; }
  { let v = cpu.r16(0x118cc44u32); cpu.imul16(v); }
  { let v: u32 = cpu.edx.wrapping_add(cpu.edx); cpu.edx = v; }
  { let v: u32 = (cpu.edx as u16) as i16 as i32 as u32; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)).wrapping_add(cpu.edx); cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x8u32); cpu.edi = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x2u32); cpu.esi = v; }
  { cpu.sub32(cpu.edi, cpu.r32(0x118cc14u32)); }
  if (cpu.cf || cpu.zf) { cpu.poll(); pc = 0x11383d6; continue; }
  pc = 0x1138414; continue;
 }
 0x1138414 => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01138415(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1138415); }
 let mut pc: u32 = 0x1138415;
 loop { match pc {
 0x1138415 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x118cc24u32)); }
  if !cpu.cf { pc = 0x1138458; continue; }
  pc = 0x113841d; continue;
 }
 0x113841d => {
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.esi)); Cpu::set_low16(&mut cpu.eax, v); }
  { let v: u32 = cpu.eax ^ 0x8000u32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = (cpu.eax as u16) as u32; cpu.eax = v; }
  { let v = cpu.r16(0x118cc40u32); cpu.imul16(v); }
  { let v: u32 = cpu.edx.wrapping_add(cpu.edx); cpu.edx = v; }
  { let v: u32 = (cpu.edx as u16) as i16 as i32 as u32; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)).wrapping_add(cpu.edx); cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = (cpu.ebx as u16) as u32; cpu.eax = v; }
  { let v = cpu.r16(0x118cc44u32); cpu.imul16(v); }
  { let v: u32 = cpu.edx.wrapping_add(cpu.edx); cpu.edx = v; }
  { let v: u32 = (cpu.edx as u16) as i16 as i32 as u32; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)).wrapping_add(cpu.edx); cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x8u32); cpu.edi = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x2u32); cpu.esi = v; }
  { cpu.sub32(cpu.edi, cpu.r32(0x118cc14u32)); }
  if (cpu.cf || cpu.zf) { cpu.poll(); pc = 0x1138415; continue; }
  pc = 0x1138458; continue;
 }
 0x1138458 => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01138459(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1138459); }
 let mut pc: u32 = 0x1138459;
 loop { match pc {
 0x1138459 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x118cc24u32)); }
  if !cpu.cf { pc = 0x1138485; continue; }
  pc = 0x1138461; continue;
 }
 0x1138461 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); Cpu::set_high8(&mut cpu.ebx, v); }
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.esi)); Cpu::set_high8(&mut cpu.eax, v); }
  { let v: u32 = (cpu.eax as u16) as u32; cpu.eax = v; }
  { let v = cpu.r16(0x118cc40u32); cpu.imul16(v); }
  { let v: u32 = cpu.edx.wrapping_add(cpu.edx); cpu.edx = v; }
  { let v: u32 = (cpu.edx as u16) as i16 as i32 as u32; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)).wrapping_add(cpu.edx); cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x4u32); cpu.edi = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x2u32); cpu.esi = v; }
  { cpu.sub32(cpu.edi, cpu.r32(0x118cc14u32)); }
  if (cpu.cf || cpu.zf) { cpu.poll(); pc = 0x1138459; continue; }
  pc = 0x1138485; continue;
 }
 0x1138485 => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01138486(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1138486); }
 let mut pc: u32 = 0x1138486;
 loop { match pc {
 0x1138486 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x118cc24u32)); }
  if !cpu.cf { pc = 0x11384bd; continue; }
  pc = 0x113848e; continue;
 }
 0x113848e => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); Cpu::set_high8(&mut cpu.ebx, v); }
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.esi)); Cpu::set_high8(&mut cpu.eax, v); }
  { let v: u32 = cpu.eax ^ 0x8000u32; cpu.eax = v; }
  { let v: u32 = cpu.ebx ^ 0x8000u32; cpu.ebx = v; }
  { let v: u32 = (cpu.eax as u16) as u32; cpu.eax = v; }
  { let v = cpu.r16(0x118cc40u32); cpu.imul16(v); }
  { let v: u32 = cpu.edx.wrapping_add(cpu.edx); cpu.edx = v; }
  { let v: u32 = (cpu.edx as u16) as i16 as i32 as u32; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)).wrapping_add(cpu.edx); cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x4u32); cpu.edi = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x2u32); cpu.esi = v; }
  { cpu.sub32(cpu.edi, cpu.r32(0x118cc14u32)); }
  if (cpu.cf || cpu.zf) { cpu.poll(); pc = 0x1138486; continue; }
  pc = 0x11384bd; continue;
 }
 0x11384bd => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_011384be(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11384be); }
 let mut pc: u32 = 0x11384be;
 loop { match pc {
 0x11384be => {
  { cpu.sub32(cpu.esi, cpu.r32(0x118cc24u32)); }
  if !cpu.cf { pc = 0x11384ec; continue; }
  pc = 0x11384c6; continue;
 }
 0x11384c6 => {
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.esi)); Cpu::set_low16(&mut cpu.ebx, v); }
  { let v: u16 = cpu.r16(0x2u32.wrapping_add(cpu.esi)); Cpu::set_low16(&mut cpu.eax, v); }
  { let v: u32 = (cpu.eax as u16) as u32; cpu.eax = v; }
  { let v = cpu.r16(0x118cc40u32); cpu.imul16(v); }
  { let v: u32 = cpu.edx.wrapping_add(cpu.edx); cpu.edx = v; }
  { let v: u32 = (cpu.edx as u16) as i16 as i32 as u32; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)).wrapping_add(cpu.edx); cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x4u32); cpu.edi = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x4u32); cpu.esi = v; }
  { cpu.sub32(cpu.edi, cpu.r32(0x118cc14u32)); }
  if (cpu.cf || cpu.zf) { cpu.poll(); pc = 0x11384be; continue; }
  pc = 0x11384ec; continue;
 }
 0x11384ec => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_011384ed(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11384ed); }
 let mut pc: u32 = 0x11384ed;
 loop { match pc {
 0x11384ed => {
  { cpu.sub32(cpu.esi, cpu.r32(0x118cc24u32)); }
  if !cpu.cf { pc = 0x1138526; continue; }
  pc = 0x11384f5; continue;
 }
 0x11384f5 => {
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.esi)); Cpu::set_low16(&mut cpu.ebx, v); }
  { let v: u16 = cpu.r16(0x2u32.wrapping_add(cpu.esi)); Cpu::set_low16(&mut cpu.eax, v); }
  { let v: u32 = cpu.eax ^ 0x8000u32; cpu.eax = v; }
  { let v: u32 = cpu.ebx ^ 0x8000u32; cpu.ebx = v; }
  { let v: u32 = (cpu.eax as u16) as u32; cpu.eax = v; }
  { let v = cpu.r16(0x118cc40u32); cpu.imul16(v); }
  { let v: u32 = cpu.edx.wrapping_add(cpu.edx); cpu.edx = v; }
  { let v: u32 = (cpu.edx as u16) as i16 as i32 as u32; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)).wrapping_add(cpu.edx); cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x4u32); cpu.edi = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x4u32); cpu.esi = v; }
  { cpu.sub32(cpu.edi, cpu.r32(0x118cc14u32)); }
  if (cpu.cf || cpu.zf) { cpu.poll(); pc = 0x11384ed; continue; }
  pc = 0x1138526; continue;
 }
 0x1138526 => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01138527(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1138527); }
 let mut pc: u32 = 0x1138527;
 loop { match pc {
 0x1138527 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x118cc24u32)); }
  if !cpu.cf { pc = 0x1138565; continue; }
  pc = 0x113852f; continue;
 }
 0x113852f => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); Cpu::set_high8(&mut cpu.ebx, v); }
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.esi)); Cpu::set_high8(&mut cpu.eax, v); }
  { let v: u32 = (cpu.eax as u16) as u32; cpu.eax = v; }
  { let v = cpu.r16(0x118cc40u32); cpu.imul16(v); }
  { let v: u32 = cpu.edx.wrapping_add(cpu.edx); cpu.edx = v; }
  { let v: u32 = (cpu.edx as u16) as i16 as i32 as u32; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)).wrapping_add(cpu.edx); cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = (cpu.ebx as u16) as u32; cpu.eax = v; }
  { let v = cpu.r16(0x118cc44u32); cpu.imul16(v); }
  { let v: u32 = cpu.edx.wrapping_add(cpu.edx); cpu.edx = v; }
  { let v: u32 = (cpu.edx as u16) as i16 as i32 as u32; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)).wrapping_add(cpu.edx); cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x8u32); cpu.edi = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x2u32); cpu.esi = v; }
  { cpu.sub32(cpu.edi, cpu.r32(0x118cc14u32)); }
  if (cpu.cf || cpu.zf) { cpu.poll(); pc = 0x1138527; continue; }
  pc = 0x1138565; continue;
 }
 0x1138565 => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01138566(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1138566); }
 let mut pc: u32 = 0x1138566;
 loop { match pc {
 0x1138566 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x118cc24u32)); }
  if !cpu.cf { pc = 0x11385af; continue; }
  pc = 0x113856e; continue;
 }
 0x113856e => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); Cpu::set_high8(&mut cpu.ebx, v); }
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.esi)); Cpu::set_high8(&mut cpu.eax, v); }
  { let v: u32 = cpu.eax ^ 0x8000u32; cpu.eax = v; }
  { let v: u32 = cpu.ebx ^ 0x8000u32; cpu.ebx = v; }
  { let v: u32 = (cpu.eax as u16) as u32; cpu.eax = v; }
  { let v = cpu.r16(0x118cc40u32); cpu.imul16(v); }
  { let v: u32 = cpu.edx.wrapping_add(cpu.edx); cpu.edx = v; }
  { let v: u32 = (cpu.edx as u16) as i16 as i32 as u32; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)).wrapping_add(cpu.edx); cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = (cpu.ebx as u16) as u32; cpu.eax = v; }
  { let v = cpu.r16(0x118cc44u32); cpu.imul16(v); }
  { let v: u32 = cpu.edx.wrapping_add(cpu.edx); cpu.edx = v; }
  { let v: u32 = (cpu.edx as u16) as i16 as i32 as u32; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)).wrapping_add(cpu.edx); cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x8u32); cpu.edi = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x2u32); cpu.esi = v; }
  { cpu.sub32(cpu.edi, cpu.r32(0x118cc14u32)); }
  if (cpu.cf || cpu.zf) { cpu.poll(); pc = 0x1138566; continue; }
  pc = 0x11385af; continue;
 }
 0x11385af => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_011385b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11385b0); }
 let mut pc: u32 = 0x11385b0;
 loop { match pc {
 0x11385b0 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x118cc24u32)); }
  if !cpu.cf { pc = 0x11385f0; continue; }
  pc = 0x11385b8; continue;
 }
 0x11385b8 => {
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.esi)); Cpu::set_low16(&mut cpu.ebx, v); }
  { let v: u16 = cpu.r16(0x2u32.wrapping_add(cpu.esi)); Cpu::set_low16(&mut cpu.eax, v); }
  { let v: u32 = (cpu.eax as u16) as u32; cpu.eax = v; }
  { let v = cpu.r16(0x118cc40u32); cpu.imul16(v); }
  { let v: u32 = cpu.edx.wrapping_add(cpu.edx); cpu.edx = v; }
  { let v: u32 = (cpu.edx as u16) as i16 as i32 as u32; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)).wrapping_add(cpu.edx); cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = (cpu.ebx as u16) as u32; cpu.eax = v; }
  { let v = cpu.r16(0x118cc44u32); cpu.imul16(v); }
  { let v: u32 = cpu.edx.wrapping_add(cpu.edx); cpu.edx = v; }
  { let v: u32 = (cpu.edx as u16) as i16 as i32 as u32; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)).wrapping_add(cpu.edx); cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x8u32); cpu.edi = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x4u32); cpu.esi = v; }
  { cpu.sub32(cpu.edi, cpu.r32(0x118cc14u32)); }
  if (cpu.cf || cpu.zf) { cpu.poll(); pc = 0x11385b0; continue; }
  pc = 0x11385f0; continue;
 }
 0x11385f0 => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_011385f1(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11385f1); }
 let mut pc: u32 = 0x11385f1;
 loop { match pc {
 0x11385f1 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x118cc24u32)); }
  if !cpu.cf { pc = 0x113863c; continue; }
  pc = 0x11385f9; continue;
 }
 0x11385f9 => {
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.esi)); Cpu::set_low16(&mut cpu.ebx, v); }
  { let v: u16 = cpu.r16(0x2u32.wrapping_add(cpu.esi)); Cpu::set_low16(&mut cpu.eax, v); }
  { let v: u32 = cpu.eax ^ 0x8000u32; cpu.eax = v; }
  { let v: u32 = cpu.ebx ^ 0x8000u32; cpu.ebx = v; }
  { let v: u32 = (cpu.eax as u16) as u32; cpu.eax = v; }
  { let v = cpu.r16(0x118cc40u32); cpu.imul16(v); }
  { let v: u32 = cpu.edx.wrapping_add(cpu.edx); cpu.edx = v; }
  { let v: u32 = (cpu.edx as u16) as i16 as i32 as u32; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)).wrapping_add(cpu.edx); cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = (cpu.ebx as u16) as u32; cpu.eax = v; }
  { let v = cpu.r16(0x118cc44u32); cpu.imul16(v); }
  { let v: u32 = cpu.edx.wrapping_add(cpu.edx); cpu.edx = v; }
  { let v: u32 = (cpu.edx as u16) as i16 as i32 as u32; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)).wrapping_add(cpu.edx); cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x8u32); cpu.edi = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x4u32); cpu.esi = v; }
  { cpu.sub32(cpu.edi, cpu.r32(0x118cc14u32)); }
  if (cpu.cf || cpu.zf) { cpu.poll(); pc = 0x11385f1; continue; }
  pc = 0x113863c; continue;
 }
 0x113863c => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0113863d(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x113863d); }
 let mut pc: u32 = 0x113863d;
 loop { match pc {
 0x113863d => {
  { cpu.sub32(cpu.esi, cpu.r32(0x118cc24u32)); }
  if !cpu.cf { pc = 0x113866f; continue; }
  pc = 0x1138645; continue;
 }
 0x1138645 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); Cpu::set_high8(&mut cpu.eax, v); }
  { let v: u32 = (cpu.eax as u16) as u32; cpu.eax = v; }
  { let v = cpu.r16(0x118cc40u32); cpu.imul16(v); }
  { let v: u32 = cpu.edx.wrapping_add(cpu.edx); cpu.edx = v; }
  { let v: u32 = (cpu.edx as u16) as i16 as i32 as u32; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)).wrapping_add(cpu.edx); cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x4u32); cpu.edi = v; }
  { let v: u32 = cpu.add32(cpu.ecx, cpu.r32(0x118cc28u32)); cpu.ecx = v; }
  { let v: u32 = cpu.adc32(cpu.esi, cpu.r32(0x118cc2cu32)); cpu.esi = v; }
  { cpu.sub32(cpu.edi, cpu.r32(0x118cc14u32)); }
  if (cpu.cf || cpu.zf) { cpu.poll(); pc = 0x113863d; continue; }
  pc = 0x113866f; continue;
 }
 0x113866f => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01138670(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1138670); }
 let mut pc: u32 = 0x1138670;
 loop { match pc {
 0x1138670 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x118cc24u32)); }
  if !cpu.cf { pc = 0x11386a7; continue; }
  pc = 0x1138678; continue;
 }
 0x1138678 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); Cpu::set_high8(&mut cpu.eax, v); }
  { let v: u32 = cpu.eax ^ 0x8000u32; cpu.eax = v; }
  { let v: u32 = (cpu.eax as u16) as u32; cpu.eax = v; }
  { let v = cpu.r16(0x118cc40u32); cpu.imul16(v); }
  { let v: u32 = cpu.edx.wrapping_add(cpu.edx); cpu.edx = v; }
  { let v: u32 = (cpu.edx as u16) as i16 as i32 as u32; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)).wrapping_add(cpu.edx); cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x4u32); cpu.edi = v; }
  { let v: u32 = cpu.add32(cpu.ecx, cpu.r32(0x118cc28u32)); cpu.ecx = v; }
  { let v: u32 = cpu.adc32(cpu.esi, cpu.r32(0x118cc2cu32)); cpu.esi = v; }
  { cpu.sub32(cpu.edi, cpu.r32(0x118cc14u32)); }
  if (cpu.cf || cpu.zf) { cpu.poll(); pc = 0x1138670; continue; }
  pc = 0x11386a7; continue;
 }
 0x11386a7 => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_011386a8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11386a8); }
 let mut pc: u32 = 0x11386a8;
 loop { match pc {
 0x11386a8 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x118cc24u32)); }
  if !cpu.cf { pc = 0x11386e0; continue; }
  pc = 0x11386b0; continue;
 }
 0x11386b0 => {
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.esi)); Cpu::set_low16(&mut cpu.eax, v); }
  { let v: u32 = (cpu.eax as u16) as u32; cpu.eax = v; }
  { let v = cpu.r16(0x118cc40u32); cpu.imul16(v); }
  { let v: u32 = cpu.edx.wrapping_add(cpu.edx); cpu.edx = v; }
  { let v: u32 = (cpu.edx as u16) as i16 as i32 as u32; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)).wrapping_add(cpu.edx); cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x4u32); cpu.edi = v; }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  { let v: u32 = cpu.add32(cpu.ecx, cpu.r32(0x118cc28u32)); cpu.ecx = v; }
  { let v: u32 = cpu.adc32(cpu.ebp, cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.r32(0x118cc2cu32.wrapping_add(cpu.ebp.wrapping_mul(4)))); cpu.esi = v; }
  { cpu.sub32(cpu.edi, cpu.r32(0x118cc14u32)); }
  if (cpu.cf || cpu.zf) { cpu.poll(); pc = 0x11386a8; continue; }
  pc = 0x11386e0; continue;
 }
 0x11386e0 => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_011386e1(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11386e1); }
 let mut pc: u32 = 0x11386e1;
 loop { match pc {
 0x11386e1 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x118cc24u32)); }
  if !cpu.cf { pc = 0x113871e; continue; }
  pc = 0x11386e9; continue;
 }
 0x11386e9 => {
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.esi)); Cpu::set_low16(&mut cpu.eax, v); }
  { let v: u32 = cpu.eax ^ 0x8000u32; cpu.eax = v; }
  { let v: u32 = (cpu.eax as u16) as u32; cpu.eax = v; }
  { let v = cpu.r16(0x118cc40u32); cpu.imul16(v); }
  { let v: u32 = cpu.edx.wrapping_add(cpu.edx); cpu.edx = v; }
  { let v: u32 = (cpu.edx as u16) as i16 as i32 as u32; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)).wrapping_add(cpu.edx); cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x4u32); cpu.edi = v; }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  { let v: u32 = cpu.add32(cpu.ecx, cpu.r32(0x118cc28u32)); cpu.ecx = v; }
  { let v: u32 = cpu.adc32(cpu.ebp, cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.r32(0x118cc2cu32.wrapping_add(cpu.ebp.wrapping_mul(4)))); cpu.esi = v; }
  { cpu.sub32(cpu.edi, cpu.r32(0x118cc14u32)); }
  if (cpu.cf || cpu.zf) { cpu.poll(); pc = 0x11386e1; continue; }
  pc = 0x113871e; continue;
 }
 0x113871e => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0113871f(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x113871f); }
 let mut pc: u32 = 0x113871f;
 loop { match pc {
 0x113871f => {
  { cpu.sub32(cpu.esi, cpu.r32(0x118cc24u32)); }
  if !cpu.cf { pc = 0x1138765; continue; }
  pc = 0x1138727; continue;
 }
 0x1138727 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); Cpu::set_high8(&mut cpu.eax, v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = (cpu.eax as u16) as u32; cpu.eax = v; }
  { let v = cpu.r16(0x118cc40u32); cpu.imul16(v); }
  { let v: u32 = cpu.edx.wrapping_add(cpu.edx); cpu.edx = v; }
  { let v: u32 = (cpu.edx as u16) as i16 as i32 as u32; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)).wrapping_add(cpu.edx); cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = (cpu.ebx as u16) as u32; cpu.eax = v; }
  { let v = cpu.r16(0x118cc44u32); cpu.imul16(v); }
  { let v: u32 = cpu.edx.wrapping_add(cpu.edx); cpu.edx = v; }
  { let v: u32 = (cpu.edx as u16) as i16 as i32 as u32; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)).wrapping_add(cpu.edx); cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x8u32); cpu.edi = v; }
  { let v: u32 = cpu.add32(cpu.ecx, cpu.r32(0x118cc28u32)); cpu.ecx = v; }
  { let v: u32 = cpu.adc32(cpu.esi, cpu.r32(0x118cc2cu32)); cpu.esi = v; }
  { cpu.sub32(cpu.edi, cpu.r32(0x118cc14u32)); }
  if (cpu.cf || cpu.zf) { cpu.poll(); pc = 0x113871f; continue; }
  pc = 0x1138765; continue;
 }
 0x1138765 => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01138766(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1138766); }
 let mut pc: u32 = 0x1138766;
 loop { match pc {
 0x1138766 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x118cc24u32)); }
  if !cpu.cf { pc = 0x11387b1; continue; }
  pc = 0x113876e; continue;
 }
 0x113876e => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); Cpu::set_high8(&mut cpu.eax, v); }
  { let v: u32 = cpu.eax ^ 0x8000u32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = (cpu.eax as u16) as u32; cpu.eax = v; }
  { let v = cpu.r16(0x118cc40u32); cpu.imul16(v); }
  { let v: u32 = cpu.edx.wrapping_add(cpu.edx); cpu.edx = v; }
  { let v: u32 = (cpu.edx as u16) as i16 as i32 as u32; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)).wrapping_add(cpu.edx); cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = (cpu.ebx as u16) as u32; cpu.eax = v; }
  { let v = cpu.r16(0x118cc44u32); cpu.imul16(v); }
  { let v: u32 = cpu.edx.wrapping_add(cpu.edx); cpu.edx = v; }
  { let v: u32 = (cpu.edx as u16) as i16 as i32 as u32; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)).wrapping_add(cpu.edx); cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x8u32); cpu.edi = v; }
  { let v: u32 = cpu.add32(cpu.ecx, cpu.r32(0x118cc28u32)); cpu.ecx = v; }
  { let v: u32 = cpu.adc32(cpu.esi, cpu.r32(0x118cc2cu32)); cpu.esi = v; }
  { cpu.sub32(cpu.edi, cpu.r32(0x118cc14u32)); }
  if (cpu.cf || cpu.zf) { cpu.poll(); pc = 0x1138766; continue; }
  pc = 0x11387b1; continue;
 }
 0x11387b1 => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_011387b2(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11387b2); }
 let mut pc: u32 = 0x11387b2;
 loop { match pc {
 0x11387b2 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x118cc24u32)); }
  if !cpu.cf { pc = 0x11387fe; continue; }
  pc = 0x11387ba; continue;
 }
 0x11387ba => {
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.esi)); Cpu::set_low16(&mut cpu.eax, v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = (cpu.eax as u16) as u32; cpu.eax = v; }
  { let v = cpu.r16(0x118cc40u32); cpu.imul16(v); }
  { let v: u32 = cpu.edx.wrapping_add(cpu.edx); cpu.edx = v; }
  { let v: u32 = (cpu.edx as u16) as i16 as i32 as u32; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)).wrapping_add(cpu.edx); cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = (cpu.ebx as u16) as u32; cpu.eax = v; }
  { let v = cpu.r16(0x118cc44u32); cpu.imul16(v); }
  { let v: u32 = cpu.edx.wrapping_add(cpu.edx); cpu.edx = v; }
  { let v: u32 = (cpu.edx as u16) as i16 as i32 as u32; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)).wrapping_add(cpu.edx); cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x8u32); cpu.edi = v; }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  { let v: u32 = cpu.add32(cpu.ecx, cpu.r32(0x118cc28u32)); cpu.ecx = v; }
  { let v: u32 = cpu.adc32(cpu.ebp, cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.r32(0x118cc2cu32.wrapping_add(cpu.ebp.wrapping_mul(4)))); cpu.esi = v; }
  { cpu.sub32(cpu.edi, cpu.r32(0x118cc14u32)); }
  if (cpu.cf || cpu.zf) { cpu.poll(); pc = 0x11387b2; continue; }
  pc = 0x11387fe; continue;
 }
 0x11387fe => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_011387ff(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11387ff); }
 let mut pc: u32 = 0x11387ff;
 loop { match pc {
 0x11387ff => {
  { cpu.sub32(cpu.esi, cpu.r32(0x118cc24u32)); }
  if !cpu.cf { pc = 0x1138850; continue; }
  pc = 0x1138807; continue;
 }
 0x1138807 => {
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.esi)); Cpu::set_low16(&mut cpu.eax, v); }
  { let v: u32 = cpu.eax ^ 0x8000u32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = (cpu.eax as u16) as u32; cpu.eax = v; }
  { let v = cpu.r16(0x118cc40u32); cpu.imul16(v); }
  { let v: u32 = cpu.edx.wrapping_add(cpu.edx); cpu.edx = v; }
  { let v: u32 = (cpu.edx as u16) as i16 as i32 as u32; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)).wrapping_add(cpu.edx); cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = (cpu.ebx as u16) as u32; cpu.eax = v; }
  { let v = cpu.r16(0x118cc44u32); cpu.imul16(v); }
  { let v: u32 = cpu.edx.wrapping_add(cpu.edx); cpu.edx = v; }
  { let v: u32 = (cpu.edx as u16) as i16 as i32 as u32; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)).wrapping_add(cpu.edx); cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x8u32); cpu.edi = v; }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  { let v: u32 = cpu.add32(cpu.ecx, cpu.r32(0x118cc28u32)); cpu.ecx = v; }
  { let v: u32 = cpu.adc32(cpu.ebp, cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.r32(0x118cc2cu32.wrapping_add(cpu.ebp.wrapping_mul(4)))); cpu.esi = v; }
  { cpu.sub32(cpu.edi, cpu.r32(0x118cc14u32)); }
  if (cpu.cf || cpu.zf) { cpu.poll(); pc = 0x11387ff; continue; }
  pc = 0x1138850; continue;
 }
 0x1138850 => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01138851(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1138851); }
 let mut pc: u32 = 0x1138851;
 loop { match pc {
 0x1138851 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x118cc24u32)); }
  if !cpu.cf { pc = 0x113888b; continue; }
  pc = 0x1138859; continue;
 }
 0x1138859 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); Cpu::set_high8(&mut cpu.ebx, v); }
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.esi)); Cpu::set_high8(&mut cpu.eax, v); }
  { let v: u32 = (cpu.eax as u16) as u32; cpu.eax = v; }
  { let v = cpu.r16(0x118cc40u32); cpu.imul16(v); }
  { let v: u32 = cpu.edx.wrapping_add(cpu.edx); cpu.edx = v; }
  { let v: u32 = (cpu.edx as u16) as i16 as i32 as u32; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)).wrapping_add(cpu.edx); cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x4u32); cpu.edi = v; }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  { let v: u32 = cpu.add32(cpu.ecx, cpu.r32(0x118cc28u32)); cpu.ecx = v; }
  { let v: u32 = cpu.adc32(cpu.ebp, cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.r32(0x118cc2cu32.wrapping_add(cpu.ebp.wrapping_mul(4)))); cpu.esi = v; }
  { cpu.sub32(cpu.edi, cpu.r32(0x118cc14u32)); }
  if (cpu.cf || cpu.zf) { cpu.poll(); pc = 0x1138851; continue; }
  pc = 0x113888b; continue;
 }
 0x113888b => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0113888c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x113888c); }
 let mut pc: u32 = 0x113888c;
 loop { match pc {
 0x113888c => {
  { cpu.sub32(cpu.esi, cpu.r32(0x118cc24u32)); }
  if !cpu.cf { pc = 0x11388d1; continue; }
  pc = 0x1138894; continue;
 }
 0x1138894 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); Cpu::set_high8(&mut cpu.ebx, v); }
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.esi)); Cpu::set_high8(&mut cpu.eax, v); }
  { let v: u32 = cpu.eax ^ 0x8000u32; cpu.eax = v; }
  { let v: u32 = cpu.ebx ^ 0x8000u32; cpu.ebx = v; }
  { let v: u32 = (cpu.eax as u16) as u32; cpu.eax = v; }
  { let v = cpu.r16(0x118cc40u32); cpu.imul16(v); }
  { let v: u32 = cpu.edx.wrapping_add(cpu.edx); cpu.edx = v; }
  { let v: u32 = (cpu.edx as u16) as i16 as i32 as u32; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)).wrapping_add(cpu.edx); cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x4u32); cpu.edi = v; }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  { let v: u32 = cpu.add32(cpu.ecx, cpu.r32(0x118cc28u32)); cpu.ecx = v; }
  { let v: u32 = cpu.adc32(cpu.ebp, cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.r32(0x118cc2cu32.wrapping_add(cpu.ebp.wrapping_mul(4)))); cpu.esi = v; }
  { cpu.sub32(cpu.edi, cpu.r32(0x118cc14u32)); }
  if (cpu.cf || cpu.zf) { cpu.poll(); pc = 0x113888c; continue; }
  pc = 0x11388d1; continue;
 }
 0x11388d1 => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_011388d2(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11388d2); }
 let mut pc: u32 = 0x11388d2;
 loop { match pc {
 0x11388d2 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x118cc24u32)); }
  if !cpu.cf { pc = 0x113890e; continue; }
  pc = 0x11388da; continue;
 }
 0x11388da => {
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.esi)); Cpu::set_low16(&mut cpu.ebx, v); }
  { let v: u16 = cpu.r16(0x2u32.wrapping_add(cpu.esi)); Cpu::set_low16(&mut cpu.eax, v); }
  { let v: u32 = (cpu.eax as u16) as u32; cpu.eax = v; }
  { let v = cpu.r16(0x118cc40u32); cpu.imul16(v); }
  { let v: u32 = cpu.edx.wrapping_add(cpu.edx); cpu.edx = v; }
  { let v: u32 = (cpu.edx as u16) as i16 as i32 as u32; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)).wrapping_add(cpu.edx); cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x4u32); cpu.edi = v; }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  { let v: u32 = cpu.add32(cpu.ecx, cpu.r32(0x118cc28u32)); cpu.ecx = v; }
  { let v: u32 = cpu.adc32(cpu.ebp, cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.r32(0x118cc2cu32.wrapping_add(cpu.ebp.wrapping_mul(4)))); cpu.esi = v; }
  { cpu.sub32(cpu.edi, cpu.r32(0x118cc14u32)); }
  if (cpu.cf || cpu.zf) { cpu.poll(); pc = 0x11388d2; continue; }
  pc = 0x113890e; continue;
 }
 0x113890e => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0113890f(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x113890f); }
 let mut pc: u32 = 0x113890f;
 loop { match pc {
 0x113890f => {
  { cpu.sub32(cpu.esi, cpu.r32(0x118cc24u32)); }
  if !cpu.cf { pc = 0x1138956; continue; }
  pc = 0x1138917; continue;
 }
 0x1138917 => {
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.esi)); Cpu::set_low16(&mut cpu.ebx, v); }
  { let v: u16 = cpu.r16(0x2u32.wrapping_add(cpu.esi)); Cpu::set_low16(&mut cpu.eax, v); }
  { let v: u32 = cpu.eax ^ 0x8000u32; cpu.eax = v; }
  { let v: u32 = cpu.ebx ^ 0x8000u32; cpu.ebx = v; }
  { let v: u32 = (cpu.eax as u16) as u32; cpu.eax = v; }
  { let v = cpu.r16(0x118cc40u32); cpu.imul16(v); }
  { let v: u32 = cpu.edx.wrapping_add(cpu.edx); cpu.edx = v; }
  { let v: u32 = (cpu.edx as u16) as i16 as i32 as u32; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)).wrapping_add(cpu.edx); cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x4u32); cpu.edi = v; }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  { let v: u32 = cpu.add32(cpu.ecx, cpu.r32(0x118cc28u32)); cpu.ecx = v; }
  { let v: u32 = cpu.adc32(cpu.ebp, cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.r32(0x118cc2cu32.wrapping_add(cpu.ebp.wrapping_mul(4)))); cpu.esi = v; }
  { cpu.sub32(cpu.edi, cpu.r32(0x118cc14u32)); }
  if (cpu.cf || cpu.zf) { cpu.poll(); pc = 0x113890f; continue; }
  pc = 0x1138956; continue;
 }
 0x1138956 => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01138957(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1138957); }
 let mut pc: u32 = 0x1138957;
 loop { match pc {
 0x1138957 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x118cc24u32)); }
  if !cpu.cf { pc = 0x11389a3; continue; }
  pc = 0x113895f; continue;
 }
 0x113895f => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); Cpu::set_high8(&mut cpu.ebx, v); }
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.esi)); Cpu::set_high8(&mut cpu.eax, v); }
  { let v: u32 = (cpu.eax as u16) as u32; cpu.eax = v; }
  { let v = cpu.r16(0x118cc40u32); cpu.imul16(v); }
  { let v: u32 = cpu.edx.wrapping_add(cpu.edx); cpu.edx = v; }
  { let v: u32 = (cpu.edx as u16) as i16 as i32 as u32; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)).wrapping_add(cpu.edx); cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = (cpu.ebx as u16) as u32; cpu.eax = v; }
  { let v = cpu.r16(0x118cc44u32); cpu.imul16(v); }
  { let v: u32 = cpu.edx.wrapping_add(cpu.edx); cpu.edx = v; }
  { let v: u32 = (cpu.edx as u16) as i16 as i32 as u32; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)).wrapping_add(cpu.edx); cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x8u32); cpu.edi = v; }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  { let v: u32 = cpu.add32(cpu.ecx, cpu.r32(0x118cc28u32)); cpu.ecx = v; }
  { let v: u32 = cpu.adc32(cpu.ebp, cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.r32(0x118cc2cu32.wrapping_add(cpu.ebp.wrapping_mul(4)))); cpu.esi = v; }
  { cpu.sub32(cpu.edi, cpu.r32(0x118cc14u32)); }
  if (cpu.cf || cpu.zf) { cpu.poll(); pc = 0x1138957; continue; }
  pc = 0x11389a3; continue;
 }
 0x11389a3 => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_011389a4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11389a4); }
 let mut pc: u32 = 0x11389a4;
 loop { match pc {
 0x11389a4 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x118cc24u32)); }
  if !cpu.cf { pc = 0x11389fb; continue; }
  pc = 0x11389ac; continue;
 }
 0x11389ac => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); Cpu::set_high8(&mut cpu.ebx, v); }
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.esi)); Cpu::set_high8(&mut cpu.eax, v); }
  { let v: u32 = cpu.eax ^ 0x8000u32; cpu.eax = v; }
  { let v: u32 = cpu.ebx ^ 0x8000u32; cpu.ebx = v; }
  { let v: u32 = (cpu.eax as u16) as u32; cpu.eax = v; }
  { let v = cpu.r16(0x118cc40u32); cpu.imul16(v); }
  { let v: u32 = cpu.edx.wrapping_add(cpu.edx); cpu.edx = v; }
  { let v: u32 = (cpu.edx as u16) as i16 as i32 as u32; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)).wrapping_add(cpu.edx); cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = (cpu.ebx as u16) as u32; cpu.eax = v; }
  { let v = cpu.r16(0x118cc44u32); cpu.imul16(v); }
  { let v: u32 = cpu.edx.wrapping_add(cpu.edx); cpu.edx = v; }
  { let v: u32 = (cpu.edx as u16) as i16 as i32 as u32; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)).wrapping_add(cpu.edx); cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x8u32); cpu.edi = v; }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  { let v: u32 = cpu.add32(cpu.ecx, cpu.r32(0x118cc28u32)); cpu.ecx = v; }
  { let v: u32 = cpu.adc32(cpu.ebp, cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.r32(0x118cc2cu32.wrapping_add(cpu.ebp.wrapping_mul(4)))); cpu.esi = v; }
  { cpu.sub32(cpu.edi, cpu.r32(0x118cc14u32)); }
  if (cpu.cf || cpu.zf) { cpu.poll(); pc = 0x11389a4; continue; }
  pc = 0x11389fb; continue;
 }
 0x11389fb => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_011389fc(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11389fc); }
 let mut pc: u32 = 0x11389fc;
 loop { match pc {
 0x11389fc => {
  { cpu.sub32(cpu.esi, cpu.r32(0x118cc24u32)); }
  if !cpu.cf { pc = 0x1138a4a; continue; }
  pc = 0x1138a04; continue;
 }
 0x1138a04 => {
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.esi)); Cpu::set_low16(&mut cpu.ebx, v); }
  { let v: u16 = cpu.r16(0x2u32.wrapping_add(cpu.esi)); Cpu::set_low16(&mut cpu.eax, v); }
  { let v: u32 = (cpu.eax as u16) as u32; cpu.eax = v; }
  { let v = cpu.r16(0x118cc40u32); cpu.imul16(v); }
  { let v: u32 = cpu.edx.wrapping_add(cpu.edx); cpu.edx = v; }
  { let v: u32 = (cpu.edx as u16) as i16 as i32 as u32; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)).wrapping_add(cpu.edx); cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = (cpu.ebx as u16) as u32; cpu.eax = v; }
  { let v = cpu.r16(0x118cc44u32); cpu.imul16(v); }
  { let v: u32 = cpu.edx.wrapping_add(cpu.edx); cpu.edx = v; }
  { let v: u32 = (cpu.edx as u16) as i16 as i32 as u32; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)).wrapping_add(cpu.edx); cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x8u32); cpu.edi = v; }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  { let v: u32 = cpu.add32(cpu.ecx, cpu.r32(0x118cc28u32)); cpu.ecx = v; }
  { let v: u32 = cpu.adc32(cpu.ebp, cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.r32(0x118cc2cu32.wrapping_add(cpu.ebp.wrapping_mul(4)))); cpu.esi = v; }
  { cpu.sub32(cpu.edi, cpu.r32(0x118cc14u32)); }
  if (cpu.cf || cpu.zf) { cpu.poll(); pc = 0x11389fc; continue; }
  pc = 0x1138a4a; continue;
 }
 0x1138a4a => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01138a4b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1138a4b); }
 let mut pc: u32 = 0x1138a4b;
 loop { match pc {
 0x1138a4b => {
  { cpu.sub32(cpu.esi, cpu.r32(0x118cc24u32)); }
  if !cpu.cf { pc = 0x1138aa4; continue; }
  pc = 0x1138a53; continue;
 }
 0x1138a53 => {
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.esi)); Cpu::set_low16(&mut cpu.ebx, v); }
  { let v: u16 = cpu.r16(0x2u32.wrapping_add(cpu.esi)); Cpu::set_low16(&mut cpu.eax, v); }
  { let v: u32 = cpu.eax ^ 0x8000u32; cpu.eax = v; }
  { let v: u32 = cpu.ebx ^ 0x8000u32; cpu.ebx = v; }
  { let v: u32 = (cpu.eax as u16) as u32; cpu.eax = v; }
  { let v = cpu.r16(0x118cc40u32); cpu.imul16(v); }
  { let v: u32 = cpu.edx.wrapping_add(cpu.edx); cpu.edx = v; }
  { let v: u32 = (cpu.edx as u16) as i16 as i32 as u32; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)).wrapping_add(cpu.edx); cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = (cpu.ebx as u16) as u32; cpu.eax = v; }
  { let v = cpu.r16(0x118cc44u32); cpu.imul16(v); }
  { let v: u32 = cpu.edx.wrapping_add(cpu.edx); cpu.edx = v; }
  { let v: u32 = (cpu.edx as u16) as i16 as i32 as u32; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)).wrapping_add(cpu.edx); cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x8u32); cpu.edi = v; }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  { let v: u32 = cpu.add32(cpu.ecx, cpu.r32(0x118cc28u32)); cpu.ecx = v; }
  { let v: u32 = cpu.adc32(cpu.ebp, cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.r32(0x118cc2cu32.wrapping_add(cpu.ebp.wrapping_mul(4)))); cpu.esi = v; }
  { cpu.sub32(cpu.edi, cpu.r32(0x118cc14u32)); }
  if (cpu.cf || cpu.zf) { cpu.poll(); pc = 0x1138a4b; continue; }
  pc = 0x1138aa4; continue;
 }
 0x1138aa4 => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01138eb7(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1138eb7); }
 let mut pc: u32 = 0x1138eb7;
 loop { match pc {
 0x1138eb7 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x4u32); cpu.esi = v; }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.add32(cpu.edi, 0x2u32); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  if !cpu.zf { cpu.poll(); pc = 0x1138eb7; continue; }
  pc = 0x1138ec5; continue;
 }
 0x1138ec5 => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01138ec6(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1138ec6); }
 let mut pc: u32 = 0x1138ec6;
 loop { match pc {
 0x1138ec6 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x4u32); cpu.esi = v; }
  { let v: u32 = cpu.eax ^ 0x8000u32; cpu.eax = v; }
  { let v: u8 = ((cpu.eax >> 8) as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.add32(cpu.edi, 0x1u32); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  if !cpu.zf { cpu.poll(); pc = 0x1138ec6; continue; }
  pc = 0x1138ed8; continue;
 }
 0x1138ed8 => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01138ed9(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1138ed9); }
 let mut pc: u32 = 0x1138ed9;
 loop { match pc {
 0x1138ed9 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x4u32); cpu.esi = v; }
  { let v: u32 = cpu.eax ^ 0x8000u32; cpu.eax = v; }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.add32(cpu.edi, 0x2u32); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  if !cpu.zf { cpu.poll(); pc = 0x1138ed9; continue; }
  pc = 0x1138eec; continue;
 }
 0x1138eec => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01138eed(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1138eed); }
 let mut pc: u32 = 0x1138eed;
 loop { match pc {
 0x1138eed => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ebx = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x8u32); cpu.esi = v; }
  { let v: u8 = ((cpu.eax >> 8) as u8); Cpu::set_low8(&mut cpu.ebx, v); }
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.add32(cpu.edi, 0x2u32); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  if !cpu.zf { cpu.poll(); pc = 0x1138eed; continue; }
  pc = 0x1138f00; continue;
 }
 0x1138f00 => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01138f01(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1138f01); }
 let mut pc: u32 = 0x1138f01;
 loop { match pc {
 0x1138f01 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ebx = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x8u32); cpu.esi = v; }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x2u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.add32(cpu.edi, 0x4u32); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  if !cpu.zf { cpu.poll(); pc = 0x1138f01; continue; }
  pc = 0x1138f16; continue;
 }
 0x1138f16 => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01138f17(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1138f17); }
 let mut pc: u32 = 0x1138f17;
 loop { match pc {
 0x1138f17 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ebx = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x8u32); cpu.esi = v; }
  { let v: u32 = cpu.eax ^ 0x8000u32; cpu.eax = v; }
  { let v: u32 = cpu.ebx ^ 0x8000u32; cpu.ebx = v; }
  { let v: u8 = ((cpu.eax >> 8) as u8); Cpu::set_low8(&mut cpu.ebx, v); }
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.add32(cpu.edi, 0x2u32); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  if !cpu.zf { cpu.poll(); pc = 0x1138f17; continue; }
  pc = 0x1138f35; continue;
 }
 0x1138f35 => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01138f36(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1138f36); }
 let mut pc: u32 = 0x1138f36;
 loop { match pc {
 0x1138f36 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ebx = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x8u32); cpu.esi = v; }
  { let v: u32 = cpu.eax ^ 0x8000u32; cpu.eax = v; }
  { let v: u32 = cpu.ebx ^ 0x8000u32; cpu.ebx = v; }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x2u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.add32(cpu.edi, 0x4u32); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  if !cpu.zf { cpu.poll(); pc = 0x1138f36; continue; }
  pc = 0x1138f56; continue;
 }
 0x1138f56 => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01138f57(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1138f57); }
 let mut pc: u32 = 0x1138f57;
 loop { match pc {
 0x1138f57 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x4u32); cpu.esi = v; }
  { let v: u8 = ((cpu.eax >> 8) as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.add32(cpu.edi, 0x1u32); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  if !cpu.zf { cpu.poll(); pc = 0x1138f57; continue; }
  pc = 0x1138f64; continue;
 }
 0x1138f64 => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01138f65(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1138f65); }
 let mut pc: u32 = 0x1138f65;
 loop { match pc {
 0x1138f65 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x4u32); cpu.esi = v; }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.add32(cpu.edi, 0x2u32); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  if !cpu.zf { cpu.poll(); pc = 0x1138f65; continue; }
  pc = 0x1138f73; continue;
 }
 0x1138f73 => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01138f74(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1138f74); }
 let mut pc: u32 = 0x1138f74;
 loop { match pc {
 0x1138f74 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x4u32); cpu.esi = v; }
  { let v: u32 = cpu.eax ^ 0x8000u32; cpu.eax = v; }
  { let v: u8 = ((cpu.eax >> 8) as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.add32(cpu.edi, 0x1u32); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  if !cpu.zf { cpu.poll(); pc = 0x1138f74; continue; }
  pc = 0x1138f86; continue;
 }
 0x1138f86 => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01138f87(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1138f87); }
 let mut pc: u32 = 0x1138f87;
 loop { match pc {
 0x1138f87 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x4u32); cpu.esi = v; }
  { let v: u32 = cpu.eax ^ 0x8000u32; cpu.eax = v; }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.add32(cpu.edi, 0x2u32); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  if !cpu.zf { cpu.poll(); pc = 0x1138f87; continue; }
  pc = 0x1138f9a; continue;
 }
 0x1138f9a => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01138f9b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1138f9b); }
 let mut pc: u32 = 0x1138f9b;
 loop { match pc {
 0x1138f9b => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ebx = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x8u32); cpu.esi = v; }
  { let v: u8 = ((cpu.ebx >> 8) as u8); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.add32(cpu.edi, 0x2u32); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  if !cpu.zf { cpu.poll(); pc = 0x1138f9b; continue; }
  pc = 0x1138fae; continue;
 }
 0x1138fae => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01138faf(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1138faf); }
 let mut pc: u32 = 0x1138faf;
 loop { match pc {
 0x1138faf => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ebx = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x8u32); cpu.esi = v; }
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0x2u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.add32(cpu.edi, 0x4u32); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  if !cpu.zf { cpu.poll(); pc = 0x1138faf; continue; }
  pc = 0x1138fc4; continue;
 }
 0x1138fc4 => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01138fc5(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1138fc5); }
 let mut pc: u32 = 0x1138fc5;
 loop { match pc {
 0x1138fc5 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ebx = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x8u32); cpu.esi = v; }
  { let v: u32 = cpu.eax ^ 0x8000u32; cpu.eax = v; }
  { let v: u32 = cpu.ebx ^ 0x8000u32; cpu.ebx = v; }
  { let v: u8 = ((cpu.ebx >> 8) as u8); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.add32(cpu.edi, 0x2u32); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  if !cpu.zf { cpu.poll(); pc = 0x1138fc5; continue; }
  pc = 0x1138fe3; continue;
 }
 0x1138fe3 => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01138fe4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1138fe4); }
 let mut pc: u32 = 0x1138fe4;
 loop { match pc {
 0x1138fe4 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ebx = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x8u32); cpu.esi = v; }
  { let v: u32 = cpu.eax ^ 0x8000u32; cpu.eax = v; }
  { let v: u32 = cpu.ebx ^ 0x8000u32; cpu.ebx = v; }
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0x2u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.add32(cpu.edi, 0x4u32); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  if !cpu.zf { cpu.poll(); pc = 0x1138fe4; continue; }
  pc = 0x1139004; continue;
 }
 0x1139004 => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01139005(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1139005); }
 let mut pc: u32 = 0x1139005;
 loop { match pc {
 0x1139005 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x4u32); cpu.esi = v; }
  { cpu.sub32(cpu.eax, 0x7fffu32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x1139021; continue; }
  pc = 0x1139011; continue;
 }
 0x1139011 => {
  { cpu.sub32(cpu.eax, 0xffff8000u32); }
  if (cpu.sf != cpu.of) { pc = 0x1139028; continue; }
  pc = 0x1139018; continue;
 }
 0x1139018 => {
  { let v: u8 = ((cpu.eax >> 8) as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.add32(cpu.edi, 0x1u32); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  if !cpu.zf { cpu.poll(); pc = 0x1139005; continue; }
  pc = 0x1139020; continue;
 }
 0x1139020 => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1139021 => {
  { let v: u32 = 0x7fffu32; cpu.eax = v; }
  cpu.poll(); pc = 0x1139018; continue;
 }
 0x1139028 => {
  { let v: u32 = 0xffff8000u32; cpu.eax = v; }
  cpu.poll(); pc = 0x1139018; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0113902f(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x113902f); }
 let mut pc: u32 = 0x113902f;
 loop { match pc {
 0x113902f => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x4u32); cpu.esi = v; }
  { cpu.sub32(cpu.eax, 0x7fffu32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x113904c; continue; }
  pc = 0x113903b; continue;
 }
 0x113903b => {
  { cpu.sub32(cpu.eax, 0xffff8000u32); }
  if (cpu.sf != cpu.of) { pc = 0x1139053; continue; }
  pc = 0x1139042; continue;
 }
 0x1139042 => {
  { let v: u16 = (cpu.eax as u16); cpu.w16(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.add32(cpu.edi, 0x2u32); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  if !cpu.zf { cpu.poll(); pc = 0x113902f; continue; }
  pc = 0x113904b; continue;
 }
 0x113904b => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x113904c => {
  { let v: u32 = 0x7fffu32; cpu.eax = v; }
  cpu.poll(); pc = 0x1139042; continue;
 }
 0x1139053 => {
  { let v: u32 = 0xffff8000u32; cpu.eax = v; }
  cpu.poll(); pc = 0x1139042; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0113905a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x113905a); }
 let mut pc: u32 = 0x113905a;
 loop { match pc {
 0x113905a => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x4u32); cpu.esi = v; }
  { cpu.sub32(cpu.eax, 0x7fffu32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x113907b; continue; }
  pc = 0x1139066; continue;
 }
 0x1139066 => {
  { cpu.sub32(cpu.eax, 0xffff8000u32); }
  if (cpu.sf != cpu.of) { pc = 0x1139082; continue; }
  pc = 0x113906d; continue;
 }
 0x113906d => {
  { let v: u32 = cpu.eax ^ 0x8000u32; cpu.eax = v; }
  { let v: u8 = ((cpu.eax >> 8) as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.add32(cpu.edi, 0x1u32); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  if !cpu.zf { cpu.poll(); pc = 0x113905a; continue; }
  pc = 0x113907a; continue;
 }
 0x113907a => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x113907b => {
  { let v: u32 = 0x7fffu32; cpu.eax = v; }
  cpu.poll(); pc = 0x113906d; continue;
 }
 0x1139082 => {
  { let v: u32 = 0xffff8000u32; cpu.eax = v; }
  cpu.poll(); pc = 0x113906d; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01139089(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1139089); }
 let mut pc: u32 = 0x1139089;
 loop { match pc {
 0x1139089 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x4u32); cpu.esi = v; }
  { cpu.sub32(cpu.eax, 0x7fffu32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x11390ab; continue; }
  pc = 0x1139095; continue;
 }
 0x1139095 => {
  { cpu.sub32(cpu.eax, 0xffff8000u32); }
  if (cpu.sf != cpu.of) { pc = 0x11390b2; continue; }
  pc = 0x113909c; continue;
 }
 0x113909c => {
  { let v: u32 = cpu.eax ^ 0x8000u32; cpu.eax = v; }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.add32(cpu.edi, 0x2u32); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  if !cpu.zf { cpu.poll(); pc = 0x1139089; continue; }
  pc = 0x11390aa; continue;
 }
 0x11390aa => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11390ab => {
  { let v: u32 = 0x7fffu32; cpu.eax = v; }
  cpu.poll(); pc = 0x113909c; continue;
 }
 0x11390b2 => {
  { let v: u32 = 0xffff8000u32; cpu.eax = v; }
  cpu.poll(); pc = 0x113909c; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_011390b9(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11390b9); }
 let mut pc: u32 = 0x11390b9;
 loop { match pc {
 0x11390b9 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ebx = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x8u32); cpu.esi = v; }
  { cpu.sub32(cpu.eax, 0x7fffu32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x11390eb; continue; }
  pc = 0x11390c8; continue;
 }
 0x11390c8 => {
  { cpu.sub32(cpu.eax, 0xffff8000u32); }
  if (cpu.sf != cpu.of) { pc = 0x11390f2; continue; }
  pc = 0x11390cf; continue;
 }
 0x11390cf => {
  { cpu.sub32(cpu.ebx, 0x7fffu32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x11390f9; continue; }
  pc = 0x11390d7; continue;
 }
 0x11390d7 => {
  { cpu.sub32(cpu.ebx, 0xffff8000u32); }
  if (cpu.sf != cpu.of) { pc = 0x1139100; continue; }
  pc = 0x11390df; continue;
 }
 0x11390df => {
  { let v: u8 = ((cpu.eax >> 8) as u8); Cpu::set_low8(&mut cpu.ebx, v); }
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.add32(cpu.edi, 0x2u32); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  if !cpu.zf { cpu.poll(); pc = 0x11390b9; continue; }
  pc = 0x11390ea; continue;
 }
 0x11390ea => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11390eb => {
  { let v: u32 = 0x7fffu32; cpu.eax = v; }
  cpu.poll(); pc = 0x11390cf; continue;
 }
 0x11390f2 => {
  { let v: u32 = 0xffff8000u32; cpu.eax = v; }
  cpu.poll(); pc = 0x11390cf; continue;
 }
 0x11390f9 => {
  { let v: u32 = 0x7fffu32; cpu.ebx = v; }
  cpu.poll(); pc = 0x11390df; continue;
 }
 0x1139100 => {
  { let v: u32 = 0xffff8000u32; cpu.ebx = v; }
  cpu.poll(); pc = 0x11390df; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01139107(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1139107); }
 let mut pc: u32 = 0x1139107;
 loop { match pc {
 0x1139107 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ebx = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x8u32); cpu.esi = v; }
  { cpu.sub32(cpu.eax, 0x7fffu32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x113913b; continue; }
  pc = 0x1139116; continue;
 }
 0x1139116 => {
  { cpu.sub32(cpu.eax, 0xffff8000u32); }
  if (cpu.sf != cpu.of) { pc = 0x1139142; continue; }
  pc = 0x113911d; continue;
 }
 0x113911d => {
  { cpu.sub32(cpu.ebx, 0x7fffu32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x1139149; continue; }
  pc = 0x1139125; continue;
 }
 0x1139125 => {
  { cpu.sub32(cpu.ebx, 0xffff8000u32); }
  if (cpu.sf != cpu.of) { pc = 0x1139150; continue; }
  pc = 0x113912d; continue;
 }
 0x113912d => {
  { let v: u16 = (cpu.eax as u16); cpu.w16(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x2u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.add32(cpu.edi, 0x4u32); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  if !cpu.zf { cpu.poll(); pc = 0x1139107; continue; }
  pc = 0x113913a; continue;
 }
 0x113913a => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x113913b => {
  { let v: u32 = 0x7fffu32; cpu.eax = v; }
  cpu.poll(); pc = 0x113911d; continue;
 }
 0x1139142 => {
  { let v: u32 = 0xffff8000u32; cpu.eax = v; }
  cpu.poll(); pc = 0x113911d; continue;
 }
 0x1139149 => {
  { let v: u32 = 0x7fffu32; cpu.ebx = v; }
  cpu.poll(); pc = 0x113912d; continue;
 }
 0x1139150 => {
  { let v: u32 = 0xffff8000u32; cpu.ebx = v; }
  cpu.poll(); pc = 0x113912d; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01139157(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1139157); }
 let mut pc: u32 = 0x1139157;
 loop { match pc {
 0x1139157 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ebx = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x8u32); cpu.esi = v; }
  { cpu.sub32(cpu.eax, 0x7fffu32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x1139194; continue; }
  pc = 0x1139166; continue;
 }
 0x1139166 => {
  { cpu.sub32(cpu.eax, 0xffff8000u32); }
  if (cpu.sf != cpu.of) { pc = 0x113919b; continue; }
  pc = 0x113916d; continue;
 }
 0x113916d => {
  { cpu.sub32(cpu.ebx, 0x7fffu32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x11391a2; continue; }
  pc = 0x1139175; continue;
 }
 0x1139175 => {
  { cpu.sub32(cpu.ebx, 0xffff8000u32); }
  if (cpu.sf != cpu.of) { pc = 0x11391a9; continue; }
  pc = 0x113917d; continue;
 }
 0x113917d => {
  { let v: u32 = cpu.eax ^ 0x8000u32; cpu.eax = v; }
  { let v: u32 = cpu.ebx ^ 0x8000u32; cpu.ebx = v; }
  { let v: u8 = ((cpu.eax >> 8) as u8); Cpu::set_low8(&mut cpu.ebx, v); }
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.add32(cpu.edi, 0x2u32); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  if !cpu.zf { cpu.poll(); pc = 0x1139157; continue; }
  pc = 0x1139193; continue;
 }
 0x1139193 => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1139194 => {
  { let v: u32 = 0x7fffu32; cpu.eax = v; }
  cpu.poll(); pc = 0x113916d; continue;
 }
 0x113919b => {
  { let v: u32 = 0xffff8000u32; cpu.eax = v; }
  cpu.poll(); pc = 0x113916d; continue;
 }
 0x11391a2 => {
  { let v: u32 = 0x7fffu32; cpu.ebx = v; }
  cpu.poll(); pc = 0x113917d; continue;
 }
 0x11391a9 => {
  { let v: u32 = 0xffff8000u32; cpu.ebx = v; }
  cpu.poll(); pc = 0x113917d; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_011391b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11391b0); }
 let mut pc: u32 = 0x11391b0;
 loop { match pc {
 0x11391b0 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ebx = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x8u32); cpu.esi = v; }
  { cpu.sub32(cpu.eax, 0x7fffu32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x11391ef; continue; }
  pc = 0x11391bf; continue;
 }
 0x11391bf => {
  { cpu.sub32(cpu.eax, 0xffff8000u32); }
  if (cpu.sf != cpu.of) { pc = 0x11391f6; continue; }
  pc = 0x11391c6; continue;
 }
 0x11391c6 => {
  { cpu.sub32(cpu.ebx, 0x7fffu32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x11391fd; continue; }
  pc = 0x11391ce; continue;
 }
 0x11391ce => {
  { cpu.sub32(cpu.ebx, 0xffff8000u32); }
  if (cpu.sf != cpu.of) { pc = 0x1139204; continue; }
  pc = 0x11391d6; continue;
 }
 0x11391d6 => {
  { let v: u32 = cpu.eax ^ 0x8000u32; cpu.eax = v; }
  { let v: u32 = cpu.ebx ^ 0x8000u32; cpu.ebx = v; }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x2u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.add32(cpu.edi, 0x4u32); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  if !cpu.zf { cpu.poll(); pc = 0x11391b0; continue; }
  pc = 0x11391ee; continue;
 }
 0x11391ee => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11391ef => {
  { let v: u32 = 0x7fffu32; cpu.eax = v; }
  cpu.poll(); pc = 0x11391c6; continue;
 }
 0x11391f6 => {
  { let v: u32 = 0xffff8000u32; cpu.eax = v; }
  cpu.poll(); pc = 0x11391c6; continue;
 }
 0x11391fd => {
  { let v: u32 = 0x7fffu32; cpu.ebx = v; }
  cpu.poll(); pc = 0x11391d6; continue;
 }
 0x1139204 => {
  { let v: u32 = 0xffff8000u32; cpu.ebx = v; }
  cpu.poll(); pc = 0x11391d6; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0113920b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x113920b); }
 let mut pc: u32 = 0x113920b;
 loop { match pc {
 0x113920b => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x4u32); cpu.esi = v; }
  { cpu.sub32(cpu.eax, 0x7fffu32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x1139227; continue; }
  pc = 0x1139217; continue;
 }
 0x1139217 => {
  { cpu.sub32(cpu.eax, 0xffff8000u32); }
  if (cpu.sf != cpu.of) { pc = 0x113922e; continue; }
  pc = 0x113921e; continue;
 }
 0x113921e => {
  { let v: u8 = ((cpu.eax >> 8) as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.add32(cpu.edi, 0x1u32); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  if !cpu.zf { cpu.poll(); pc = 0x113920b; continue; }
  pc = 0x1139226; continue;
 }
 0x1139226 => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1139227 => {
  { let v: u32 = 0x7fffu32; cpu.eax = v; }
  cpu.poll(); pc = 0x113921e; continue;
 }
 0x113922e => {
  { let v: u32 = 0xffff8000u32; cpu.eax = v; }
  cpu.poll(); pc = 0x113921e; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01139235(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1139235); }
 let mut pc: u32 = 0x1139235;
 loop { match pc {
 0x1139235 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x4u32); cpu.esi = v; }
  { cpu.sub32(cpu.eax, 0x7fffu32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x1139252; continue; }
  pc = 0x1139241; continue;
 }
 0x1139241 => {
  { cpu.sub32(cpu.eax, 0xffff8000u32); }
  if (cpu.sf != cpu.of) { pc = 0x1139259; continue; }
  pc = 0x1139248; continue;
 }
 0x1139248 => {
  { let v: u16 = (cpu.eax as u16); cpu.w16(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.add32(cpu.edi, 0x2u32); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  if !cpu.zf { cpu.poll(); pc = 0x1139235; continue; }
  pc = 0x1139251; continue;
 }
 0x1139251 => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1139252 => {
  { let v: u32 = 0x7fffu32; cpu.eax = v; }
  cpu.poll(); pc = 0x1139248; continue;
 }
 0x1139259 => {
  { let v: u32 = 0xffff8000u32; cpu.eax = v; }
  cpu.poll(); pc = 0x1139248; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01139260(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1139260); }
 let mut pc: u32 = 0x1139260;
 loop { match pc {
 0x1139260 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x4u32); cpu.esi = v; }
  { cpu.sub32(cpu.eax, 0x7fffu32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x1139281; continue; }
  pc = 0x113926c; continue;
 }
 0x113926c => {
  { cpu.sub32(cpu.eax, 0xffff8000u32); }
  if (cpu.sf != cpu.of) { pc = 0x1139288; continue; }
  pc = 0x1139273; continue;
 }
 0x1139273 => {
  { let v: u32 = cpu.eax ^ 0x8000u32; cpu.eax = v; }
  { let v: u8 = ((cpu.eax >> 8) as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.add32(cpu.edi, 0x1u32); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  if !cpu.zf { cpu.poll(); pc = 0x1139260; continue; }
  pc = 0x1139280; continue;
 }
 0x1139280 => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1139281 => {
  { let v: u32 = 0x7fffu32; cpu.eax = v; }
  cpu.poll(); pc = 0x1139273; continue;
 }
 0x1139288 => {
  { let v: u32 = 0xffff8000u32; cpu.eax = v; }
  cpu.poll(); pc = 0x1139273; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0113928f(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x113928f); }
 let mut pc: u32 = 0x113928f;
 loop { match pc {
 0x113928f => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x4u32); cpu.esi = v; }
  { cpu.sub32(cpu.eax, 0x7fffu32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x11392b1; continue; }
  pc = 0x113929b; continue;
 }
 0x113929b => {
  { cpu.sub32(cpu.eax, 0xffff8000u32); }
  if (cpu.sf != cpu.of) { pc = 0x11392b8; continue; }
  pc = 0x11392a2; continue;
 }
 0x11392a2 => {
  { let v: u32 = cpu.eax ^ 0x8000u32; cpu.eax = v; }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.add32(cpu.edi, 0x2u32); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  if !cpu.zf { cpu.poll(); pc = 0x113928f; continue; }
  pc = 0x11392b0; continue;
 }
 0x11392b0 => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11392b1 => {
  { let v: u32 = 0x7fffu32; cpu.eax = v; }
  cpu.poll(); pc = 0x11392a2; continue;
 }
 0x11392b8 => {
  { let v: u32 = 0xffff8000u32; cpu.eax = v; }
  cpu.poll(); pc = 0x11392a2; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_011392bf(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11392bf); }
 let mut pc: u32 = 0x11392bf;
 loop { match pc {
 0x11392bf => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ebx = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x8u32); cpu.esi = v; }
  { cpu.sub32(cpu.eax, 0x7fffu32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x11392f1; continue; }
  pc = 0x11392ce; continue;
 }
 0x11392ce => {
  { cpu.sub32(cpu.eax, 0xffff8000u32); }
  if (cpu.sf != cpu.of) { pc = 0x11392f8; continue; }
  pc = 0x11392d5; continue;
 }
 0x11392d5 => {
  { cpu.sub32(cpu.ebx, 0x7fffu32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x11392ff; continue; }
  pc = 0x11392dd; continue;
 }
 0x11392dd => {
  { cpu.sub32(cpu.ebx, 0xffff8000u32); }
  if (cpu.sf != cpu.of) { pc = 0x1139306; continue; }
  pc = 0x11392e5; continue;
 }
 0x11392e5 => {
  { let v: u8 = ((cpu.ebx >> 8) as u8); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.add32(cpu.edi, 0x2u32); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  if !cpu.zf { cpu.poll(); pc = 0x11392bf; continue; }
  pc = 0x11392f0; continue;
 }
 0x11392f0 => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11392f1 => {
  { let v: u32 = 0x7fffu32; cpu.eax = v; }
  cpu.poll(); pc = 0x11392d5; continue;
 }
 0x11392f8 => {
  { let v: u32 = 0xffff8000u32; cpu.eax = v; }
  cpu.poll(); pc = 0x11392d5; continue;
 }
 0x11392ff => {
  { let v: u32 = 0x7fffu32; cpu.ebx = v; }
  cpu.poll(); pc = 0x11392e5; continue;
 }
 0x1139306 => {
  { let v: u32 = 0xffff8000u32; cpu.ebx = v; }
  cpu.poll(); pc = 0x11392e5; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0113930d(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x113930d); }
 let mut pc: u32 = 0x113930d;
 loop { match pc {
 0x113930d => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ebx = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x8u32); cpu.esi = v; }
  { cpu.sub32(cpu.eax, 0x7fffu32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x1139341; continue; }
  pc = 0x113931c; continue;
 }
 0x113931c => {
  { cpu.sub32(cpu.eax, 0xffff8000u32); }
  if (cpu.sf != cpu.of) { pc = 0x1139348; continue; }
  pc = 0x1139323; continue;
 }
 0x1139323 => {
  { cpu.sub32(cpu.ebx, 0x7fffu32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x113934f; continue; }
  pc = 0x113932b; continue;
 }
 0x113932b => {
  { cpu.sub32(cpu.ebx, 0xffff8000u32); }
  if (cpu.sf != cpu.of) { pc = 0x1139356; continue; }
  pc = 0x1139333; continue;
 }
 0x1139333 => {
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0x2u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.add32(cpu.edi, 0x4u32); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  if !cpu.zf { cpu.poll(); pc = 0x113930d; continue; }
  pc = 0x1139340; continue;
 }
 0x1139340 => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1139341 => {
  { let v: u32 = 0x7fffu32; cpu.eax = v; }
  cpu.poll(); pc = 0x1139323; continue;
 }
 0x1139348 => {
  { let v: u32 = 0xffff8000u32; cpu.eax = v; }
  cpu.poll(); pc = 0x1139323; continue;
 }
 0x113934f => {
  { let v: u32 = 0x7fffu32; cpu.ebx = v; }
  cpu.poll(); pc = 0x1139333; continue;
 }
 0x1139356 => {
  { let v: u32 = 0xffff8000u32; cpu.ebx = v; }
  cpu.poll(); pc = 0x1139333; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0113935d(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x113935d); }
 let mut pc: u32 = 0x113935d;
 loop { match pc {
 0x113935d => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ebx = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x8u32); cpu.esi = v; }
  { cpu.sub32(cpu.eax, 0x7fffu32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x113939a; continue; }
  pc = 0x113936c; continue;
 }
 0x113936c => {
  { cpu.sub32(cpu.eax, 0xffff8000u32); }
  if (cpu.sf != cpu.of) { pc = 0x11393a1; continue; }
  pc = 0x1139373; continue;
 }
 0x1139373 => {
  { cpu.sub32(cpu.ebx, 0x7fffu32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x11393a8; continue; }
  pc = 0x113937b; continue;
 }
 0x113937b => {
  { cpu.sub32(cpu.ebx, 0xffff8000u32); }
  if (cpu.sf != cpu.of) { pc = 0x11393af; continue; }
  pc = 0x1139383; continue;
 }
 0x1139383 => {
  { let v: u32 = cpu.eax ^ 0x8000u32; cpu.eax = v; }
  { let v: u32 = cpu.ebx ^ 0x8000u32; cpu.ebx = v; }
  { let v: u8 = ((cpu.ebx >> 8) as u8); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.add32(cpu.edi, 0x2u32); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  if !cpu.zf { cpu.poll(); pc = 0x113935d; continue; }
  pc = 0x1139399; continue;
 }
 0x1139399 => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x113939a => {
  { let v: u32 = 0x7fffu32; cpu.eax = v; }
  cpu.poll(); pc = 0x1139373; continue;
 }
 0x11393a1 => {
  { let v: u32 = 0xffff8000u32; cpu.eax = v; }
  cpu.poll(); pc = 0x1139373; continue;
 }
 0x11393a8 => {
  { let v: u32 = 0x7fffu32; cpu.ebx = v; }
  cpu.poll(); pc = 0x1139383; continue;
 }
 0x11393af => {
  { let v: u32 = 0xffff8000u32; cpu.ebx = v; }
  cpu.poll(); pc = 0x1139383; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_011393b6(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11393b6); }
 let mut pc: u32 = 0x11393b6;
 loop { match pc {
 0x11393b6 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ebx = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x8u32); cpu.esi = v; }
  { cpu.sub32(cpu.eax, 0x7fffu32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x11393f5; continue; }
  pc = 0x11393c5; continue;
 }
 0x11393c5 => {
  { cpu.sub32(cpu.eax, 0xffff8000u32); }
  if (cpu.sf != cpu.of) { pc = 0x11393fc; continue; }
  pc = 0x11393cc; continue;
 }
 0x11393cc => {
  { cpu.sub32(cpu.ebx, 0x7fffu32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x1139403; continue; }
  pc = 0x11393d4; continue;
 }
 0x11393d4 => {
  { cpu.sub32(cpu.ebx, 0xffff8000u32); }
  if (cpu.sf != cpu.of) { pc = 0x113940a; continue; }
  pc = 0x11393dc; continue;
 }
 0x11393dc => {
  { let v: u32 = cpu.eax ^ 0x8000u32; cpu.eax = v; }
  { let v: u32 = cpu.ebx ^ 0x8000u32; cpu.ebx = v; }
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0x2u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.add32(cpu.edi, 0x4u32); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  if !cpu.zf { cpu.poll(); pc = 0x11393b6; continue; }
  pc = 0x11393f4; continue;
 }
 0x11393f4 => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11393f5 => {
  { let v: u32 = 0x7fffu32; cpu.eax = v; }
  cpu.poll(); pc = 0x11393cc; continue;
 }
 0x11393fc => {
  { let v: u32 = 0xffff8000u32; cpu.eax = v; }
  cpu.poll(); pc = 0x11393cc; continue;
 }
 0x1139403 => {
  { let v: u32 = 0x7fffu32; cpu.ebx = v; }
  cpu.poll(); pc = 0x11393dc; continue;
 }
 0x113940a => {
  { let v: u32 = 0xffff8000u32; cpu.ebx = v; }
  cpu.poll(); pc = 0x11393dc; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
