#![allow(warnings)]
use recomp_runtime::Cpu;
use super::*;

pub fn f_0113ceff(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x113ceff); }
 let mut pc: u32 = 0x113ceff;
 loop { match pc {
 0x113ceff => {
  { let v: u32 = cpu.esp.wrapping_sub(0x2cu32); cpu.esp = v; }
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf80(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x113cf0e); f_0113c94c(cpu); if cpu.returned_to != 0x113cf0e { return; }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0113cf12(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x113cf12); }
 let mut pc: u32 = 0x113cf12;
 loop { match pc {
 0x113cf12 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x2cu32); cpu.esp = v; }
  { let v = cpu.st(0); cpu.wf80(0xcu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x113cf21); f_0113c94c(cpu); if cpu.returned_to != 0x113cf21 { return; }
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0113cf84(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x113cf84); }
 let mut pc: u32 = 0x113cf84;
 loop { match pc {
 0x113cf84 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax & 0x7ff00000u32; cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x7ff00000u32); }
  if cpu.zf { pc = 0x113cfc8; continue; }
  pc = 0x113cf95; continue;
 }
 0x113cf95 => {
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { let v: u32 = cpu.and32(cpu.eax, 0x3800u32); cpu.eax = v; }
  if cpu.zf { pc = 0x113cfab; continue; }
  pc = 0x113cf9e; continue;
 }
 0x113cf9e => {
  { let v = cpu.rf64(0x8u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  cpu.push(0x113cfa7); f_0113ceff(cpu); if cpu.returned_to != 0x113cfa7 { return; }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 0x113cfab => {
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf64(0x14u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  cpu.push(0x113cfbc); f_0113ceff(cpu); if cpu.returned_to != 0x113cfbc { return; }
  { let v = cpu.rf80(0x0u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 0x113cfc8 => {
  { let v = cpu.st(0) / cpu.rf64(0x8u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(12);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0113cfd0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x113cfd0); }
 let mut pc: u32 = 0x113cfd0;
 loop { match pc {
 0x113cfd0 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax & 0x7f800000u32; cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x7f800000u32); }
  if cpu.zf { pc = 0x113d014; continue; }
  pc = 0x113cfe1; continue;
 }
 0x113cfe1 => {
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { let v: u32 = cpu.and32(cpu.eax, 0x3800u32); cpu.eax = v; }
  if cpu.zf { pc = 0x113cff7; continue; }
  pc = 0x113cfea; continue;
 }
 0x113cfea => {
  { let v = cpu.rf32(0x8u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  cpu.push(0x113cff3); f_0113cf12(cpu); if cpu.returned_to != 0x113cff3 { return; }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x113cff7 => {
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = cpu.rf32(0x14u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  cpu.push(0x113d008); f_0113cf12(cpu); if cpu.returned_to != 0x113d008 { return; }
  { let v = cpu.rf80(0x0u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 0x113d014 => {
  { let v = cpu.rf32(0x8u32.wrapping_add(cpu.esp)) / cpu.st(0); cpu.set_st(0, v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(8);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0113d08c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x113d08c); }
 let mut pc: u32 = 0x113d08c;
 loop { match pc {
 0x113d08c => {
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u16 = cpu.r16(0x11899e8u32); Cpu::set_low16(&mut cpu.eax, v); }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0x1190424u32, v); }
  cpu.push(0x113d0a1); f_01119d59(cpu); if cpu.returned_to != 0x113d0a1 { return; }
  { let v: u32 = 0xcu32.wrapping_add(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0113d0a7(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x113d0a7); }
 let mut pc: u32 = 0x113d0a7;
 loop { match pc {
 0x113d0a7 => {
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x113d0b0); f_0111889d(cpu); if cpu.returned_to != 0x113d0b0 { return; }
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.esp = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0113d0b5(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x113d0b5); }
 let mut pc: u32 = 0x113d0b5;
 loop { match pc {
 0x113d0b5 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x113d0bb); f_0111650b(cpu); if cpu.returned_to != 0x113d0bb { return; }
  cpu.unimplemented(0x113d0bb, "Int3");
  cpu.unimplemented(0x113d0bc, "Hlt");
  f_0113d0bd(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0113d0bd(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x113d0bd); }
 let mut pc: u32 = 0x113d0bd;
 loop { match pc {
 0x113d0bd => {
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x113d0c5); f_0112c2b0(cpu); if cpu.returned_to != 0x113d0c5 { return; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0113d0c9(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x113d0c9); }
 let mut pc: u32 = 0x113d0c9;
 loop { match pc {
 0x113d0c9 => {
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x113d0d2); f_01118338(cpu); if cpu.returned_to != 0x113d0d2 { return; }
  { let v: u32 = 0xcu32.wrapping_add(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0113d0d8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x113d0d8); }
 let mut pc: u32 = 0x113d0d8;
 loop { match pc {
 0x113d0d8 => {
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x113d0e0); f_01113b5a(cpu); if cpu.returned_to != 0x113d0e0 { return; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0113d0e4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x113d0e4); }
 let mut pc: u32 = 0x113d0e4;
 loop { match pc {
 0x113d0e4 => {
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x113d0ec); f_0112c303(cpu); if cpu.returned_to != 0x113d0ec { return; }
  { let v: u32 = cpu.pop(); cpu.edx = v; }
  { let v: u32 = cpu.pop(); cpu.edx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0113d0f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x113d0f0); }
 let mut pc: u32 = 0x113d0f0;
 loop { match pc {
 0x113d0f0 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.push(cpu.segments[0] as u32); }
  { cpu.push(cpu.segments[4] as u32); }
  { let v = cpu.ebp; cpu.push(v); }
  { cpu.sub32(cpu.r32(0x1190350u32), 0x0u32); }
  if !cpu.zf { pc = 0x113d1c5; continue; }
  pc = 0x113d104; continue;
 }
 0x113d104 => {
  { let v = cpu.r16(0x1189a11u32); cpu.set_segment(4, v as u16); }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u8 = (cpu.edx as u8) ^ (cpu.edx as u8); Cpu::set_low8(&mut cpu.edx, v); }
  { let v: u32 = (cpu.segments[4] as u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x1189a0du32); cpu.ebp = v; }
  { let v = cpu.eax; cpu.set_segment(0, v as u16); }
  { let v: u32 = cpu.ebp; cpu.eax = v; }
  pc = 0x113d11a; continue;
 }
 0x113d11a => {
  { cpu.sub8((cpu.edx as u8), cpu.r8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.bases[0]))); }
  if cpu.zf { pc = 0x113d132; continue; }
  pc = 0x113d11f; continue;
 }
 0x113d11f => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.bases[0])); Cpu::set_low8(&mut cpu.ecx, v); }
  { let v: u32 = 0x1u32.wrapping_add(cpu.eax); cpu.ebx = v; }
  { cpu.sub8((cpu.edx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x113d12d; continue; }
  pc = 0x113d129; continue;
 }
 0x113d129 => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.poll(); pc = 0x113d11f; continue;
 }
 0x113d12d => {
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.poll(); pc = 0x113d11a; continue;
 }
 0x113d132 => {
  { let v: u32 = cpu.sub32(cpu.eax, cpu.ebp); cpu.eax = v; }
  if !cpu.zf { pc = 0x113d13b; continue; }
  pc = 0x113d136; continue;
 }
 0x113d136 => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  pc = 0x113d13b; continue;
 }
 0x113d13b => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x113d141); f_0111724f(cpu); if cpu.returned_to != 0x113d141 { return; }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x113d1c5; continue; }
  pc = 0x113d150; continue;
 }
 0x113d150 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 2u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.eax); cpu.esi = v; }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x113d160); f_0111724f(cpu); if cpu.returned_to != 0x113d160 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x113d1bc; continue; }
  pc = 0x113d167; continue;
 }
 0x113d167 => {
  { let v: u32 = cpu.eax; cpu.w32(0x1190350u32, v); }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u32 = (cpu.segments[4] as u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v = cpu.eax; cpu.set_segment(0, v as u16); }
  { let v: u32 = cpu.ebp; cpu.eax = v; }
  pc = 0x113d176; continue;
 }
 0x113d176 => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.bases[0])), 0x0u8); }
  if cpu.zf { pc = 0x113d196; continue; }
  pc = 0x113d17c; continue;
 }
 0x113d17c => {
  { let v: u32 = cpu.r32(0x1190350u32); cpu.edx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.edx.wrapping_mul(1)), v); }
  pc = 0x113d185; continue;
 }
 0x113d185 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.bases[0])); Cpu::set_low8(&mut cpu.edx, v); }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { cpu.and8((cpu.edx as u8), (cpu.edx as u8)); }
  if !cpu.zf { cpu.poll(); pc = 0x113d185; continue; }
  pc = 0x113d190; continue;
 }
 0x113d190 => {
  { let v: u32 = cpu.ecx.wrapping_add(0x4u32); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  cpu.poll(); pc = 0x113d176; continue;
 }
 0x113d196 => {
  { let v: u32 = cpu.r32(0x1190350u32); cpu.edx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.edx.wrapping_mul(1)), v); }
  { let v: u32 = cpu.ecx.wrapping_add(0x4u32); cpu.ecx = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = cpu.edx.wrapping_add(cpu.ecx); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.edx; cpu.w32(0x1190354u32, v); }
  cpu.push(0x113d1b7); f_01106880(cpu); if cpu.returned_to != 0x113d1b7 { return; }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  pc = 0x113d1c5; continue;
 }
 0x113d1bc => {
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x113d1c2); f_011167ef(cpu); if cpu.returned_to != 0x113d1c2 { return; }
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  pc = 0x113d1c5; continue;
 }
 0x113d1c5 => {
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v = cpu.pop(); cpu.set_segment(4, v as u16); }
  { let v = cpu.pop(); cpu.set_segment(0, v as u16); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0113d244(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x113d244); }
 let mut pc: u32 = 0x113d244;
 loop { match pc {
 0x113d244 => {
  { let v = 0xffffffffu32; cpu.push(v); }
  cpu.push(0x113d24b); f_0113d24f(cpu); if cpu.returned_to != 0x113d24b { return; }
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0113d24f(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x113d24f); }
 let mut pc: u32 = 0x113d24f;
 loop { match pc {
 0x113d24f => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x127a770u32); cpu.ebx = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  pc = 0x113d27c; continue;
 }
 0x113d260 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.and32(cpu.r32(0xcu32.wrapping_add(cpu.eax)), cpu.edi); }
  if cpu.zf { pc = 0x113d27a; continue; }
  pc = 0x113d268; continue;
 }
 0x113d268 => {
  { let v: u8 = cpu.r8(0xdu32.wrapping_add(cpu.eax)); Cpu::set_low8(&mut cpu.edx, v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { cpu.and8((cpu.edx as u8), 0x10u8); }
  if cpu.zf { pc = 0x113d27a; continue; }
  pc = 0x113d271; continue;
 }
 0x113d271 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x113d277); f_0112dc4c(cpu); if cpu.returned_to != 0x113d277 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x113d27a; continue;
 }
 0x113d27a => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ebx = v; }
  pc = 0x113d27c; continue;
 }
 0x113d27c => {
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if !cpu.zf { cpu.poll(); pc = 0x113d260; continue; }
  pc = 0x113d280; continue;
 }
 0x113d280 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0113d286(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x113d286); }
 let mut pc: u32 = 0x113d286;
 loop { match pc {
 0x113d286 => {
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x113d28d); f_0113d38a(cpu); if cpu.returned_to != 0x113d28d { return; }
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0113d291(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x113d291); }
 let mut pc: u32 = 0x113d291;
 loop { match pc {
 0x113d291 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x1191430u32); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.edx, 0x1u32); }
  if cpu.zf { pc = 0x113d2c1; continue; }
  pc = 0x113d2a3; continue;
 }
 0x113d2a3 => {
  { cpu.sub32(cpu.edx, 0x2u32); }
  if cpu.zf { pc = 0x113d2c1; continue; }
  pc = 0x113d2a8; continue;
 }
 0x113d2a8 => {
  { cpu.sub32(cpu.edx, 0x3u32); }
  if cpu.zf { pc = 0x113d2c1; continue; }
  pc = 0x113d2ad; continue;
 }
 0x113d2ad => {
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x2u32; cpu.esi = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.w32(0x1191430u32, v); }
  let t = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.push(0x113d2be); cpu.call(t); if cpu.returned_to != 0x113d2be { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x113d2c1; continue;
 }
 0x113d2c1 => {
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0113d2c6(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x113d2c6); }
 let mut pc: u32 = 0x113d2c6;
 loop { match pc {
 0x113d2c6 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { cpu.sub32(cpu.esi, 0x1u32); }
  if (cpu.sf != cpu.of) { pc = 0x113d2da; continue; }
  pc = 0x113d2d5; continue;
 }
 0x113d2d5 => {
  { cpu.sub32(cpu.esi, 0xcu32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x113d2ec; continue; }
  pc = 0x113d2da; continue;
 }
 0x113d2da => {
  { let v = 0x9u32; cpu.push(v); }
  cpu.push(0x113d2e1); f_0111c507(cpu); if cpu.returned_to != 0x113d2e1 { return; }
  { let v: u32 = 0x3u32; cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x113d2ec => {
  { let v: u32 = 0x113d286u32; cpu.w32(0x118ca90u32, v); }
  { cpu.sub32(cpu.esi, 0x4u32); }
  if !cpu.zf { pc = 0x113d313; continue; }
  pc = 0x113d2fb; continue;
 }
 0x113d2fb => {
  { cpu.sub32(cpu.ebx, 0x2u32); }
  if !cpu.zf { pc = 0x113d307; continue; }
  pc = 0x113d300; continue;
 }
 0x113d300 => {
  cpu.push(0x113d305); f_0113b3a9(cpu); if cpu.returned_to != 0x113d305 { return; }
  pc = 0x113d343; continue;
 }
 0x113d307 => {
  { cpu.sub32(cpu.ebx, 0x3u32); }
  if cpu.zf { pc = 0x113d343; continue; }
  pc = 0x113d30c; continue;
 }
 0x113d30c => {
  cpu.push(0x113d311); f_0113b593(cpu); if cpu.returned_to != 0x113d311 { return; }
  pc = 0x113d343; continue;
 }
 0x113d313 => {
  { cpu.sub32(cpu.esi, 0x7u32); }
  if !cpu.zf { pc = 0x113d330; continue; }
  pc = 0x113d318; continue;
 }
 0x113d318 => {
  { cpu.sub32(cpu.ebx, 0x2u32); }
  if !cpu.zf { pc = 0x113d324; continue; }
  pc = 0x113d31d; continue;
 }
 0x113d31d => {
  cpu.push(0x113d322); f_0113b55d(cpu); if cpu.returned_to != 0x113d322 { return; }
  pc = 0x113d343; continue;
 }
 0x113d324 => {
  { cpu.sub32(cpu.ebx, 0x3u32); }
  if cpu.zf { pc = 0x113d343; continue; }
  pc = 0x113d329; continue;
 }
 0x113d329 => {
  cpu.push(0x113d32e); f_0113b6a7(cpu); if cpu.returned_to != 0x113d32e { return; }
  pc = 0x113d343; continue;
 }
 0x113d330 => {
  { cpu.sub32(cpu.esi, 0x2u32); }
  if !cpu.zf { pc = 0x113d343; continue; }
  pc = 0x113d335; continue;
 }
 0x113d335 => {
  { cpu.sub32(cpu.ebx, cpu.esi); }
  if cpu.zf { pc = 0x113d343; continue; }
  pc = 0x113d339; continue;
 }
 0x113d339 => {
  { cpu.sub32(cpu.ebx, 0x3u32); }
  if cpu.zf { pc = 0x113d343; continue; }
  pc = 0x113d33e; continue;
 }
 0x113d33e => {
  cpu.push(0x113d343); f_0113e093(cpu); if cpu.returned_to != 0x113d343 { return; }
  pc = 0x113d343; continue;
 }
 0x113d343 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x1191428u32.wrapping_add(cpu.esi.wrapping_mul(4))); cpu.esi = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x1191428u32.wrapping_add(cpu.eax.wrapping_mul(4)), v); }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0113d35a(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x113d35a); } r_0113d35a(cpu, 0x113d35a); }
pub fn f_0113d38a(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x113d38a); } r_0113d35a(cpu, 0x113d38a); }
fn r_0113d35a(cpu: &mut Cpu, start: u32) {
 let mut pc: u32 = start;
 loop { match pc {
 0x113d35a => {
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  { let v: u32 = cpu.rcl32(cpu.r32(0x0u32.wrapping_add(cpu.ebx)), (cpu.ecx & 0xff)); cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x230113d3u32.wrapping_add(cpu.esi)).wrapping_add(cpu.esi); cpu.w32(0x230113d3u32.wrapping_add(cpu.esi), v); }
  cpu.unimplemented(0x113d363, "Aam");
  { let v: u32 = cpu.add32(cpu.esp, cpu.edx); cpu.esp = v; }
  { let v: u32 = cpu.rcl32(cpu.r32(0x0u32.wrapping_add(cpu.ebx)), (cpu.ecx & 0xff)); cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)).wrapping_add(cpu.esp); cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  cpu.unimplemented(0x113d36b, "Aam");
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)).wrapping_add(cpu.esp); cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  cpu.unimplemented(0x113d36f, "Aam");
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  cpu.unimplemented(0x113d373, "Aam");
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)).wrapping_add(cpu.esp); cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  cpu.unimplemented(0x113d377, "Aam");
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)).wrapping_add(cpu.esp); cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  cpu.unimplemented(0x113d37b, "Aam");
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)).wrapping_add(cpu.esp); cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  cpu.unimplemented(0x113d37f, "Aam");
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)).wrapping_add(cpu.esp); cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  cpu.unimplemented(0x113d383, "Aam");
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)).wrapping_add(cpu.esp); cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  cpu.unimplemented(0x113d387, "Aam");
  { let v: u32 = cpu.r32(0x57u32.wrapping_add(cpu.ebx)).wrapping_add(cpu.edx); cpu.w32(0x57u32.wrapping_add(cpu.ebx), v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 2u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x1191428u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0xffffffffu32.wrapping_add(cpu.ebx); cpu.edx = v; }
  { cpu.sub32(cpu.edx, 0xbu32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x113d444; continue; }
  pc = 0x113d3ae; continue;
 }
 0x113d38a => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 2u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x1191428u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0xffffffffu32.wrapping_add(cpu.ebx); cpu.edx = v; }
  { cpu.sub32(cpu.edx, 0xbu32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x113d444; continue; }
  pc = 0x113d3ae; continue;
 }
 0x113d3ae => {
  cpu.poll(); pc = cpu.r32(0x113d35au32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x113d3b6 => {
  { let v: u32 = 0x8cu32; cpu.eax = v; }
  cpu.push(0x113d3c0); f_0113d291(cpu); if cpu.returned_to != 0x113d3c0 { return; }
  pc = 0x113d3c0; continue;
 }
 0x113d3c0 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x113d3c2; continue;
 }
 0x113d3c2 => {
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x113d3c9 => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.esp)), 0x2u32); }
  if !cpu.zf { pc = 0x113d3d4; continue; }
  pc = 0x113d3cf; continue;
 }
 0x113d3cf => {
  cpu.push(0x113d3d4); f_0112ac55(cpu); if cpu.returned_to != 0x113d3d4 { return; }
  pc = 0x113d3d4; continue;
 }
 0x113d3d4 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { cpu.sub32(cpu.edi, 0x1u32); }
  if cpu.zf { cpu.poll(); pc = 0x113d3c0; continue; }
  pc = 0x113d3dc; continue;
 }
 0x113d3dc => {
  { cpu.sub32(cpu.edi, 0x2u32); }
  if cpu.zf { cpu.poll(); pc = 0x113d3c0; continue; }
  pc = 0x113d3e1; continue;
 }
 0x113d3e1 => {
  { cpu.sub32(cpu.edi, 0x3u32); }
  if cpu.zf { cpu.poll(); pc = 0x113d3c0; continue; }
  pc = 0x113d3e6; continue;
 }
 0x113d3e6 => {
  { let v: u32 = 0x2u32; cpu.w32(0x1191428u32.wrapping_add(cpu.ebx.wrapping_mul(4)), v); }
  cpu.push(0x113d3f6); f_0113b3a9(cpu); if cpu.returned_to != 0x113d3f6 { return; }
  pc = 0x113d3f6; continue;
 }
 0x113d3f6 => {
  { let v = cpu.ebx; cpu.push(v); }
  pc = 0x113d3f7; continue;
 }
 0x113d3f7 => {
  let t = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.push(0x113d3fb); cpu.call(t); if cpu.returned_to != 0x113d3fb { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  cpu.poll(); pc = 0x113d3c0; continue;
 }
 0x113d400 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { cpu.sub32(cpu.edx, 0x1u32); }
  if cpu.zf { cpu.poll(); pc = 0x113d3c0; continue; }
  pc = 0x113d408; continue;
 }
 0x113d408 => {
  { cpu.sub32(cpu.edx, 0x2u32); }
  if cpu.zf { cpu.poll(); pc = 0x113d3c0; continue; }
  pc = 0x113d40d; continue;
 }
 0x113d40d => {
  { cpu.sub32(cpu.edx, 0x3u32); }
  if cpu.zf { cpu.poll(); pc = 0x113d3c0; continue; }
  pc = 0x113d412; continue;
 }
 0x113d412 => {
  { let v: u32 = 0x2u32; cpu.w32(0x1191428u32.wrapping_add(cpu.eax), v); }
  cpu.push(0x113d421); f_0113b55d(cpu); if cpu.returned_to != 0x113d421 { return; }
  cpu.poll(); pc = 0x113d3f6; continue;
 }
 0x113d423 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  { cpu.sub32(cpu.ebp, 0x1u32); }
  if cpu.zf { cpu.poll(); pc = 0x113d3c0; continue; }
  pc = 0x113d42b; continue;
 }
 0x113d42b => {
  { cpu.sub32(cpu.ebp, 0x2u32); }
  if cpu.zf { cpu.poll(); pc = 0x113d3c0; continue; }
  pc = 0x113d430; continue;
 }
 0x113d430 => {
  { cpu.sub32(cpu.ebp, 0x3u32); }
  if cpu.zf { cpu.poll(); pc = 0x113d3c0; continue; }
  pc = 0x113d435; continue;
 }
 0x113d435 => {
  { let v: u32 = 0x2u32; cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x1191428u32.wrapping_add(cpu.ebx.wrapping_mul(4)), v); }
  cpu.poll(); pc = 0x113d3f7; continue;
 }
 0x113d444 => {
  { let v: u32 = 0xffffffffu32; cpu.eax = v; }
  cpu.poll(); pc = 0x113d3c2; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0113d44e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x113d44e); }
 let mut pc: u32 = 0x113d44e;
 loop { match pc {
 0x113d44e => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let a = cpu.r32(0x28u32.wrapping_add(cpu.ebp)); let b = cpu.ecx; { let v: u32 = b; cpu.w32(0x28u32.wrapping_add(cpu.ebp), v); } { let v: u32 = a; cpu.ecx = v; } }
  { let a = cpu.r32(0x2cu32.wrapping_add(cpu.ebp)); let b = cpu.eax; { let v: u32 = b; cpu.w32(0x2cu32.wrapping_add(cpu.ebp), v); } { let v: u32 = a; cpu.eax = v; } }
  { let v = cpu.pop(); cpu.set_segment(5, v as u16); }
  { let v = cpu.pop(); cpu.set_segment(4, v as u16); }
  { let v = cpu.pop(); cpu.set_segment(0, v as u16); }
  { let v = cpu.pop(); cpu.set_segment(3, v as u16); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.edx = v; }
  cpu.returned_to = cpu.pop(); cpu.pop(); cpu.esp = cpu.esp.wrapping_add(0); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0113d46f(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x113d46f); }
 let mut pc: u32 = 0x113d46f;
 loop { match pc {
 0x113d46f => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x1189a0au32.wrapping_add(cpu.bases[3])); Cpu::set_low8(&mut cpu.eax, v); }
  { cpu.sub32(cpu.eax, 0x2u32); }
  if (cpu.sf != cpu.of) { pc = 0x113d49d; continue; }
  pc = 0x113d488; continue;
 }
 0x113d488 => {
  { cpu.sub32(cpu.eax, 0x8u32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x113d49d; continue; }
  pc = 0x113d48d; continue;
 }
 0x113d48d => {
  { let v: u8 = (cpu.ebx as u8); Cpu::set_low8(&mut cpu.eax, v); }
  { cpu.push(cpu.segments[3] as u32); }
  { let v = cpu.ecx; cpu.set_segment(3, v as u16); }
  { let v: u8 = (cpu.eax as u8); Cpu::set_low8(&mut cpu.ecx, v); }
  { let v: u8 = 0x4u8; Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u8 = 0x25u8; Cpu::set_high8(&mut cpu.eax, v); }
  { cpu.interrupt(0x21); }
  { let v = cpu.pop(); cpu.set_segment(3, v as u16); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.flat_ds(0x113d49c); cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x113d49d => {
  { let v: u8 = (cpu.ebx as u8); Cpu::set_low8(&mut cpu.eax, v); }
  { cpu.push(cpu.segments[3] as u32); }
  { let v = cpu.ecx; cpu.set_segment(3, v as u16); }
  { let v: u8 = 0x25u8; Cpu::set_high8(&mut cpu.eax, v); }
  { cpu.interrupt(0x21); }
  { let v = cpu.pop(); cpu.set_segment(3, v as u16); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.flat_ds(0x113d4a8); cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0113d4a9(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x113d4a9); }
 let mut pc: u32 = 0x113d4a9;
 loop { match pc {
 0x113d4a9 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x1189a0au32); Cpu::set_low8(&mut cpu.eax, v); }
  { cpu.sub32(cpu.eax, 0x2u32); }
  if (cpu.sf != cpu.of) { pc = 0x113d4c8; continue; }
  pc = 0x113d4ba; continue;
 }
 0x113d4ba => {
  { cpu.sub32(cpu.eax, 0x8u32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x113d4c8; continue; }
  pc = 0x113d4bf; continue;
 }
 0x113d4bf => {
  { let v: u32 = 0x2502u32; cpu.eax = v; }
  { let v: u8 = (cpu.edx as u8); Cpu::set_low8(&mut cpu.ecx, v); }
  pc = 0x113d4d4; continue;
 }
 0x113d4c8 => {
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.eax & 0xffu32; cpu.eax = v; }
  { let v: u8 = (cpu.ecx as u8) ^ (cpu.ecx as u8); Cpu::set_low8(&mut cpu.ecx, v); }
  { let v: u8 = cpu.or8(((cpu.eax >> 8) as u8), 0x35u8); Cpu::set_high8(&mut cpu.eax, v); }
  pc = 0x113d4d4; continue;
 }
 0x113d4d4 => {
  { cpu.push(cpu.segments[0] as u32); }
  { cpu.interrupt(0x21); }
  { let v: u32 = (cpu.segments[0] as u32); cpu.edx = v; }
  { let v = cpu.pop(); cpu.set_segment(0, v as u16); }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0113d4de(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x113d4de); }
 let mut pc: u32 = 0x113d4de;
 loop { match pc {
 0x113d4de => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { cpu.and8(cpu.r8(0xcu32.wrapping_add(cpu.ebx)), 0x2u8); }
  if !cpu.zf { pc = 0x113d50d; continue; }
  pc = 0x113d4f3; continue;
 }
 0x113d4f3 => {
  { let v = 0x4u32; cpu.push(v); }
  cpu.push(0x113d4fa); f_0111c507(cpu); if cpu.returned_to != 0x113d4fa { return; }
  { let v: u8 = cpu.r8(0xcu32.wrapping_add(cpu.ebx)); Cpu::set_high8(&mut cpu.eax, v); }
  { let v: u8 = ((cpu.eax >> 8) as u8) | 0x20u8; Cpu::set_high8(&mut cpu.eax, v); }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u8 = ((cpu.eax >> 8) as u8); cpu.w8(0xcu32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x113d6b5; continue;
 }
 0x113d50d => {
  { let v: u32 = cpu.imul2_32(cpu.edi, cpu.r32(0x24u32.wrapping_add(cpu.esp))); cpu.edi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if !cpu.zf { pc = 0x113d51d; continue; }
  pc = 0x113d516; continue;
 }
 0x113d516 => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
  pc = 0x113d6b5; continue;
 }
 0x113d51d => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebx)), 0x0u32); }
  if !cpu.zf { pc = 0x113d52c; continue; }
  pc = 0x113d523; continue;
 }
 0x113d523 => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x113d529); f_011367cc(cpu); if cpu.returned_to != 0x113d529 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x113d52c; continue;
 }
 0x113d52c => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u8 = cpu.r8(0xcu32.wrapping_add(cpu.ebx)); Cpu::set_low8(&mut cpu.edx, v); }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u32 = cpu.eax & 0x30u32; cpu.eax = v; }
  { let v: u8 = (cpu.edx as u8) & 0xcfu8; Cpu::set_low8(&mut cpu.edx, v); }
  { let v: u32 = cpu.esi; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u8 = (cpu.edx as u8); cpu.w8(0xcu32.wrapping_add(cpu.ebx), v); }
  { cpu.and8((cpu.edx as u8), 0x40u8); }
  if cpu.zf { pc = 0x113d62e; continue; }
  pc = 0x113d54d; continue;
 }
 0x113d54d => {
  { let v: u32 = cpu.edi; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  pc = 0x113d551; continue;
 }
 0x113d551 => {
  { cpu.sub32(cpu.r32(0x4u32.wrapping_add(cpu.ebx)), 0x0u32); }
  if !cpu.zf { pc = 0x113d59f; continue; }
  pc = 0x113d557; continue;
 }
 0x113d557 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0x14u32.wrapping_add(cpu.ebx))); }
  if cpu.cf { pc = 0x113d59f; continue; }
  pc = 0x113d560; continue;
 }
 0x113d560 => {
  { let v: u8 = (cpu.eax as u8) ^ (cpu.eax as u8); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u8 = ((cpu.eax >> 8) as u8) & 0xfeu8; Cpu::set_high8(&mut cpu.eax, v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x113d56d; continue; }
  pc = 0x113d569; continue;
 }
 0x113d569 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  pc = 0x113d56d; continue;
 }
 0x113d56d => {
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x113d57c); f_0113b16a(cpu); if cpu.returned_to != 0x113d57c { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.ebp = v; }
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if cpu.zf { pc = 0x113d599; continue; }
  pc = 0x113d586; continue;
 }
 0x113d586 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x113d5fe; continue; }
  pc = 0x113d58e; continue;
 }
 0x113d58e => {
  cpu.push(0x113d593); f_01116921(cpu); if cpu.returned_to != 0x113d593 { return; }
  { let v: u32 = 0xcu32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x113d599; continue;
 }
 0x113d599 => {
  { let v: u8 = cpu.r8(0xcu32.wrapping_add(cpu.ebx)) | 0x20u8; cpu.w8(0xcu32.wrapping_add(cpu.ebx), v); }
  pc = 0x113d5fe; continue;
 }
 0x113d59f => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebx)); cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.ebp.wrapping_sub(cpu.eax); cpu.ebp = v; }
  { cpu.sub32(cpu.ebp, cpu.edx); }
  if (cpu.cf || cpu.zf) { pc = 0x113d5b1; continue; }
  pc = 0x113d5af; continue;
 }
 0x113d5af => {
  { let v: u32 = cpu.edx; cpu.ebp = v; }
  pc = 0x113d5b1; continue;
 }
 0x113d5b1 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edi = v; }
  { cpu.push(cpu.segments[0] as u32); }
  { let v: u32 = (cpu.segments[3] as u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.set_segment(0, v as u16); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u8 = (cpu.eax as u8); Cpu::set_low8(&mut cpu.ecx, v); }
  { let v: u8 = (cpu.ecx as u8) & 0x3u8; Cpu::set_low8(&mut cpu.ecx, v); }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v = cpu.pop(); cpu.set_segment(0, v as u16); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebx)); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.esi.wrapping_add(cpu.ebp); cpu.esi = v; }
  { let v: u8 = cpu.r8(0xdu32.wrapping_add(cpu.ebx)); Cpu::set_high8(&mut cpu.ecx, v); }
  { let v: u32 = cpu.esi; cpu.w32(0x4u32.wrapping_add(cpu.ebx), v); }
  { let v: u8 = ((cpu.ecx >> 8) as u8) | 0x10u8; Cpu::set_high8(&mut cpu.ecx, v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u8 = ((cpu.ecx >> 8) as u8); cpu.w8(0xdu32.wrapping_add(cpu.ebx), v); }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if cpu.zf { pc = 0x113d5f5; continue; }
  pc = 0x113d5f0; continue;
 }
 0x113d5f0 => {
  { cpu.and8(((cpu.ecx >> 8) as u8), 0x4u8); }
  if cpu.zf { pc = 0x113d5fe; continue; }
  pc = 0x113d5f5; continue;
 }
 0x113d5f5 => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x113d5fb); f_0112dc4c(cpu); if cpu.returned_to != 0x113d5fb { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x113d5fe; continue;
 }
 0x113d5fe => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.sub32(cpu.esi, cpu.ebp); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  if cpu.zf { pc = 0x113d692; continue; }
  pc = 0x113d622; continue;
 }
 0x113d622 => {
  { cpu.and8(cpu.r8(0xcu32.wrapping_add(cpu.ebx)), 0x20u8); }
  if cpu.zf { cpu.poll(); pc = 0x113d551; continue; }
  pc = 0x113d62c; continue;
 }
 0x113d62c => {
  pc = 0x113d692; continue;
 }
 0x113d62e => {
  { let v: u8 = cpu.r8(0xdu32.wrapping_add(cpu.ebx)); Cpu::set_low8(&mut cpu.ecx, v); }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  { cpu.and8((cpu.ecx as u8), 0x4u8); }
  if cpu.zf { pc = 0x113d649; continue; }
  pc = 0x113d638; continue;
 }
 0x113d638 => {
  { let v: u8 = (cpu.ecx as u8); Cpu::set_high8(&mut cpu.ecx, v); }
  { let v: u8 = ((cpu.ecx >> 8) as u8) & 0xfau8; Cpu::set_high8(&mut cpu.ecx, v); }
  { let v: u8 = ((cpu.ecx >> 8) as u8); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u8 = (cpu.eax as u8) | 0x1u8; Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = 0x1u32; cpu.ebp = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0xdu32.wrapping_add(cpu.ebx), v); }
  pc = 0x113d649; continue;
 }
 0x113d649 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edx)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x1u32.wrapping_add(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x113d65f); f_011366fe(cpu); if cpu.returned_to != 0x113d65f { return; }
  { let v: u8 = cpu.r8(0xcu32.wrapping_add(cpu.ebx)); Cpu::set_low8(&mut cpu.edx, v); }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and8((cpu.edx as u8), 0x30u8); }
  if !cpu.zf { pc = 0x113d677; continue; }
  pc = 0x113d66a; continue;
 }
 0x113d66a => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.edi, cpu.edx); }
  if !cpu.zf { cpu.poll(); pc = 0x113d649; continue; }
  pc = 0x113d677; continue;
 }
 0x113d677 => {
  { cpu.and32(cpu.ebp, cpu.ebp); }
  if cpu.zf { pc = 0x113d692; continue; }
  pc = 0x113d67b; continue;
 }
 0x113d67b => {
  { let v: u8 = cpu.r8(0xdu32.wrapping_add(cpu.ebx)); Cpu::set_high8(&mut cpu.edx, v); }
  { let v: u8 = ((cpu.edx >> 8) as u8) & 0xfau8; Cpu::set_high8(&mut cpu.edx, v); }
  { let v: u8 = ((cpu.edx >> 8) as u8); Cpu::set_low8(&mut cpu.ecx, v); }
  { let v: u8 = (cpu.ecx as u8) | 0x4u8; Cpu::set_low8(&mut cpu.ecx, v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0xdu32.wrapping_add(cpu.ebx), v); }
  cpu.push(0x113d68f); f_0112dc4c(cpu); if cpu.returned_to != 0x113d68f { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x113d692; continue;
 }
 0x113d692 => {
  { cpu.and8(cpu.r8(0xcu32.wrapping_add(cpu.ebx)), 0x20u8); }
  if cpu.zf { pc = 0x113d69e; continue; }
  pc = 0x113d698; continue;
 }
 0x113d698 => {
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  pc = 0x113d69e; continue;
 }
 0x113d69e => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.edx | cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcu32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v = cpu.ebx; cpu.div32(v); }
  pc = 0x113d6b5; continue;
 }
 0x113d6b5 => {
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0113d6bd(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x113d6bd); }
 let mut pc: u32 = 0x113d6bd;
 loop { match pc {
 0x113d6bd => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { cpu.and8(cpu.r8(0xcu32.wrapping_add(cpu.ebx)), 0x1u8); }
  if !cpu.zf { pc = 0x113d6e3; continue; }
  pc = 0x113d6c9; continue;
 }
 0x113d6c9 => {
  { let v = 0x4u32; cpu.push(v); }
  cpu.push(0x113d6d0); f_0111c507(cpu); if cpu.returned_to != 0x113d6d0 { return; }
  { let v: u8 = cpu.r8(0xcu32.wrapping_add(cpu.ebx)); Cpu::set_low8(&mut cpu.edx, v); }
  { let v: u32 = 0xffffffffu32; cpu.eax = v; }
  { let v: u8 = (cpu.edx as u8) | 0x20u8; Cpu::set_low8(&mut cpu.edx, v); }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u8 = (cpu.edx as u8); cpu.w8(0xcu32.wrapping_add(cpu.ebx), v); }
  pc = 0x113d705; continue;
 }
 0x113d6e3 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.ebx), v); }
  { cpu.and32(cpu.edx, cpu.edx); }
  if (cpu.sf == cpu.of) { pc = 0x113d6f9; continue; }
  pc = 0x113d6ee; continue;
 }
 0x113d6ee => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x113d6f4); f_0113d748(cpu); if cpu.returned_to != 0x113d6f4 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x113d705; continue;
 }
 0x113d6f9 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edx)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.eax & 0xffu32; cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  pc = 0x113d705; continue;
 }
 0x113d705 => {
  { cpu.and8(cpu.r8(0xcu32.wrapping_add(cpu.ebx)), 0x40u8); }
  if !cpu.zf { pc = 0x113d745; continue; }
  pc = 0x113d70b; continue;
 }
 0x113d70b => {
  { cpu.sub32(cpu.eax, 0xdu32); }
  if !cpu.zf { pc = 0x113d732; continue; }
  pc = 0x113d710; continue;
 }
 0x113d710 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x4u32.wrapping_add(cpu.ebx), v); }
  { cpu.and32(cpu.esi, cpu.esi); }
  if (cpu.sf == cpu.of) { pc = 0x113d726; continue; }
  pc = 0x113d71b; continue;
 }
 0x113d71b => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x113d721); f_0113d748(cpu); if cpu.returned_to != 0x113d721 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x113d732; continue;
 }
 0x113d726 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edx)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.eax & 0xffu32; cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  pc = 0x113d732; continue;
 }
 0x113d732 => {
  { cpu.sub32(cpu.eax, 0x1au32); }
  if !cpu.zf { pc = 0x113d745; continue; }
  pc = 0x113d737; continue;
 }
 0x113d737 => {
  { let v: u8 = cpu.r8(0xcu32.wrapping_add(cpu.ebx)); Cpu::set_low8(&mut cpu.ecx, v); }
  { let v: u8 = cpu.or8((cpu.ecx as u8), 0x10u8); Cpu::set_low8(&mut cpu.ecx, v); }
  { let v: u32 = 0xffffffffu32; cpu.eax = v; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0xcu32.wrapping_add(cpu.ebx), v); }
  pc = 0x113d745; continue;
 }
 0x113d745 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0113d748(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x113d748); }
 let mut pc: u32 = 0x113d748;
 loop { match pc {
 0x113d748 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x113d753); f_0113d777(cpu); if cpu.returned_to != 0x113d753 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x113d761; continue; }
  pc = 0x113d75a; continue;
 }
 0x113d75a => {
  { let v: u32 = 0xffffffffu32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x113d761 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u8 = cpu.r8(0xffffffffu32.wrapping_add(cpu.ecx)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.and32(cpu.eax, 0xffu32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0113d777(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x113d777); }
 let mut pc: u32 = 0x113d777;
 loop { match pc {
 0x113d777 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebx)), 0x0u32); }
  if !cpu.zf { pc = 0x113d78e; continue; }
  pc = 0x113d785; continue;
 }
 0x113d785 => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x113d78b); f_011367cc(cpu); if cpu.returned_to != 0x113d78b { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x113d78e; continue;
 }
 0x113d78e => {
  { let v: u8 = cpu.r8(0xdu32.wrapping_add(cpu.ebx)); Cpu::set_high8(&mut cpu.eax, v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x20u8); }
  if cpu.zf { pc = 0x113d7a8; continue; }
  pc = 0x113d796; continue;
 }
 0x113d796 => {
  { cpu.and8(((cpu.eax >> 8) as u8), 0x6u8); }
  if cpu.zf { pc = 0x113d7a8; continue; }
  pc = 0x113d79b; continue;
 }
 0x113d79b => {
  { let v = 0x2000u32; cpu.push(v); }
  cpu.push(0x113d7a5); f_0113d24f(cpu); if cpu.returned_to != 0x113d7a5 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x113d7a8; continue;
 }
 0x113d7a8 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u8 = cpu.r8(0xcu32.wrapping_add(cpu.ebx)); Cpu::set_high8(&mut cpu.edx, v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u8 = ((cpu.edx >> 8) as u8) & 0xfbu8; Cpu::set_high8(&mut cpu.edx, v); }
  { let v: u32 = cpu.eax & 0x2400u32; cpu.eax = v; }
  { let v: u8 = ((cpu.edx >> 8) as u8); cpu.w8(0xcu32.wrapping_add(cpu.ebx), v); }
  { cpu.sub32(cpu.eax, 0x2400u32); }
  if !cpu.zf { pc = 0x113d7e8; continue; }
  pc = 0x113d7c5; continue;
 }
 0x113d7c5 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if !cpu.zf { pc = 0x113d7e8; continue; }
  pc = 0x113d7cc; continue;
 }
 0x113d7cc => {
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.ebx), v); }
  cpu.push(0x113d7d4); f_0113e098(cpu); if cpu.returned_to != 0x113d7d4 { return; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if cpu.zf { pc = 0x113d80b; continue; }
  pc = 0x113d7db; continue;
 }
 0x113d7db => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = 0x1u32; cpu.w32(0x4u32.wrapping_add(cpu.ebx), v); }
  pc = 0x113d80b; continue;
 }
 0x113d7e8 => {
  { cpu.and8(cpu.r8(0xdu32.wrapping_add(cpu.ebx)), 0x4u8); }
  if cpu.zf { pc = 0x113d7f5; continue; }
  pc = 0x113d7ee; continue;
 }
 0x113d7ee => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  pc = 0x113d7f8; continue;
 }
 0x113d7f5 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  pc = 0x113d7f8; continue;
 }
 0x113d7f8 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebx)); cpu.edi = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x113d805); f_0113e0b3(cpu); if cpu.returned_to != 0x113d805 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.ebx), v); }
  pc = 0x113d80b; continue;
 }
 0x113d80b => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.ebp = v; }
  { cpu.and32(cpu.ebp, cpu.ebp); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x113d82a; continue; }
  pc = 0x113d812; continue;
 }
 0x113d812 => {
  if !cpu.zf { pc = 0x113d81a; continue; }
  pc = 0x113d814; continue;
 }
 0x113d814 => {
  { let v: u8 = cpu.or8(cpu.r8(0xcu32.wrapping_add(cpu.ebx)), 0x10u8); cpu.w8(0xcu32.wrapping_add(cpu.ebx), v); }
  pc = 0x113d82a; continue;
 }
 0x113d81a => {
  { let v: u8 = cpu.r8(0xcu32.wrapping_add(cpu.ebx)); Cpu::set_high8(&mut cpu.ecx, v); }
  { let v: u32 = 0x0u32; cpu.w32(0x4u32.wrapping_add(cpu.ebx), v); }
  { let v: u8 = cpu.or8(((cpu.ecx >> 8) as u8), 0x20u8); Cpu::set_high8(&mut cpu.ecx, v); }
  { let v: u8 = ((cpu.ecx >> 8) as u8); cpu.w8(0xcu32.wrapping_add(cpu.ebx), v); }
  pc = 0x113d82a; continue;
 }
 0x113d82a => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0113d834(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x113d834); }
 let mut pc: u32 = 0x113d834;
 loop { match pc {
 0x113d834 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { cpu.and8(cpu.r8(0x24u32.wrapping_add(cpu.ebx)), 0x2u8); }
  if cpu.zf { pc = 0x113d84a; continue; }
  pc = 0x113d83f; continue;
 }
 0x113d83f => {
  { let v = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.push(v); }
  cpu.push(0x113d847); f_0113d8b0(cpu); if cpu.returned_to != 0x113d847 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x113d84a; continue;
 }
 0x113d84a => {
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.esp)), 0x0u32); }
  if cpu.zf { pc = 0x113d85b; continue; }
  pc = 0x113d851; continue;
 }
 0x113d851 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0xcu32.wrapping_add(cpu.esp))); }
  if (!cpu.cf && !cpu.zf) { pc = 0x113d873; continue; }
  pc = 0x113d85b; continue;
 }
 0x113d85b => {
  { let v: u32 = 0x0u32; cpu.w32(0x4u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x8u32.wrapping_add(cpu.ebx), v); }
  { let v: u8 = cpu.r8(0x24u32.wrapping_add(cpu.ebx)) & 0xfcu8; cpu.w8(0x24u32.wrapping_add(cpu.ebx), v); }
  { let v: u8 = cpu.or8(cpu.r8(0x24u32.wrapping_add(cpu.ebx)), 0x1u8); cpu.w8(0x24u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x113d873 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = 0x24u32.wrapping_add(cpu.ebx); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x14u32.wrapping_add(cpu.esp)), 0x0u32); }
  { let v: u8 = (!cpu.zf) as u8; Cpu::set_low8(&mut cpu.edx, v); }
  { let v: u32 = (cpu.edx as u8) as u32; cpu.edx = v; }
  { let v: u32 = (cpu.edx as u8) as u32; cpu.edx = v; }
  { let v: u32 = cpu.edx & 0x1u32; cpu.edx = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) & 0xfdu8; cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.edx.wrapping_add(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)) | cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.and8(cpu.r8(0x24u32.wrapping_add(cpu.ebx)), 0xfeu8); cpu.w8(0x24u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0113d8a2(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x113d8a2); }
 let mut pc: u32 = 0x113d8a2;
 loop { match pc {
 0x113d8a2 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x113d8ac); f_01117241(cpu); if cpu.returned_to != 0x113d8ac { return; }
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0113d8b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x113d8b0); }
 let mut pc: u32 = 0x113d8b0;
 loop { match pc {
 0x113d8b0 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x113d8ba); f_011167e1(cpu); if cpu.returned_to != 0x113d8ba { return; }
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0113d8c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x113d8c0); }
 let mut pc: u32 = 0x113d8c0;
 loop { match pc {
 0x113d8c0 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = 0x117b7acu32; cpu.w32(0x28u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.edx)); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x10u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.edx)); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.edx)); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x14u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.edx)); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x18u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.edx)); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x1cu32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x24u32.wrapping_add(cpu.edx)); Cpu::set_low8(&mut cpu.ebx, v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x24u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x20u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0113d910(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x113d910); }
 let mut pc: u32 = 0x113d910;
 loop { match pc {
 0x113d910 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  pc = 0x113d918; continue;
 }
 0x113d918 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x113d92b; continue; }
  pc = 0x113d91c; continue;
 }
 0x113d91c => {
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ebx = v; }
  cpu.push(0x113d924); f_0113d8b0(cpu); if cpu.returned_to != 0x113d924 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.poll(); pc = 0x113d918; continue;
 }
 0x113d92b => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0113d92d(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x113d92d); }
 let mut pc: u32 = 0x113d92d;
 loop { match pc {
 0x113d92d => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x6u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax & 0x7ff0u32; cpu.eax = v; }
  { let v: u32 = cpu.eax & 0xffffu32; cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x7ff0u32); }
  if !cpu.zf { pc = 0x113d9b7; continue; }
  pc = 0x113d959; continue;
 }
 0x113d959 => {
  { let v: u32 = cpu.r32(0x6u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u8 = (cpu.edx as u8) ^ (cpu.edx as u8); Cpu::set_low8(&mut cpu.edx, v); }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u8 = ((cpu.edx >> 8) as u8) & 0x80u8; Cpu::set_high8(&mut cpu.edx, v); }
  { let v: u32 = cpu.and32(cpu.edx, 0xffffu32); cpu.edx = v; }
  if cpu.zf { pc = 0x113d972; continue; }
  pc = 0x113d96c; continue;
 }
 0x113d96c => {
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebx); cpu.eax = v; }
  { let v: u8 = 0x2du8; cpu.w8(0x0u32.wrapping_add(cpu.ebx), v); }
  pc = 0x113d972; continue;
 }
 0x113d972 => {
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u16 = cpu.r16(0x2u32.wrapping_add(cpu.esp)); Cpu::set_low16(&mut cpu.ebx, v); }
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.esp)); Cpu::set_low16(&mut cpu.edx, v); }
  { let v: u32 = cpu.ebx | cpu.edx; cpu.ebx = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u16 = cpu.r16(0x4u32.wrapping_add(cpu.esp)); Cpu::set_low16(&mut cpu.edx, v); }
  { let v: u32 = cpu.edx | cpu.ebx; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x6u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u8 = ((cpu.ebx >> 8) as u8) ^ ((cpu.ebx >> 8) as u8); Cpu::set_high8(&mut cpu.ebx, v); }
  { let v: u8 = (cpu.ebx as u8) & 0xfu8; Cpu::set_low8(&mut cpu.ebx, v); }
  { let v: u32 = cpu.ebx & 0xffffu32; cpu.ebx = v; }
  { let v: u32 = cpu.or32(cpu.edx, cpu.ebx); cpu.edx = v; }
  if !cpu.zf { pc = 0x113d9a5; continue; }
  pc = 0x113d99d; continue;
 }
 0x113d99d => {
  { let v: u32 = cpu.r32(0x11751a0u32); cpu.edx = v; }
  pc = 0x113d9ab; continue;
 }
 0x113d9a5 => {
  { let v: u32 = cpu.r32(0x11751a4u32); cpu.edx = v; }
  pc = 0x113d9ab; continue;
 }
 0x113d9ab => {
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x113d9b7 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0113d9be(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x113d9be); } r_0113d9be(cpu, 0x113d9be); }
pub fn f_0113da0e(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x113da0e); } r_0113d9be(cpu, 0x113da0e); }
fn r_0113d9be(cpu: &mut Cpu, start: u32) {
 let mut pc: u32 = start;
 loop { match pc {
 0x113d9be => {
  { let v: u8 = 0xau8; Cpu::set_low8(&mut cpu.eax, v); }
  pc = 0x113d9c0; continue;
 }
 0x113d9c0 => {
  { let a = cpu.st(0); cpu.fcom(a, 0.0); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.sub32(cpu.esp, 0x10u32); cpu.esp = v; }
  {  }
  { let v = cpu.fstatus(); cpu.w16(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  {  }
  { let v: u8 = cpu.r8(0xfffffff1u32.wrapping_add(cpu.ebp)); Cpu::set_high8(&mut cpu.eax, v); }
  { let v = (cpu.eax >> 8) & 0xff; let d = cpu.df; let o = cpu.of; cpu.set_flags(v); cpu.df = d; cpu.of = o; }
  if (!cpu.cf && !cpu.zf) { pc = 0x113d9ee; continue; }
  pc = 0x113d9d3; continue;
 }
 0x113d9d3 => {
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.st(0); cpu.wf64(0xfffffff0u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x113d9e1); f_0113e0de(cpu); if cpu.returned_to != 0x113d9e1 { return; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.rf64(0x0u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  {  }
  { let v: u8 = 0x1u8; Cpu::set_low8(&mut cpu.eax, v); }
  pc = 0x113da06; continue;
 }
 0x113d9ee => {
  { cpu.sub8((cpu.eax as u8), 0xbu8); }
  if !cpu.zf { pc = 0x113d9f6; continue; }
  pc = 0x113d9f2; continue;
 }
 0x113d9f2 => {
  { cpu.fpush(std::f64::consts::LOG10_2); }
  pc = 0x113da00; continue;
 }
 0x113d9f6 => {
  { cpu.sub8((cpu.eax as u8), 0x9u8); }
  if !cpu.zf { pc = 0x113d9fe; continue; }
  pc = 0x113d9fa; continue;
 }
 0x113d9fa => {
  { cpu.fpush(1.0); }
  pc = 0x113da00; continue;
 }
 0x113d9fe => {
  { cpu.fpush(std::f64::consts::LN_2); }
  pc = 0x113da00; continue;
 }
 0x113da00 => {
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { let v = cpu.st(1) * cpu.st(0).log2(); cpu.fpop(); cpu.set_st(0, v); }
  { let v: u8 = 0x0u8; Cpu::set_low8(&mut cpu.eax, v); }
  pc = 0x113da06; continue;
 }
 0x113da06 => {
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x113da0e => {
  { let v: u8 = 0xbu8; Cpu::set_low8(&mut cpu.eax, v); }
  cpu.poll(); pc = 0x113d9c0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0113da12(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x113da12); }
 let mut pc: u32 = 0x113da12;
 loop { match pc {
 0x113da12 => {
  { let v = cpu.rf64(0x4u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  cpu.push(0x113da1b); f_0113d9be(cpu); if cpu.returned_to != 0x113da1b { return; }
  { let v: u32 = cpu.sub32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  {  }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0113da4b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x113da4b); }
 let mut pc: u32 = 0x113da4b;
 loop { match pc {
 0x113da4b => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x10u32); cpu.esp = v; }
  { let v: u32 = 0xffffffecu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x113da63); f_0113e138(cpu); if cpu.returned_to != 0x113da63 { return; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v = cpu.rf64(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { cpu.fpush(0.0); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.fcom(a, b); cpu.fpop(); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { let v = (cpu.eax >> 8) & 0xff; let d = cpu.df; let o = cpu.of; cpu.set_flags(v); cpu.df = d; cpu.of = o; }
  if (cpu.cf || cpu.zf) { pc = 0x113da84; continue; }
  pc = 0x113da78; continue;
 }
 0x113da78 => {
  { let v = cpu.rf64(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v = cpu.st(0) + cpu.rf64(0x11751a8u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf64(0xffffffecu32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  pc = 0x113da84; continue;
 }
 0x113da84 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ebp); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0113da90(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x113da90); }
 let mut pc: u32 = 0x113da90;
 loop { match pc {
 0x113da90 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.sub32(cpu.esi, cpu.edx); }
  if cpu.zf { pc = 0x113dacd; continue; }
  pc = 0x113daa6; continue;
 }
 0x113daa6 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.edx); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x113dab8); f_0113dae8(cpu); if cpu.returned_to != 0x113dab8 { return; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.ebp), v); }
  pc = 0x113dacd; continue;
 }
 0x113dacd => {
  { let v: u32 = 0xcu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.edx = v; }
  cpu.push(0x113dad7); f_0113e192(cpu); if cpu.returned_to != 0x113dad7 { return; }
  { let v: u32 = cpu.ebx; cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  cpu.push(0x113dae0); f_0113e158(cpu); if cpu.returned_to != 0x113dae0 { return; }
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0113dae8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x113dae8); }
 let mut pc: u32 = 0x113dae8;
 loop { match pc {
 0x113dae8 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.rf64(0x1cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf64(0x117b7b0u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { let v = (cpu.eax >> 8) & 0xff; let d = cpu.df; let o = cpu.of; cpu.set_flags(v); cpu.df = d; cpu.of = o; }
  if !cpu.zf { pc = 0x113db10; continue; }
  pc = 0x113db00; continue;
 }
 0x113db00 => {
  { let v: u32 = cpu.r32(0x117b7c0u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x117b7c4u32); cpu.eax = v; }
  pc = 0x113db2d; continue;
 }
 0x113db10 => {
  { let v = cpu.rf64(0x1cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf64(0x117b7b8u32); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { let v = (cpu.eax >> 8) & 0xff; let d = cpu.df; let o = cpu.of; cpu.set_flags(v); cpu.df = d; cpu.of = o; }
  if !cpu.zf { pc = 0x113db31; continue; }
  pc = 0x113db1f; continue;
 }
 0x113db1f => {
  { let v: u32 = cpu.r32(0x117b7c8u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x117b7ccu32); cpu.eax = v; }
  pc = 0x113db2d; continue;
 }
 0x113db2d => {
  { let v: u32 = cpu.eax; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  pc = 0x113db31; continue;
 }
 0x113db31 => {
  { let v: u32 = 0x117b7d8u32; cpu.eax = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if (cpu.sf == cpu.of) { pc = 0x113db74; continue; }
  pc = 0x113db3a; continue;
 }
 0x113db3a => {
  { let v: u32 = cpu.ecx; cpu.edx = v; }
  { let v: u32 = cpu.neg32(cpu.edx); cpu.edx = v; }
  { cpu.sub32(cpu.edx, 0x134u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x113db92; continue; }
  pc = 0x113db46; continue;
 }
 0x113db46 => {
  { let v = cpu.rf64(0x1cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { cpu.and8(cpu.r8(0x118ca70u32), 0x1u8); }
  if cpu.zf { pc = 0x113db66; continue; }
  pc = 0x113db53; continue;
 }
 0x113db53 => {
  { let v = cpu.r32(0x117b7deu32); cpu.push(v); }
  { let v = cpu.r32(0x117b7dau32); cpu.push(v); }
  cpu.push(0x113db64); f_0113cf84(cpu); if cpu.returned_to != 0x113db64 { return; }
  pc = 0x113db6c; continue;
 }
 0x113db66 => {
  { let v = cpu.st(0) / cpu.rf64(0x117b7dau32); cpu.set_st(0, v); }
  pc = 0x113db6c; continue;
 }
 0x113db6c => {
  { let v: u32 = cpu.edx.wrapping_sub(0xd8u32); cpu.edx = v; }
  pc = 0x113db8e; continue;
 }
 0x113db74 => {
  { let v: u32 = cpu.ecx; cpu.edx = v; }
  { cpu.sub32(cpu.ecx, 0x134u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x113db92; continue; }
  pc = 0x113db7e; continue;
 }
 0x113db7e => {
  { let v = cpu.rf64(0x1cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf64(0x117b7dau32); cpu.set_st(0, v); }
  { let v: u32 = 0xffffff28u32.wrapping_add(cpu.ecx); cpu.edx = v; }
  pc = 0x113db8e; continue;
 }
 0x113db8e => {
  { let v = cpu.st(0); cpu.wf64(0x1cu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  pc = 0x113db92; continue;
 }
 0x113db92 => {
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = 0x3ff00000u32; cpu.esi = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  pc = 0x113dba1; continue;
 }
 0x113dba1 => {
  { let v: u32 = cpu.r16(0x0u32.wrapping_add(cpu.eax)) as i16 as i32 as u32; cpu.ebx = v; }
  { cpu.sub32(cpu.edx, cpu.ebx); }
  if (cpu.sf != cpu.of) { pc = 0x113dbb5; continue; }
  pc = 0x113dba8; continue;
 }
 0x113dba8 => {
  { let v = cpu.rf64(0x8u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf64(0x2u32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.ebx); cpu.edx = v; }
  { let v = cpu.st(0); cpu.wf64(0x8u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  pc = 0x113dbb5; continue;
 }
 0x113dbb5 => {
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x113dbc6; continue; }
  pc = 0x113dbb9; continue;
 }
 0x113dbb9 => {
  { let v: u32 = cpu.r16(0x0u32.wrapping_add(cpu.eax)) as i16 as i32 as u32; cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, 0x1u32); }
  if cpu.zf { cpu.poll(); pc = 0x113dba1; continue; }
  pc = 0x113dbc1; continue;
 }
 0x113dbc1 => {
  { let v: u32 = cpu.eax.wrapping_add(0xau32); cpu.eax = v; }
  cpu.poll(); pc = 0x113dba1; continue;
 }
 0x113dbc6 => {
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if (cpu.sf == cpu.of) { pc = 0x113dbec; continue; }
  pc = 0x113dbca; continue;
 }
 0x113dbca => {
  { let v = cpu.rf64(0x1cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { cpu.and8(cpu.r8(0x118ca70u32), 0x1u8); }
  if cpu.zf { pc = 0x113dbe6; continue; }
  pc = 0x113dbd7; continue;
 }
 0x113dbd7 => {
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.push(v); }
  cpu.push(0x113dbe4); f_0113cf84(cpu); if cpu.returned_to != 0x113dbe4 { return; }
  pc = 0x113dbf4; continue;
 }
 0x113dbe6 => {
  { let v = cpu.st(0) / cpu.rf64(0x8u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  pc = 0x113dbf4; continue;
 }
 0x113dbec => {
  { let v = cpu.rf64(0x1cu32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf64(0x8u32.wrapping_add(cpu.esp)); cpu.set_st(0, v); }
  pc = 0x113dbf4; continue;
 }
 0x113dbf4 => {
  { let v = cpu.st(0); cpu.wf64(0x1cu32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0113dc14(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x113dc14); }
 let mut pc: u32 = 0x113dc14;
 loop { match pc {
 0x113dc14 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x30u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x113dc43); f_0113d92d(cpu); if cpu.returned_to != 0x113dc43 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x113dc52; continue; }
  pc = 0x113dc4a; continue;
 }
 0x113dc4a => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  pc = 0x113de0c; continue;
 }
 0x113dc52 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v: u16 = (cpu.edx as u16); cpu.w16(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u16 = (cpu.ecx as u16); cpu.w16(0xffffffeau32.wrapping_add(cpu.ebp), v); }
  { let v: u16 = (cpu.edi as u16); cpu.w16(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  { let v: u16 = (cpu.edx as u16); cpu.w16(0xffffffeeu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.and32(cpu.eax, 0x7fffffffu32); }
  if !cpu.zf { pc = 0x113dc7d; continue; }
  pc = 0x113dc75; continue;
 }
 0x113dc75 => {
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x113ddc9; continue; }
  pc = 0x113dc7d; continue;
 }
 0x113dc7d => {
  { cpu.fpush(0.0); }
  { let a = cpu.st(0); let b = cpu.rf64(0x8u32.wrapping_add(cpu.ebp)); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { let v = (cpu.eax >> 8) & 0xff; let d = cpu.df; let o = cpu.of; cpu.set_flags(v); cpu.df = d; cpu.of = o; }
  if (cpu.cf || cpu.zf) { pc = 0x113dc98; continue; }
  pc = 0x113dc87; continue;
 }
 0x113dc87 => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.rf64(0x8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v = -cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf64(0x8u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  pc = 0x113dc98; continue;
 }
 0x113dc98 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x113dca6); f_0113e31e(cpu); if cpu.returned_to != 0x113dca6 { return; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if (cpu.sf == cpu.of) { pc = 0x113dcb1; continue; }
  pc = 0x113dcaf; continue;
 }
 0x113dcaf => {
  { let v: u32 = cpu.neg32(cpu.edi); cpu.edi = v; }
  pc = 0x113dcb1; continue;
 }
 0x113dcb1 => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.edi, 2u32); cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.eax); cpu.edi = v; }
  { let v: u32 = 0x5u32.wrapping_add(cpu.edi); cpu.edx = v; }
  { let v: u32 = 0xau32; cpu.edi = v; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.edx, 31u32); cpu.edx = v; }
  { let v = cpu.edi; cpu.idiv32(v); }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.esi)), 0x0u32); }
  if (cpu.sf == cpu.of) { pc = 0x113dcd0; continue; }
  pc = 0x113dcce; continue;
 }
 0x113dcce => {
  { let v: u32 = cpu.neg32(cpu.edi); cpu.edi = v; }
  pc = 0x113dcd0; continue;
 }
 0x113dcd0 => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { cpu.sub32(cpu.edx, 0x46u32); }
  if !cpu.zf { pc = 0x113dcdc; continue; }
  pc = 0x113dcda; continue;
 }
 0x113dcda => {
  { let v: u32 = cpu.ebx.wrapping_add(cpu.edi); cpu.ebx = v; }
  pc = 0x113dcdc; continue;
 }
 0x113dcdc => {
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if (cpu.sf != cpu.of) { pc = 0x113dd90; continue; }
  pc = 0x113dce4; continue;
 }
 0x113dce4 => {
  { cpu.sub32(cpu.ebx, 0x10u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x113dcee; continue; }
  pc = 0x113dce9; continue;
 }
 0x113dce9 => {
  { let v: u32 = 0x10u32; cpu.ebx = v; }
  pc = 0x113dcee; continue;
 }
 0x113dcee => {
  { let v: u8 = ((cpu.eax >> 8) as u8) ^ ((cpu.eax >> 8) as u8); Cpu::set_high8(&mut cpu.eax, v); }
  { let v: u8 = ((cpu.eax >> 8) as u8); cpu.w8(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0xffffffd8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x113dd04); f_0113e138(cpu); if cpu.returned_to != 0x113dd04 { return; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v = cpu.rf64(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { cpu.fpush(0.0); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.fcom(a, b); cpu.fpop(); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { let v = (cpu.eax >> 8) & 0xff; let d = cpu.df; let o = cpu.of; cpu.set_flags(v); cpu.df = d; cpu.of = o; }
  if !cpu.zf { pc = 0x113dd24; continue; }
  pc = 0x113dd19; continue;
 }
 0x113dd19 => {
  { cpu.sub32(cpu.ebx, cpu.edi); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x113dd24; continue; }
  pc = 0x113dd1d; continue;
 }
 0x113dd1d => {
  { let v: u8 = 0x1u8; Cpu::set_low8(&mut cpu.edx, v); }
  { let v: u32 = cpu.edi; cpu.ebx = v; }
  { let v: u8 = (cpu.edx as u8); cpu.w8(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x113dd24; continue;
 }
 0x113dd24 => {
  { let v: u32 = 0xffffffe8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x113dd39); f_0113da90(cpu); if cpu.returned_to != 0x113dd39 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x113dd90; continue; }
  pc = 0x113dd42; continue;
 }
 0x113dd42 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.eax); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { cpu.sub32(cpu.eax, 0x46u32); }
  if cpu.zf { pc = 0x113dd56; continue; }
  pc = 0x113dd50; continue;
 }
 0x113dd50 => {
  { cpu.sub8(cpu.r8(0xfffffff0u32.wrapping_add(cpu.ebp)), 0x0u8); }
  if cpu.zf { pc = 0x113dd58; continue; }
  pc = 0x113dd56; continue;
 }
 0x113dd56 => {
  { let v: u32 = cpu.ebx.wrapping_add(cpu.edx); cpu.ebx = v; }
  pc = 0x113dd58; continue;
 }
 0x113dd58 => {
  { cpu.sub32(cpu.ebx, 0x1u32); }
  if (cpu.sf == cpu.of) { pc = 0x113dd64; continue; }
  pc = 0x113dd5d; continue;
 }
 0x113dd5d => {
  { let v: u32 = 0x1u32; cpu.ebx = v; }
  pc = 0x113dd6e; continue;
 }
 0x113dd64 => {
  { cpu.sub32(cpu.ebx, 0x10u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x113dd6e; continue; }
  pc = 0x113dd69; continue;
 }
 0x113dd69 => {
  { let v: u32 = 0x10u32; cpu.ebx = v; }
  pc = 0x113dd6e; continue;
 }
 0x113dd6e => {
  { let v: u32 = 0xffffffe8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x113dd83); f_0113da90(cpu); if cpu.returned_to != 0x113dd83 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x113dd90; continue; }
  pc = 0x113dd8a; continue;
 }
 0x113dd8a => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x113dd90; continue;
 }
 0x113dd90 => {
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xffffffe6u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 16u32); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.edx, 16u32); cpu.edx = v; }
  { let v: u32 = cpu.edx | cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.r32(0xffffffeau32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 16u32); cpu.eax = v; }
  { let v: u32 = cpu.eax | cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.sar32(cpu.edx, 16u32); cpu.edx = v; }
  { let v: u32 = cpu.or32(cpu.eax, cpu.edx); cpu.eax = v; }
  if !cpu.zf { pc = 0x113ddc9; continue; }
  pc = 0x113ddb0; continue;
 }
 0x113ddb0 => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { cpu.sub32(cpu.ecx, 0x46u32); }
  if !cpu.zf { pc = 0x113ddc9; continue; }
  pc = 0x113ddc7; continue;
 }
 0x113ddc7 => {
  { let v: u32 = cpu.ebx.wrapping_sub(cpu.edi); cpu.ebx = v; }
  pc = 0x113ddc9; continue;
 }
 0x113ddc9 => {
  { cpu.sub32(cpu.ebx, 0x1u32); }
  if (cpu.sf == cpu.of) { pc = 0x113ddd5; continue; }
  pc = 0x113ddce; continue;
 }
 0x113ddce => {
  { let v: u32 = 0x1u32; cpu.ebx = v; }
  pc = 0x113dddf; continue;
 }
 0x113ddd5 => {
  { cpu.sub32(cpu.ebx, 0x11u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x113dddf; continue; }
  pc = 0x113ddda; continue;
 }
 0x113ddda => {
  { let v: u32 = 0x11u32; cpu.ebx = v; }
  pc = 0x113dddf; continue;
 }
 0x113dddf => {
  { let v: u32 = 0xffffffc4u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = 0xffffffe8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = 0xffffffc4u32.wrapping_add(cpu.ebp); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  cpu.push(0x113ddf0); f_0113e1fd(cpu); if cpu.returned_to != 0x113ddf0 { return; }
  { let v = cpu.edi; cpu.push(v); }
  pc = 0x113ddf1; continue;
 }
 0x113ddf1 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { cpu.sub8((cpu.eax as u8), 0x0u8); }
  if cpu.zf { pc = 0x113de09; continue; }
  pc = 0x113ddf9; continue;
 }
 0x113ddf9 => {
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.esi)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.esi.wrapping_add(0x2u32); cpu.esi = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x1u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x2u32); cpu.edi = v; }
  { cpu.sub8((cpu.eax as u8), 0x0u8); }
  if !cpu.zf { cpu.poll(); pc = 0x113ddf1; continue; }
  pc = 0x113de09; continue;
 }
 0x113de09 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  pc = 0x113de0c; continue;
 }
 0x113de0c => {
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0113de14(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x113de14); }
 let mut pc: u32 = 0x113de14;
 loop { match pc {
 0x113de14 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.edx; cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let a = cpu.esi; let b = cpu.ebp; { let v: u32 = b; cpu.esi = v; } { let v: u32 = a; cpu.ebp = v; } }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.and32(cpu.ecx, 0x7ff00000u32); cpu.ecx = v; }
  if cpu.zf { pc = 0x113de3f; continue; }
  pc = 0x113de35; continue;
 }
 0x113de35 => {
  { cpu.sub32(cpu.ecx, 0x43300000u32); }
  if cpu.cf { pc = 0x113de4d; continue; }
  pc = 0x113de3d; continue;
 }
 0x113de3d => {
  { let a = cpu.ebp; let b = cpu.esi; { let v: u32 = b; cpu.ebp = v; } { let v: u32 = a; cpu.esi = v; } }
  pc = 0x113de3f; continue;
 }
 0x113de3f => {
  { let v: u32 = cpu.sub32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x113de4d => {
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 20u32); cpu.ecx = v; }
  { let v: u16 = cpu.sub16((cpu.ecx as u16), 0x3ffu16); Cpu::set_low16(&mut cpu.ecx, v); }
  if cpu.cf { cpu.poll(); pc = 0x113de3f; continue; }
  pc = 0x113de59; continue;
 }
 0x113de59 => {
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.eax); cpu.eax = v; }
  { let v: u32 = 0xfff00000u32; cpu.edx = v; }
  { cpu.sub8((cpu.ecx as u8), 0x14u8); }
  if (cpu.cf || cpu.zf) { pc = 0x113de72; continue; }
  pc = 0x113de66; continue;
 }
 0x113de66 => {
  { let v: u32 = cpu.sar32(cpu.edx, 21u32); cpu.edx = v; }
  { let v: u32 = cpu.rcr32(cpu.eax, 1u32); cpu.eax = v; }
  { let v: u8 = (cpu.ecx as u8).wrapping_sub(0x15u8); Cpu::set_low8(&mut cpu.ecx, v); }
  { let v: u32 = cpu.sar32(cpu.eax, (cpu.ecx & 0xff)); cpu.eax = v; }
  pc = 0x113de74; continue;
 }
 0x113de72 => {
  { let v: u32 = cpu.sar32(cpu.edx, (cpu.ecx & 0xff)); cpu.edx = v; }
  pc = 0x113de74; continue;
 }
 0x113de74 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)) & cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)) & cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = !cpu.edx; cpu.edx = v; }
  { let v: u32 = !cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.ebp = v; }
  { let v: u32 = cpu.edx & cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.eax & cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  cpu.push(0x113de8b); f_0113deef(cpu); if cpu.returned_to != 0x113de8b { return; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.or32(cpu.edx, cpu.edx); cpu.edx = v; }
  if cpu.zf { pc = 0x113de98; continue; }
  pc = 0x113de90; continue;
 }
 0x113de90 => {
  { let v: u32 = cpu.esi & 0x80000000u32; cpu.esi = v; }
  { let v: u32 = cpu.or32(cpu.edx, cpu.esi); cpu.edx = v; }
  pc = 0x113de98; continue;
 }
 0x113de98 => {
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0113dea4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x113dea4); }
 let mut pc: u32 = 0x113dea4;
 loop { match pc {
 0x113dea4 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.eax); cpu.eax = v; }
  pc = 0x113deb2; continue;
 }
 0x113deb2 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); Cpu::set_low8(&mut cpu.eax, v); }
  { cpu.sub8((cpu.eax as u8), 0x0u8); }
  if cpu.zf { pc = 0x113ded6; continue; }
  pc = 0x113deb8; continue;
 }
 0x113deb8 => {
  { let v: u32 = cpu.edx; cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.adc32(cpu.edx, cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.adc32(cpu.edx, cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, cpu.ebx); cpu.ecx = v; }
  { let v: u32 = cpu.adc32(cpu.edx, cpu.edi); cpu.edx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.adc32(cpu.edx, cpu.edx); cpu.edx = v; }
  { let v: u8 = (cpu.eax as u8) & 0xfu8; Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.add32(cpu.ecx, cpu.eax); cpu.ecx = v; }
  { let v: u32 = cpu.adc32(cpu.edx, 0x0u32); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  cpu.poll(); pc = 0x113deb2; continue;
 }
 0x113ded6 => {
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = 0x43300000u32; cpu.edi = v; }
  cpu.push(0x113dee2); f_0113deef(cpu); if cpu.returned_to != 0x113dee2 { return; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0113deef(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x113deef); }
 let mut pc: u32 = 0x113deef;
 loop { match pc {
 0x113deef => {
  { let v: u32 = cpu.esi.wrapping_sub(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.esi | cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.or32(cpu.esi, cpu.edx); cpu.esi = v; }
  if cpu.zf { pc = 0x113df3f; continue; }
  pc = 0x113def7; continue;
 }
 0x113def7 => {
  { cpu.and32(cpu.edx, 0xfff00000u32); }
  if !cpu.zf { pc = 0x113df13; continue; }
  pc = 0x113deff; continue;
 }
 0x113deff => {
  { let v: u32 = cpu.edi.wrapping_sub(0x100000u32); cpu.edi = v; }
  { let v: u32 = cpu.add32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.adc32(cpu.edx, cpu.edx); cpu.edx = v; }
  { cpu.and32(cpu.edx, 0xfff00000u32); }
  if cpu.zf { cpu.poll(); pc = 0x113deff; continue; }
  pc = 0x113df11; continue;
 }
 0x113df11 => {
  pc = 0x113df37; continue;
 }
 0x113df13 => {
  { cpu.and32(cpu.edx, 0xffe00000u32); }
  if cpu.zf { pc = 0x113df37; continue; }
  pc = 0x113df1b; continue;
 }
 0x113df1b => {
  { let v: u32 = cpu.edi.wrapping_add(0x100000u32); cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.edx, 1u32); cpu.edx = v; }
  { let v: u32 = cpu.rcr32(cpu.eax, 1u32); cpu.eax = v; }
  { let v: u32 = cpu.rcr32(cpu.esi, 1u32); cpu.esi = v; }
  { cpu.and32(cpu.edx, 0xffe00000u32); }
  if !cpu.zf { cpu.poll(); pc = 0x113df1b; continue; }
  pc = 0x113df2f; continue;
 }
 0x113df2f => {
  { let v: u32 = cpu.adc32(cpu.esi, cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.adc32(cpu.eax, 0x0u32); cpu.eax = v; }
  { let v: u32 = cpu.adc32(cpu.edx, 0x0u32); cpu.edx = v; }
  pc = 0x113df37; continue;
 }
 0x113df37 => {
  { let v: u32 = cpu.edx & 0xfffffu32; cpu.edx = v; }
  { let v: u32 = cpu.or32(cpu.edx, cpu.edi); cpu.edx = v; }
  pc = 0x113df3f; continue;
 }
 0x113df3f => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0113df40(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x113df40); }
 let mut pc: u32 = 0x113df40;
 loop { match pc {
 0x113df40 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x1189a0au32); Cpu::set_low8(&mut cpu.eax, v); }
  { cpu.sub32(cpu.eax, 0x1u32); }
  if !cpu.zf { pc = 0x113df59; continue; }
  pc = 0x113df50; continue;
 }
 0x113df50 => {
  { cpu.sub8(cpu.r8(0x1189a0bu32), 0x0u8); }
  if cpu.zf { pc = 0x113df60; continue; }
  pc = 0x113df59; continue;
 }
 0x113df59 => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  pc = 0x113df62; continue;
 }
 0x113df60 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x113df62; continue;
 }
 0x113df62 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x113e087; continue; }
  pc = 0x113df6a; continue;
 }
 0x113df6a => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x1189a0au32); Cpu::set_low8(&mut cpu.eax, v); }
  { cpu.sub32(cpu.eax, 0x9u32); }
  { let v: u8 = (!cpu.zf) as u8; Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.and32(cpu.eax, 0xffu32); cpu.eax = v; }
  if cpu.zf { pc = 0x113e087; continue; }
  pc = 0x113df82; continue;
 }
 0x113df82 => {
  { let v: u32 = cpu.r32(0x118976cu32); cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x113e08c; continue; }
  pc = 0x113df90; continue;
 }
 0x113df90 => {
  { let v: u32 = cpu.edx; cpu.ebx = v; }
  pc = 0x113df96; continue;
 }
 0x113df94 => {
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  pc = 0x113df96; continue;
 }
 0x113df96 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if !cpu.zf { cpu.poll(); pc = 0x113df94; continue; }
  pc = 0x113df9d; continue;
 }
 0x113df9d => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_add(cpu.esi); cpu.edi = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.edi)), 0xffffffffu32); }
  if !cpu.zf { pc = 0x113e08c; continue; }
  pc = 0x113dfad; continue;
 }
 0x113dfad => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.ebx); cpu.eax = v; }
  { cpu.sub32(cpu.edi, cpu.eax); }
  if !cpu.zf { pc = 0x113e08c; continue; }
  pc = 0x113dfb9; continue;
 }
 0x113dfb9 => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.esi)), 0x1000u32); }
  if cpu.cf { pc = 0x113e08c; continue; }
  pc = 0x113dfc5; continue;
 }
 0x113dfc5 => {
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x113dfcb); f_011369d0(cpu); if cpu.returned_to != 0x113dfcb { return; }
  { let v: u32 = cpu.edi.wrapping_add(0x4u32); cpu.edi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if !cpu.zf { pc = 0x113e08c; continue; }
  pc = 0x113dfd9; continue;
 }
 0x113dfd9 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.r32(0x0u32.wrapping_add(cpu.esi))); cpu.edi = v; }
  { cpu.sub32(cpu.edi, 0x2cu32); }
  if (cpu.cf || cpu.zf) { pc = 0x113e033; continue; }
  pc = 0x113dfe2; continue;
 }
 0x113dfe2 => {
  { let v: u32 = 0xfffu32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v: u8 = (cpu.eax as u8) ^ (cpu.eax as u8); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u8 = ((cpu.eax >> 8) as u8) & 0xf0u8; Cpu::set_high8(&mut cpu.eax, v); }
  { let v: u32 = cpu.eax.wrapping_sub(0x4u32); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if !cpu.zf { pc = 0x113e018; continue; }
  pc = 0x113dff4; continue;
 }
 0x113dff4 => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x1cu32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = 0x20u32.wrapping_add(cpu.ebx); cpu.edi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x24u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebx)); cpu.edi = v; }
  { cpu.sub32(cpu.esi, cpu.edi); }
  if !cpu.zf { pc = 0x113e028; continue; }
  pc = 0x113e010; continue;
 }
 0x113e010 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.ebx), v); }
  pc = 0x113e028; continue;
 }
 0x113e018 => {
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.esi); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.edi); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  pc = 0x113e028; continue;
 }
 0x113e028 => {
  { let v: u32 = 0x4u32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x113e06c; continue;
 }
 0x113e033 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x113e045; continue; }
  pc = 0x113e03a; continue;
 }
 0x113e03a => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  pc = 0x113e050; continue;
 }
 0x113e045 => {
  { let v: u32 = cpu.r32(0x118976cu32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x118976cu32, v); }
  pc = 0x113e050; continue;
 }
 0x113e050 => {
  { cpu.sub32(cpu.ebx, cpu.r32(0x1189770u32)); }
  if !cpu.zf { pc = 0x113e06c; continue; }
  pc = 0x113e058; continue;
 }
 0x113e058 => {
  { let v: u32 = cpu.r32(0x118976cu32); cpu.ebx = v; }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x1189770u32, v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x1189774u32, v); }
  pc = 0x113e06c; continue;
 }
 0x113e06c => {
  { let v: u8 = (cpu.edx as u8) ^ (cpu.edx as u8); Cpu::set_low8(&mut cpu.edx, v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x127a768u32, v); }
  cpu.push(0x113e07a); f_01136a9a(cpu); if cpu.returned_to != 0x113e07a { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if !cpu.zf { pc = 0x113e08c; continue; }
  pc = 0x113e082; continue;
 }
 0x113e082 => {
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x113e087 => {
  cpu.push(0x113e08c); f_0112b4ac(cpu); if cpu.returned_to != 0x113e08c { return; }
  pc = 0x113e08c; continue;
 }
 0x113e08c => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0113e093(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x113e093); }
 let mut pc: u32 = 0x113e093;
 loop { match pc {
 0x113e093 => {
  f_0113e399(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0113e098(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x113e098); }
 let mut pc: u32 = 0x113e098;
 loop { match pc {
 0x113e098 => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x11899fcu32); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x11899fcu32, v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x113e0b2; continue; }
  pc = 0x113e0a9; continue;
 }
 0x113e0a9 => {
  { let v: u8 = 0x1u8; Cpu::set_high8(&mut cpu.eax, v); }
  { cpu.interrupt(0x21); }
  { let v: u32 = cpu.and32(cpu.eax, 0xffu32); cpu.eax = v; }
  pc = 0x113e0b2; continue;
 }
 0x113e0b2 => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0113e0b3(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x113e0b3); }
 let mut pc: u32 = 0x113e0b3;
 loop { match pc {
 0x113e0b3 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u8 = 0x3fu8; Cpu::set_high8(&mut cpu.eax, v); }
  { cpu.interrupt(0x21); }
  { let v: u32 = cpu.rcl32(cpu.eax, 1u32); cpu.eax = v; }
  { let v: u32 = cpu.ror32(cpu.eax, 1u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x113e0dc; continue; }
  pc = 0x113e0ce; continue;
 }
 0x113e0ce => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u16 = (cpu.edx as u16); Cpu::set_low16(&mut cpu.eax, v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x113e0d9); f_01122d6b(cpu); if cpu.returned_to != 0x113e0d9 { return; }
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  pc = 0x113e0dc; continue;
 }
 0x113e0dc => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0113e0de(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x113e0de); }
 let mut pc: u32 = 0x113e0de;
 loop { match pc {
 0x113e0de => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax & 0x1fu32; cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x8u32); }
  if cpu.zf { pc = 0x113e108; continue; }
  pc = 0x113e0f0; continue;
 }
 0x113e0f0 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { cpu.and32(cpu.edx, 0x7fffffffu32); }
  if !cpu.zf { pc = 0x113e108; continue; }
  pc = 0x113e0fe; continue;
 }
 0x113e0fe => {
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if !cpu.zf { pc = 0x113e108; continue; }
  pc = 0x113e102; continue;
 }
 0x113e102 => {
  { let v: u16 = (cpu.eax as u16) | 0x1080u16; Cpu::set_low16(&mut cpu.eax, v); }
  pc = 0x113e10c; continue;
 }
 0x113e108 => {
  { let v: u16 = (cpu.eax as u16) | 0x1040u16; Cpu::set_low16(&mut cpu.eax, v); }
  pc = 0x113e10c; continue;
 }
 0x113e10c => {
  { let v: u32 = 0x8u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x113e116); f_0113e3c7(cpu); if cpu.returned_to != 0x113e116 { return; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ebp); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0113e138(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x113e138); }
 let mut pc: u32 = 0x113e138;
 loop { match pc {
 0x113e138 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.rf64(0x8u32.wrapping_add(cpu.esp)); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.fpush(v); }
  cpu.push(0x113e144); f_0110feba(cpu); if cpu.returned_to != 0x113e144 { return; }
  { let v = cpu.st(1) - cpu.st(0); cpu.set_st(1, v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.sub32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  {  }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edx = v; }
  {  }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0113e158(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x113e158); }
 let mut pc: u32 = 0x113e158;
 loop { match pc {
 0x113e158 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x113e15f); f_0113e267(cpu); if cpu.returned_to != 0x113e15f { return; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.eax); cpu.eax = v; }
  pc = 0x113e16a; continue;
 }
 0x113e16a => {
  { cpu.sub32(cpu.edx, cpu.r32(0x0u32.wrapping_add(cpu.edi))); }
  if !cpu.zf { pc = 0x113e173; continue; }
  pc = 0x113e16f; continue;
 }
 0x113e16f => {
  { cpu.sub32(cpu.ecx, cpu.r32(0x4u32.wrapping_add(cpu.edi))); }
  pc = 0x113e173; continue;
 }
 0x113e173 => {
  if cpu.cf { pc = 0x113e17b; continue; }
  pc = 0x113e175; continue;
 }
 0x113e175 => {
  { let v: u32 = cpu.edi.wrapping_add(0x8u32); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  cpu.poll(); pc = 0x113e16a; continue;
 }
 0x113e17b => {
  { let v: u32 = cpu.edi.wrapping_sub(0x8u32); cpu.edi = v; }
  pc = 0x113e17e; continue;
 }
 0x113e17e => {
  { cpu.sub32(cpu.edx, cpu.r32(0x0u32.wrapping_add(cpu.edi))); }
  if !cpu.zf { pc = 0x113e187; continue; }
  pc = 0x113e183; continue;
 }
 0x113e183 => {
  { cpu.sub32(cpu.ecx, cpu.r32(0x4u32.wrapping_add(cpu.edi))); }
  pc = 0x113e187; continue;
 }
 0x113e187 => {
  if !cpu.cf { pc = 0x113e18f; continue; }
  pc = 0x113e189; continue;
 }
 0x113e189 => {
  { let v: u32 = cpu.edi.wrapping_sub(0x8u32); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  cpu.poll(); pc = 0x113e17e; continue;
 }
 0x113e18f => {
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0113e192(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x113e192); }
 let mut pc: u32 = 0x113e192;
 loop { match pc {
 0x113e192 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.ebp = v; }
  { let v: u32 = cpu.ebp & 0xfff00000u32; cpu.ebp = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebp; cpu.ebx = v; }
  { let v: u32 = cpu.ebx ^ 0x100000u32; cpu.ebx = v; }
  { let v: u32 = cpu.shr32(cpu.ebp, 20u32); cpu.ebp = v; }
  { let v: u32 = cpu.sub32(cpu.ebp, 0x433u32); cpu.ebp = v; }
  if cpu.zf { pc = 0x113e1f0; continue; }
  pc = 0x113e1bb; continue;
 }
 0x113e1bb => {
  if (cpu.cf || cpu.zf) { pc = 0x113e1c6; continue; }
  pc = 0x113e1bd; continue;
 }
 0x113e1bd => {
  { let v: u32 = cpu.shl32(cpu.ecx, 1u32); cpu.ecx = v; }
  { let v: u32 = cpu.rcl32(cpu.ebx, 1u32); cpu.ebx = v; }
  { let v: u32 = cpu.dec32(cpu.ebp); cpu.ebp = v; }
  if !cpu.zf { cpu.poll(); pc = 0x113e1bd; continue; }
  pc = 0x113e1c4; continue;
 }
 0x113e1c4 => {
  pc = 0x113e1f0; continue;
 }
 0x113e1c6 => {
  { let v: u32 = cpu.eax.wrapping_sub(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_sub(cpu.esi); cpu.esi = v; }
  pc = 0x113e1ca; continue;
 }
 0x113e1ca => {
  { let v: u32 = cpu.shr32(cpu.ebx, 1u32); cpu.ebx = v; }
  { let v: u32 = cpu.rcr32(cpu.ecx, 1u32); cpu.ecx = v; }
  { let v: u32 = cpu.rcr32(cpu.eax, 1u32); cpu.eax = v; }
  { let v: u32 = cpu.adc32(cpu.esi, cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  if !cpu.zf { cpu.poll(); pc = 0x113e1ca; continue; }
  pc = 0x113e1d5; continue;
 }
 0x113e1d5 => {
  { cpu.sub32(cpu.eax, 0x80000000u32); }
  if cpu.cf { pc = 0x113e1f0; continue; }
  pc = 0x113e1dc; continue;
 }
 0x113e1dc => {
  if !cpu.zf { pc = 0x113e1ea; continue; }
  pc = 0x113e1de; continue;
 }
 0x113e1de => {
  { let v: u32 = cpu.or32(cpu.esi, cpu.esi); cpu.esi = v; }
  if !cpu.zf { pc = 0x113e1ea; continue; }
  pc = 0x113e1e2; continue;
 }
 0x113e1e2 => {
  { cpu.and32(cpu.ecx, 0x1u32); }
  if cpu.zf { pc = 0x113e1f0; continue; }
  pc = 0x113e1ea; continue;
 }
 0x113e1ea => {
  { let v: u32 = cpu.add32(cpu.ecx, 0x1u32); cpu.ecx = v; }
  { let v: u32 = cpu.adc32(cpu.ebx, 0x0u32); cpu.ebx = v; }
  pc = 0x113e1f0; continue;
 }
 0x113e1f0 => {
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.edx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0113e1fd(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x113e1fd); }
 let mut pc: u32 = 0x113e1fd;
 loop { match pc {
 0x113e1fd => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.ebp = v; }
  { let v: u32 = cpu.ebp.wrapping_add(cpu.ebx); cpu.ebp = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.eax; cpu.push(v); }
  pc = 0x113e212; continue;
 }
 0x113e212 => {
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = 0x2710u32; cpu.edi = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.or32(cpu.eax, cpu.eax); cpu.eax = v; }
  if !cpu.zf { pc = 0x113e225; continue; }
  pc = 0x113e21e; continue;
 }
 0x113e21e => {
  { let v: u32 = cpu.or32(cpu.ecx, cpu.ecx); cpu.ecx = v; }
  if !cpu.zf { pc = 0x113e227; continue; }
  pc = 0x113e222; continue;
 }
 0x113e222 => {
  { let v = cpu.eax; cpu.push(v); }
  pc = 0x113e23d; continue;
 }
 0x113e225 => {
  { let v = cpu.edi; cpu.div32(v); }
  pc = 0x113e227; continue;
 }
 0x113e227 => {
  { let a = cpu.ecx; let b = cpu.eax; { let v: u32 = b; cpu.ecx = v; } { let v: u32 = a; cpu.eax = v; } }
  { let v = cpu.edi; cpu.div32(v); }
  { let a = cpu.ecx; let b = cpu.eax; { let v: u32 = b; cpu.ecx = v; } { let v: u32 = a; cpu.eax = v; } }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u8 = 0x64u8; Cpu::set_low8(&mut cpu.edx, v); }
  { let v = (cpu.edx as u8); cpu.div8(v); }
  { let v: u8 = ((cpu.eax >> 8) as u8); Cpu::set_low8(&mut cpu.edx, v); }
  { let v: u8 = 0x0u8; Cpu::set_high8(&mut cpu.eax, v); }
  cpu.unimplemented(0x113e236, "Aam");
  { let a = cpu.edx; let b = cpu.eax; { let v: u32 = b; cpu.edx = v; } { let v: u32 = a; cpu.eax = v; } }
  { let v: u8 = 0x0u8; Cpu::set_high8(&mut cpu.eax, v); }
  cpu.unimplemented(0x113e23b, "Aam");
  pc = 0x113e23d; continue;
 }
 0x113e23d => {
  { let v: u16 = (cpu.eax as u16).wrapping_add(0x3030u16); Cpu::set_low16(&mut cpu.eax, v); }
  { let v: u16 = (cpu.edx as u16).wrapping_add(0x3030u16); Cpu::set_low16(&mut cpu.edx, v); }
  { let v: u32 = cpu.sub32(cpu.ebp, 0x4u32); cpu.ebp = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x3u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.dec32(cpu.ebx); cpu.ebx = v; }
  if cpu.zf { pc = 0x113e261; continue; }
  pc = 0x113e24f; continue;
 }
 0x113e24f => {
  { let v: u8 = ((cpu.eax >> 8) as u8); cpu.w8(0x2u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.dec32(cpu.ebx); cpu.ebx = v; }
  if cpu.zf { pc = 0x113e261; continue; }
  pc = 0x113e255; continue;
 }
 0x113e255 => {
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x1u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.dec32(cpu.ebx); cpu.ebx = v; }
  if cpu.zf { pc = 0x113e261; continue; }
  pc = 0x113e25b; continue;
 }
 0x113e25b => {
  { let v: u8 = ((cpu.edx >> 8) as u8); cpu.w8(0x0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.dec32(cpu.ebx); cpu.ebx = v; }
  if !cpu.zf { cpu.poll(); pc = 0x113e212; continue; }
  pc = 0x113e261; continue;
 }
 0x113e261 => {
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0113e267(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x113e267); }
 let mut pc: u32 = 0x113e267;
 loop { match pc {
 0x113e267 => {
  cpu.push(0x113e26c); f_0113e31c(cpu); if cpu.returned_to != 0x113e26c { return; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = (cpu.eax as u8) | cpu.r8(0x0u32.wrapping_add(cpu.eax)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.bases[4])).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.bases[4]), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = (cpu.eax as u8).wrapping_add(((cpu.ecx >> 8) as u8)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.eax))); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.add8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), (cpu.edx as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  cpu.unimplemented(0x113e299, "Daa");
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x186u32); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x42u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x42u32.wrapping_add(cpu.eax), v); }
  cpu.unimplemented(0x113e2aa, "Sldt");
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x9896u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x9896u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.add8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), (cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  if { cpu.ecx = cpu.ecx.wrapping_sub(1); cpu.ecx != 0 && cpu.zf } { cpu.poll(); pc = 0x113e2b0; continue; }
  pc = 0x113e2bb; continue;
 }
 0x113e2b0 => {
  { let v: u8 = cpu.adc8(cpu.r8(0x98u32.wrapping_add(cpu.esi)), 0x0u8); cpu.w8(0x98u32.wrapping_add(cpu.esi), v); }
  { let v: u8 = cpu.add8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), (cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  if { cpu.ecx = cpu.ecx.wrapping_sub(1); cpu.ecx != 0 && cpu.zf } { cpu.poll(); pc = 0x113e2b0; continue; }
  pc = 0x113e2bb; continue;
 }
 0x113e2bb => {
  { let v: u32 = cpu.eax.wrapping_add(0x0u32); cpu.eax = v; }
  { let v: u8 = (cpu.edx as u8).wrapping_add((cpu.ecx as u8)); Cpu::set_low8(&mut cpu.edx, v); }
  cpu.push(0x113e2c9); cpu.call(0x0); if cpu.returned_to != 0x113e2c9 { return; }
  { let v: u8 = cpu.port_in(0xbu16, 1) as u8; Cpu::set_low8(&mut cpu.eax, v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v = cpu.pop(); cpu.set_segment(2, v as u16); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  cpu.push(0x113e2d6); cpu.call(0x1fc2b4c); if cpu.returned_to != 0x113e2d6 { return; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.edx as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { cpu.movs(4, false); }
  cpu.unimplemented(0x113e2db, "Aam");
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)) | cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x5af34e72u32); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.add8(cpu.r8(0x7au32.wrapping_add(cpu.eax)), (cpu.eax as u8)); cpu.w8(0x7au32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.adc8(cpu.r8(0xffffff8du32.wrapping_add(cpu.esi)), ((cpu.ebx >> 8) as u8)); cpu.w8(0xffffff8du32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.eax))); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x86f2a4c6u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x86f2a4c6u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.eax & cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.shr32(cpu.r32(0x78u32.wrapping_add(cpu.edi)), 69u32); cpu.w32(0x78u32.wrapping_add(cpu.edi), v); }
  cpu.unimplemented(0x113e2fe, "Arpl");
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0xffffffb3u32.wrapping_add(cpu.ebp)); Cpu::set_low8(&mut cpu.ebx, v); }
  { let v: u8 = 0xe0u8; Cpu::set_high8(&mut cpu.edx, v); }
  { let v: u32 = cpu.eax | 0xa7640000u32; cpu.eax = v; }
  { let v: u8 = cpu.add8((cpu.eax as u8), 0x23u8); Cpu::set_low8(&mut cpu.eax, v); }
  cpu.call(0x113e30e); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0113e31c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x113e31c); }
 let mut pc: u32 = 0x113e31c;
 loop { match pc {
 0x113e31c => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0113e31e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x113e31e); }
 let mut pc: u32 = 0x113e31e;
 loop { match pc {
 0x113e31e => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, 0x7fffffffu32); }
  if !cpu.zf { pc = 0x113e342; continue; }
  pc = 0x113e33e; continue;
 }
 0x113e33e => {
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x113e377; continue; }
  pc = 0x113e342; continue;
 }
 0x113e342 => {
  { let v: u32 = cpu.r32(0x6u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.edx & 0x7ff0u32; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x6u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.edx & 0xffffu32; cpu.edx = v; }
  { let v: u32 = cpu.ebx & 0x800fu32; cpu.ebx = v; }
  { let v: u32 = cpu.sar32(cpu.edx, 4u32); cpu.edx = v; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x6u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx | 0x3fe0u32; cpu.ecx = v; }
  { let v: u32 = cpu.edx.wrapping_sub(0x3feu32); cpu.edx = v; }
  { let v: u16 = (cpu.ecx as u16); cpu.w16(0x6u32.wrapping_add(cpu.esp), v); }
  pc = 0x113e377; continue;
 }
 0x113e377 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0113e399(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x113e399); }
 let mut pc: u32 = 0x113e399;
 loop { match pc {
 0x113e399 => {
  { cpu.sub32(cpu.r32(0x1189758u32), 0x113e555u32); }
  if cpu.zf { f_0113e5b2(cpu); return; }
  pc = 0x113e3a9; continue;
 }
 0x113e3a9 => {
  { let v: u32 = 0x113d291u32; cpu.w32(0x1189a15u32, v); }
  cpu.push(0x113e3b8); f_0113e4f8(cpu); if cpu.returned_to != 0x113e3b8 { return; }
  { let v: u32 = 0x113e555u32; cpu.w32(0x1189758u32, v); }
  f_0113e5b2(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0113e3c7(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x113e3c7); }
 let mut pc: u32 = 0x113e3c7;
 loop { match pc {
 0x113e3c7 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x113e3db); f_0113e3fa(cpu); if cpu.returned_to != 0x113e3db { return; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0113e3fa(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x113e3fa); }
 let mut pc: u32 = 0x113e3fa;
 loop { match pc {
 0x113e3fa => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x30u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffd0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffd4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffd8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  { cpu.and8((cpu.edx as u8), 0x40u8); }
  if cpu.zf { pc = 0x113e42d; continue; }
  pc = 0x113e426; continue;
 }
 0x113e426 => {
  { let v: u32 = 0x1u32; cpu.ebx = v; }
  pc = 0x113e467; continue;
 }
 0x113e42d => {
  { cpu.and8((cpu.edx as u8), 0x80u8); }
  if cpu.zf { pc = 0x113e439; continue; }
  pc = 0x113e432; continue;
 }
 0x113e432 => {
  { let v: u32 = 0x2u32; cpu.ebx = v; }
  pc = 0x113e467; continue;
 }
 0x113e439 => {
  { cpu.and8(((cpu.edx >> 8) as u8), 0x1u8); }
  if cpu.zf { pc = 0x113e445; continue; }
  pc = 0x113e43e; continue;
 }
 0x113e43e => {
  { let v: u32 = 0x3u32; cpu.ebx = v; }
  pc = 0x113e467; continue;
 }
 0x113e445 => {
  { cpu.and8(((cpu.edx >> 8) as u8), 0x8u8); }
  if cpu.zf { pc = 0x113e451; continue; }
  pc = 0x113e44a; continue;
 }
 0x113e44a => {
  { let v: u32 = 0x4u32; cpu.ebx = v; }
  pc = 0x113e467; continue;
 }
 0x113e451 => {
  { cpu.and8(((cpu.edx >> 8) as u8), 0x2u8); }
  if cpu.zf { pc = 0x113e45d; continue; }
  pc = 0x113e456; continue;
 }
 0x113e456 => {
  { let v: u32 = 0x6u32; cpu.ebx = v; }
  pc = 0x113e467; continue;
 }
 0x113e45d => {
  { cpu.and8(((cpu.edx >> 8) as u8), 0x4u8); }
  if cpu.zf { pc = 0x113e467; continue; }
  pc = 0x113e462; continue;
 }
 0x113e462 => {
  { let v: u32 = 0x5u32; cpu.ebx = v; }
  pc = 0x113e467; continue;
 }
 0x113e467 => {
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.eax & 0x1fu32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x1191458u32.wrapping_add(cpu.eax.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffc8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffccu32.wrapping_add(cpu.ebp), v); }
  { cpu.and8(((cpu.edx >> 8) as u8), 0x10u8); }
  if cpu.zf { pc = 0x113e48b; continue; }
  pc = 0x113e47e; continue;
 }
 0x113e47e => {
  { let v = cpu.rf64(0x117b7d0u32); cpu.fpush(v); }
  { let v = -cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf64(0xffffffe0u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  pc = 0x113e4cd; continue;
 }
 0x113e48b => {
  { cpu.and8(((cpu.edx >> 8) as u8), 0x20u8); }
  if cpu.zf { pc = 0x113e49a; continue; }
  pc = 0x113e490; continue;
 }
 0x113e490 => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x113e4cd; continue;
 }
 0x113e49a => {
  { cpu.and8(((cpu.edx >> 8) as u8), 0x40u8); }
  if cpu.zf { pc = 0x113e4ae; continue; }
  pc = 0x113e49f; continue;
 }
 0x113e49f => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = 0x3ff00000u32; cpu.ebx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x113e4cd; continue;
 }
 0x113e4ae => {
  { cpu.and8(((cpu.edx >> 8) as u8), 0x80u8); }
  if cpu.zf { pc = 0x113e4c2; continue; }
  pc = 0x113e4b3; continue;
 }
 0x113e4b3 => {
  { let v: u32 = cpu.r32(0x117b7d0u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x117b7d4u32); cpu.eax = v; }
  pc = 0x113e4ca; continue;
 }
 0x113e4c2 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  pc = 0x113e4ca; continue;
 }
 0x113e4ca => {
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x113e4cd; continue;
 }
 0x113e4cd => {
  { let v: u32 = 0xffffffc8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x113e4d6); f_0113e869(cpu); if cpu.returned_to != 0x113e4d6 { return; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = 0xfffffff8u32.wrapping_add(cpu.ebp); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0113e4f8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x113e4f8); }
 let mut pc: u32 = 0x113e4f8;
 loop { match pc {
 0x113e4f8 => {
  { cpu.sub16(cpu.r16(0x11914b8u32.wrapping_add(cpu.bases[3])), 0x0u16); }
  if !cpu.zf { pc = 0x113e50d; continue; }
  pc = 0x113e502; continue;
 }
 0x113e502 => {
  { cpu.sub8(cpu.r8(0x118667cu32.wrapping_add(cpu.bases[3])), 0x0u8); }
  if cpu.zf { pc = 0x113e50d; continue; }
  pc = 0x113e50b; continue;
 }
 0x113e50b => {
  pc = 0x113e50e; continue;
 }
 0x113e50d => {
  cpu.flat_ds(0x113e50d); cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x113e50e => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { cpu.push(cpu.segments[0] as u32); }
  { cpu.push(cpu.segments[3] as u32); }
  { cpu.sub8(cpu.r8(0x1189a0au32.wrapping_add(cpu.bases[3])), 0x0u8); }
  if !cpu.zf { pc = 0x113e524; continue; }
  pc = 0x113e51d; continue;
 }
 0x113e51d => {
  cpu.flat_ds(0x113e51d); cpu.push(0x113e522); f_0113e9f4(cpu); if cpu.returned_to != 0x113e522 { return; }
  pc = 0x113e549; continue;
 }
 0x113e524 => {
  { cpu.sub8(cpu.r8(0x1189a0au32.wrapping_add(cpu.bases[3])), 0x1u8); }
  if !cpu.zf { pc = 0x113e534; continue; }
  pc = 0x113e52d; continue;
 }
 0x113e52d => {
  cpu.flat_ds(0x113e52d); cpu.push(0x113e532); f_0113e9ae(cpu); if cpu.returned_to != 0x113e532 { return; }
  pc = 0x113e549; continue;
 }
 0x113e534 => {
  { cpu.sub8(cpu.r8(0x1189a0au32.wrapping_add(cpu.bases[3])), 0x9u8); }
  if !cpu.zf { pc = 0x113e544; continue; }
  pc = 0x113e53d; continue;
 }
 0x113e53d => {
  cpu.flat_ds(0x113e53d); cpu.push(0x113e542); f_0113ea4c(cpu); if cpu.returned_to != 0x113e542 { return; }
  pc = 0x113e549; continue;
 }
 0x113e544 => {
  cpu.flat_ds(0x113e544); cpu.push(0x113e549); f_0113e8be(cpu); if cpu.returned_to != 0x113e549 { return; }
  pc = 0x113e549; continue;
 }
 0x113e549 => {
  { let v = cpu.pop(); cpu.set_segment(3, v as u16); }
  cpu.flat_ds(0x113e54a); cpu.push(0x113e54f); f_0113e5b2(cpu); if cpu.returned_to != 0x113e54f { return; }
  { let v = cpu.pop(); cpu.set_segment(0, v as u16); }
  { let v: u32 = cpu.pop(); cpu.edx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  cpu.flat_ds(0x113e554); cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0113e555(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x113e555); }
 let mut pc: u32 = 0x113e555;
 loop { match pc {
 0x113e555 => {
  { cpu.sub16(cpu.r16(0x11914b8u32.wrapping_add(cpu.bases[3])), 0x0u16); }
  if !cpu.zf { pc = 0x113e560; continue; }
  pc = 0x113e55f; continue;
 }
 0x113e55f => {
  cpu.flat_ds(0x113e55f); cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x113e560 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { cpu.push(cpu.segments[3] as u32); }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  {  }
  { let v = cpu.fpu_control; cpu.w16(0x0u32.wrapping_add(cpu.esp), v); }
  {  }
  { let v: u8 = 0x7fu8; cpu.w8(0x0u32.wrapping_add(cpu.esp), v); }
  { cpu.fpu_control = cpu.r16(0x0u32.wrapping_add(cpu.esp)); }
  {  }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.sub8(cpu.r8(0x1189a0au32.wrapping_add(cpu.bases[3])), 0x0u8); }
  if !cpu.zf { pc = 0x113e587; continue; }
  pc = 0x113e580; continue;
 }
 0x113e580 => {
  cpu.flat_ds(0x113e580); cpu.push(0x113e585); f_0113ea32(cpu); if cpu.returned_to != 0x113e585 { return; }
  pc = 0x113e5ac; continue;
 }
 0x113e587 => {
  { cpu.sub8(cpu.r8(0x1189a0au32.wrapping_add(cpu.bases[3])), 0x1u8); }
  if !cpu.zf { pc = 0x113e597; continue; }
  pc = 0x113e590; continue;
 }
 0x113e590 => {
  cpu.flat_ds(0x113e590); cpu.push(0x113e595); f_0113e9db(cpu); if cpu.returned_to != 0x113e595 { return; }
  pc = 0x113e5ac; continue;
 }
 0x113e597 => {
  { cpu.sub8(cpu.r8(0x1189a0au32.wrapping_add(cpu.bases[3])), 0x9u8); }
  if !cpu.zf { pc = 0x113e5a7; continue; }
  pc = 0x113e5a0; continue;
 }
 0x113e5a0 => {
  cpu.flat_ds(0x113e5a0); cpu.push(0x113e5a5); f_0113eaa4(cpu); if cpu.returned_to != 0x113e5a5 { return; }
  pc = 0x113e5ac; continue;
 }
 0x113e5a7 => {
  cpu.flat_ds(0x113e5a7); cpu.push(0x113e5ac); f_0113e981(cpu); if cpu.returned_to != 0x113e5ac { return; }
  pc = 0x113e5ac; continue;
 }
 0x113e5ac => {
  { let v = cpu.pop(); cpu.set_segment(3, v as u16); }
  { let v: u32 = cpu.pop(); cpu.edx = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  cpu.flat_ds(0x113e5b0); cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0113e5b2(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x113e5b2); }
 let mut pc: u32 = 0x113e5b2;
 loop { match pc {
 0x113e5b2 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  {  }
  { let v = cpu.fpu_control; cpu.w16(0x0u32.wrapping_add(cpu.esp), v); }
  {  }
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.esp)) & 0xfff2u16; cpu.w16(0x0u32.wrapping_add(cpu.esp), v); }
  { cpu.fpu_control = cpu.r16(0x0u32.wrapping_add(cpu.esp)); }
  {  }
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0113e5c7(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x113e5c7); } r_0113e5c7(cpu, 0x113e5c7); }
pub fn f_0113e5d4(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x113e5d4); } r_0113e5c7(cpu, 0x113e5d4); }
fn r_0113e5c7(cpu: &mut Cpu, start: u32) {
 let mut pc: u32 = start;
 loop { match pc {
 0x113e5c7 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v: u8 = 0x20u8; Cpu::set_low8(&mut cpu.eax, v); }
  { cpu.port_out(0x20u16, 1, (cpu.eax as u8) as u32); }
  { cpu.port_out(0xa0u16, 1, (cpu.eax as u8) as u32); }
  { let v: u16 = (cpu.eax as u16) ^ (cpu.eax as u16); Cpu::set_low16(&mut cpu.eax, v); }
  { cpu.port_out(0xf0u16, 1, (cpu.eax as u8) as u32); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  pc = 0x113e5d4; continue;
 }
 0x113e5d4 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { cpu.push(cpu.segments[3] as u32); }
  { cpu.push(cpu.segments[0] as u32); }
  { let v: u32 = cpu.esp.wrapping_sub(0x1cu32); cpu.esp = v; }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  cpu.unimplemented(0x113e5e2, "Fnstenv");
  {  }
  {  }
  {  }
  {  }
  cpu.unimplemented(0x113e5ea, "Fndisi");
  {  }
  cpu.flat_ds(0x113e5ed); cpu.push(0x113e5f2); f_01107dd8(cpu); if cpu.returned_to != 0x113e5f2 { return; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = !cpu.edx; cpu.edx = v; }
  { let v: u8 = 0xffu8; Cpu::set_high8(&mut cpu.edx, v); }
  { let v: u32 = cpu.edx & cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.r16(0x10u32.wrapping_add(cpu.ebp)); cpu.set_segment(0, v as u16); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  pc = 0x113e602; continue;
 }
 0x113e602 => {
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.bases[0])); Cpu::set_low16(&mut cpu.ebx, v); }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { cpu.sub8((cpu.ebx as u8), 0xd8u8); }
  if cpu.cf { cpu.poll(); pc = 0x113e602; continue; }
  pc = 0x113e60c; continue;
 }
 0x113e60c => {
  { cpu.sub8((cpu.ebx as u8), 0xdfu8); }
  if (!cpu.cf && !cpu.zf) { cpu.poll(); pc = 0x113e602; continue; }
  pc = 0x113e611; continue;
 }
 0x113e611 => {
  { let v = cpu.r16(0x18u32.wrapping_add(cpu.ebp)); cpu.set_segment(0, v as u16); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let a = (cpu.ebx as u8); let b = ((cpu.ebx >> 8) as u8); { let v: u8 = b; Cpu::set_low8(&mut cpu.ebx, v); } { let v: u8 = a; Cpu::set_high8(&mut cpu.ebx, v); } }
  { let v: u8 = 0x0u8; Cpu::set_low8(&mut cpu.ecx, v); }
  { cpu.and8((cpu.edx as u8), 0x20u8); }
  if cpu.zf { pc = 0x113e624; continue; }
  pc = 0x113e620; continue;
 }
 0x113e620 => {
  { let v: u8 = 0x86u8; Cpu::set_low8(&mut cpu.ecx, v); }
  pc = 0x113e670; continue;
 }
 0x113e624 => {
  { cpu.and8((cpu.edx as u8), 0x40u8); }
  if cpu.zf { pc = 0x113e638; continue; }
  pc = 0x113e629; continue;
 }
 0x113e629 => {
  { cpu.and16((cpu.edx as u16), 0x200u16); }
  if !cpu.zf { pc = 0x113e634; continue; }
  pc = 0x113e630; continue;
 }
 0x113e630 => {
  { let v: u8 = 0x8bu8; Cpu::set_low8(&mut cpu.ecx, v); }
  pc = 0x113e636; continue;
 }
 0x113e634 => {
  { let v: u8 = 0x8au8; Cpu::set_low8(&mut cpu.ecx, v); }
  pc = 0x113e636; continue;
 }
 0x113e636 => {
  pc = 0x113e670; continue;
 }
 0x113e638 => {
  { cpu.and8((cpu.edx as u8), 0x1u8); }
  if cpu.zf { pc = 0x113e644; continue; }
  pc = 0x113e63d; continue;
 }
 0x113e63d => {
  cpu.flat_ds(0x113e63d); cpu.push(0x113e642); f_0113e6da(cpu); if cpu.returned_to != 0x113e642 { return; }
  pc = 0x113e670; continue;
 }
 0x113e644 => {
  { cpu.and8((cpu.edx as u8), 0x2u8); }
  if cpu.zf { pc = 0x113e64d; continue; }
  pc = 0x113e649; continue;
 }
 0x113e649 => {
  { let v: u8 = 0x82u8; Cpu::set_low8(&mut cpu.ecx, v); }
  pc = 0x113e670; continue;
 }
 0x113e64d => {
  { cpu.and8((cpu.edx as u8), 0x8u8); }
  if cpu.zf { pc = 0x113e65b; continue; }
  pc = 0x113e652; continue;
 }
 0x113e652 => {
  cpu.flat_ds(0x113e652); cpu.push(0x113e657); f_0113e767(cpu); if cpu.returned_to != 0x113e657 { return; }
  { let v: u8 = 0x84u8; Cpu::set_low8(&mut cpu.ecx, v); }
  pc = 0x113e670; continue;
 }
 0x113e65b => {
  { cpu.and8((cpu.edx as u8), 0x10u8); }
  if cpu.zf { pc = 0x113e664; continue; }
  pc = 0x113e660; continue;
 }
 0x113e660 => {
  { let v: u8 = 0x85u8; Cpu::set_low8(&mut cpu.ecx, v); }
  pc = 0x113e670; continue;
 }
 0x113e664 => {
  { cpu.and8((cpu.edx as u8), 0x4u8); }
  if cpu.zf { pc = 0x113e670; continue; }
  pc = 0x113e669; continue;
 }
 0x113e669 => {
  cpu.flat_ds(0x113e669); cpu.push(0x113e66e); f_0113e7b9(cpu); if cpu.returned_to != 0x113e66e { return; }
  { let v: u8 = 0x83u8; Cpu::set_low8(&mut cpu.ecx, v); }
  pc = 0x113e670; continue;
 }
 0x113e670 => {
  { cpu.sub8((cpu.ecx as u8), 0x0u8); }
  if cpu.zf { pc = 0x113e6c0; continue; }
  pc = 0x113e675; continue;
 }
 0x113e675 => {
  { let v = cpu.r32(0x11899ecu32.wrapping_add(cpu.bases[3])); cpu.push(v); }
  { let v: u16 = (cpu.segments[2] as u16); cpu.w16(0x11916dau32.wrapping_add(cpu.bases[3]), v); }
  { let v: u32 = cpu.esp; cpu.w32(0x11916dcu32.wrapping_add(cpu.bases[3]), v); }
  { cpu.push(cpu.segments[3] as u32); }
  { let v = cpu.pop(); cpu.set_segment(2, v as u16); }
  { let v: u32 = 0x11916dau32; cpu.esp = v; }
  { let v: u32 = 0x11914dau32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x11899ecu32.wrapping_add(cpu.bases[3]), v); }
  { let v: u32 = (cpu.ecx as u8) as u32; cpu.eax = v; }
  let t = cpu.r32(0x1189a15u32.wrapping_add(cpu.bases[3])); cpu.flat_ds(0x113e69e); cpu.push(0x113e6a4); cpu.call(t); if cpu.returned_to != 0x113e6a4 { return; }
  { let v = cpu.r16(0x11916dau32.wrapping_add(cpu.bases[3])); cpu.set_segment(2, v as u16); }
  { let v: u32 = cpu.r32(0x11916dcu32.wrapping_add(cpu.bases[3])); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.w32(0x11899ecu32.wrapping_add(cpu.bases[3]), v); }
  { let v: u16 = 0x0u16; cpu.w16(0x11916dau32.wrapping_add(cpu.bases[3]), v); }
  pc = 0x113e6c0; continue;
 }
 0x113e6c0 => {
  {  }
  {  }
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.ebp)) & 0xff72u16; cpu.w16(0x0u32.wrapping_add(cpu.ebp), v); }
  { cpu.fpu_control = cpu.r16(0x0u32.wrapping_add(cpu.ebp)); }
  {  }
  { let v: u32 = cpu.esp.wrapping_add(0x1cu32); cpu.esp = v; }
  { let v = cpu.pop(); cpu.set_segment(0, v as u16); }
  { let v = cpu.pop(); cpu.set_segment(3, v as u16); }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  cpu.flat_ds(0x113e6d9); cpu.returned_to = cpu.pop(); cpu.pop(); let f = cpu.pop(); cpu.set_flags(f); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0113e6da(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x113e6da); }
 let mut pc: u32 = 0x113e6da;
 loop { match pc {
 0x113e6da => {
  { let v: u8 = 0x81u8; Cpu::set_low8(&mut cpu.ecx, v); }
  { cpu.sub16((cpu.ebx as u16), 0xd9fau16); }
  if !cpu.zf { pc = 0x113e6e6; continue; }
  pc = 0x113e6e3; continue;
 }
 0x113e6e3 => {
  { let v: u8 = 0x88u8; Cpu::set_low8(&mut cpu.ecx, v); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x113e6e6 => {
  { cpu.sub16((cpu.ebx as u16), 0xd9f1u16); }
  if !cpu.zf { pc = 0x113e6f0; continue; }
  pc = 0x113e6ed; continue;
 }
 0x113e6ed => {
  { let v: u8 = 0x8eu8; Cpu::set_low8(&mut cpu.ecx, v); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x113e6f0 => {
  { cpu.sub16((cpu.ebx as u16), 0xd9f8u16); }
  if cpu.zf { pc = 0x113e6fc; continue; }
  pc = 0x113e6f7; continue;
 }
 0x113e6f7 => {
  { cpu.sub16((cpu.ebx as u16), 0xd9f5u16); }
  pc = 0x113e6fc; continue;
 }
 0x113e6fc => {
  if !cpu.zf { pc = 0x113e702; continue; }
  pc = 0x113e6fe; continue;
 }
 0x113e6fe => {
  { let v: u8 = 0x8fu8; Cpu::set_low8(&mut cpu.ecx, v); }
  pc = 0x113e766; continue;
 }
 0x113e702 => {
  { let v: u16 = (cpu.ebx as u16); Cpu::set_low16(&mut cpu.edx, v); }
  { let v: u16 = (cpu.edx as u16) & 0x310u16; Cpu::set_low16(&mut cpu.edx, v); }
  { cpu.sub16((cpu.edx as u16), 0x310u16); }
  if !cpu.zf { pc = 0x113e715; continue; }
  pc = 0x113e711; continue;
 }
 0x113e711 => {
  { let v: u8 = 0x8du8; Cpu::set_low8(&mut cpu.ecx, v); }
  pc = 0x113e766; continue;
 }
 0x113e715 => {
  { let v: u16 = (cpu.edx as u16) & 0x110u16; Cpu::set_low16(&mut cpu.edx, v); }
  { cpu.sub16((cpu.edx as u16), 0x110u16); }
  if !cpu.zf { pc = 0x113e73f; continue; }
  pc = 0x113e721; continue;
 }
 0x113e721 => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { cpu.fpush(0.0); }
  { let v: u8 = (cpu.ebx as u8); Cpu::set_low8(&mut cpu.edx, v); }
  { let v: u8 = (cpu.edx as u8) & 0xc0u8; Cpu::set_low8(&mut cpu.edx, v); }
  { cpu.sub8((cpu.edx as u8), 0xc0u8); }
  if cpu.zf { pc = 0x113e734; continue; }
  pc = 0x113e72f; continue;
 }
 0x113e72f => {
  cpu.push(0x113e734); f_0113e804(cpu); if cpu.returned_to != 0x113e734 { return; }
  pc = 0x113e734; continue;
 }
 0x113e734 => {
  { cpu.and8((cpu.ebx as u8), 0x8u8); }
  if cpu.zf { pc = 0x113e73b; continue; }
  pc = 0x113e739; continue;
 }
 0x113e739 => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  pc = 0x113e73b; continue;
 }
 0x113e73b => {
  { let v: u8 = 0x85u8; Cpu::set_low8(&mut cpu.ecx, v); }
  pc = 0x113e766; continue;
 }
 0x113e73f => {
  { let v: u16 = (cpu.ebx as u16); Cpu::set_low16(&mut cpu.edx, v); }
  { let v: u16 = (cpu.edx as u16) & 0x130u16; Cpu::set_low16(&mut cpu.edx, v); }
  { cpu.sub16((cpu.edx as u16), 0x30u16); }
  if !cpu.zf { pc = 0x113e766; continue; }
  pc = 0x113e74d; continue;
 }
 0x113e74d => {
  { let v: u16 = cpu.r16(0x8u32.wrapping_add(cpu.ebp)); Cpu::set_low16(&mut cpu.edx, v); }
  { let v: u8 = ((cpu.eax >> 8) as u8); Cpu::set_low8(&mut cpu.ecx, v); }
  { let v: u8 = (cpu.ecx as u8) & 0x38u8; Cpu::set_low8(&mut cpu.ecx, v); }
  { let v: u8 = cpu.shr8((cpu.ecx as u8), 2u32); Cpu::set_low8(&mut cpu.ecx, v); }
  { let v: u16 = cpu.ror16((cpu.edx as u16), (cpu.ecx & 0xff)); Cpu::set_low16(&mut cpu.edx, v); }
  { let v: u8 = (cpu.edx as u8) & 0x5u8; Cpu::set_low8(&mut cpu.edx, v); }
  { cpu.sub8((cpu.edx as u8), 0x5u8); }
  if !cpu.zf { pc = 0x113e766; continue; }
  pc = 0x113e764; continue;
 }
 0x113e764 => {
  { let v: u8 = 0x83u8; Cpu::set_low8(&mut cpu.ecx, v); }
  pc = 0x113e766; continue;
 }
 0x113e766 => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0113e767(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x113e767); }
 let mut pc: u32 = 0x113e767;
 loop { match pc {
 0x113e767 => {
  { cpu.sub16((cpu.ebx as u16), 0xd9fdu16); }
  if !cpu.zf { pc = 0x113e770; continue; }
  pc = 0x113e76e; continue;
 }
 0x113e76e => {
  pc = 0x113e7b8; continue;
 }
 0x113e770 => {
  { let v: u16 = (cpu.ebx as u16); Cpu::set_low16(&mut cpu.edx, v); }
  { let v: u16 = (cpu.edx as u16) & 0x110u16; Cpu::set_low16(&mut cpu.edx, v); }
  { cpu.sub16((cpu.edx as u16), 0x110u16); }
  if !cpu.zf { pc = 0x113e79c; continue; }
  pc = 0x113e77f; continue;
 }
 0x113e77f => {
  cpu.push(0x113e784); f_0113e7b9(cpu); if cpu.returned_to != 0x113e784 { return; }
  { let v: u8 = (cpu.ebx as u8); Cpu::set_low8(&mut cpu.edx, v); }
  { let v: u8 = (cpu.edx as u8) & 0xc0u8; Cpu::set_low8(&mut cpu.edx, v); }
  { cpu.sub8((cpu.edx as u8), 0xc0u8); }
  if cpu.zf { pc = 0x113e793; continue; }
  pc = 0x113e78e; continue;
 }
 0x113e78e => {
  cpu.push(0x113e793); f_0113e804(cpu); if cpu.returned_to != 0x113e793 { return; }
  pc = 0x113e793; continue;
 }
 0x113e793 => {
  { cpu.and8((cpu.ebx as u8), 0x8u8); }
  if cpu.zf { pc = 0x113e79a; continue; }
  pc = 0x113e798; continue;
 }
 0x113e798 => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  pc = 0x113e79a; continue;
 }
 0x113e79a => {
  pc = 0x113e7b8; continue;
 }
 0x113e79c => {
  { let v: u8 = (cpu.ebx as u8); Cpu::set_low8(&mut cpu.edx, v); }
  { let v: u8 = (cpu.edx as u8) & 0xc0u8; Cpu::set_low8(&mut cpu.edx, v); }
  { cpu.sub8((cpu.edx as u8), 0xc0u8); }
  if !cpu.zf { pc = 0x113e7b3; continue; }
  pc = 0x113e7a6; continue;
 }
 0x113e7a6 => {
  { let v: u32 = 0x11914c4u32; cpu.esi = v; }
  cpu.push(0x113e7b1); f_0113e7df(cpu); if cpu.returned_to != 0x113e7b1 { return; }
  pc = 0x113e7b8; continue;
 }
 0x113e7b3 => {
  cpu.push(0x113e7b8); f_0113e7b9(cpu); if cpu.returned_to != 0x113e7b8 { return; }
  pc = 0x113e7b8; continue;
 }
 0x113e7b8 => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0113e7b9(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x113e7b9); }
 let mut pc: u32 = 0x113e7b9;
 loop { match pc {
 0x113e7b9 => {
  { let a = cpu.st(0); cpu.fcom(a, 0.0); }
  {  }
  { let v = cpu.fstatus(); cpu.w16(0x14u32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { cpu.and8(((cpu.ebx >> 8) as u8), 0x4u8); }
  if cpu.zf { pc = 0x113e7ce; continue; }
  pc = 0x113e7c6; continue;
 }
 0x113e7c6 => {
  { let v = cpu.rf64(0x11914ceu32); cpu.fpush(v); }
  pc = 0x113e7d4; continue;
 }
 0x113e7ce => {
  { let v = cpu.rf32(0x11914d6u32); cpu.fpush(v); }
  pc = 0x113e7d4; continue;
 }
 0x113e7d4 => {
  { cpu.and16(cpu.r16(0x14u32.wrapping_add(cpu.ebp)), 0x100u16); }
  if cpu.zf { pc = 0x113e7de; continue; }
  pc = 0x113e7dc; continue;
 }
 0x113e7dc => {
  { let v = -cpu.st(0); cpu.set_st(0, v); }
  pc = 0x113e7de; continue;
 }
 0x113e7de => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0113e7df(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x113e7df); }
 let mut pc: u32 = 0x113e7df;
 loop { match pc {
 0x113e7df => {
  { cpu.and8(((cpu.ebx >> 8) as u8), 0x4u8); }
  if !cpu.zf { pc = 0x113e7e8; continue; }
  pc = 0x113e7e4; continue;
 }
 0x113e7e4 => {
  { let v: u8 = 0x0u8; Cpu::set_low8(&mut cpu.edx, v); }
  pc = 0x113e7ed; continue;
 }
 0x113e7e8 => {
  { let v: u8 = (cpu.ebx as u8); Cpu::set_low8(&mut cpu.edx, v); }
  { let v: u8 = cpu.and8((cpu.edx as u8), 0x7u8); Cpu::set_low8(&mut cpu.edx, v); }
  pc = 0x113e7ed; continue;
 }
 0x113e7ed => {
  { let v = cpu.edx; cpu.push(v); }
  pc = 0x113e7ee; continue;
 }
 0x113e7ee => {
  { let v: u8 = cpu.dec8((cpu.edx as u8)); Cpu::set_low8(&mut cpu.edx, v); }
  if (cpu.sf != cpu.of) { pc = 0x113e7f6; continue; }
  pc = 0x113e7f2; continue;
 }
 0x113e7f2 => {
  cpu.unimplemented(0x113e7f2, "Fincstp");
  cpu.poll(); pc = 0x113e7ee; continue;
 }
 0x113e7f6 => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.rf80(0x0u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v: u32 = cpu.pop(); cpu.edx = v; }
  pc = 0x113e7fb; continue;
 }
 0x113e7fb => {
  { let v: u8 = cpu.dec8((cpu.edx as u8)); Cpu::set_low8(&mut cpu.edx, v); }
  if (cpu.sf != cpu.of) { pc = 0x113e803; continue; }
  pc = 0x113e7ff; continue;
 }
 0x113e7ff => {
  cpu.unimplemented(0x113e7ff, "Fdecstp");
  cpu.poll(); pc = 0x113e7fb; continue;
 }
 0x113e803 => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0113e804(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x113e804); }
 let mut pc: u32 = 0x113e804;
 loop { match pc {
 0x113e804 => {
  { cpu.and8((cpu.ebx as u8), 0x4u8); }
  if cpu.zf { pc = 0x113e80e; continue; }
  pc = 0x113e809; continue;
 }
 0x113e809 => {
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.bases[0]), v); }
  pc = 0x113e811; continue;
 }
 0x113e80e => {
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.bases[0]), v); }
  pc = 0x113e811; continue;
 }
 0x113e811 => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0113e812(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x113e812); }
 let mut pc: u32 = 0x113e812;
 loop { match pc {
 0x113e812 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x11916e0u32, v); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0113e81c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x113e81c); }
 let mut pc: u32 = 0x113e81c;
 loop { match pc {
 0x113e81c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x2u32; cpu.push(v); }
  cpu.push(0x113e827); f_0112df85(cpu); if cpu.returned_to != 0x113e827 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x117b828u32.wrapping_add(cpu.eax.wrapping_mul(4))); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x113e83d); f_0113eaab(cpu); if cpu.returned_to != 0x113e83d { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x11752a1u32; cpu.push(v); }
  cpu.push(0x113e84b); f_0113eaab(cpu); if cpu.returned_to != 0x113e84b { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x113e858); f_0113eaab(cpu); if cpu.returned_to != 0x113e858 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0xau32; cpu.push(v); }
  cpu.push(0x113e863); f_011366fe(cpu); if cpu.returned_to != 0x113e863 { return; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0113e869(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x113e869); }
 let mut pc: u32 = 0x113e869;
 loop { match pc {
 0x113e869 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.r32(0x11916e0u32); cpu.push(0x113e87b); cpu.call(t); if cpu.returned_to != 0x113e87b { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x113e8a4; continue; }
  pc = 0x113e882; continue;
 }
 0x113e882 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x113e88e); f_0113e81c(cpu); if cpu.returned_to != 0x113e88e { return; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.sub32(cpu.esi, 0x1u32); }
  if !cpu.zf { pc = 0x113e89f; continue; }
  pc = 0x113e898; continue;
 }
 0x113e898 => {
  cpu.push(0x113e89d); f_0111c4e8(cpu); if cpu.returned_to != 0x113e89d { return; }
  pc = 0x113e8a4; continue;
 }
 0x113e89f => {
  cpu.push(0x113e8a4); f_0111c4f3(cpu); if cpu.returned_to != 0x113e8a4 { return; }
  pc = 0x113e8a4; continue;
 }
 0x113e8a4 => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = 0xfffffff8u32.wrapping_add(cpu.ebp); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0113e8be(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x113e8be); }
 let mut pc: u32 = 0x113e8be;
 loop { match pc {
 0x113e8be => {
  { cpu.push(cpu.segments[3] as u32); }
  { cpu.sub8(cpu.r8(0x11916e7u32.wrapping_add(cpu.bases[3])), 0x20u8); }
  if !cpu.zf { pc = 0x113e8d0; continue; }
  pc = 0x113e8c8; continue;
 }
 0x113e8c8 => {
  { let v: u32 = 0x113e5c7u32; cpu.edx = v; }
  pc = 0x113e8d6; continue;
 }
 0x113e8d0 => {
  { let v: u32 = 0x113e5d4u32; cpu.edx = v; }
  pc = 0x113e8d6; continue;
 }
 0x113e8d6 => {
  { cpu.sub8(cpu.r8(0x1189a0au32.wrapping_add(cpu.bases[3])), 0x3u8); }
  if !cpu.cf { pc = 0x113e8fd; continue; }
  pc = 0x113e8df; continue;
 }
 0x113e8df => {
  { let v: u8 = 0x50u8; Cpu::set_low8(&mut cpu.ecx, v); }
  { let v: u16 = 0x2503u16; Cpu::set_low16(&mut cpu.eax, v); }
  { cpu.interrupt(0x21); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u16 = 0x2502u16; Cpu::set_low16(&mut cpu.eax, v); }
  { cpu.interrupt(0x21); }
  { let v = cpu.ebx; cpu.push(v); }
  { cpu.push(cpu.segments[0] as u32); }
  { cpu.push(cpu.segments[3] as u32); }
  { let v: u16 = (cpu.segments[1] as u16); Cpu::set_low16(&mut cpu.eax, v); }
  { let v = cpu.eax; cpu.set_segment(3, v as u16); }
  { let v: u16 = 0x2506u16; Cpu::set_low16(&mut cpu.eax, v); }
  { cpu.interrupt(0x21); }
  { let v = cpu.pop(); cpu.set_segment(3, v as u16); }
  pc = 0x113e8fd; continue;
 }
 0x113e8fd => {
  { let v: u16 = 0x250cu16; Cpu::set_low16(&mut cpu.eax, v); }
  { cpu.interrupt(0x21); }
  { let v: u8 = ((cpu.eax >> 8) as u8); Cpu::set_low8(&mut cpu.ecx, v); }
  { let v: u8 = (cpu.ecx as u8).wrapping_add(cpu.r8(0x11916e5u32.wrapping_add(cpu.bases[3]))); Cpu::set_low8(&mut cpu.ecx, v); }
  { let v: u8 = (cpu.ecx as u8).wrapping_sub(0x8u8); Cpu::set_low8(&mut cpu.ecx, v); }
  { let v: u16 = 0x2502u16; Cpu::set_low16(&mut cpu.eax, v); }
  { cpu.interrupt(0x21); }
  { let v: u32 = cpu.ebx; cpu.w32(0x11914bau32.wrapping_add(cpu.bases[3]), v); }
  { let v: u16 = (cpu.segments[0] as u16); cpu.w16(0x11914b8u32.wrapping_add(cpu.bases[3]), v); }
  { let v: u16 = 0x2503u16; Cpu::set_low16(&mut cpu.eax, v); }
  { cpu.interrupt(0x21); }
  { let v: u32 = cpu.ebx; cpu.w32(0x11914beu32.wrapping_add(cpu.bases[3]), v); }
  { cpu.sub8(cpu.r8(0x1189a0au32.wrapping_add(cpu.bases[3])), 0x3u8); }
  if !cpu.cf { pc = 0x113e974; continue; }
  pc = 0x113e936; continue;
 }
 0x113e936 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  cpu.unimplemented(0x113e939, "Sidt");
  { let v: u16 = 0x60u16; Cpu::set_low16(&mut cpu.eax, v); }
  { let v = cpu.eax; cpu.set_segment(0, v as u16); }
  { let v: u32 = cpu.r32(0x2u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x280u32.wrapping_add(cpu.ebx).wrapping_add(cpu.bases[0])); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x284u32.wrapping_add(cpu.ebx).wrapping_add(cpu.bases[0])); cpu.edx = v; }
  { let v: u32 = (cpu.ecx as u8) as u32; cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.ecx, 3u32); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ebx).wrapping_add(cpu.ecx.wrapping_mul(1)).wrapping_add(cpu.bases[0]), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.ebx).wrapping_add(cpu.ecx.wrapping_mul(1)).wrapping_add(cpu.bases[0]), v); }
  { let v: u8 = 0x50u8; Cpu::set_low8(&mut cpu.ecx, v); }
  { let v = cpu.pop(); cpu.set_segment(3, v as u16); }
  { let v: u32 = cpu.pop(); cpu.edx = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u16 = 0x2507u16; Cpu::set_low16(&mut cpu.eax, v); }
  { cpu.interrupt(0x21); }
  pc = 0x113e97f; continue;
 }
 0x113e974 => {
  { let v: u16 = (cpu.segments[1] as u16); Cpu::set_low16(&mut cpu.eax, v); }
  { let v = cpu.eax; cpu.set_segment(3, v as u16); }
  { let v: u16 = 0x2506u16; Cpu::set_low16(&mut cpu.eax, v); }
  { cpu.interrupt(0x21); }
  pc = 0x113e97f; continue;
 }
 0x113e97f => {
  { let v = cpu.pop(); cpu.set_segment(3, v as u16); }
  cpu.flat_ds(0x113e980); cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0113e981(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x113e981); }
 let mut pc: u32 = 0x113e981;
 loop { match pc {
 0x113e981 => {
  { cpu.push(cpu.segments[3] as u32); }
  { let v: u16 = 0x250cu16; Cpu::set_low16(&mut cpu.eax, v); }
  { cpu.interrupt(0x21); }
  { let v: u8 = ((cpu.eax >> 8) as u8); Cpu::set_low8(&mut cpu.ecx, v); }
  { let v: u8 = (cpu.ecx as u8).wrapping_add(cpu.r8(0x11916e5u32.wrapping_add(cpu.bases[3]))); Cpu::set_low8(&mut cpu.ecx, v); }
  { let v: u8 = cpu.sub8((cpu.ecx as u8), 0x8u8); Cpu::set_low8(&mut cpu.ecx, v); }
  { let v: u32 = cpu.r32(0x11914beu32.wrapping_add(cpu.bases[3])); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x11914bau32.wrapping_add(cpu.bases[3])); cpu.edx = v; }
  { let v = cpu.r16(0x11914b8u32.wrapping_add(cpu.bases[3])); cpu.set_segment(3, v as u16); }
  { let v: u16 = 0x2507u16; Cpu::set_low16(&mut cpu.eax, v); }
  { cpu.interrupt(0x21); }
  { let v = cpu.pop(); cpu.set_segment(3, v as u16); }
  cpu.flat_ds(0x113e9ad); cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0113e9ae(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x113e9ae); }
 let mut pc: u32 = 0x113e9ae;
 loop { match pc {
 0x113e9ae => {
  { cpu.push(cpu.segments[3] as u32); }
  { let v: u8 = 0x35u8; Cpu::set_high8(&mut cpu.eax, v); }
  { let v: u8 = cpu.r8(0x11916e4u32.wrapping_add(cpu.bases[3])); Cpu::set_low8(&mut cpu.eax, v); }
  { cpu.interrupt(0x21); }
  { let v: u32 = cpu.ebx; cpu.w32(0x11914bau32.wrapping_add(cpu.bases[3]), v); }
  { let v: u16 = (cpu.segments[0] as u16); cpu.w16(0x11914b8u32.wrapping_add(cpu.bases[3]), v); }
  { let v: u8 = 0x25u8; Cpu::set_high8(&mut cpu.eax, v); }
  { let v: u8 = cpu.r8(0x11916e4u32.wrapping_add(cpu.bases[3])); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u16 = (cpu.segments[1] as u16); Cpu::set_low16(&mut cpu.edx, v); }
  { let v = cpu.edx; cpu.set_segment(3, v as u16); }
  { let v: u32 = 0x113e5d4u32; cpu.edx = v; }
  { cpu.interrupt(0x21); }
  { let v = cpu.pop(); cpu.set_segment(3, v as u16); }
  cpu.flat_ds(0x113e9da); cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0113e9db(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x113e9db); }
 let mut pc: u32 = 0x113e9db;
 loop { match pc {
 0x113e9db => {
  { cpu.push(cpu.segments[3] as u32); }
  { let v: u8 = 0x25u8; Cpu::set_high8(&mut cpu.eax, v); }
  { let v: u8 = cpu.r8(0x11916e4u32.wrapping_add(cpu.bases[3])); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.r32(0x11914bau32.wrapping_add(cpu.bases[3])); cpu.edx = v; }
  { let v = cpu.r16(0x11914b8u32.wrapping_add(cpu.bases[3])); cpu.set_segment(3, v as u16); }
  { cpu.interrupt(0x21); }
  { let v = cpu.pop(); cpu.set_segment(3, v as u16); }
  cpu.flat_ds(0x113e9f3); cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0113e9f4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x113e9f4); }
 let mut pc: u32 = 0x113e9f4;
 loop { match pc {
 0x113e9f4 => {
  { cpu.push(cpu.segments[3] as u32); }
  { let v: u8 = 0x35u8; Cpu::set_high8(&mut cpu.eax, v); }
  { let v: u8 = cpu.r8(0x11916e6u32.wrapping_add(cpu.bases[3])); Cpu::set_low8(&mut cpu.eax, v); }
  { cpu.interrupt(0x21); }
  { let v: u32 = cpu.ebx; cpu.w32(0x11914bau32.wrapping_add(cpu.bases[3]), v); }
  { let v: u16 = (cpu.segments[0] as u16); cpu.w16(0x11914b8u32.wrapping_add(cpu.bases[3]), v); }
  { let v: u8 = 0x25u8; Cpu::set_high8(&mut cpu.eax, v); }
  { let v: u8 = cpu.r8(0x11916e6u32.wrapping_add(cpu.bases[3])); Cpu::set_low8(&mut cpu.eax, v); }
  { cpu.sub8(cpu.r8(0x11916e7u32.wrapping_add(cpu.bases[3])), 0x20u8); }
  if !cpu.zf { pc = 0x113ea23; continue; }
  pc = 0x113ea1b; continue;
 }
 0x113ea1b => {
  { let v: u32 = 0x113e5c7u32; cpu.edx = v; }
  pc = 0x113ea29; continue;
 }
 0x113ea23 => {
  { let v: u32 = 0x113e5d4u32; cpu.edx = v; }
  pc = 0x113ea29; continue;
 }
 0x113ea29 => {
  { let v: u16 = (cpu.segments[1] as u16); Cpu::set_low16(&mut cpu.ebx, v); }
  { let v = cpu.ebx; cpu.set_segment(3, v as u16); }
  { cpu.interrupt(0x21); }
  { let v = cpu.pop(); cpu.set_segment(3, v as u16); }
  cpu.flat_ds(0x113ea31); cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0113ea32(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x113ea32); }
 let mut pc: u32 = 0x113ea32;
 loop { match pc {
 0x113ea32 => {
  { cpu.push(cpu.segments[3] as u32); }
  { let v: u8 = 0x25u8; Cpu::set_high8(&mut cpu.eax, v); }
  { let v: u8 = cpu.r8(0x11916e6u32.wrapping_add(cpu.bases[3])); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.r32(0x11914bau32.wrapping_add(cpu.bases[3])); cpu.edx = v; }
  { let v = cpu.r16(0x11914b8u32.wrapping_add(cpu.bases[3])); cpu.set_segment(3, v as u16); }
  { cpu.interrupt(0x21); }
  { let v = cpu.pop(); cpu.set_segment(3, v as u16); }
  cpu.flat_ds(0x113ea4a); cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0113ea4c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x113ea4c); }
 let mut pc: u32 = 0x113ea4c;
 loop { match pc {
 0x113ea4c => {
  { let v: u16 = 0x204u16; Cpu::set_low16(&mut cpu.eax, v); }
  { let v: u8 = cpu.r8(0x11916e4u32); Cpu::set_low8(&mut cpu.ebx, v); }
  { cpu.interrupt(0x31); }
  { let v: u32 = cpu.edx; cpu.w32(0x11914bau32, v); }
  { let v: u16 = (cpu.ecx as u16); cpu.w16(0x11914b8u32, v); }
  { let v: u16 = 0x200u16; Cpu::set_low16(&mut cpu.eax, v); }
  { let v: u8 = cpu.r8(0x11916e4u32); Cpu::set_low8(&mut cpu.ebx, v); }
  { cpu.interrupt(0x31); }
  { let v: u32 = cpu.shl32(cpu.ecx, 16u32); cpu.ecx = v; }
  { let v: u16 = (cpu.edx as u16); Cpu::set_low16(&mut cpu.ecx, v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x11914beu32, v); }
  { let v: u16 = (cpu.segments[1] as u16); Cpu::set_low16(&mut cpu.ecx, v); }
  { cpu.sub8(cpu.r8(0x11916e7u32), 0x20u8); }
  if !cpu.zf { pc = 0x113ea91; continue; }
  pc = 0x113ea89; continue;
 }
 0x113ea89 => {
  { let v: u32 = 0x113e5c7u32; cpu.edx = v; }
  pc = 0x113ea97; continue;
 }
 0x113ea91 => {
  { let v: u32 = 0x113e5d4u32; cpu.edx = v; }
  pc = 0x113ea97; continue;
 }
 0x113ea97 => {
  { let v: u16 = 0x205u16; Cpu::set_low16(&mut cpu.eax, v); }
  { let v: u8 = cpu.r8(0x11916e4u32); Cpu::set_low8(&mut cpu.ebx, v); }
  { cpu.interrupt(0x31); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0113eaa4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x113eaa4); }
 let mut pc: u32 = 0x113eaa4;
 loop { match pc {
 0x113eaa4 => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0113eaa6(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x113eaa6); }
 let mut pc: u32 = 0x113eaa6;
 loop { match pc {
 0x113eaa6 => {
  pc = 0x113eb3a; continue;
 }
 0x113eb3a => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0113eaab(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x113eaab); }
 let mut pc: u32 = 0x113eaab;
 loop { match pc {
 0x113eaab => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.esi)), 0x0u32); }
  if !cpu.zf { pc = 0x113eac9; continue; }
  pc = 0x113eac0; continue;
 }
 0x113eac0 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x113eac6); f_011367cc(cpu); if cpu.returned_to != 0x113eac6 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x113eac9; continue;
 }
 0x113eac9 => {
  { let v: u8 = cpu.r8(0xdu32.wrapping_add(cpu.esi)); Cpu::set_high8(&mut cpu.eax, v); }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x4u8); }
  if cpu.zf { pc = 0x113eae5; continue; }
  pc = 0x113ead3; continue;
 }
 0x113ead3 => {
  { let v: u8 = ((cpu.eax >> 8) as u8); Cpu::set_low8(&mut cpu.edx, v); }
  { let v: u8 = (cpu.edx as u8) & 0xf9u8; Cpu::set_low8(&mut cpu.edx, v); }
  { let v: u8 = (cpu.edx as u8); Cpu::set_high8(&mut cpu.edx, v); }
  { let v: u8 = ((cpu.edx >> 8) as u8) | 0x2u8; Cpu::set_high8(&mut cpu.edx, v); }
  { let v: u32 = 0x1u32; cpu.ebp = v; }
  { let v: u8 = ((cpu.edx >> 8) as u8); cpu.w8(0xdu32.wrapping_add(cpu.esi), v); }
  pc = 0x113eae5; continue;
 }
 0x113eae5 => {
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  pc = 0x113eaea; continue;
 }
 0x113eaea => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ebx)); Cpu::set_low8(&mut cpu.eax, v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x113eb04; continue; }
  pc = 0x113eaf2; continue;
 }
 0x113eaf2 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  cpu.push(0x113eafa); f_011366fe(cpu); if cpu.returned_to != 0x113eafa { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if !cpu.zf { cpu.poll(); pc = 0x113eaea; continue; }
  pc = 0x113eb02; continue;
 }
 0x113eb02 => {
  { let v: u32 = cpu.eax; cpu.edi = v; }
  pc = 0x113eb04; continue;
 }
 0x113eb04 => {
  { cpu.and32(cpu.ebp, cpu.ebp); }
  if cpu.zf { pc = 0x113eb25; continue; }
  pc = 0x113eb08; continue;
 }
 0x113eb08 => {
  { let v: u8 = cpu.r8(0xdu32.wrapping_add(cpu.esi)); Cpu::set_low8(&mut cpu.ecx, v); }
  { let v: u8 = (cpu.ecx as u8) & 0xf9u8; Cpu::set_low8(&mut cpu.ecx, v); }
  { let v: u8 = (cpu.ecx as u8); Cpu::set_high8(&mut cpu.ecx, v); }
  { let v: u8 = ((cpu.ecx >> 8) as u8) | 0x4u8; Cpu::set_high8(&mut cpu.ecx, v); }
  { let v: u8 = ((cpu.ecx >> 8) as u8); cpu.w8(0xdu32.wrapping_add(cpu.esi), v); }
  { cpu.and32(cpu.edi, cpu.edi); }
  if !cpu.zf { pc = 0x113eb25; continue; }
  pc = 0x113eb1a; continue;
 }
 0x113eb1a => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x113eb20); f_0112dc4c(cpu); if cpu.returned_to != 0x113eb20 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  pc = 0x113eb25; continue;
 }
 0x113eb25 => {
  { cpu.and32(cpu.edi, cpu.edi); }
  if !cpu.zf { pc = 0x113eb30; continue; }
  pc = 0x113eb29; continue;
 }
 0x113eb29 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  pc = 0x113eb30; continue;
 }
 0x113eb30 => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0113eb40(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x113eb40); }
 let mut pc: u32 = 0x113eb40;
 loop { match pc {
 0x113eb40 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.eax)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.ebx); }
  if cpu.cf { pc = 0x113eb59; continue; }
  pc = 0x113eb4f; continue;
 }
 0x113eb4f => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { cpu.sub32(cpu.edx, cpu.eax); }
  if (cpu.cf || cpu.zf) { pc = 0x113eb60; continue; }
  pc = 0x113eb59; continue;
 }
 0x113eb59 => {
  { let v: u32 = 0xffffffffu32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x113eb60 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0113eb64(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x113eb64); } r_0113eb64(cpu, 0x113eb64); }
pub fn f_0113eb74(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x113eb74); } r_0113eb64(cpu, 0x113eb74); }
pub fn f_0113eb85(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x113eb85); } r_0113eb64(cpu, 0x113eb85); }
pub fn f_0113eb99(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x113eb99); } r_0113eb64(cpu, 0x113eb99); }
pub fn f_0113ebb6(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x113ebb6); } r_0113eb64(cpu, 0x113ebb6); }
pub fn f_0113ebcb(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x113ebcb); } r_0113eb64(cpu, 0x113ebcb); }
pub fn f_0113ebe4(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x113ebe4); } r_0113eb64(cpu, 0x113ebe4); }
pub fn f_0113ebf7(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x113ebf7); } r_0113eb64(cpu, 0x113ebf7); }
pub fn f_0113ec17(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x113ec17); } r_0113eb64(cpu, 0x113ec17); }
pub fn f_0113ec2e(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x113ec2e); } r_0113eb64(cpu, 0x113ec2e); }
pub fn f_0113ec4b(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x113ec4b); } r_0113eb64(cpu, 0x113ec4b); }
pub fn f_0113ec5d(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x113ec5d); } r_0113eb64(cpu, 0x113ec5d); }
pub fn f_0113ec73(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x113ec73); } r_0113eb64(cpu, 0x113ec73); }
pub fn f_0113ec83(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x113ec83); } r_0113eb64(cpu, 0x113ec83); }
pub fn f_0113ec95(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x113ec95); } r_0113eb64(cpu, 0x113ec95); }
pub fn f_0113eca8(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x113eca8); } r_0113eb64(cpu, 0x113eca8); }
pub fn f_0113ecbc(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x113ecbc); } r_0113eb64(cpu, 0x113ecbc); }
pub fn f_0113eccd(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x113eccd); } r_0113eb64(cpu, 0x113eccd); }
pub fn f_0113ece0(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x113ece0); } r_0113eb64(cpu, 0x113ece0); }
pub fn f_0113ecef(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x113ecef); } r_0113eb64(cpu, 0x113ecef); }
pub fn f_0113ed09(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x113ed09); } r_0113eb64(cpu, 0x113ed09); }
pub fn f_0113ed21(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x113ed21); } r_0113eb64(cpu, 0x113ed21); }
pub fn f_0113ed2f(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x113ed2f); } r_0113eb64(cpu, 0x113ed2f); }
pub fn f_0113ed43(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x113ed43); } r_0113eb64(cpu, 0x113ed43); }
pub fn f_0113ed5c(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x113ed5c); } r_0113eb64(cpu, 0x113ed5c); }
pub fn f_0113ed71(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x113ed71); } r_0113eb64(cpu, 0x113ed71); }
pub fn f_0113ed80(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x113ed80); } r_0113eb64(cpu, 0x113ed80); }
pub fn f_0113ed97(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x113ed97); } r_0113eb64(cpu, 0x113ed97); }
pub fn f_0113eda7(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x113eda7); } r_0113eb64(cpu, 0x113eda7); }
pub fn f_0113edb5(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x113edb5); } r_0113eb64(cpu, 0x113edb5); }
pub fn f_0113edcd(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x113edcd); } r_0113eb64(cpu, 0x113edcd); }
pub fn f_0113edee(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x113edee); } r_0113eb64(cpu, 0x113edee); }
pub fn f_0113edfd(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x113edfd); } r_0113eb64(cpu, 0x113edfd); }
pub fn f_0113ee0f(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x113ee0f); } r_0113eb64(cpu, 0x113ee0f); }
pub fn f_0113ee2a(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x113ee2a); } r_0113eb64(cpu, 0x113ee2a); }
pub fn f_0113ee3d(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x113ee3d); } r_0113eb64(cpu, 0x113ee3d); }
pub fn f_0113ee53(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x113ee53); } r_0113eb64(cpu, 0x113ee53); }
pub fn f_0113ee66(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x113ee66); } r_0113eb64(cpu, 0x113ee66); }
pub fn f_0113ee73(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x113ee73); } r_0113eb64(cpu, 0x113ee73); }
pub fn f_0113ee81(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x113ee81); } r_0113eb64(cpu, 0x113ee81); }
pub fn f_0113ee9b(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x113ee9b); } r_0113eb64(cpu, 0x113ee9b); }
pub fn f_0113eeae(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x113eeae); } r_0113eb64(cpu, 0x113eeae); }
pub fn f_0113eec3(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x113eec3); } r_0113eb64(cpu, 0x113eec3); }
pub fn f_0113eed2(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x113eed2); } r_0113eb64(cpu, 0x113eed2); }
pub fn f_0113eee5(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x113eee5); } r_0113eb64(cpu, 0x113eee5); }
pub fn f_0113eefd(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x113eefd); } r_0113eb64(cpu, 0x113eefd); }
pub fn f_0113ef10(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x113ef10); } r_0113eb64(cpu, 0x113ef10); }
pub fn f_0113ef1b(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x113ef1b); } r_0113eb64(cpu, 0x113ef1b); }
pub fn f_0113ef31(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x113ef31); } r_0113eb64(cpu, 0x113ef31); }
pub fn f_0113ef47(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x113ef47); } r_0113eb64(cpu, 0x113ef47); }
pub fn f_0113ef55(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x113ef55); } r_0113eb64(cpu, 0x113ef55); }
pub fn f_0113ef69(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x113ef69); } r_0113eb64(cpu, 0x113ef69); }
pub fn f_0113ef7e(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x113ef7e); } r_0113eb64(cpu, 0x113ef7e); }
pub fn f_0113ef8d(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x113ef8d); } r_0113eb64(cpu, 0x113ef8d); }
pub fn f_0113efa6(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x113efa6); } r_0113eb64(cpu, 0x113efa6); }
pub fn f_0113efc0(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x113efc0); } r_0113eb64(cpu, 0x113efc0); }
pub fn f_0113efd2(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x113efd2); } r_0113eb64(cpu, 0x113efd2); }
pub fn f_0113efe5(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x113efe5); } r_0113eb64(cpu, 0x113efe5); }
pub fn f_0113eff2(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x113eff2); } r_0113eb64(cpu, 0x113eff2); }
pub fn f_0113f00a(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x113f00a); } r_0113eb64(cpu, 0x113f00a); }
pub fn f_0113f01a(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x113f01a); } r_0113eb64(cpu, 0x113f01a); }
pub fn f_0113f027(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x113f027); } r_0113eb64(cpu, 0x113f027); }
pub fn f_0113f036(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x113f036); } r_0113eb64(cpu, 0x113f036); }
pub fn f_0113f045(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x113f045); } r_0113eb64(cpu, 0x113f045); }
pub fn f_0113f057(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x113f057); } r_0113eb64(cpu, 0x113f057); }
pub fn f_0113f06b(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x113f06b); } r_0113eb64(cpu, 0x113f06b); }
pub fn f_0113f081(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x113f081); } r_0113eb64(cpu, 0x113f081); }
pub fn f_0113f098(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x113f098); } r_0113eb64(cpu, 0x113f098); }
pub fn f_0113f0ad(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x113f0ad); } r_0113eb64(cpu, 0x113f0ad); }
pub fn f_0113f0c1(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x113f0c1); } r_0113eb64(cpu, 0x113f0c1); }
pub fn f_0113f0d0(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x113f0d0); } r_0113eb64(cpu, 0x113f0d0); }
pub fn f_0113f0df(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x113f0df); } r_0113eb64(cpu, 0x113f0df); }
pub fn f_0113f0f1(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x113f0f1); } r_0113eb64(cpu, 0x113f0f1); }
pub fn f_0113f101(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x113f101); } r_0113eb64(cpu, 0x113f101); }
pub fn f_0113f114(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x113f114); } r_0113eb64(cpu, 0x113f114); }
pub fn f_0113f125(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x113f125); } r_0113eb64(cpu, 0x113f125); }
pub fn f_0113f136(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x113f136); } r_0113eb64(cpu, 0x113f136); }
pub fn f_0113f14f(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x113f14f); } r_0113eb64(cpu, 0x113f14f); }
pub fn f_0113f162(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x113f162); } r_0113eb64(cpu, 0x113f162); }
pub fn f_0113f173(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x113f173); } r_0113eb64(cpu, 0x113f173); }
pub fn f_0113f18b(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x113f18b); } r_0113eb64(cpu, 0x113f18b); }
pub fn f_0113f1a2(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x113f1a2); } r_0113eb64(cpu, 0x113f1a2); }
pub fn f_0113f1ba(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x113f1ba); } r_0113eb64(cpu, 0x113f1ba); }
pub fn f_0113f1d7(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x113f1d7); } r_0113eb64(cpu, 0x113f1d7); }
pub fn f_0113f1fb(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x113f1fb); } r_0113eb64(cpu, 0x113f1fb); }
pub fn f_0113f212(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x113f212); } r_0113eb64(cpu, 0x113f212); }
pub fn f_0113f230(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x113f230); } r_0113eb64(cpu, 0x113f230); }
pub fn f_0113f244(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x113f244); } r_0113eb64(cpu, 0x113f244); }
pub fn f_0113f259(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x113f259); } r_0113eb64(cpu, 0x113f259); }
pub fn f_0113f26c(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x113f26c); } r_0113eb64(cpu, 0x113f26c); }
pub fn f_0113f27f(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x113f27f); } r_0113eb64(cpu, 0x113f27f); }
pub fn f_0113f293(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x113f293); } r_0113eb64(cpu, 0x113f293); }
pub fn f_0113f2a5(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x113f2a5); } r_0113eb64(cpu, 0x113f2a5); }
pub fn f_0113f2bf(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x113f2bf); } r_0113eb64(cpu, 0x113f2bf); }
pub fn f_0113f2d0(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x113f2d0); } r_0113eb64(cpu, 0x113f2d0); }
pub fn f_0113f2e0(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x113f2e0); } r_0113eb64(cpu, 0x113f2e0); }
pub fn f_0113f2fb(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x113f2fb); } r_0113eb64(cpu, 0x113f2fb); }
pub fn f_0113f309(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x113f309); } r_0113eb64(cpu, 0x113f309); }
pub fn f_0113f319(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x113f319); } r_0113eb64(cpu, 0x113f319); }
pub fn f_0113f326(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x113f326); } r_0113eb64(cpu, 0x113f326); }
pub fn f_0113f343(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x113f343); } r_0113eb64(cpu, 0x113f343); }
pub fn f_0113f354(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x113f354); } r_0113eb64(cpu, 0x113f354); }
pub fn f_0113f36e(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x113f36e); } r_0113eb64(cpu, 0x113f36e); }
pub fn f_0113f391(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x113f391); } r_0113eb64(cpu, 0x113f391); }
pub fn f_0113f3ac(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x113f3ac); } r_0113eb64(cpu, 0x113f3ac); }
pub fn f_0113f3be(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x113f3be); } r_0113eb64(cpu, 0x113f3be); }
pub fn f_0113f3d3(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x113f3d3); } r_0113eb64(cpu, 0x113f3d3); }
pub fn f_0113f3e8(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x113f3e8); } r_0113eb64(cpu, 0x113f3e8); }
pub fn f_0113f3fd(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x113f3fd); } r_0113eb64(cpu, 0x113f3fd); }
pub fn f_0113f411(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x113f411); } r_0113eb64(cpu, 0x113f411); }
pub fn f_0113f429(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x113f429); } r_0113eb64(cpu, 0x113f429); }
pub fn f_0113f43f(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x113f43f); } r_0113eb64(cpu, 0x113f43f); }
pub fn f_0113f451(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x113f451); } r_0113eb64(cpu, 0x113f451); }
pub fn f_0113f461(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x113f461); } r_0113eb64(cpu, 0x113f461); }
pub fn f_0113f470(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x113f470); } r_0113eb64(cpu, 0x113f470); }
pub fn f_0113f485(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x113f485); } r_0113eb64(cpu, 0x113f485); }
pub fn f_0113f491(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x113f491); } r_0113eb64(cpu, 0x113f491); }
pub fn f_0113f4ab(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x113f4ab); } r_0113eb64(cpu, 0x113f4ab); }
pub fn f_0113f4bc(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x113f4bc); } r_0113eb64(cpu, 0x113f4bc); }
pub fn f_0113f4d4(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x113f4d4); } r_0113eb64(cpu, 0x113f4d4); }
pub fn f_0113f4ee(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x113f4ee); } r_0113eb64(cpu, 0x113f4ee); }
pub fn f_0113f506(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x113f506); } r_0113eb64(cpu, 0x113f506); }
pub fn f_0113f520(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x113f520); } r_0113eb64(cpu, 0x113f520); }
pub fn f_0113f538(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x113f538); } r_0113eb64(cpu, 0x113f538); }
pub fn f_0113f555(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x113f555); } r_0113eb64(cpu, 0x113f555); }
pub fn f_0113f56e(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x113f56e); } r_0113eb64(cpu, 0x113f56e); }
pub fn f_0113f584(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x113f584); } r_0113eb64(cpu, 0x113f584); }
pub fn f_0113f59a(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x113f59a); } r_0113eb64(cpu, 0x113f59a); }
pub fn f_0113f5ab(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x113f5ab); } r_0113eb64(cpu, 0x113f5ab); }
pub fn f_0113f5ba(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x113f5ba); } r_0113eb64(cpu, 0x113f5ba); }
pub fn f_0113f5d4(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x113f5d4); } r_0113eb64(cpu, 0x113f5d4); }
fn r_0113eb64(cpu: &mut Cpu, start: u32) {
 let mut pc: u32 = start;
 loop { match pc {
 0x113eb64 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), (cpu.eax as u8)); }
  pc = 0x113eb74; continue;
 }
 0x113eb74 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = (cpu.eax as u8) ^ 0x0u8; Cpu::set_low8(&mut cpu.eax, v); }
  pc = 0x113eb85; continue;
 }
 0x113eb85 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)) ^ cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u8 = cpu.r8(0x47u32.wrapping_add(cpu.edi)).wrapping_add((cpu.ebx as u8)); cpu.w8(0x47u32.wrapping_add(cpu.edi), v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), (cpu.eax as u8)); }
  pc = 0x113ebb6; continue;
 }
 0x113eb99 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), (cpu.eax as u8)); }
  pc = 0x113ebb6; continue;
 }
 0x113ebb6 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = ((cpu.edx >> 8) as u8) ^ cpu.r8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(1))); Cpu::set_high8(&mut cpu.edx, v); }
  pc = 0x113ebcb; continue;
 }
 0x113ebcb => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)) ^ cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u8 = cpu.r8(0x47u32.wrapping_add(cpu.edi)).wrapping_add((cpu.ebx as u8)); cpu.w8(0x47u32.wrapping_add(cpu.edi), v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = ((cpu.edx >> 8) as u8) ^ cpu.r8(0x0u32.wrapping_add(cpu.eax)); Cpu::set_high8(&mut cpu.edx, v); }
  { let v: u8 = cpu.r8(0x47u32.wrapping_add(cpu.edi)).wrapping_add((cpu.ebx as u8)); cpu.w8(0x47u32.wrapping_add(cpu.edi), v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v = cpu.esp; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.esp; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = (cpu.eax as u8) ^ 0x0u8; Cpu::set_low8(&mut cpu.eax, v); }
  pc = 0x113ec17; continue;
 }
 0x113ebe4 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = ((cpu.edx >> 8) as u8) ^ cpu.r8(0x0u32.wrapping_add(cpu.eax)); Cpu::set_high8(&mut cpu.edx, v); }
  { let v: u8 = cpu.r8(0x47u32.wrapping_add(cpu.edi)).wrapping_add((cpu.ebx as u8)); cpu.w8(0x47u32.wrapping_add(cpu.edi), v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v = cpu.esp; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.esp; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = (cpu.eax as u8) ^ 0x0u8; Cpu::set_low8(&mut cpu.eax, v); }
  pc = 0x113ec17; continue;
 }
 0x113ebf7 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v = cpu.esp; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.esp; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = (cpu.eax as u8) ^ 0x0u8; Cpu::set_low8(&mut cpu.eax, v); }
  pc = 0x113ec17; continue;
 }
 0x113ec17 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = (cpu.eax as u8) ^ 0x0u8; Cpu::set_low8(&mut cpu.eax, v); }
  pc = 0x113ec2e; continue;
 }
 0x113ec2e => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = (cpu.eax as u8) ^ 0x0u8; Cpu::set_low8(&mut cpu.eax, v); }
  pc = 0x113ec4b; continue;
 }
 0x113ec4b => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)) ^ cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u8 = cpu.r8(0x47u32.wrapping_add(cpu.edi)).wrapping_add((cpu.ebx as u8)); cpu.w8(0x47u32.wrapping_add(cpu.edi), v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.ebp); cpu.ebp = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) ^ (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x113ec73; continue;
 }
 0x113ec5d => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.ebp); cpu.ebp = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) ^ (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x113ec73; continue;
 }
 0x113ec73 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = (cpu.eax as u8) ^ 0x0u8; Cpu::set_low8(&mut cpu.eax, v); }
  pc = 0x113ec83; continue;
 }
 0x113ec83 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.dec32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = (cpu.eax as u8) ^ 0x0u8; Cpu::set_low8(&mut cpu.eax, v); }
  pc = 0x113ec95; continue;
 }
 0x113ec95 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = (cpu.eax as u8) ^ 0x0u8; Cpu::set_low8(&mut cpu.eax, v); }
  pc = 0x113eca8; continue;
 }
 0x113eca8 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = (cpu.eax as u8) ^ 0x0u8; Cpu::set_low8(&mut cpu.eax, v); }
  pc = 0x113ecbc; continue;
 }
 0x113ecbc => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)) ^ cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u8 = cpu.r8(0x47u32.wrapping_add(cpu.edi)).wrapping_add((cpu.ebx as u8)); cpu.w8(0x47u32.wrapping_add(cpu.edi), v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = ((cpu.edx >> 8) as u8) ^ cpu.r8(0x0u32.wrapping_add(cpu.eax)); Cpu::set_high8(&mut cpu.edx, v); }
  { let v: u8 = cpu.r8(0x47u32.wrapping_add(cpu.edi)).wrapping_add((cpu.ebx as u8)); cpu.w8(0x47u32.wrapping_add(cpu.edi), v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), (cpu.eax as u8)); }
  pc = 0x113ecef; continue;
 }
 0x113eccd => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = ((cpu.edx >> 8) as u8) ^ cpu.r8(0x0u32.wrapping_add(cpu.eax)); Cpu::set_high8(&mut cpu.edx, v); }
  { let v: u8 = cpu.r8(0x47u32.wrapping_add(cpu.edi)).wrapping_add((cpu.ebx as u8)); cpu.w8(0x47u32.wrapping_add(cpu.edi), v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), (cpu.eax as u8)); }
  pc = 0x113ecef; continue;
 }
 0x113ece0 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), (cpu.eax as u8)); }
  pc = 0x113ecef; continue;
 }
 0x113ecef => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u8 = (cpu.eax as u8) ^ 0x40u8; Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)) ^ cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u8 = cpu.r8(0x47u32.wrapping_add(cpu.edi)).wrapping_add((cpu.ebx as u8)); cpu.w8(0x47u32.wrapping_add(cpu.edi), v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = (cpu.eax as u8) ^ 0x0u8; Cpu::set_low8(&mut cpu.eax, v); }
  pc = 0x113ed21; continue;
 }
 0x113ed09 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = (cpu.eax as u8) ^ 0x0u8; Cpu::set_low8(&mut cpu.eax, v); }
  pc = 0x113ed21; continue;
 }
 0x113ed21 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = (cpu.eax as u8) ^ 0x0u8; Cpu::set_low8(&mut cpu.eax, v); }
  pc = 0x113ed2f; continue;
 }
 0x113ed2f => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = (cpu.eax as u8) ^ 0x0u8; Cpu::set_low8(&mut cpu.eax, v); }
  pc = 0x113ed43; continue;
 }
 0x113ed43 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = (cpu.eax as u8) ^ 0x0u8; Cpu::set_low8(&mut cpu.eax, v); }
  pc = 0x113ed5c; continue;
 }
 0x113ed5c => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = (cpu.eax as u8) ^ 0x0u8; Cpu::set_low8(&mut cpu.eax, v); }
  pc = 0x113ed71; continue;
 }
 0x113ed71 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = (cpu.eax as u8) ^ 0x0u8; Cpu::set_low8(&mut cpu.eax, v); }
  pc = 0x113ed80; continue;
 }
 0x113ed80 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v = cpu.esp; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) ^ (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x113ed97; continue;
 }
 0x113ed97 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = (cpu.eax as u8) ^ 0x0u8; Cpu::set_low8(&mut cpu.eax, v); }
  pc = 0x113eda7; continue;
 }
 0x113eda7 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), (cpu.eax as u8)); }
  pc = 0x113edb5; continue;
 }
 0x113edb5 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)) ^ cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u8 = cpu.r8(0x47u32.wrapping_add(cpu.edi)).wrapping_add((cpu.ebx as u8)); cpu.w8(0x47u32.wrapping_add(cpu.edi), v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), (cpu.eax as u8)); }
  pc = 0x113edee; continue;
 }
 0x113edcd => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), (cpu.eax as u8)); }
  pc = 0x113edee; continue;
 }
 0x113edee => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = (cpu.eax as u8) ^ 0x0u8; Cpu::set_low8(&mut cpu.eax, v); }
  pc = 0x113edfd; continue;
 }
 0x113edfd => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)) ^ cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u8 = cpu.r8(0x47u32.wrapping_add(cpu.edi)).wrapping_add((cpu.ebx as u8)); cpu.w8(0x47u32.wrapping_add(cpu.edi), v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), (cpu.eax as u8)); }
  pc = 0x113ee2a; continue;
 }
 0x113ee0f => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), (cpu.eax as u8)); }
  pc = 0x113ee2a; continue;
 }
 0x113ee2a => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)) ^ cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u8 = cpu.r8(0x47u32.wrapping_add(cpu.edi)).wrapping_add((cpu.ebx as u8)); cpu.w8(0x47u32.wrapping_add(cpu.edi), v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.dec32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = (cpu.eax as u8) ^ 0x0u8; Cpu::set_low8(&mut cpu.eax, v); }
  pc = 0x113ee53; continue;
 }
 0x113ee3d => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.dec32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = (cpu.eax as u8) ^ 0x0u8; Cpu::set_low8(&mut cpu.eax, v); }
  pc = 0x113ee53; continue;
 }
 0x113ee53 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = (cpu.eax as u8) ^ 0x0u8; Cpu::set_low8(&mut cpu.eax, v); }
  pc = 0x113ee66; continue;
 }
 0x113ee66 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = (cpu.eax as u8) ^ 0x0u8; Cpu::set_low8(&mut cpu.eax, v); }
  pc = 0x113ee73; continue;
 }
 0x113ee73 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = (cpu.eax as u8) ^ 0x0u8; Cpu::set_low8(&mut cpu.eax, v); }
  pc = 0x113ee81; continue;
 }
 0x113ee81 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.dec32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = (cpu.eax as u8) ^ 0x0u8; Cpu::set_low8(&mut cpu.eax, v); }
  pc = 0x113ee9b; continue;
 }
 0x113ee9b => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v = cpu.esp; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = (cpu.eax as u8) ^ 0x0u8; Cpu::set_low8(&mut cpu.eax, v); }
  pc = 0x113eeae; continue;
 }
 0x113eeae => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v = cpu.esp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = (cpu.eax as u8) ^ 0x0u8; Cpu::set_low8(&mut cpu.eax, v); }
  pc = 0x113eec3; continue;
 }
 0x113eec3 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) ^ (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x113eed2; continue;
 }
 0x113eed2 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v = cpu.esp; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = (cpu.eax as u8) ^ 0x0u8; Cpu::set_low8(&mut cpu.eax, v); }
  pc = 0x113eee5; continue;
 }
 0x113eee5 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = (cpu.eax as u8) ^ 0x0u8; Cpu::set_low8(&mut cpu.eax, v); }
  pc = 0x113eefd; continue;
 }
 0x113eefd => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) ^ (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x113ef10; continue;
 }
 0x113ef10 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v = cpu.esp; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), (cpu.eax as u8)); }
  pc = 0x113ef1b; continue;
 }
 0x113ef1b => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = (cpu.eax as u8) ^ 0x0u8; Cpu::set_low8(&mut cpu.eax, v); }
  pc = 0x113ef31; continue;
 }
 0x113ef31 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = (cpu.eax as u8) ^ 0x0u8; Cpu::set_low8(&mut cpu.eax, v); }
  pc = 0x113ef47; continue;
 }
 0x113ef47 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.dec32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = ((cpu.edx >> 8) as u8) ^ cpu.r8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(1))); Cpu::set_high8(&mut cpu.edx, v); }
  pc = 0x113ef55; continue;
 }
 0x113ef55 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = ((cpu.ebx >> 8) as u8) ^ cpu.r8(0x0u32.wrapping_add(cpu.eax)); Cpu::set_high8(&mut cpu.ebx, v); }
  { let v: u8 = cpu.r8(0x47u32.wrapping_add(cpu.edi)).wrapping_add((cpu.ebx as u8)); cpu.w8(0x47u32.wrapping_add(cpu.edi), v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.esi ^ cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.esi = v; }
  { let v: u8 = cpu.r8(0x47u32.wrapping_add(cpu.edi)).wrapping_add((cpu.ebx as u8)); cpu.w8(0x47u32.wrapping_add(cpu.edi), v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.dec32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), (cpu.eax as u8)); }
  pc = 0x113ef8d; continue;
 }
 0x113ef69 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.esi ^ cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.esi = v; }
  { let v: u8 = cpu.r8(0x47u32.wrapping_add(cpu.edi)).wrapping_add((cpu.ebx as u8)); cpu.w8(0x47u32.wrapping_add(cpu.edi), v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.dec32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), (cpu.eax as u8)); }
  pc = 0x113ef8d; continue;
 }
 0x113ef7e => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.dec32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), (cpu.eax as u8)); }
  pc = 0x113ef8d; continue;
 }
 0x113ef8d => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = (cpu.eax as u8) ^ 0x0u8; Cpu::set_low8(&mut cpu.eax, v); }
  pc = 0x113efa6; continue;
 }
 0x113efa6 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edx = v; }
  { let v: u32 = cpu.pop(); cpu.edx = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), (cpu.eax as u8)); }
  pc = 0x113efc0; continue;
 }
 0x113efc0 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = (cpu.eax as u8) ^ 0x0u8; Cpu::set_low8(&mut cpu.eax, v); }
  pc = 0x113efd2; continue;
 }
 0x113efd2 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v = cpu.esp; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.esp; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) ^ (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x113efe5; continue;
 }
 0x113efe5 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = ((cpu.edx >> 8) as u8) ^ cpu.r8(0x0u32.wrapping_add(cpu.eax)); Cpu::set_high8(&mut cpu.edx, v); }
  { let v: u8 = cpu.r8(0x47u32.wrapping_add(cpu.edi)).wrapping_add((cpu.ebx as u8)); cpu.w8(0x47u32.wrapping_add(cpu.edi), v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)) ^ cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u8 = cpu.r8(0x47u32.wrapping_add(cpu.edi)).wrapping_add((cpu.ebx as u8)); cpu.w8(0x47u32.wrapping_add(cpu.edi), v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v = cpu.esp; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = (cpu.eax as u8) ^ 0x0u8; Cpu::set_low8(&mut cpu.eax, v); }
  pc = 0x113f01a; continue;
 }
 0x113eff2 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)) ^ cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u8 = cpu.r8(0x47u32.wrapping_add(cpu.edi)).wrapping_add((cpu.ebx as u8)); cpu.w8(0x47u32.wrapping_add(cpu.edi), v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v = cpu.esp; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = (cpu.eax as u8) ^ 0x0u8; Cpu::set_low8(&mut cpu.eax, v); }
  pc = 0x113f01a; continue;
 }
 0x113f00a => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v = cpu.esp; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = (cpu.eax as u8) ^ 0x0u8; Cpu::set_low8(&mut cpu.eax, v); }
  pc = 0x113f01a; continue;
 }
 0x113f01a => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) ^ (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x113f027; continue;
 }
 0x113f027 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) ^ (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x113f036; continue;
 }
 0x113f036 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = (cpu.eax as u8) ^ 0x0u8; Cpu::set_low8(&mut cpu.eax, v); }
  pc = 0x113f045; continue;
 }
 0x113f045 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.esp; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = (cpu.eax as u8) ^ 0x0u8; Cpu::set_low8(&mut cpu.eax, v); }
  pc = 0x113f057; continue;
 }
 0x113f057 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = (cpu.eax as u8) ^ 0x0u8; Cpu::set_low8(&mut cpu.eax, v); }
  pc = 0x113f06b; continue;
 }
 0x113f06b => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = (cpu.eax as u8) ^ 0x0u8; Cpu::set_low8(&mut cpu.eax, v); }
  pc = 0x113f081; continue;
 }
 0x113f081 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v = cpu.esp; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.esp; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) ^ (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x113f098; continue;
 }
 0x113f098 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) ^ (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x113f0ad; continue;
 }
 0x113f0ad => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) ^ (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x113f0c1; continue;
 }
 0x113f0c1 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = (cpu.eax as u8) ^ 0x0u8; Cpu::set_low8(&mut cpu.eax, v); }
  pc = 0x113f0d0; continue;
 }
 0x113f0d0 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.esp; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) ^ (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x113f0df; continue;
 }
 0x113f0df => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) ^ (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x113f0f1; continue;
 }
 0x113f0f1 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), (cpu.eax as u8)); }
  pc = 0x113f101; continue;
 }
 0x113f101 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v = cpu.esp; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) ^ (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x113f114; continue;
 }
 0x113f114 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) ^ (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x113f125; continue;
 }
 0x113f125 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = ((cpu.ebx >> 8) as u8) ^ cpu.r8(0x0u32.wrapping_add(cpu.eax)); Cpu::set_high8(&mut cpu.ebx, v); }
  { let v: u8 = cpu.r8(0x47u32.wrapping_add(cpu.edi)).wrapping_add((cpu.ebx as u8)); cpu.w8(0x47u32.wrapping_add(cpu.edi), v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.dec32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.dec32(cpu.ebp); cpu.ebp = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)) ^ cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u8 = cpu.r8(0x47u32.wrapping_add(cpu.edi)).wrapping_add((cpu.ebx as u8)); cpu.w8(0x47u32.wrapping_add(cpu.edi), v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ebp); cpu.ebp = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)) ^ cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u8 = cpu.r8(0x47u32.wrapping_add(cpu.edi)).wrapping_add((cpu.ebx as u8)); cpu.w8(0x47u32.wrapping_add(cpu.edi), v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = ((cpu.ebx >> 8) as u8) ^ cpu.r8(0x0u32.wrapping_add(cpu.eax)); Cpu::set_high8(&mut cpu.ebx, v); }
  { let v: u8 = cpu.r8(0x47u32.wrapping_add(cpu.edi)).wrapping_add((cpu.ebx as u8)); cpu.w8(0x47u32.wrapping_add(cpu.edi), v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), (cpu.eax as u8)); }
  pc = 0x113f18b; continue;
 }
 0x113f136 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.dec32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.dec32(cpu.ebp); cpu.ebp = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)) ^ cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u8 = cpu.r8(0x47u32.wrapping_add(cpu.edi)).wrapping_add((cpu.ebx as u8)); cpu.w8(0x47u32.wrapping_add(cpu.edi), v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ebp); cpu.ebp = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)) ^ cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u8 = cpu.r8(0x47u32.wrapping_add(cpu.edi)).wrapping_add((cpu.ebx as u8)); cpu.w8(0x47u32.wrapping_add(cpu.edi), v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = ((cpu.ebx >> 8) as u8) ^ cpu.r8(0x0u32.wrapping_add(cpu.eax)); Cpu::set_high8(&mut cpu.ebx, v); }
  { let v: u8 = cpu.r8(0x47u32.wrapping_add(cpu.edi)).wrapping_add((cpu.ebx as u8)); cpu.w8(0x47u32.wrapping_add(cpu.edi), v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), (cpu.eax as u8)); }
  pc = 0x113f18b; continue;
 }
 0x113f14f => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ebp); cpu.ebp = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)) ^ cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u8 = cpu.r8(0x47u32.wrapping_add(cpu.edi)).wrapping_add((cpu.ebx as u8)); cpu.w8(0x47u32.wrapping_add(cpu.edi), v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = ((cpu.ebx >> 8) as u8) ^ cpu.r8(0x0u32.wrapping_add(cpu.eax)); Cpu::set_high8(&mut cpu.ebx, v); }
  { let v: u8 = cpu.r8(0x47u32.wrapping_add(cpu.edi)).wrapping_add((cpu.ebx as u8)); cpu.w8(0x47u32.wrapping_add(cpu.edi), v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), (cpu.eax as u8)); }
  pc = 0x113f18b; continue;
 }
 0x113f162 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = ((cpu.ebx >> 8) as u8) ^ cpu.r8(0x0u32.wrapping_add(cpu.eax)); Cpu::set_high8(&mut cpu.ebx, v); }
  { let v: u8 = cpu.r8(0x47u32.wrapping_add(cpu.edi)).wrapping_add((cpu.ebx as u8)); cpu.w8(0x47u32.wrapping_add(cpu.edi), v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), (cpu.eax as u8)); }
  pc = 0x113f18b; continue;
 }
 0x113f173 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), (cpu.eax as u8)); }
  pc = 0x113f18b; continue;
 }
 0x113f18b => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v = cpu.esp; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)) ^ cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u8 = cpu.r8(0x47u32.wrapping_add(cpu.edi)).wrapping_add((cpu.ebx as u8)); cpu.w8(0x47u32.wrapping_add(cpu.edi), v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)) ^ cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u8 = cpu.r8(0x47u32.wrapping_add(cpu.edi)).wrapping_add((cpu.ebx as u8)); cpu.w8(0x47u32.wrapping_add(cpu.edi), v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.esi ^ cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.esi = v; }
  { let v: u8 = cpu.r8(0x47u32.wrapping_add(cpu.edi)).wrapping_add((cpu.ebx as u8)); cpu.w8(0x47u32.wrapping_add(cpu.edi), v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = (cpu.eax as u8) ^ 0x30u8; Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u8 = cpu.r8(0x47u32.wrapping_add(cpu.edi)).wrapping_add((cpu.ebx as u8)); cpu.w8(0x47u32.wrapping_add(cpu.edi), v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)) ^ cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u8 = cpu.r8(0x47u32.wrapping_add(cpu.edi)).wrapping_add((cpu.ebx as u8)); cpu.w8(0x47u32.wrapping_add(cpu.edi), v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = ((cpu.edx >> 8) as u8) ^ cpu.r8(0x0u32.wrapping_add(cpu.eax)); Cpu::set_high8(&mut cpu.edx, v); }
  { let v: u8 = cpu.r8(0x47u32.wrapping_add(cpu.edi)).wrapping_add((cpu.ebx as u8)); cpu.w8(0x47u32.wrapping_add(cpu.edi), v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)) ^ cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u8 = cpu.r8(0x47u32.wrapping_add(cpu.edi)).wrapping_add((cpu.ebx as u8)); cpu.w8(0x47u32.wrapping_add(cpu.edi), v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), (cpu.eax as u8)); }
  pc = 0x113f259; continue;
 }
 0x113f1a2 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)) ^ cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u8 = cpu.r8(0x47u32.wrapping_add(cpu.edi)).wrapping_add((cpu.ebx as u8)); cpu.w8(0x47u32.wrapping_add(cpu.edi), v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.esi ^ cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.esi = v; }
  { let v: u8 = cpu.r8(0x47u32.wrapping_add(cpu.edi)).wrapping_add((cpu.ebx as u8)); cpu.w8(0x47u32.wrapping_add(cpu.edi), v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = (cpu.eax as u8) ^ 0x30u8; Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u8 = cpu.r8(0x47u32.wrapping_add(cpu.edi)).wrapping_add((cpu.ebx as u8)); cpu.w8(0x47u32.wrapping_add(cpu.edi), v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)) ^ cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u8 = cpu.r8(0x47u32.wrapping_add(cpu.edi)).wrapping_add((cpu.ebx as u8)); cpu.w8(0x47u32.wrapping_add(cpu.edi), v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = ((cpu.edx >> 8) as u8) ^ cpu.r8(0x0u32.wrapping_add(cpu.eax)); Cpu::set_high8(&mut cpu.edx, v); }
  { let v: u8 = cpu.r8(0x47u32.wrapping_add(cpu.edi)).wrapping_add((cpu.ebx as u8)); cpu.w8(0x47u32.wrapping_add(cpu.edi), v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)) ^ cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u8 = cpu.r8(0x47u32.wrapping_add(cpu.edi)).wrapping_add((cpu.ebx as u8)); cpu.w8(0x47u32.wrapping_add(cpu.edi), v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), (cpu.eax as u8)); }
  pc = 0x113f259; continue;
 }
 0x113f1ba => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.esi ^ cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.esi = v; }
  { let v: u8 = cpu.r8(0x47u32.wrapping_add(cpu.edi)).wrapping_add((cpu.ebx as u8)); cpu.w8(0x47u32.wrapping_add(cpu.edi), v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = (cpu.eax as u8) ^ 0x30u8; Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u8 = cpu.r8(0x47u32.wrapping_add(cpu.edi)).wrapping_add((cpu.ebx as u8)); cpu.w8(0x47u32.wrapping_add(cpu.edi), v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)) ^ cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u8 = cpu.r8(0x47u32.wrapping_add(cpu.edi)).wrapping_add((cpu.ebx as u8)); cpu.w8(0x47u32.wrapping_add(cpu.edi), v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = ((cpu.edx >> 8) as u8) ^ cpu.r8(0x0u32.wrapping_add(cpu.eax)); Cpu::set_high8(&mut cpu.edx, v); }
  { let v: u8 = cpu.r8(0x47u32.wrapping_add(cpu.edi)).wrapping_add((cpu.ebx as u8)); cpu.w8(0x47u32.wrapping_add(cpu.edi), v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)) ^ cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u8 = cpu.r8(0x47u32.wrapping_add(cpu.edi)).wrapping_add((cpu.ebx as u8)); cpu.w8(0x47u32.wrapping_add(cpu.edi), v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), (cpu.eax as u8)); }
  pc = 0x113f259; continue;
 }
 0x113f1d7 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = (cpu.eax as u8) ^ 0x30u8; Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u8 = cpu.r8(0x47u32.wrapping_add(cpu.edi)).wrapping_add((cpu.ebx as u8)); cpu.w8(0x47u32.wrapping_add(cpu.edi), v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)) ^ cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u8 = cpu.r8(0x47u32.wrapping_add(cpu.edi)).wrapping_add((cpu.ebx as u8)); cpu.w8(0x47u32.wrapping_add(cpu.edi), v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = ((cpu.edx >> 8) as u8) ^ cpu.r8(0x0u32.wrapping_add(cpu.eax)); Cpu::set_high8(&mut cpu.edx, v); }
  { let v: u8 = cpu.r8(0x47u32.wrapping_add(cpu.edi)).wrapping_add((cpu.ebx as u8)); cpu.w8(0x47u32.wrapping_add(cpu.edi), v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)) ^ cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u8 = cpu.r8(0x47u32.wrapping_add(cpu.edi)).wrapping_add((cpu.ebx as u8)); cpu.w8(0x47u32.wrapping_add(cpu.edi), v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), (cpu.eax as u8)); }
  pc = 0x113f259; continue;
 }
 0x113f1fb => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)) ^ cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u8 = cpu.r8(0x47u32.wrapping_add(cpu.edi)).wrapping_add((cpu.ebx as u8)); cpu.w8(0x47u32.wrapping_add(cpu.edi), v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = ((cpu.edx >> 8) as u8) ^ cpu.r8(0x0u32.wrapping_add(cpu.eax)); Cpu::set_high8(&mut cpu.edx, v); }
  { let v: u8 = cpu.r8(0x47u32.wrapping_add(cpu.edi)).wrapping_add((cpu.ebx as u8)); cpu.w8(0x47u32.wrapping_add(cpu.edi), v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)) ^ cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u8 = cpu.r8(0x47u32.wrapping_add(cpu.edi)).wrapping_add((cpu.ebx as u8)); cpu.w8(0x47u32.wrapping_add(cpu.edi), v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), (cpu.eax as u8)); }
  pc = 0x113f259; continue;
 }
 0x113f212 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = ((cpu.edx >> 8) as u8) ^ cpu.r8(0x0u32.wrapping_add(cpu.eax)); Cpu::set_high8(&mut cpu.edx, v); }
  { let v: u8 = cpu.r8(0x47u32.wrapping_add(cpu.edi)).wrapping_add((cpu.ebx as u8)); cpu.w8(0x47u32.wrapping_add(cpu.edi), v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)) ^ cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u8 = cpu.r8(0x47u32.wrapping_add(cpu.edi)).wrapping_add((cpu.ebx as u8)); cpu.w8(0x47u32.wrapping_add(cpu.edi), v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), (cpu.eax as u8)); }
  pc = 0x113f259; continue;
 }
 0x113f230 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)) ^ cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u8 = cpu.r8(0x47u32.wrapping_add(cpu.edi)).wrapping_add((cpu.ebx as u8)); cpu.w8(0x47u32.wrapping_add(cpu.edi), v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), (cpu.eax as u8)); }
  pc = 0x113f259; continue;
 }
 0x113f244 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), (cpu.eax as u8)); }
  pc = 0x113f259; continue;
 }
 0x113f259 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = (cpu.eax as u8) ^ 0x0u8; Cpu::set_low8(&mut cpu.eax, v); }
  pc = 0x113f26c; continue;
 }
 0x113f26c => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = (cpu.eax as u8) ^ 0x0u8; Cpu::set_low8(&mut cpu.eax, v); }
  pc = 0x113f27f; continue;
 }
 0x113f27f => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)) ^ cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u8 = cpu.r8(0x47u32.wrapping_add(cpu.edi)).wrapping_add((cpu.ebx as u8)); cpu.w8(0x47u32.wrapping_add(cpu.edi), v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.ebp); cpu.ebp = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), (cpu.eax as u8)); }
  pc = 0x113f2a5; continue;
 }
 0x113f293 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.ebp); cpu.ebp = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), (cpu.eax as u8)); }
  pc = 0x113f2a5; continue;
 }
 0x113f2a5 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.ebp); cpu.ebp = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = ((cpu.edx >> 8) as u8) ^ cpu.r8(0x0u32.wrapping_add(cpu.eax)); Cpu::set_high8(&mut cpu.edx, v); }
  { let v: u8 = cpu.r8(0x47u32.wrapping_add(cpu.edi)).wrapping_add((cpu.ebx as u8)); cpu.w8(0x47u32.wrapping_add(cpu.edi), v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), (cpu.eax as u8)); }
  pc = 0x113f2d0; continue;
 }
 0x113f2bf => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), (cpu.eax as u8)); }
  pc = 0x113f2d0; continue;
 }
 0x113f2d0 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)) ^ cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u8 = cpu.r8(0x47u32.wrapping_add(cpu.edi)).wrapping_add((cpu.ebx as u8)); cpu.w8(0x47u32.wrapping_add(cpu.edi), v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v = cpu.esp; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.dec32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.dec32(cpu.ebp); cpu.ebp = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), (cpu.eax as u8)); }
  pc = 0x113f2fb; continue;
 }
 0x113f2e0 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v = cpu.esp; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.dec32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.dec32(cpu.ebp); cpu.ebp = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), (cpu.eax as u8)); }
  pc = 0x113f2fb; continue;
 }
 0x113f2fb => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.esp; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), (cpu.eax as u8)); }
  pc = 0x113f309; continue;
 }
 0x113f309 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.eax ^ cpu.r32(0x47u32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(2))); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), (cpu.eax as u8)); }
  pc = 0x113f319; continue;
 }
 0x113f319 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.eax ^ cpu.r32(0x4cu32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(2))); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), (cpu.eax as u8)); }
  pc = 0x113f326; continue;
 }
 0x113f326 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)) ^ cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u8 = cpu.r8(0x47u32.wrapping_add(cpu.edi)).wrapping_add((cpu.ebx as u8)); cpu.w8(0x47u32.wrapping_add(cpu.edi), v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = (cpu.eax as u8) ^ 0x0u8; Cpu::set_low8(&mut cpu.eax, v); }
  pc = 0x113f354; continue;
 }
 0x113f343 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = (cpu.eax as u8) ^ 0x0u8; Cpu::set_low8(&mut cpu.eax, v); }
  pc = 0x113f354; continue;
 }
 0x113f354 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = (cpu.eax as u8) ^ 0x0u8; Cpu::set_low8(&mut cpu.eax, v); }
  pc = 0x113f36e; continue;
 }
 0x113f36e => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), (cpu.eax as u8)); }
  pc = 0x113f391; continue;
 }
 0x113f391 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)) ^ cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u8 = cpu.r8(0x47u32.wrapping_add(cpu.edi)).wrapping_add((cpu.ebx as u8)); cpu.w8(0x47u32.wrapping_add(cpu.edi), v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)) ^ cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)) ^ cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u8 = cpu.r8(0x47u32.wrapping_add(cpu.edi)).wrapping_add((cpu.ebx as u8)); cpu.w8(0x47u32.wrapping_add(cpu.edi), v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = (cpu.eax as u8) ^ 0x0u8; Cpu::set_low8(&mut cpu.eax, v); }
  pc = 0x113f3d3; continue;
 }
 0x113f3ac => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)) ^ cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)) ^ cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u8 = cpu.r8(0x47u32.wrapping_add(cpu.edi)).wrapping_add((cpu.ebx as u8)); cpu.w8(0x47u32.wrapping_add(cpu.edi), v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = (cpu.eax as u8) ^ 0x0u8; Cpu::set_low8(&mut cpu.eax, v); }
  pc = 0x113f3d3; continue;
 }
 0x113f3be => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = (cpu.eax as u8) ^ 0x0u8; Cpu::set_low8(&mut cpu.eax, v); }
  pc = 0x113f3d3; continue;
 }
 0x113f3d3 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = (cpu.eax as u8) ^ 0x0u8; Cpu::set_low8(&mut cpu.eax, v); }
  pc = 0x113f3e8; continue;
 }
 0x113f3e8 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u8 = (cpu.eax as u8) ^ cpu.r8(0x38u32.wrapping_add(cpu.eax)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u8 = cpu.r8(0x47u32.wrapping_add(cpu.edi)).wrapping_add((cpu.ebx as u8)); cpu.w8(0x47u32.wrapping_add(cpu.edi), v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), (cpu.eax as u8)); }
  pc = 0x113f411; continue;
 }
 0x113f3fd => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), (cpu.eax as u8)); }
  pc = 0x113f411; continue;
 }
 0x113f411 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)) ^ cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u8 = cpu.r8(0x47u32.wrapping_add(cpu.edi)).wrapping_add((cpu.ebx as u8)); cpu.w8(0x47u32.wrapping_add(cpu.edi), v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = (cpu.eax as u8) ^ 0x0u8; Cpu::set_low8(&mut cpu.eax, v); }
  pc = 0x113f43f; continue;
 }
 0x113f429 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = (cpu.eax as u8) ^ 0x0u8; Cpu::set_low8(&mut cpu.eax, v); }
  pc = 0x113f43f; continue;
 }
 0x113f43f => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = (cpu.eax as u8) ^ 0x0u8; Cpu::set_low8(&mut cpu.eax, v); }
  pc = 0x113f451; continue;
 }
 0x113f451 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) ^ (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x113f461; continue;
 }
 0x113f461 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) ^ (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x113f470; continue;
 }
 0x113f470 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.ebp); cpu.ebp = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)) ^ cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u8 = cpu.r8(0x47u32.wrapping_add(cpu.edi)).wrapping_add((cpu.ebx as u8)); cpu.w8(0x47u32.wrapping_add(cpu.edi), v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.ebp); cpu.ebp = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) ^ (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x113f491; continue;
 }
 0x113f485 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.ebp); cpu.ebp = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) ^ (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x113f491; continue;
 }
 0x113f491 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.ebp); cpu.ebp = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = (cpu.eax as u8) ^ 0x0u8; Cpu::set_low8(&mut cpu.eax, v); }
  pc = 0x113f4ab; continue;
 }
 0x113f4ab => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.ebp); cpu.ebp = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), (cpu.eax as u8)); }
  pc = 0x113f4bc; continue;
 }
 0x113f4bc => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.dec32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.dec32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) ^ (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x113f4d4; continue;
 }
 0x113f4d4 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.esp; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = (cpu.eax as u8) ^ 0x38u8; Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u8 = cpu.r8(0x47u32.wrapping_add(cpu.edi)).wrapping_add((cpu.ebx as u8)); cpu.w8(0x47u32.wrapping_add(cpu.edi), v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), (cpu.eax as u8)); }
  pc = 0x113f506; continue;
 }
 0x113f4ee => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), (cpu.eax as u8)); }
  pc = 0x113f506; continue;
 }
 0x113f506 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) ^ (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x113f520; continue;
 }
 0x113f520 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)) ^ cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u8 = cpu.r8(0x47u32.wrapping_add(cpu.edi)).wrapping_add((cpu.ebx as u8)); cpu.w8(0x47u32.wrapping_add(cpu.edi), v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)) ^ cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u8 = cpu.r8(0x47u32.wrapping_add(cpu.edi)).wrapping_add((cpu.ebx as u8)); cpu.w8(0x47u32.wrapping_add(cpu.edi), v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = (cpu.eax as u8) ^ 0x0u8; Cpu::set_low8(&mut cpu.eax, v); }
  pc = 0x113f56e; continue;
 }
 0x113f538 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)) ^ cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u8 = cpu.r8(0x47u32.wrapping_add(cpu.edi)).wrapping_add((cpu.ebx as u8)); cpu.w8(0x47u32.wrapping_add(cpu.edi), v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = (cpu.eax as u8) ^ 0x0u8; Cpu::set_low8(&mut cpu.eax, v); }
  pc = 0x113f56e; continue;
 }
 0x113f555 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = (cpu.eax as u8) ^ 0x0u8; Cpu::set_low8(&mut cpu.eax, v); }
  pc = 0x113f56e; continue;
 }
 0x113f56e => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = (cpu.eax as u8) ^ 0x0u8; Cpu::set_low8(&mut cpu.eax, v); }
  pc = 0x113f584; continue;
 }
 0x113f584 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.dec32(cpu.ebp); cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = (cpu.eax as u8) ^ 0x0u8; Cpu::set_low8(&mut cpu.eax, v); }
  pc = 0x113f59a; continue;
 }
 0x113f59a => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.dec32(cpu.ebp); cpu.ebp = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) ^ (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x113f5ab; continue;
 }
 0x113f5ab => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = (cpu.eax as u8) ^ 0x0u8; Cpu::set_low8(&mut cpu.eax, v); }
  pc = 0x113f5ba; continue;
 }
 0x113f5ba => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = cpu.xor8((cpu.eax as u8), 0x0u8); Cpu::set_low8(&mut cpu.eax, v); }
  pc = 0x113f5d4; continue;
 }
 0x113f5d4 => {
  cpu.push(0x113f5d9); f_0112c224(cpu); if cpu.returned_to != 0x113f5d9 { return; }
  cpu.push(0x113f5de); f_0112c224(cpu); if cpu.returned_to != 0x113f5de { return; }
  cpu.push(0x113f5e3); f_0112c224(cpu); if cpu.returned_to != 0x113f5e3 { return; }
  cpu.push(0x113f5e8); f_0112c224(cpu); if cpu.returned_to != 0x113f5e8 { return; }
  cpu.push(0x113f5ed); f_0112c224(cpu); if cpu.returned_to != 0x113f5ed { return; }
  f_0113f5ed(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0113f5ed(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x113f5ed); }
 let mut pc: u32 = 0x113f5ed;
 loop { match pc {
 0x113f5ed => {
  cpu.push(0x113f5f2); f_0112c224(cpu); if cpu.returned_to != 0x113f5f2 { return; }
  f_0113f5f2(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0113f5f2(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x113f5f2); }
 let mut pc: u32 = 0x113f5f2;
 loop { match pc {
 0x113f5f2 => {
  cpu.push(0x113f5f7); f_0112c224(cpu); if cpu.returned_to != 0x113f5f7 { return; }
  cpu.push(0x113f5fc); f_0112c224(cpu); if cpu.returned_to != 0x113f5fc { return; }
  cpu.push(0x113f601); f_0112c224(cpu); if cpu.returned_to != 0x113f601 { return; }
  cpu.push(0x113f606); f_0112c224(cpu); if cpu.returned_to != 0x113f606 { return; }
  f_0113f606(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0113f606(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x113f606); }
 let mut pc: u32 = 0x113f606;
 loop { match pc {
 0x113f606 => {
  cpu.push(0x113f60b); f_0112c224(cpu); if cpu.returned_to != 0x113f60b { return; }
  cpu.push(0x113f610); f_0112c224(cpu); if cpu.returned_to != 0x113f610 { return; }
  f_0113f610(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0113f610(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x113f610); }
 let mut pc: u32 = 0x113f610;
 loop { match pc {
 0x113f610 => {
  cpu.push(0x113f615); f_0112c224(cpu); if cpu.returned_to != 0x113f615 { return; }
  cpu.push(0x113f61a); f_0112c224(cpu); if cpu.returned_to != 0x113f61a { return; }
  f_0113f61a(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0113f61a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x113f61a); }
 let mut pc: u32 = 0x113f61a;
 loop { match pc {
 0x113f61a => {
  cpu.push(0x113f61f); f_0112c224(cpu); if cpu.returned_to != 0x113f61f { return; }
  f_0113f61f(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0113f61f(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x113f61f); }
 let mut pc: u32 = 0x113f61f;
 loop { match pc {
 0x113f61f => {
  cpu.push(0x113f624); f_0112c224(cpu); if cpu.returned_to != 0x113f624 { return; }
  f_0113f624(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0113f624(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x113f624); }
 let mut pc: u32 = 0x113f624;
 loop { match pc {
 0x113f624 => {
  cpu.push(0x113f629); f_0112c224(cpu); if cpu.returned_to != 0x113f629 { return; }
  f_0113f629(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0113f629(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x113f629); }
 let mut pc: u32 = 0x113f629;
 loop { match pc {
 0x113f629 => {
  cpu.push(0x113f62e); f_0112c224(cpu); if cpu.returned_to != 0x113f62e { return; }
  f_0113f62e(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0113f62e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x113f62e); }
 let mut pc: u32 = 0x113f62e;
 loop { match pc {
 0x113f62e => {
  cpu.push(0x113f633); f_0112c224(cpu); if cpu.returned_to != 0x113f633 { return; }
  cpu.push(0x113f638); f_0112c224(cpu); if cpu.returned_to != 0x113f638 { return; }
  f_0113f638(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0113f638(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x113f638); }
 let mut pc: u32 = 0x113f638;
 loop { match pc {
 0x113f638 => {
  cpu.push(0x113f63d); f_0112c224(cpu); if cpu.returned_to != 0x113f63d { return; }
  f_0113f63d(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0113f63d(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x113f63d); }
 let mut pc: u32 = 0x113f63d;
 loop { match pc {
 0x113f63d => {
  cpu.push(0x113f642); f_0112c224(cpu); if cpu.returned_to != 0x113f642 { return; }
  cpu.push(0x113f647); f_0112c224(cpu); if cpu.returned_to != 0x113f647 { return; }
  cpu.push(0x113f64c); f_0112c224(cpu); if cpu.returned_to != 0x113f64c { return; }
  cpu.push(0x113f651); f_0112c224(cpu); if cpu.returned_to != 0x113f651 { return; }
  cpu.push(0x113f656); f_0112c224(cpu); if cpu.returned_to != 0x113f656 { return; }
  cpu.push(0x113f65b); f_0112c224(cpu); if cpu.returned_to != 0x113f65b { return; }
  f_0113f65b(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0113f65b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x113f65b); }
 let mut pc: u32 = 0x113f65b;
 loop { match pc {
 0x113f65b => {
  cpu.push(0x113f660); f_0112c224(cpu); if cpu.returned_to != 0x113f660 { return; }
  f_0113f660(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0113f660(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x113f660); }
 let mut pc: u32 = 0x113f660;
 loop { match pc {
 0x113f660 => {
  cpu.push(0x113f665); f_0112c224(cpu); if cpu.returned_to != 0x113f665 { return; }
  cpu.push(0x113f66a); f_0112c224(cpu); if cpu.returned_to != 0x113f66a { return; }
  cpu.push(0x113f66f); f_0112c224(cpu); if cpu.returned_to != 0x113f66f { return; }
  cpu.push(0x113f674); f_0112c224(cpu); if cpu.returned_to != 0x113f674 { return; }
  cpu.push(0x113f679); f_0112c224(cpu); if cpu.returned_to != 0x113f679 { return; }
  f_0113f679(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0113f679(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x113f679); }
 let mut pc: u32 = 0x113f679;
 loop { match pc {
 0x113f679 => {
  cpu.push(0x113f67e); f_0112c224(cpu); if cpu.returned_to != 0x113f67e { return; }
  cpu.push(0x113f683); f_0112c224(cpu); if cpu.returned_to != 0x113f683 { return; }
  cpu.push(0x113f688); f_0112c224(cpu); if cpu.returned_to != 0x113f688 { return; }
  cpu.push(0x113f68d); f_0112c224(cpu); if cpu.returned_to != 0x113f68d { return; }
  cpu.push(0x113f692); f_0112c224(cpu); if cpu.returned_to != 0x113f692 { return; }
  cpu.push(0x113f697); f_0112c224(cpu); if cpu.returned_to != 0x113f697 { return; }
  f_0113f697(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0113f697(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x113f697); }
 let mut pc: u32 = 0x113f697;
 loop { match pc {
 0x113f697 => {
  cpu.push(0x113f69c); f_0112c224(cpu); if cpu.returned_to != 0x113f69c { return; }
  cpu.push(0x113f6a1); f_0112c224(cpu); if cpu.returned_to != 0x113f6a1 { return; }
  cpu.push(0x113f6a6); f_0112c224(cpu); if cpu.returned_to != 0x113f6a6 { return; }
  f_0113f6a6(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0113f6c9(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x113f6c9); }
 let mut pc: u32 = 0x113f6c9;
 loop { match pc {
 0x113f6c9 => {
  cpu.push(0x113f6ce); f_0112c224(cpu); if cpu.returned_to != 0x113f6ce { return; }
  f_0113f6ce(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0113f6ce(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x113f6ce); }
 let mut pc: u32 = 0x113f6ce;
 loop { match pc {
 0x113f6ce => {
  cpu.push(0x113f6d3); f_0112c224(cpu); if cpu.returned_to != 0x113f6d3 { return; }
  f_0113f6d3(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0113f6d3(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x113f6d3); }
 let mut pc: u32 = 0x113f6d3;
 loop { match pc {
 0x113f6d3 => {
  cpu.push(0x113f6d8); f_0112c224(cpu); if cpu.returned_to != 0x113f6d8 { return; }
  f_0113f6d8(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0113f6d8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x113f6d8); }
 let mut pc: u32 = 0x113f6d8;
 loop { match pc {
 0x113f6d8 => {
  cpu.push(0x113f6dd); f_0112c224(cpu); if cpu.returned_to != 0x113f6dd { return; }
  cpu.push(0x113f6e2); f_0112c224(cpu); if cpu.returned_to != 0x113f6e2 { return; }
  cpu.push(0x113f6e7); f_0112c224(cpu); if cpu.returned_to != 0x113f6e7 { return; }
  f_0113f6e7(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0113f6e7(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x113f6e7); }
 let mut pc: u32 = 0x113f6e7;
 loop { match pc {
 0x113f6e7 => {
  cpu.push(0x113f6ec); f_0112c224(cpu); if cpu.returned_to != 0x113f6ec { return; }
  cpu.push(0x113f6f1); f_0112c224(cpu); if cpu.returned_to != 0x113f6f1 { return; }
  cpu.push(0x113f6f6); f_0112c224(cpu); if cpu.returned_to != 0x113f6f6 { return; }
  cpu.push(0x113f6fb); f_0112c224(cpu); if cpu.returned_to != 0x113f6fb { return; }
  cpu.push(0x113f700); f_0112c224(cpu); if cpu.returned_to != 0x113f700 { return; }
  cpu.push(0x113f705); f_0112c224(cpu); if cpu.returned_to != 0x113f705 { return; }
  cpu.push(0x113f70a); f_0112c224(cpu); if cpu.returned_to != 0x113f70a { return; }
  cpu.push(0x113f70f); f_0112c224(cpu); if cpu.returned_to != 0x113f70f { return; }
  cpu.push(0x113f714); f_0112c224(cpu); if cpu.returned_to != 0x113f714 { return; }
  f_0113f714(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0113f714(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x113f714); }
 let mut pc: u32 = 0x113f714;
 loop { match pc {
 0x113f714 => {
  cpu.push(0x113f719); f_0112c224(cpu); if cpu.returned_to != 0x113f719 { return; }
  f_0113f719(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0113f719(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x113f719); }
 let mut pc: u32 = 0x113f719;
 loop { match pc {
 0x113f719 => {
  cpu.push(0x113f71e); f_0112c224(cpu); if cpu.returned_to != 0x113f71e { return; }
  cpu.push(0x113f723); f_0112c224(cpu); if cpu.returned_to != 0x113f723 { return; }
  f_0113f723(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0113f723(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x113f723); }
 let mut pc: u32 = 0x113f723;
 loop { match pc {
 0x113f723 => {
  cpu.push(0x113f728); f_0112c224(cpu); if cpu.returned_to != 0x113f728 { return; }
  f_0113f728(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0113f728(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x113f728); }
 let mut pc: u32 = 0x113f728;
 loop { match pc {
 0x113f728 => {
  cpu.push(0x113f72d); f_0112c224(cpu); if cpu.returned_to != 0x113f72d { return; }
  f_0113f72d(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0113f72d(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x113f72d); }
 let mut pc: u32 = 0x113f72d;
 loop { match pc {
 0x113f72d => {
  cpu.push(0x113f732); f_0112c224(cpu); if cpu.returned_to != 0x113f732 { return; }
  cpu.push(0x113f737); f_0112c224(cpu); if cpu.returned_to != 0x113f737 { return; }
  cpu.push(0x113f73c); f_0112c224(cpu); if cpu.returned_to != 0x113f73c { return; }
  cpu.push(0x113f741); f_0112c224(cpu); if cpu.returned_to != 0x113f741 { return; }
  cpu.push(0x113f746); f_0112c224(cpu); if cpu.returned_to != 0x113f746 { return; }
  f_0113f746(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0113f746(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x113f746); }
 let mut pc: u32 = 0x113f746;
 loop { match pc {
 0x113f746 => {
  cpu.push(0x113f74b); f_0112c224(cpu); if cpu.returned_to != 0x113f74b { return; }
  f_0113f74b(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0113f74b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x113f74b); }
 let mut pc: u32 = 0x113f74b;
 loop { match pc {
 0x113f74b => {
  cpu.push(0x113f750); f_0112c224(cpu); if cpu.returned_to != 0x113f750 { return; }
  cpu.push(0x113f755); f_0112c224(cpu); if cpu.returned_to != 0x113f755 { return; }
  f_0113f755(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0113f755(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x113f755); }
 let mut pc: u32 = 0x113f755;
 loop { match pc {
 0x113f755 => {
  cpu.push(0x113f75a); f_0112c224(cpu); if cpu.returned_to != 0x113f75a { return; }
  f_0113f75a(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0113f75a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x113f75a); }
 let mut pc: u32 = 0x113f75a;
 loop { match pc {
 0x113f75a => {
  cpu.push(0x113f75f); f_0112c224(cpu); if cpu.returned_to != 0x113f75f { return; }
  cpu.push(0x113f764); f_0112c224(cpu); if cpu.returned_to != 0x113f764 { return; }
  cpu.push(0x113f769); f_0112c224(cpu); if cpu.returned_to != 0x113f769 { return; }
  f_0113f769(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0113f769(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x113f769); }
 let mut pc: u32 = 0x113f769;
 loop { match pc {
 0x113f769 => {
  cpu.push(0x113f76e); f_0112c224(cpu); if cpu.returned_to != 0x113f76e { return; }
  cpu.push(0x113f773); f_0112c224(cpu); if cpu.returned_to != 0x113f773 { return; }
  cpu.push(0x113f778); f_0112c224(cpu); if cpu.returned_to != 0x113f778 { return; }
  f_0113f778(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0113f778(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x113f778); }
 let mut pc: u32 = 0x113f778;
 loop { match pc {
 0x113f778 => {
  cpu.push(0x113f77d); f_0112c224(cpu); if cpu.returned_to != 0x113f77d { return; }
  cpu.push(0x113f782); f_0112c224(cpu); if cpu.returned_to != 0x113f782 { return; }
  f_0113f782(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0113f782(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x113f782); }
 let mut pc: u32 = 0x113f782;
 loop { match pc {
 0x113f782 => {
  cpu.push(0x113f787); f_0112c224(cpu); if cpu.returned_to != 0x113f787 { return; }
  cpu.push(0x113f78c); f_0112c224(cpu); if cpu.returned_to != 0x113f78c { return; }
  f_0113f78c(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0113f78c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x113f78c); }
 let mut pc: u32 = 0x113f78c;
 loop { match pc {
 0x113f78c => {
  cpu.push(0x113f791); f_0112c224(cpu); if cpu.returned_to != 0x113f791 { return; }
  f_0113f791(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0113f791(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x113f791); }
 let mut pc: u32 = 0x113f791;
 loop { match pc {
 0x113f791 => {
  cpu.push(0x113f796); f_0112c224(cpu); if cpu.returned_to != 0x113f796 { return; }
  cpu.push(0x113f79b); f_0112c224(cpu); if cpu.returned_to != 0x113f79b { return; }
  cpu.push(0x113f7a0); f_0112c224(cpu); if cpu.returned_to != 0x113f7a0 { return; }
  cpu.push(0x113f7a5); f_0112c224(cpu); if cpu.returned_to != 0x113f7a5 { return; }
  cpu.push(0x113f7aa); f_0112c224(cpu); if cpu.returned_to != 0x113f7aa { return; }
  f_0113f7aa(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0113f7aa(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x113f7aa); }
 let mut pc: u32 = 0x113f7aa;
 loop { match pc {
 0x113f7aa => {
  cpu.push(0x113f7af); f_0112c224(cpu); if cpu.returned_to != 0x113f7af { return; }
  f_0113f7af(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0113f7af(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x113f7af); } r_0113f7af(cpu, 0x113f7af); }
pub fn f_0113f860(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x113f860); } r_0113f7af(cpu, 0x113f860); }
fn r_0113f7af(cpu: &mut Cpu, start: u32) {
 let mut pc: u32 = start;
 loop { match pc {
 0x113f7af => {
  cpu.push(0x113f7b4); f_0112c224(cpu); if cpu.returned_to != 0x113f7b4 { return; }
  cpu.push(0x113f7b9); f_0112c224(cpu); if cpu.returned_to != 0x113f7b9 { return; }
  cpu.push(0x113f7be); f_0112c224(cpu); if cpu.returned_to != 0x113f7be { return; }
  cpu.push(0x113f7c3); f_0112c224(cpu); if cpu.returned_to != 0x113f7c3 { return; }
  cpu.push(0x113f7c8); f_0112c224(cpu); if cpu.returned_to != 0x113f7c8 { return; }
  cpu.push(0x113f7cd); f_0112c224(cpu); if cpu.returned_to != 0x113f7cd { return; }
  cpu.push(0x113f7d2); f_0112c224(cpu); if cpu.returned_to != 0x113f7d2 { return; }
  cpu.push(0x113f7d7); f_0112c224(cpu); if cpu.returned_to != 0x113f7d7 { return; }
  cpu.push(0x113f7dc); f_0112c224(cpu); if cpu.returned_to != 0x113f7dc { return; }
  cpu.push(0x113f7e1); f_0112c224(cpu); if cpu.returned_to != 0x113f7e1 { return; }
  cpu.push(0x113f7e6); f_0112c224(cpu); if cpu.returned_to != 0x113f7e6 { return; }
  cpu.push(0x113f7eb); f_0112c224(cpu); if cpu.returned_to != 0x113f7eb { return; }
  cpu.push(0x113f7f0); f_0112c224(cpu); if cpu.returned_to != 0x113f7f0 { return; }
  cpu.push(0x113f7f5); f_0112c224(cpu); if cpu.returned_to != 0x113f7f5 { return; }
  cpu.push(0x113f7fa); f_0112c224(cpu); if cpu.returned_to != 0x113f7fa { return; }
  cpu.push(0x113f7ff); f_0112c224(cpu); if cpu.returned_to != 0x113f7ff { return; }
  cpu.push(0x113f804); f_0112c224(cpu); if cpu.returned_to != 0x113f804 { return; }
  cpu.push(0x113f809); f_0112c224(cpu); if cpu.returned_to != 0x113f809 { return; }
  cpu.push(0x113f80e); f_0112c224(cpu); if cpu.returned_to != 0x113f80e { return; }
  cpu.push(0x113f813); f_0112c224(cpu); if cpu.returned_to != 0x113f813 { return; }
  cpu.push(0x113f818); f_0112c224(cpu); if cpu.returned_to != 0x113f818 { return; }
  cpu.push(0x113f81d); f_0112c224(cpu); if cpu.returned_to != 0x113f81d { return; }
  cpu.push(0x113f822); f_0112c224(cpu); if cpu.returned_to != 0x113f822 { return; }
  cpu.push(0x113f827); f_0112c224(cpu); if cpu.returned_to != 0x113f827 { return; }
  cpu.push(0x113f82c); f_0112c224(cpu); if cpu.returned_to != 0x113f82c { return; }
  cpu.push(0x113f831); f_0112c224(cpu); if cpu.returned_to != 0x113f831 { return; }
  cpu.push(0x113f836); f_0112c224(cpu); if cpu.returned_to != 0x113f836 { return; }
  cpu.push(0x113f83b); f_0112c224(cpu); if cpu.returned_to != 0x113f83b { return; }
  cpu.push(0x113f840); f_0112c224(cpu); if cpu.returned_to != 0x113f840 { return; }
  cpu.push(0x113f845); f_0112c224(cpu); if cpu.returned_to != 0x113f845 { return; }
  cpu.push(0x113f84a); f_0112c224(cpu); if cpu.returned_to != 0x113f84a { return; }
  cpu.push(0x113f84f); f_0112c224(cpu); if cpu.returned_to != 0x113f84f { return; }
  cpu.push(0x113f854); f_0112c224(cpu); if cpu.returned_to != 0x113f854 { return; }
  cpu.push(0x113f859); f_0112c224(cpu); if cpu.returned_to != 0x113f859 { return; }
  cpu.push(0x113f85e); f_0112c224(cpu); if cpu.returned_to != 0x113f85e { return; }
  { let v: u8 = cpu.add8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), (cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x113f860; continue;
 }
 0x113f860 => {
  pc = 0x113f876; continue;
 }
 0x113f876 => {
  { let v: u32 = cpu.adc32(cpu.eax, cpu.r32(0x0u32.wrapping_add(cpu.ecx))); cpu.eax = v; }
  { let v: u8 = cpu.port_in(0xebu16, 1) as u8; Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.adc32(cpu.eax, cpu.r32(0x0u32.wrapping_add(cpu.ecx))); cpu.eax = v; }
  { let v = cpu.ebx; cpu.imul32(v); }
  pc = 0x113f87e; continue;
 }
 0x113f87e => {
  { let v: u32 = cpu.adc32(cpu.eax, cpu.r32(0x0u32.wrapping_add(cpu.ecx))); cpu.eax = v; }
  { let v = cpu.pop(); cpu.set_segment(2, v as u16); }
  { let v: u8 = cpu.port_in((cpu.edx as u16), 1) as u8; Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.adc32(cpu.eax, cpu.r32(0x0u32.wrapping_add(cpu.ecx))); cpu.eax = v; }
  { let v: u8 = cpu.port_in((cpu.edx as u16), 1) as u8; Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.adc32(cpu.eax, cpu.r32(0x0u32.wrapping_add(cpu.ecx))); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.ebx); cpu.ebx = v; }
  { let v: u8 = cpu.port_in((cpu.edx as u16), 1) as u8; Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.adc32(cpu.eax, cpu.r32(0x0u32.wrapping_add(cpu.ecx))); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u8 = cpu.port_in((cpu.edx as u16), 1) as u8; Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.adc32(cpu.eax, cpu.r32(0x0u32.wrapping_add(cpu.ecx))); cpu.eax = v; }
  if !cpu.cf { cpu.poll(); pc = 0x113f87e; continue; }
  pc = 0x113f892; continue;
 }
 0x113f892 => {
  { let v: u32 = cpu.adc32(cpu.eax, cpu.r32(0x0u32.wrapping_add(cpu.ecx))); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x13u32); cpu.esp = v; }
  { let v: u32 = cpu.add32(cpu.r32(0xa80113ecu32.wrapping_add(cpu.ebp)), cpu.edx); cpu.w32(0xa80113ecu32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = cpu.port_in((cpu.edx as u16), 1) as u8; Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.adc32(cpu.eax, cpu.r32(0x0u32.wrapping_add(cpu.ecx))); cpu.eax = v; }
  { let v: u32 = 0xcd0113ecu32; cpu.esp = v; }
  { let v: u8 = cpu.port_in((cpu.edx as u16), 1) as u8; Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.adc32(cpu.eax, cpu.r32(0x0u32.wrapping_add(cpu.ecx))); cpu.eax = v; }
  if { cpu.ecx = cpu.ecx.wrapping_sub(1); cpu.ecx != 0 && !cpu.zf } { cpu.poll(); pc = 0x113f896; continue; }
  pc = 0x113f8aa; continue;
 }
 0x113f896 => {
  { let v: u32 = cpu.adc32(cpu.eax, cpu.r32(0x0u32.wrapping_add(cpu.ecx))); cpu.eax = v; }
  { let a = cpu.ebp; let b = cpu.eax; { let v: u32 = b; cpu.ebp = v; } { let v: u32 = a; cpu.eax = v; } }
  { let v: u8 = cpu.port_in((cpu.edx as u16), 1) as u8; Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.adc32(cpu.eax, cpu.r32(0x0u32.wrapping_add(cpu.ecx))); cpu.eax = v; }
  { cpu.and8((cpu.eax as u8), 0xecu8); }
  { let v: u32 = cpu.adc32(cpu.eax, cpu.r32(0x0u32.wrapping_add(cpu.ecx))); cpu.eax = v; }
  { let v: u32 = 0xcd0113ecu32; cpu.esp = v; }
  { let v: u8 = cpu.port_in((cpu.edx as u16), 1) as u8; Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.adc32(cpu.eax, cpu.r32(0x0u32.wrapping_add(cpu.ecx))); cpu.eax = v; }
  if { cpu.ecx = cpu.ecx.wrapping_sub(1); cpu.ecx != 0 && !cpu.zf } { cpu.poll(); pc = 0x113f896; continue; }
  pc = 0x113f8aa; continue;
 }
 0x113f8aa => {
  { let v: u32 = cpu.adc32(cpu.eax, cpu.r32(0x0u32.wrapping_add(cpu.ecx))); cpu.eax = v; }
  { cpu.port_out((cpu.edx as u16), 4, cpu.eax as u32); }
  { let v: u8 = cpu.port_in((cpu.edx as u16), 1) as u8; Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.adc32(cpu.eax, cpu.r32(0x0u32.wrapping_add(cpu.ecx))); cpu.eax = v; }
  { let v: u32 = cpu.or32(cpu.ebp, cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.adc32(cpu.eax, cpu.r32(0x0u32.wrapping_add(cpu.ecx))); cpu.eax = v; }
  { let v: u32 = cpu.and32(cpu.ebp, cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.adc32(cpu.eax, cpu.r32(0x0u32.wrapping_add(cpu.ecx))); cpu.eax = v; }
  cpu.unimplemented(0x113f8b8, "Das");
  { let v: u32 = cpu.port_in((cpu.edx as u16), 4) as u32; cpu.eax = v; }
  { let v: u32 = cpu.adc32(cpu.eax, cpu.r32(0x0u32.wrapping_add(cpu.ecx))); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.port_in((cpu.edx as u16), 4) as u32; cpu.eax = v; }
  { let v: u32 = cpu.adc32(cpu.eax, cpu.r32(0x0u32.wrapping_add(cpu.ecx))); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esp = v; }
  { let v: u32 = cpu.port_in((cpu.edx as u16), 4) as u32; cpu.eax = v; }
  { let v: u32 = cpu.adc32(cpu.eax, cpu.r32(0x0u32.wrapping_add(cpu.ecx))); cpu.eax = v; }
  if !cpu.of { cpu.poll(); pc = 0x113f8b3; continue; }
  pc = 0x113f8c6; continue;
 }
 0x113f8b3 => {
  { let v: u32 = cpu.add32(cpu.r32(0x0u32.wrapping_add(cpu.ecx)), cpu.esp); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.port_in((cpu.edx as u16), 4) as u32; cpu.eax = v; }
  { let v: u32 = cpu.adc32(cpu.eax, cpu.r32(0x0u32.wrapping_add(cpu.ecx))); cpu.eax = v; }
  cpu.unimplemented(0x113f8b8, "Das");
  { let v: u32 = cpu.port_in((cpu.edx as u16), 4) as u32; cpu.eax = v; }
  { let v: u32 = cpu.adc32(cpu.eax, cpu.r32(0x0u32.wrapping_add(cpu.ecx))); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.port_in((cpu.edx as u16), 4) as u32; cpu.eax = v; }
  { let v: u32 = cpu.adc32(cpu.eax, cpu.r32(0x0u32.wrapping_add(cpu.ecx))); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esp = v; }
  { let v: u32 = cpu.port_in((cpu.edx as u16), 4) as u32; cpu.eax = v; }
  { let v: u32 = cpu.adc32(cpu.eax, cpu.r32(0x0u32.wrapping_add(cpu.ecx))); cpu.eax = v; }
  if !cpu.of { cpu.poll(); pc = 0x113f8b3; continue; }
  pc = 0x113f8c6; continue;
 }
 0x113f8c6 => {
  { let v: u32 = cpu.adc32(cpu.eax, cpu.r32(0x0u32.wrapping_add(cpu.ecx))); cpu.eax = v; }
  { let v: u8 = ((cpu.ecx >> 8) as u8).wrapping_sub(0x13u8); Cpu::set_high8(&mut cpu.ecx, v); }
  { let v: u32 = cpu.add32(cpu.r32(0xa70113edu32.wrapping_add(cpu.edi)), cpu.edx); cpu.w32(0xa70113edu32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.port_in((cpu.edx as u16), 4) as u32; cpu.eax = v; }
  { let v: u32 = cpu.adc32(cpu.eax, cpu.r32(0x0u32.wrapping_add(cpu.ecx))); cpu.eax = v; }
  { let v: u8 = 0xedu8; Cpu::set_high8(&mut cpu.ecx, v); }
  { let v: u32 = cpu.adc32(cpu.eax, cpu.r32(0x0u32.wrapping_add(cpu.ecx))); cpu.eax = v; }
  { cpu.interrupt(0xed); }
  { let v: u32 = cpu.adc32(cpu.eax, cpu.r32(0x0u32.wrapping_add(cpu.ecx))); cpu.eax = v; }
  { cpu.port_out((cpu.edx as u16), 1, (cpu.eax as u8) as u32); }
  { let v: u32 = cpu.port_in((cpu.edx as u16), 4) as u32; cpu.eax = v; }
  { let v: u32 = cpu.adc32(cpu.eax, cpu.r32(0x0u32.wrapping_add(cpu.ecx))); cpu.eax = v; }
  { cpu.df = true; }
  { let v: u32 = cpu.port_in((cpu.edx as u16), 4) as u32; cpu.eax = v; }
  { let v: u32 = cpu.adc32(cpu.eax, cpu.r32(0x0u32.wrapping_add(cpu.ecx))); cpu.eax = v; }
  cpu.unimplemented(0x113f8e4, "Pmaxsw");
  { let v: u32 = cpu.add32(cpu.r32(0x0u32.wrapping_add(cpu.edx)), cpu.ebp); cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { cpu.port_out((cpu.edx as u16), 1, (cpu.eax as u8) as u32); }
  { let v: u32 = cpu.adc32(cpu.eax, cpu.r32(0x0u32.wrapping_add(cpu.ecx))); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x530113eeu32); }
  { cpu.port_out((cpu.edx as u16), 1, (cpu.eax as u8) as u32); }
  { let v: u32 = cpu.adc32(cpu.eax, cpu.r32(0x0u32.wrapping_add(cpu.ecx))); cpu.eax = v; }
  { cpu.port_out((cpu.edx as u16), 1, (cpu.eax as u8) as u32); }
  { let v: u32 = cpu.adc32(cpu.eax, cpu.r32(0x0u32.wrapping_add(cpu.ecx))); cpu.eax = v; }
  if !cpu.cf { cpu.poll(); pc = 0x113f8e8; continue; }
  pc = 0x113f8fa; continue;
 }
 0x113f8e8 => {
  { let v: u8 = cpu.sub8(((cpu.ecx >> 8) as u8), ((cpu.edx >> 8) as u8)); Cpu::set_high8(&mut cpu.ecx, v); }
  { let v: u32 = cpu.adc32(cpu.eax, cpu.r32(0x0u32.wrapping_add(cpu.ecx))); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x530113eeu32); }
  { cpu.port_out((cpu.edx as u16), 1, (cpu.eax as u8) as u32); }
  { let v: u32 = cpu.adc32(cpu.eax, cpu.r32(0x0u32.wrapping_add(cpu.ecx))); cpu.eax = v; }
  { cpu.port_out((cpu.edx as u16), 1, (cpu.eax as u8) as u32); }
  { let v: u32 = cpu.adc32(cpu.eax, cpu.r32(0x0u32.wrapping_add(cpu.ecx))); cpu.eax = v; }
  if !cpu.cf { cpu.poll(); pc = 0x113f8e8; continue; }
  pc = 0x113f8fa; continue;
 }
 0x113f8fa => {
  { let v: u32 = cpu.adc32(cpu.eax, cpu.r32(0x0u32.wrapping_add(cpu.ecx))); cpu.eax = v; }
  { let v: u32 = cpu.sub32(cpu.esi, 0xee9b0113u32); cpu.esi = v; }
  { let v: u32 = cpu.adc32(cpu.eax, cpu.r32(0x0u32.wrapping_add(cpu.ecx))); cpu.eax = v; }
  { cpu.scas(1, 0); }
  { cpu.port_out((cpu.edx as u16), 1, (cpu.eax as u8) as u32); }
  { let v: u32 = cpu.adc32(cpu.eax, cpu.r32(0x0u32.wrapping_add(cpu.ecx))); cpu.eax = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01140000(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x1140000); } r_01140000(cpu, 0x1140000); }
pub fn f_01140002(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x1140002); } r_01140000(cpu, 0x1140002); }
fn r_01140000(cpu: &mut Cpu, start: u32) {
 let mut pc: u32 = start;
 loop { match pc {
 0x1140000 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x1140002; continue;
 }
 0x1140002 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { cpu.and16((cpu.edi as u16), (cpu.edi as u16)); }
  if cpu.zf { pc = 0x1140042; continue; }
  pc = 0x1140009; continue;
 }
 0x1140009 => {
  { let v: u32 = 0x66670007u32; cpu.eax = v; }
  { let v: u32 = 0xffffe000u32.wrapping_add(cpu.esp); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.edx = v; }
  { let v: u16 = cpu.shr16((cpu.ecx as u16), 16u32); Cpu::set_low16(&mut cpu.ecx, v); }
  { cpu.interrupt(0x31); }
  if cpu.cf { pc = 0x1140042; continue; }
  pc = 0x114001f; continue;
 }
 0x114001f => {
  {  }
  { let v = cpu.ebx; cpu.set_segment(2, v as u16); }
  { let v: u32 = 0x8dfb2000u32; cpu.esp = v; }
  { cpu.push(cpu.segments[0] as u32); }
  { let v: u8 = (cpu.eax as u8) ^ cpu.r8(0x0u32.wrapping_add(cpu.eax)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.and32(cpu.eax, 0x500e0fffu32); cpu.eax = v; }
  { let v = (cpu.edi as u16); cpu.esp = cpu.esp.wrapping_sub(2); cpu.w16(cpu.esp, v); }
  cpu.returned_to = cpu.pop(); cpu.pop(); cpu.esp = cpu.esp.wrapping_add(0); return;
 }
 0x1140036 => {
  {  }
  { let v = cpu.r16(0x0u32.wrapping_add(cpu.esi)); cpu.set_segment(2, v as u16); }
  { let v: u8 = cpu.add8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), (cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u16 = (cpu.ebp as u16); Cpu::set_low16(&mut cpu.esp, v); }
  {  }
  cpu.returned_to = cpu.pop(); cpu.pop(); cpu.esp = cpu.esp.wrapping_add(0); return;
 }
 0x1140042 => {
  cpu.unimplemented(0x1140042, "Int3");
  { let v: u16 = (cpu.esi as u16); Cpu::set_low16(&mut cpu.eax, v); }
  cpu.poll(); pc = 0x1140036; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01000000(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x1000000); } r_01000000(cpu, 0x1000000); }
pub fn f_01000001(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x1000001); } r_01000000(cpu, 0x1000001); }
fn r_01000000(cpu: &mut Cpu, start: u32) {
 let mut pc: u32 = start;
 loop { match pc {
 0x1000000 => {
  cpu.unimplemented(0x1000000, "Int3");
  pc = 0x1000001; continue;
 }
 0x1000001 => {
  cpu.poll(); pc = 0x1000000; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_010973ca(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x10973ca); }
 let mut pc: u32 = 0x10973ca;
 loop { match pc {
 0x10973ca => {
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  cpu.push(0x10973d3); f_010e9b5c(cpu); if cpu.returned_to != 0x10973d3 { return; }
  { let v: u32 = cpu.r32(0x117e890u32); cpu.edx = v; }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0x92u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.ebx.wrapping_add(0x3du32); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x18u32); cpu.esp = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x10973f4; continue; }
  pc = 0x10973ed; continue;
 }
 0x10973ed => {
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.r32(0x8u32.wrapping_add(cpu.edx)); cpu.push(0x10973f1); cpu.call(t); if cpu.returned_to != 0x10973f1 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x10973f4; continue;
 }
 0x10973f4 => {
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0109f628(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x109f628); }
 let mut pc: u32 = 0x109f628;
 loop { match pc {
 0x109f620 => {
  { let at = 0xc35b5e5fu32.wrapping_add(cpu.ebx.wrapping_mul(2)); let selector = cpu.r16(at.wrapping_add(4)); let v: u32 = cpu.r32(at); cpu.edx = v; cpu.set_segment(0, selector); }
  {  }
  pc = 0x109f628; continue;
 }
 0x109f628 => {
  if (!cpu.zf && cpu.sf == cpu.of) { cpu.poll(); pc = 0x109f620; continue; }
  pc = 0x109f62a; continue;
 }
 0x109f62a => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)) | cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { cpu.and8(cpu.r8(0x0u32.wrapping_add(cpu.ecx)), 0x1u8); }
  { let v: u32 = 0xdc0109f6u32; cpu.eax = v; }
  { cpu.and8(cpu.r8(0x0u32.wrapping_add(cpu.ecx)), 0x1u8); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.or32(cpu.r32(0x0u32.wrapping_add(cpu.ecx)), cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.sbb32(cpu.edi, cpu.esi); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)) | cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.dec32(cpu.ebx); cpu.ebx = v; }
  { cpu.and32(cpu.r32(0x0u32.wrapping_add(cpu.ecx)), 0x9f76901u32); }
  { let v: u32 = cpu.r32(0x9f0109f7u32.wrapping_add(cpu.ebp)).wrapping_add(cpu.eax); cpu.w32(0x9f0109f7u32.wrapping_add(cpu.ebp), v); }
  { cpu.and32(cpu.r32(0x0u32.wrapping_add(cpu.ecx)), 0x9f7be01u32); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)).wrapping_add(cpu.esp); cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  { cpu.and8(cpu.r8(0x0u32.wrapping_add(cpu.ecx)), 0x1u8); }
  f_0109f658(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_010a2474(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x10a2474); }
 let mut pc: u32 = 0x10a2474;
 loop { match pc {
 0x10a2460 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { cpu.sub8((cpu.eax as u8), 0x0u8); }
  if cpu.zf { pc = 0x10a2478; continue; }
  pc = 0x10a2468; continue;
 }
 0x10a2468 => {
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.esi)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.esi.wrapping_add(0x2u32); cpu.esi = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x1u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x2u32); cpu.edi = v; }
  pc = 0x10a2474; continue;
 }
 0x10a2474 => {
  { cpu.sub8((cpu.eax as u8), 0x0u8); }
  if !cpu.zf { cpu.poll(); pc = 0x10a2460; continue; }
  pc = 0x10a2478; continue;
 }
 0x10a2478 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v = 0x2u32; cpu.push(v); }
  { let v: u32 = 0x4u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x10a2485); f_010cf70c(cpu); if cpu.returned_to != 0x10a2485 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x10a24cd; continue; }
  pc = 0x10a248e; continue;
 }
 0x10a248e => {
  { let v: u32 = cpu.ebx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.ebx, 0x2000u32); }
  if (cpu.cf || cpu.zf) { pc = 0x10a24a1; continue; }
  pc = 0x10a249a; continue;
 }
 0x10a249a => {
  { let v: u32 = 0x2000u32; cpu.esi = v; }
  pc = 0x10a24a3; continue;
 }
 0x10a24a1 => {
  { let v: u32 = cpu.ebx; cpu.esi = v; }
  pc = 0x10a24a3; continue;
 }
 0x10a24a3 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x12493ecu32; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  cpu.push(0x10a24af); f_010cf7fc(cpu); if cpu.returned_to != 0x10a24af { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if !cpu.zf { pc = 0x10a24e3; continue; }
  pc = 0x10a24b6; continue;
 }
 0x10a24b6 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x12493ecu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x10a24c2); f_010cf840(cpu); if cpu.returned_to != 0x10a24c2 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if !cpu.zf { pc = 0x10a24e3; continue; }
  pc = 0x10a24c9; continue;
 }
 0x10a24c9 => {
  { let v: u32 = cpu.sub32(cpu.ebx, cpu.eax); cpu.ebx = v; }
  if !cpu.zf { cpu.poll(); pc = 0x10a248e; continue; }
  pc = 0x10a24cd; continue;
 }
 0x10a24cd => {
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x10a24d3); f_010cf7b0(cpu); if cpu.returned_to != 0x10a24d3 { return; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x14u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x10a24e3 => {
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x10a24e9); f_010cf7b0(cpu); if cpu.returned_to != 0x10a24e9 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x14u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_011224bc(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11224bc); }
 let mut pc: u32 = 0x11224bc;
 loop { match pc {
 0x1122491 => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r16(0xe4u32.wrapping_add(cpu.eax)) as i16 as i32 as u32; cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp))); }
  if (cpu.cf || cpu.zf) { pc = 0x11224c8; continue; }
  pc = 0x11224a6; continue;
 }
 0x11224a6 => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.edx, 2u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xe8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x11224bc; continue;
 }
 0x11224bc => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r16(0x49u32.wrapping_add(cpu.eax)) as i16 as i32 as u32; cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0x18u32.wrapping_add(cpu.ebp))); }
  if !cpu.zf { cpu.poll(); pc = 0x1122491; continue; }
  pc = 0x11224c8; continue;
 }
 0x11224c8 => {
  { let v: u32 = cpu.r8(0x1cu32.wrapping_add(cpu.ebp)) as u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11224d6); f_011222ad(cpu); if cpu.returned_to != 0x11224d6 { return; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01136f83(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1136f83); }
 let mut pc: u32 = 0x1136f83;
 loop { match pc {
 0x1136f83 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x118cc24u32)); }
  if !cpu.cf { pc = 0x1136fa5; continue; }
  pc = 0x1136f8b; continue;
 }
 0x1136f8b => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); Cpu::set_high8(&mut cpu.eax, v); }
  { let v: u32 = cpu.eax ^ 0x8000u32; cpu.eax = v; }
  { let v: u32 = (cpu.eax as u16) as i16 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x4u32); cpu.edi = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x1u32); cpu.esi = v; }
  { cpu.sub32(cpu.edi, cpu.r32(0x118cc14u32)); }
  if (cpu.cf || cpu.zf) { cpu.poll(); pc = 0x1136f83; continue; }
  pc = 0x1136fa5; continue;
 }
 0x1136fa5 => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01136fa6(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1136fa6); }
 let mut pc: u32 = 0x1136fa6;
 loop { match pc {
 0x1136fa6 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x118cc24u32)); }
  if !cpu.cf { pc = 0x1136fc4; continue; }
  pc = 0x1136fae; continue;
 }
 0x1136fae => {
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.esi)); Cpu::set_low16(&mut cpu.eax, v); }
  { let v: u32 = (cpu.eax as u16) as i16 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x4u32); cpu.edi = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x2u32); cpu.esi = v; }
  { cpu.sub32(cpu.edi, cpu.r32(0x118cc14u32)); }
  if (cpu.cf || cpu.zf) { cpu.poll(); pc = 0x1136fa6; continue; }
  pc = 0x1136fc4; continue;
 }
 0x1136fc4 => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01136fc5(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1136fc5); }
 let mut pc: u32 = 0x1136fc5;
 loop { match pc {
 0x1136fc5 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x118cc24u32)); }
  if !cpu.cf { pc = 0x1136fe8; continue; }
  pc = 0x1136fcd; continue;
 }
 0x1136fcd => {
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.esi)); Cpu::set_low16(&mut cpu.eax, v); }
  { let v: u32 = cpu.eax ^ 0x8000u32; cpu.eax = v; }
  { let v: u32 = (cpu.eax as u16) as i16 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x4u32); cpu.edi = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x2u32); cpu.esi = v; }
  { cpu.sub32(cpu.edi, cpu.r32(0x118cc14u32)); }
  if (cpu.cf || cpu.zf) { cpu.poll(); pc = 0x1136fc5; continue; }
  pc = 0x1136fe8; continue;
 }
 0x1136fe8 => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01136fe9(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1136fe9); }
 let mut pc: u32 = 0x1136fe9;
 loop { match pc {
 0x1136fe9 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x118cc24u32)); }
  if !cpu.cf { pc = 0x1137009; continue; }
  pc = 0x1136ff1; continue;
 }
 0x1136ff1 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); Cpu::set_high8(&mut cpu.eax, v); }
  { let v: u32 = (cpu.eax as u16) as i16 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)).wrapping_add(cpu.eax); cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x8u32); cpu.edi = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x1u32); cpu.esi = v; }
  { cpu.sub32(cpu.edi, cpu.r32(0x118cc14u32)); }
  if (cpu.cf || cpu.zf) { cpu.poll(); pc = 0x1136fe9; continue; }
  pc = 0x1137009; continue;
 }
 0x1137009 => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0113700a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x113700a); }
 let mut pc: u32 = 0x113700a;
 loop { match pc {
 0x113700a => {
  { cpu.sub32(cpu.esi, cpu.r32(0x118cc24u32)); }
  if !cpu.cf { pc = 0x113702f; continue; }
  pc = 0x1137012; continue;
 }
 0x1137012 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); Cpu::set_high8(&mut cpu.eax, v); }
  { let v: u32 = cpu.eax ^ 0x8000u32; cpu.eax = v; }
  { let v: u32 = (cpu.eax as u16) as i16 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)).wrapping_add(cpu.eax); cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x8u32); cpu.edi = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x1u32); cpu.esi = v; }
  { cpu.sub32(cpu.edi, cpu.r32(0x118cc14u32)); }
  if (cpu.cf || cpu.zf) { cpu.poll(); pc = 0x113700a; continue; }
  pc = 0x113702f; continue;
 }
 0x113702f => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01137030(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1137030); }
 let mut pc: u32 = 0x1137030;
 loop { match pc {
 0x1137030 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x118cc24u32)); }
  if !cpu.cf { pc = 0x1137051; continue; }
  pc = 0x1137038; continue;
 }
 0x1137038 => {
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.esi)); Cpu::set_low16(&mut cpu.eax, v); }
  { let v: u32 = (cpu.eax as u16) as i16 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)).wrapping_add(cpu.eax); cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x8u32); cpu.edi = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x2u32); cpu.esi = v; }
  { cpu.sub32(cpu.edi, cpu.r32(0x118cc14u32)); }
  if (cpu.cf || cpu.zf) { cpu.poll(); pc = 0x1137030; continue; }
  pc = 0x1137051; continue;
 }
 0x1137051 => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01137052(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1137052); }
 let mut pc: u32 = 0x1137052;
 loop { match pc {
 0x1137052 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x118cc24u32)); }
  if !cpu.cf { pc = 0x1137078; continue; }
  pc = 0x113705a; continue;
 }
 0x113705a => {
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.esi)); Cpu::set_low16(&mut cpu.eax, v); }
  { let v: u32 = cpu.eax ^ 0x8000u32; cpu.eax = v; }
  { let v: u32 = (cpu.eax as u16) as i16 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)).wrapping_add(cpu.eax); cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x8u32); cpu.edi = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x2u32); cpu.esi = v; }
  { cpu.sub32(cpu.edi, cpu.r32(0x118cc14u32)); }
  if (cpu.cf || cpu.zf) { cpu.poll(); pc = 0x1137052; continue; }
  pc = 0x1137078; continue;
 }
 0x1137078 => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01137079(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1137079); }
 let mut pc: u32 = 0x1137079;
 loop { match pc {
 0x1137079 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x118cc24u32)); }
  if !cpu.cf { pc = 0x1137099; continue; }
  pc = 0x1137081; continue;
 }
 0x1137081 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); Cpu::set_high8(&mut cpu.eax, v); }
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.esi)); Cpu::set_high8(&mut cpu.ebx, v); }
  { let v: u32 = (cpu.eax as u16) as i16 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x4u32); cpu.edi = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x2u32); cpu.esi = v; }
  { cpu.sub32(cpu.edi, cpu.r32(0x118cc14u32)); }
  if (cpu.cf || cpu.zf) { cpu.poll(); pc = 0x1137079; continue; }
  pc = 0x1137099; continue;
 }
 0x1137099 => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0113709a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x113709a); }
 let mut pc: u32 = 0x113709a;
 loop { match pc {
 0x113709a => {
  { cpu.sub32(cpu.esi, cpu.r32(0x118cc24u32)); }
  if !cpu.cf { pc = 0x11370c5; continue; }
  pc = 0x11370a2; continue;
 }
 0x11370a2 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); Cpu::set_high8(&mut cpu.eax, v); }
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.esi)); Cpu::set_high8(&mut cpu.ebx, v); }
  { let v: u32 = cpu.eax ^ 0x8000u32; cpu.eax = v; }
  { let v: u32 = cpu.ebx ^ 0x8000u32; cpu.ebx = v; }
  { let v: u32 = (cpu.eax as u16) as i16 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x4u32); cpu.edi = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x2u32); cpu.esi = v; }
  { cpu.sub32(cpu.edi, cpu.r32(0x118cc14u32)); }
  if (cpu.cf || cpu.zf) { cpu.poll(); pc = 0x113709a; continue; }
  pc = 0x11370c5; continue;
 }
 0x11370c5 => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_011370c6(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11370c6); }
 let mut pc: u32 = 0x11370c6;
 loop { match pc {
 0x11370c6 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x118cc24u32)); }
  if !cpu.cf { pc = 0x11370e8; continue; }
  pc = 0x11370ce; continue;
 }
 0x11370ce => {
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.esi)); Cpu::set_low16(&mut cpu.eax, v); }
  { let v: u16 = cpu.r16(0x2u32.wrapping_add(cpu.esi)); Cpu::set_low16(&mut cpu.ebx, v); }
  { let v: u32 = (cpu.eax as u16) as i16 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x4u32); cpu.edi = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x4u32); cpu.esi = v; }
  { cpu.sub32(cpu.edi, cpu.r32(0x118cc14u32)); }
  if (cpu.cf || cpu.zf) { cpu.poll(); pc = 0x11370c6; continue; }
  pc = 0x11370e8; continue;
 }
 0x11370e8 => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_011370e9(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11370e9); }
 let mut pc: u32 = 0x11370e9;
 loop { match pc {
 0x11370e9 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x118cc24u32)); }
  if !cpu.cf { pc = 0x1137116; continue; }
  pc = 0x11370f1; continue;
 }
 0x11370f1 => {
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.esi)); Cpu::set_low16(&mut cpu.eax, v); }
  { let v: u16 = cpu.r16(0x2u32.wrapping_add(cpu.esi)); Cpu::set_low16(&mut cpu.ebx, v); }
  { let v: u32 = cpu.eax ^ 0x8000u32; cpu.eax = v; }
  { let v: u32 = cpu.ebx ^ 0x8000u32; cpu.ebx = v; }
  { let v: u32 = (cpu.eax as u16) as i16 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x4u32); cpu.edi = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x4u32); cpu.esi = v; }
  { cpu.sub32(cpu.edi, cpu.r32(0x118cc14u32)); }
  if (cpu.cf || cpu.zf) { cpu.poll(); pc = 0x11370e9; continue; }
  pc = 0x1137116; continue;
 }
 0x1137116 => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01137117(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1137117); }
 let mut pc: u32 = 0x1137117;
 loop { match pc {
 0x1137117 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x118cc24u32)); }
  if !cpu.cf { pc = 0x113713d; continue; }
  pc = 0x113711f; continue;
 }
 0x113711f => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); Cpu::set_high8(&mut cpu.eax, v); }
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.esi)); Cpu::set_high8(&mut cpu.ebx, v); }
  { let v: u32 = (cpu.eax as u16) as i16 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = (cpu.ebx as u16) as i16 as i32 as u32; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)).wrapping_add(cpu.ebx); cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x8u32); cpu.edi = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x2u32); cpu.esi = v; }
  { cpu.sub32(cpu.edi, cpu.r32(0x118cc14u32)); }
  if (cpu.cf || cpu.zf) { cpu.poll(); pc = 0x1137117; continue; }
  pc = 0x113713d; continue;
 }
 0x113713d => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0113713e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x113713e); }
 let mut pc: u32 = 0x113713e;
 loop { match pc {
 0x113713e => {
  { cpu.sub32(cpu.esi, cpu.r32(0x118cc24u32)); }
  if !cpu.cf { pc = 0x113716f; continue; }
  pc = 0x1137146; continue;
 }
 0x1137146 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); Cpu::set_high8(&mut cpu.eax, v); }
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.esi)); Cpu::set_high8(&mut cpu.ebx, v); }
  { let v: u32 = cpu.eax ^ 0x8000u32; cpu.eax = v; }
  { let v: u32 = cpu.ebx ^ 0x8000u32; cpu.ebx = v; }
  { let v: u32 = (cpu.eax as u16) as i16 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = (cpu.ebx as u16) as i16 as i32 as u32; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)).wrapping_add(cpu.ebx); cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x8u32); cpu.edi = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x2u32); cpu.esi = v; }
  { cpu.sub32(cpu.edi, cpu.r32(0x118cc14u32)); }
  if (cpu.cf || cpu.zf) { cpu.poll(); pc = 0x113713e; continue; }
  pc = 0x113716f; continue;
 }
 0x113716f => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01137170(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1137170); }
 let mut pc: u32 = 0x1137170;
 loop { match pc {
 0x1137170 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x118cc24u32)); }
  if !cpu.cf { pc = 0x1137198; continue; }
  pc = 0x1137178; continue;
 }
 0x1137178 => {
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.esi)); Cpu::set_low16(&mut cpu.eax, v); }
  { let v: u16 = cpu.r16(0x2u32.wrapping_add(cpu.esi)); Cpu::set_low16(&mut cpu.ebx, v); }
  { let v: u32 = (cpu.eax as u16) as i16 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = (cpu.ebx as u16) as i16 as i32 as u32; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)).wrapping_add(cpu.ebx); cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x8u32); cpu.edi = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x4u32); cpu.esi = v; }
  { cpu.sub32(cpu.edi, cpu.r32(0x118cc14u32)); }
  if (cpu.cf || cpu.zf) { cpu.poll(); pc = 0x1137170; continue; }
  pc = 0x1137198; continue;
 }
 0x1137198 => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01137199(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1137199); }
 let mut pc: u32 = 0x1137199;
 loop { match pc {
 0x1137199 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x118cc24u32)); }
  if !cpu.cf { pc = 0x11371cc; continue; }
  pc = 0x11371a1; continue;
 }
 0x11371a1 => {
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.esi)); Cpu::set_low16(&mut cpu.eax, v); }
  { let v: u16 = cpu.r16(0x2u32.wrapping_add(cpu.esi)); Cpu::set_low16(&mut cpu.ebx, v); }
  { let v: u32 = cpu.eax ^ 0x8000u32; cpu.eax = v; }
  { let v: u32 = cpu.ebx ^ 0x8000u32; cpu.ebx = v; }
  { let v: u32 = (cpu.eax as u16) as i16 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = (cpu.ebx as u16) as i16 as i32 as u32; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)).wrapping_add(cpu.ebx); cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x8u32); cpu.edi = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x4u32); cpu.esi = v; }
  { cpu.sub32(cpu.edi, cpu.r32(0x118cc14u32)); }
  if (cpu.cf || cpu.zf) { cpu.poll(); pc = 0x1137199; continue; }
  pc = 0x11371cc; continue;
 }
 0x11371cc => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_011371cd(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11371cd); }
 let mut pc: u32 = 0x11371cd;
 loop { match pc {
 0x11371cd => {
  { cpu.sub32(cpu.esi, cpu.r32(0x118cc24u32)); }
  if !cpu.cf { pc = 0x11371f3; continue; }
  pc = 0x11371d5; continue;
 }
 0x11371d5 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); Cpu::set_high8(&mut cpu.eax, v); }
  { let v: u32 = (cpu.eax as u16) as i16 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x4u32); cpu.edi = v; }
  { let v: u32 = cpu.add32(cpu.ecx, cpu.r32(0x118cc28u32)); cpu.ecx = v; }
  { let v: u32 = cpu.adc32(cpu.esi, cpu.r32(0x118cc2cu32)); cpu.esi = v; }
  { cpu.sub32(cpu.edi, cpu.r32(0x118cc14u32)); }
  if (cpu.cf || cpu.zf) { cpu.poll(); pc = 0x11371cd; continue; }
  pc = 0x11371f3; continue;
 }
 0x11371f3 => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_011371f4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11371f4); }
 let mut pc: u32 = 0x11371f4;
 loop { match pc {
 0x11371f4 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x118cc24u32)); }
  if !cpu.cf { pc = 0x113721f; continue; }
  pc = 0x11371fc; continue;
 }
 0x11371fc => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); Cpu::set_high8(&mut cpu.eax, v); }
  { let v: u32 = cpu.eax ^ 0x8000u32; cpu.eax = v; }
  { let v: u32 = (cpu.eax as u16) as i16 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x4u32); cpu.edi = v; }
  { let v: u32 = cpu.add32(cpu.ecx, cpu.r32(0x118cc28u32)); cpu.ecx = v; }
  { let v: u32 = cpu.adc32(cpu.esi, cpu.r32(0x118cc2cu32)); cpu.esi = v; }
  { cpu.sub32(cpu.edi, cpu.r32(0x118cc14u32)); }
  if (cpu.cf || cpu.zf) { cpu.poll(); pc = 0x11371f4; continue; }
  pc = 0x113721f; continue;
 }
 0x113721f => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01137220(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1137220); }
 let mut pc: u32 = 0x1137220;
 loop { match pc {
 0x1137220 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x118cc24u32)); }
  if !cpu.cf { pc = 0x113724c; continue; }
  pc = 0x1137228; continue;
 }
 0x1137228 => {
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.esi)); Cpu::set_low16(&mut cpu.eax, v); }
  { let v: u32 = (cpu.eax as u16) as i16 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x4u32); cpu.edi = v; }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  { let v: u32 = cpu.add32(cpu.ecx, cpu.r32(0x118cc28u32)); cpu.ecx = v; }
  { let v: u32 = cpu.adc32(cpu.ebp, cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.r32(0x118cc2cu32.wrapping_add(cpu.ebp.wrapping_mul(4)))); cpu.esi = v; }
  { cpu.sub32(cpu.edi, cpu.r32(0x118cc14u32)); }
  if (cpu.cf || cpu.zf) { cpu.poll(); pc = 0x1137220; continue; }
  pc = 0x113724c; continue;
 }
 0x113724c => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0113724d(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x113724d); }
 let mut pc: u32 = 0x113724d;
 loop { match pc {
 0x113724d => {
  { cpu.sub32(cpu.esi, cpu.r32(0x118cc24u32)); }
  if !cpu.cf { pc = 0x113727e; continue; }
  pc = 0x1137255; continue;
 }
 0x1137255 => {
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
  if (cpu.cf || cpu.zf) { cpu.poll(); pc = 0x113724d; continue; }
  pc = 0x113727e; continue;
 }
 0x113727e => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0113727f(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x113727f); }
 let mut pc: u32 = 0x113727f;
 loop { match pc {
 0x113727f => {
  { cpu.sub32(cpu.esi, cpu.r32(0x118cc24u32)); }
  if !cpu.cf { pc = 0x11372a8; continue; }
  pc = 0x1137287; continue;
 }
 0x1137287 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); Cpu::set_high8(&mut cpu.eax, v); }
  { let v: u32 = (cpu.eax as u16) as i16 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)).wrapping_add(cpu.eax); cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x8u32); cpu.edi = v; }
  { let v: u32 = cpu.add32(cpu.ecx, cpu.r32(0x118cc28u32)); cpu.ecx = v; }
  { let v: u32 = cpu.adc32(cpu.esi, cpu.r32(0x118cc2cu32)); cpu.esi = v; }
  { cpu.sub32(cpu.edi, cpu.r32(0x118cc14u32)); }
  if (cpu.cf || cpu.zf) { cpu.poll(); pc = 0x113727f; continue; }
  pc = 0x11372a8; continue;
 }
 0x11372a8 => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_011372a9(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11372a9); }
 let mut pc: u32 = 0x11372a9;
 loop { match pc {
 0x11372a9 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x118cc24u32)); }
  if !cpu.cf { pc = 0x11372d7; continue; }
  pc = 0x11372b1; continue;
 }
 0x11372b1 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); Cpu::set_high8(&mut cpu.eax, v); }
  { let v: u32 = cpu.eax ^ 0x8000u32; cpu.eax = v; }
  { let v: u32 = (cpu.eax as u16) as i16 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)).wrapping_add(cpu.eax); cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x8u32); cpu.edi = v; }
  { let v: u32 = cpu.add32(cpu.ecx, cpu.r32(0x118cc28u32)); cpu.ecx = v; }
  { let v: u32 = cpu.adc32(cpu.esi, cpu.r32(0x118cc2cu32)); cpu.esi = v; }
  { cpu.sub32(cpu.edi, cpu.r32(0x118cc14u32)); }
  if (cpu.cf || cpu.zf) { cpu.poll(); pc = 0x11372a9; continue; }
  pc = 0x11372d7; continue;
 }
 0x11372d7 => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_011372d8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11372d8); }
 let mut pc: u32 = 0x11372d8;
 loop { match pc {
 0x11372d8 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x118cc24u32)); }
  if !cpu.cf { pc = 0x1137307; continue; }
  pc = 0x11372e0; continue;
 }
 0x11372e0 => {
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
  if (cpu.cf || cpu.zf) { cpu.poll(); pc = 0x11372d8; continue; }
  pc = 0x1137307; continue;
 }
 0x1137307 => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01137308(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1137308); }
 let mut pc: u32 = 0x1137308;
 loop { match pc {
 0x1137308 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x118cc24u32)); }
  if !cpu.cf { pc = 0x113733c; continue; }
  pc = 0x1137310; continue;
 }
 0x1137310 => {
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
  if (cpu.cf || cpu.zf) { cpu.poll(); pc = 0x1137308; continue; }
  pc = 0x113733c; continue;
 }
 0x113733c => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0113733d(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x113733d); }
 let mut pc: u32 = 0x113733d;
 loop { match pc {
 0x113733d => {
  { cpu.sub32(cpu.esi, cpu.r32(0x118cc24u32)); }
  if !cpu.cf { pc = 0x113736b; continue; }
  pc = 0x1137345; continue;
 }
 0x1137345 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); Cpu::set_high8(&mut cpu.eax, v); }
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.esi)); Cpu::set_high8(&mut cpu.ebx, v); }
  { let v: u32 = (cpu.eax as u16) as i16 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x4u32); cpu.edi = v; }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  { let v: u32 = cpu.add32(cpu.ecx, cpu.r32(0x118cc28u32)); cpu.ecx = v; }
  { let v: u32 = cpu.adc32(cpu.ebp, cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.r32(0x118cc2cu32.wrapping_add(cpu.ebp.wrapping_mul(4)))); cpu.esi = v; }
  { cpu.sub32(cpu.edi, cpu.r32(0x118cc14u32)); }
  if (cpu.cf || cpu.zf) { cpu.poll(); pc = 0x113733d; continue; }
  pc = 0x113736b; continue;
 }
 0x113736b => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0113736c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x113736c); }
 let mut pc: u32 = 0x113736c;
 loop { match pc {
 0x113736c => {
  { cpu.sub32(cpu.esi, cpu.r32(0x118cc24u32)); }
  if !cpu.cf { pc = 0x11373a5; continue; }
  pc = 0x1137374; continue;
 }
 0x1137374 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); Cpu::set_high8(&mut cpu.eax, v); }
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.esi)); Cpu::set_high8(&mut cpu.ebx, v); }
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
  if (cpu.cf || cpu.zf) { cpu.poll(); pc = 0x113736c; continue; }
  pc = 0x11373a5; continue;
 }
 0x11373a5 => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_011373a6(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11373a6); }
 let mut pc: u32 = 0x11373a6;
 loop { match pc {
 0x11373a6 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x118cc24u32)); }
  if !cpu.cf { pc = 0x11373d6; continue; }
  pc = 0x11373ae; continue;
 }
 0x11373ae => {
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.esi)); Cpu::set_low16(&mut cpu.eax, v); }
  { let v: u16 = cpu.r16(0x2u32.wrapping_add(cpu.esi)); Cpu::set_low16(&mut cpu.ebx, v); }
  { let v: u32 = (cpu.eax as u16) as i16 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x4u32); cpu.edi = v; }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  { let v: u32 = cpu.add32(cpu.ecx, cpu.r32(0x118cc28u32)); cpu.ecx = v; }
  { let v: u32 = cpu.adc32(cpu.ebp, cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.r32(0x118cc2cu32.wrapping_add(cpu.ebp.wrapping_mul(4)))); cpu.esi = v; }
  { cpu.sub32(cpu.edi, cpu.r32(0x118cc14u32)); }
  if (cpu.cf || cpu.zf) { cpu.poll(); pc = 0x11373a6; continue; }
  pc = 0x11373d6; continue;
 }
 0x11373d6 => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_011373d7(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11373d7); }
 let mut pc: u32 = 0x11373d7;
 loop { match pc {
 0x11373d7 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x118cc24u32)); }
  if !cpu.cf { pc = 0x1137412; continue; }
  pc = 0x11373df; continue;
 }
 0x11373df => {
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.esi)); Cpu::set_low16(&mut cpu.eax, v); }
  { let v: u16 = cpu.r16(0x2u32.wrapping_add(cpu.esi)); Cpu::set_low16(&mut cpu.ebx, v); }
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
  if (cpu.cf || cpu.zf) { cpu.poll(); pc = 0x11373d7; continue; }
  pc = 0x1137412; continue;
 }
 0x1137412 => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01137413(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1137413); }
 let mut pc: u32 = 0x1137413;
 loop { match pc {
 0x1137413 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x118cc24u32)); }
  if !cpu.cf { pc = 0x1137447; continue; }
  pc = 0x113741b; continue;
 }
 0x113741b => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); Cpu::set_high8(&mut cpu.eax, v); }
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.esi)); Cpu::set_high8(&mut cpu.ebx, v); }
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
  if (cpu.cf || cpu.zf) { cpu.poll(); pc = 0x1137413; continue; }
  pc = 0x1137447; continue;
 }
 0x1137447 => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01137448(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1137448); }
 let mut pc: u32 = 0x1137448;
 loop { match pc {
 0x1137448 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x118cc24u32)); }
  if !cpu.cf { pc = 0x1137487; continue; }
  pc = 0x1137450; continue;
 }
 0x1137450 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); Cpu::set_high8(&mut cpu.eax, v); }
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.esi)); Cpu::set_high8(&mut cpu.ebx, v); }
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
  if (cpu.cf || cpu.zf) { cpu.poll(); pc = 0x1137448; continue; }
  pc = 0x1137487; continue;
 }
 0x1137487 => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01137488(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1137488); }
 let mut pc: u32 = 0x1137488;
 loop { match pc {
 0x1137488 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x118cc24u32)); }
  if !cpu.cf { pc = 0x11374be; continue; }
  pc = 0x1137490; continue;
 }
 0x1137490 => {
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.esi)); Cpu::set_low16(&mut cpu.eax, v); }
  { let v: u16 = cpu.r16(0x2u32.wrapping_add(cpu.esi)); Cpu::set_low16(&mut cpu.ebx, v); }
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
  if (cpu.cf || cpu.zf) { cpu.poll(); pc = 0x1137488; continue; }
  pc = 0x11374be; continue;
 }
 0x11374be => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_011374bf(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11374bf); }
 let mut pc: u32 = 0x11374bf;
 loop { match pc {
 0x11374bf => {
  { cpu.sub32(cpu.esi, cpu.r32(0x118cc24u32)); }
  if !cpu.cf { pc = 0x1137500; continue; }
  pc = 0x11374c7; continue;
 }
 0x11374c7 => {
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.esi)); Cpu::set_low16(&mut cpu.eax, v); }
  { let v: u16 = cpu.r16(0x2u32.wrapping_add(cpu.esi)); Cpu::set_low16(&mut cpu.ebx, v); }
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
  if (cpu.cf || cpu.zf) { cpu.poll(); pc = 0x11374bf; continue; }
  pc = 0x1137500; continue;
 }
 0x1137500 => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01137501(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1137501); }
 let mut pc: u32 = 0x1137501;
 loop { match pc {
 0x1137501 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x118cc24u32)); }
  if !cpu.cf { pc = 0x113752a; continue; }
  pc = 0x1137509; continue;
 }
 0x1137509 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); Cpu::set_high8(&mut cpu.eax, v); }
  { let v: u32 = (cpu.eax as u16) as u32; cpu.eax = v; }
  { let v = cpu.r16(0x118cc40u32); cpu.imul16(v); }
  { let v: u32 = cpu.edx.wrapping_add(cpu.edx); cpu.edx = v; }
  { let v: u32 = (cpu.edx as u16) as i16 as i32 as u32; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)).wrapping_add(cpu.edx); cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x4u32); cpu.edi = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x1u32); cpu.esi = v; }
  { cpu.sub32(cpu.edi, cpu.r32(0x118cc14u32)); }
  if (cpu.cf || cpu.zf) { cpu.poll(); pc = 0x1137501; continue; }
  pc = 0x113752a; continue;
 }
 0x113752a => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0113752b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x113752b); }
 let mut pc: u32 = 0x113752b;
 loop { match pc {
 0x113752b => {
  { cpu.sub32(cpu.esi, cpu.r32(0x118cc24u32)); }
  if !cpu.cf { pc = 0x1137559; continue; }
  pc = 0x1137533; continue;
 }
 0x1137533 => {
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
  if (cpu.cf || cpu.zf) { cpu.poll(); pc = 0x113752b; continue; }
  pc = 0x1137559; continue;
 }
 0x1137559 => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0113755a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x113755a); }
 let mut pc: u32 = 0x113755a;
 loop { match pc {
 0x113755a => {
  { cpu.sub32(cpu.esi, cpu.r32(0x118cc24u32)); }
  if !cpu.cf { pc = 0x1137584; continue; }
  pc = 0x1137562; continue;
 }
 0x1137562 => {
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.esi)); Cpu::set_low16(&mut cpu.eax, v); }
  { let v: u32 = (cpu.eax as u16) as u32; cpu.eax = v; }
  { let v = cpu.r16(0x118cc40u32); cpu.imul16(v); }
  { let v: u32 = cpu.edx.wrapping_add(cpu.edx); cpu.edx = v; }
  { let v: u32 = (cpu.edx as u16) as i16 as i32 as u32; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)).wrapping_add(cpu.edx); cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x4u32); cpu.edi = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x2u32); cpu.esi = v; }
  { cpu.sub32(cpu.edi, cpu.r32(0x118cc14u32)); }
  if (cpu.cf || cpu.zf) { cpu.poll(); pc = 0x113755a; continue; }
  pc = 0x1137584; continue;
 }
 0x1137584 => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01137585(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1137585); }
 let mut pc: u32 = 0x1137585;
 loop { match pc {
 0x1137585 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x118cc24u32)); }
  if !cpu.cf { pc = 0x11375b4; continue; }
  pc = 0x113758d; continue;
 }
 0x113758d => {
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
  if (cpu.cf || cpu.zf) { cpu.poll(); pc = 0x1137585; continue; }
  pc = 0x11375b4; continue;
 }
 0x11375b4 => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_011375b5(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11375b5); }
 let mut pc: u32 = 0x11375b5;
 loop { match pc {
 0x11375b5 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x118cc24u32)); }
  if !cpu.cf { pc = 0x11375f2; continue; }
  pc = 0x11375bd; continue;
 }
 0x11375bd => {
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
  if (cpu.cf || cpu.zf) { cpu.poll(); pc = 0x11375b5; continue; }
  pc = 0x11375f2; continue;
 }
 0x11375f2 => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_011375f3(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11375f3); }
 let mut pc: u32 = 0x11375f3;
 loop { match pc {
 0x11375f3 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x118cc24u32)); }
  if !cpu.cf { pc = 0x1137635; continue; }
  pc = 0x11375fb; continue;
 }
 0x11375fb => {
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
  if (cpu.cf || cpu.zf) { cpu.poll(); pc = 0x11375f3; continue; }
  pc = 0x1137635; continue;
 }
 0x1137635 => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01137636(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1137636); }
 let mut pc: u32 = 0x1137636;
 loop { match pc {
 0x1137636 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x118cc24u32)); }
  if !cpu.cf { pc = 0x1137674; continue; }
  pc = 0x113763e; continue;
 }
 0x113763e => {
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
  if (cpu.cf || cpu.zf) { cpu.poll(); pc = 0x1137636; continue; }
  pc = 0x1137674; continue;
 }
 0x1137674 => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01137675(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1137675); }
 let mut pc: u32 = 0x1137675;
 loop { match pc {
 0x1137675 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x118cc24u32)); }
  if !cpu.cf { pc = 0x11376b8; continue; }
  pc = 0x113767d; continue;
 }
 0x113767d => {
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
  if (cpu.cf || cpu.zf) { cpu.poll(); pc = 0x1137675; continue; }
  pc = 0x11376b8; continue;
 }
 0x11376b8 => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_011376b9(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11376b9); }
 let mut pc: u32 = 0x11376b9;
 loop { match pc {
 0x11376b9 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x118cc24u32)); }
  if !cpu.cf { pc = 0x11376e5; continue; }
  pc = 0x11376c1; continue;
 }
 0x11376c1 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); Cpu::set_high8(&mut cpu.eax, v); }
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.esi)); Cpu::set_high8(&mut cpu.ebx, v); }
  { let v: u32 = (cpu.eax as u16) as u32; cpu.eax = v; }
  { let v = cpu.r16(0x118cc40u32); cpu.imul16(v); }
  { let v: u32 = cpu.edx.wrapping_add(cpu.edx); cpu.edx = v; }
  { let v: u32 = (cpu.edx as u16) as i16 as i32 as u32; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)).wrapping_add(cpu.edx); cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x4u32); cpu.edi = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x2u32); cpu.esi = v; }
  { cpu.sub32(cpu.edi, cpu.r32(0x118cc14u32)); }
  if (cpu.cf || cpu.zf) { cpu.poll(); pc = 0x11376b9; continue; }
  pc = 0x11376e5; continue;
 }
 0x11376e5 => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_011376e6(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11376e6); }
 let mut pc: u32 = 0x11376e6;
 loop { match pc {
 0x11376e6 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x118cc24u32)); }
  if !cpu.cf { pc = 0x113771d; continue; }
  pc = 0x11376ee; continue;
 }
 0x11376ee => {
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
  { let v: u32 = cpu.esi.wrapping_add(0x2u32); cpu.esi = v; }
  { cpu.sub32(cpu.edi, cpu.r32(0x118cc14u32)); }
  if (cpu.cf || cpu.zf) { cpu.poll(); pc = 0x11376e6; continue; }
  pc = 0x113771d; continue;
 }
 0x113771d => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0113771e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x113771e); }
 let mut pc: u32 = 0x113771e;
 loop { match pc {
 0x113771e => {
  { cpu.sub32(cpu.esi, cpu.r32(0x118cc24u32)); }
  if !cpu.cf { pc = 0x113774c; continue; }
  pc = 0x1137726; continue;
 }
 0x1137726 => {
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.esi)); Cpu::set_low16(&mut cpu.eax, v); }
  { let v: u16 = cpu.r16(0x2u32.wrapping_add(cpu.esi)); Cpu::set_low16(&mut cpu.ebx, v); }
  { let v: u32 = (cpu.eax as u16) as u32; cpu.eax = v; }
  { let v = cpu.r16(0x118cc40u32); cpu.imul16(v); }
  { let v: u32 = cpu.edx.wrapping_add(cpu.edx); cpu.edx = v; }
  { let v: u32 = (cpu.edx as u16) as i16 as i32 as u32; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)).wrapping_add(cpu.edx); cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x4u32); cpu.edi = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x4u32); cpu.esi = v; }
  { cpu.sub32(cpu.edi, cpu.r32(0x118cc14u32)); }
  if (cpu.cf || cpu.zf) { cpu.poll(); pc = 0x113771e; continue; }
  pc = 0x113774c; continue;
 }
 0x113774c => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0113774d(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x113774d); }
 let mut pc: u32 = 0x113774d;
 loop { match pc {
 0x113774d => {
  { cpu.sub32(cpu.esi, cpu.r32(0x118cc24u32)); }
  if !cpu.cf { pc = 0x1137786; continue; }
  pc = 0x1137755; continue;
 }
 0x1137755 => {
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
  { let v: u32 = cpu.esi.wrapping_add(0x4u32); cpu.esi = v; }
  { cpu.sub32(cpu.edi, cpu.r32(0x118cc14u32)); }
  if (cpu.cf || cpu.zf) { cpu.poll(); pc = 0x113774d; continue; }
  pc = 0x1137786; continue;
 }
 0x1137786 => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
