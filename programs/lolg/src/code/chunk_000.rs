#![allow(warnings)]
use recomp_runtime::Cpu;
use super::*;

pub fn f_01000002(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x1000002); } r_01000002(cpu, 0x1000002); }
pub fn f_01000003(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x1000003); } r_01000002(cpu, 0x1000003); }
pub fn f_01000004(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x1000004); } r_01000002(cpu, 0x1000004); }
pub fn f_01000006(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x1000006); } r_01000002(cpu, 0x1000006); }
pub fn f_01000007(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x1000007); } r_01000002(cpu, 0x1000007); }
fn r_01000002(cpu: &mut Cpu, start: u32) {
 let mut pc: u32 = start;
 loop { match pc {
 0x1000002 => {
  { cpu.df = true; }
  pc = 0x1000003; continue;
 }
 0x1000003 => {
  {  }
  pc = 0x1000004; continue;
 }
 0x1000004 => {
  {  }
  {  }
  pc = 0x1000006; continue;
 }
 0x1000006 => {
  {  }
  pc = 0x1000007; continue;
 }
 0x1000007 => {
  {  }
  {  }
  {  }
  {  }
  {  }
  {  }
  {  }
  {  }
  {  }
  cpu.call(0x1000010); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01010000(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x1010000); } r_01010000(cpu, 0x1010000); }
pub fn f_01010001(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x1010001); } r_01010000(cpu, 0x1010001); }
pub fn f_010100fb(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x10100fb); } r_01010000(cpu, 0x10100fb); }
pub fn f_01010100(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x1010100); } r_01010000(cpu, 0x1010100); }
pub fn f_01010101(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x1010101); } r_01010000(cpu, 0x1010101); }
pub fn f_01010102(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x1010102); } r_01010000(cpu, 0x1010102); }
pub fn f_01010103(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x1010103); } r_01010000(cpu, 0x1010103); }
pub fn f_01010117(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x1010117); } r_01010000(cpu, 0x1010117); }
fn r_01010000(cpu: &mut Cpu, start: u32) {
 let mut pc: u32 = start;
 loop { match pc {
 0x1010000 => {
  { let v = cpu.ebx; cpu.push(v); }
  pc = 0x1010001; continue;
 }
 0x1010001 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v = 0x117b850u32; cpu.push(v); }
  cpu.push(0x1010013); f_011067eb(cpu); if cpu.returned_to != 0x1010013 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v = 0x3800u32; cpu.push(v); }
  { let v: u32 = 0x1b58u32; cpu.edx = v; }
  { let v = 0x1191a90u32; cpu.push(v); }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x101002d); f_01106839(cpu); if cpu.returned_to != 0x101002d { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = 0x1u32; cpu.ebx = v; }
  { let v = 0x11921d8u32; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x117b858u32, v); }
  cpu.push(0x1010047); f_010db110(cpu); if cpu.returned_to != 0x1010047 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x1192518u32; cpu.push(v); }
  cpu.push(0x1010056); f_010634ec(cpu); if cpu.returned_to != 0x1010056 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = 0x2u32; cpu.ecx = v; }
  { let v = 0x1192574u32; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x117b858u32, v); }
  cpu.push(0x101006e); f_01086900(cpu); if cpu.returned_to != 0x101006e { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = 0x3u32; cpu.esi = v; }
  { let v = 0x11927a4u32; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.w32(0x117b858u32, v); }
  cpu.push(0x1010086); f_01097034(cpu); if cpu.returned_to != 0x1010086 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = 0x4u32; cpu.edi = v; }
  { let v = 0x1192cd8u32; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.w32(0x117b858u32, v); }
  cpu.push(0x101009e); f_01052b10(cpu); if cpu.returned_to != 0x101009e { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v = 0x1193348u32; cpu.push(v); }
  cpu.push(0x10100ab); f_0102d724(cpu); if cpu.returned_to != 0x10100ab { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = 0x5u32; cpu.eax = v; }
  { let v = 0x1193c67u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x117b858u32, v); }
  cpu.push(0x10100c2); f_0102be90(cpu); if cpu.returned_to != 0x10100c2 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v = 0x1193c68u32; cpu.push(v); }
  cpu.push(0x10100cf); f_0109a4c0(cpu); if cpu.returned_to != 0x10100cf { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = 0x6u32; cpu.edx = v; }
  { let v = 0x11969d0u32; cpu.push(v); }
  { let v: u32 = cpu.edx; cpu.w32(0x117b858u32, v); }
  cpu.push(0x10100e7); f_010161c0(cpu); if cpu.returned_to != 0x10100e7 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = 0x7u32; cpu.ebx = v; }
  { let v = 0x1196b4cu32; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x117b858u32, v); }
  cpu.push(0x10100ff); f_010cc5f0(cpu); if cpu.returned_to != 0x10100ff { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x1010102; continue;
 }
 0x10100fb => {
  cpu.unimplemented(0x10100fb, "Int1");
  { let at = 0x0u32.wrapping_add(cpu.ebx); let selector = cpu.r16(at.wrapping_add(4)); let v: u32 = cpu.r32(at); cpu.ecx = v; cpu.set_segment(0, selector); }
  { let v: u8 = cpu.r8(0x7c6804c4u32.wrapping_add(cpu.ebx)).wrapping_add((cpu.eax as u8)); cpu.w8(0x7c6804c4u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.imul2_32(cpu.r32(0x0u32.wrapping_add(cpu.ecx)), 0x1u32); cpu.ebx = v; }
  cpu.push(0x101010c); f_010fc9b0(cpu); if cpu.returned_to != 0x101010c { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = 0x8u32; cpu.ecx = v; }
  { let v = 0x1196c54u32; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x117b858u32, v); }
  cpu.push(0x1010124); f_010c9070(cpu); if cpu.returned_to != 0x1010124 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = 0x9u32; cpu.esi = v; }
  { let v = 0x1196cdcu32; cpu.push(v); }
  { let v: u32 = 0xau32; cpu.edi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x117b858u32, v); }
  cpu.push(0x1010141); f_01094f90(cpu); if cpu.returned_to != 0x1010141 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x117b858u32, v); }
  { let v = 0x1196d14u32; cpu.push(v); }
  cpu.push(0x1010154); f_01063f90(cpu); if cpu.returned_to != 0x1010154 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v = 0x4u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = 0xbu32; cpu.eax = v; }
  { let v = 0x1196e6cu32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x117b858u32, v); }
  cpu.push(0x101016f); f_01106880(cpu); if cpu.returned_to != 0x101016f { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v = 0x4u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x1196e88u32; cpu.push(v); }
  cpu.push(0x1010180); f_01106880(cpu); if cpu.returned_to != 0x1010180 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x3cu32; cpu.push(v); }
  { let v = 0x1196ea4u32; cpu.push(v); }
  cpu.push(0x1010191); f_011068db(cpu); if cpu.returned_to != 0x1010191 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0xcu32; cpu.edx = v; }
  { let v = 0x1196fd0u32; cpu.push(v); }
  { let v: u32 = cpu.edx; cpu.w32(0x117b858u32, v); }
  cpu.push(0x10101a9); f_010dbca0(cpu); if cpu.returned_to != 0x10101a9 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = 0xdu32; cpu.ebx = v; }
  { let v = 0x1197064u32; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x117b858u32, v); }
  cpu.push(0x10101c1); f_010d1e60(cpu); if cpu.returned_to != 0x10101c1 { return; }
  { let v: u32 = 0xeu32; cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x117b858u32, v); }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1010100 => {
  { let at = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ebp.wrapping_mul(2)); let selector = cpu.r16(at.wrapping_add(4)); let v: u32 = cpu.r32(at); cpu.eax = v; cpu.set_segment(0, selector); }
  pc = 0x1010103; continue;
 }
 0x1010101 => {
  { let v: u8 = cpu.add8((cpu.eax as u8), 0x68u8); Cpu::set_low8(&mut cpu.eax, v); }
  pc = 0x1010103; continue;
 }
 0x1010102 => {
  { let v = 0x1196b7cu32; cpu.push(v); }
  cpu.push(0x101010c); f_010fc9b0(cpu); if cpu.returned_to != 0x101010c { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = 0x8u32; cpu.ecx = v; }
  { let v = 0x1196c54u32; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x117b858u32, v); }
  cpu.push(0x1010124); f_010c9070(cpu); if cpu.returned_to != 0x1010124 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = 0x9u32; cpu.esi = v; }
  { let v = 0x1196cdcu32; cpu.push(v); }
  { let v: u32 = 0xau32; cpu.edi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x117b858u32, v); }
  cpu.push(0x1010141); f_01094f90(cpu); if cpu.returned_to != 0x1010141 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x117b858u32, v); }
  { let v = 0x1196d14u32; cpu.push(v); }
  cpu.push(0x1010154); f_01063f90(cpu); if cpu.returned_to != 0x1010154 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v = 0x4u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = 0xbu32; cpu.eax = v; }
  { let v = 0x1196e6cu32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x117b858u32, v); }
  cpu.push(0x101016f); f_01106880(cpu); if cpu.returned_to != 0x101016f { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v = 0x4u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x1196e88u32; cpu.push(v); }
  cpu.push(0x1010180); f_01106880(cpu); if cpu.returned_to != 0x1010180 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x3cu32; cpu.push(v); }
  { let v = 0x1196ea4u32; cpu.push(v); }
  cpu.push(0x1010191); f_011068db(cpu); if cpu.returned_to != 0x1010191 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0xcu32; cpu.edx = v; }
  { let v = 0x1196fd0u32; cpu.push(v); }
  { let v: u32 = cpu.edx; cpu.w32(0x117b858u32, v); }
  cpu.push(0x10101a9); f_010dbca0(cpu); if cpu.returned_to != 0x10101a9 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = 0xdu32; cpu.ebx = v; }
  { let v = 0x1197064u32; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x117b858u32, v); }
  cpu.push(0x10101c1); f_010d1e60(cpu); if cpu.returned_to != 0x10101c1 { return; }
  { let v: u32 = 0xeu32; cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x117b858u32, v); }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1010103 => {
  if (cpu.sf != cpu.of) { pc = 0x1010170; continue; }
  pc = 0x1010105; continue;
 }
 0x1010105 => {
  { let v: u32 = cpu.sbb32(cpu.r32(0x0u32.wrapping_add(cpu.ecx)), cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  cpu.push(0x101010c); f_010fc9b0(cpu); if cpu.returned_to != 0x101010c { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = 0x8u32; cpu.ecx = v; }
  { let v = 0x1196c54u32; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x117b858u32, v); }
  cpu.push(0x1010124); f_010c9070(cpu); if cpu.returned_to != 0x1010124 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = 0x9u32; cpu.esi = v; }
  { let v = 0x1196cdcu32; cpu.push(v); }
  { let v: u32 = 0xau32; cpu.edi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x117b858u32, v); }
  cpu.push(0x1010141); f_01094f90(cpu); if cpu.returned_to != 0x1010141 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x117b858u32, v); }
  { let v = 0x1196d14u32; cpu.push(v); }
  cpu.push(0x1010154); f_01063f90(cpu); if cpu.returned_to != 0x1010154 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v = 0x4u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = 0xbu32; cpu.eax = v; }
  { let v = 0x1196e6cu32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x117b858u32, v); }
  cpu.push(0x101016f); f_01106880(cpu); if cpu.returned_to != 0x101016f { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v = 0x4u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x1196e88u32; cpu.push(v); }
  cpu.push(0x1010180); f_01106880(cpu); if cpu.returned_to != 0x1010180 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x3cu32; cpu.push(v); }
  { let v = 0x1196ea4u32; cpu.push(v); }
  cpu.push(0x1010191); f_011068db(cpu); if cpu.returned_to != 0x1010191 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0xcu32; cpu.edx = v; }
  { let v = 0x1196fd0u32; cpu.push(v); }
  { let v: u32 = cpu.edx; cpu.w32(0x117b858u32, v); }
  cpu.push(0x10101a9); f_010dbca0(cpu); if cpu.returned_to != 0x10101a9 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = 0xdu32; cpu.ebx = v; }
  { let v = 0x1197064u32; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x117b858u32, v); }
  cpu.push(0x10101c1); f_010d1e60(cpu); if cpu.returned_to != 0x10101c1 { return; }
  { let v: u32 = 0xeu32; cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x117b858u32, v); }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1010117 => {
  { let v: u32 = cpu.sbb32(cpu.r32(0x0u32.wrapping_add(cpu.ecx)), cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x117b858u32, v); }
  cpu.push(0x1010124); f_010c9070(cpu); if cpu.returned_to != 0x1010124 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = 0x9u32; cpu.esi = v; }
  { let v = 0x1196cdcu32; cpu.push(v); }
  { let v: u32 = 0xau32; cpu.edi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x117b858u32, v); }
  cpu.push(0x1010141); f_01094f90(cpu); if cpu.returned_to != 0x1010141 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x117b858u32, v); }
  { let v = 0x1196d14u32; cpu.push(v); }
  cpu.push(0x1010154); f_01063f90(cpu); if cpu.returned_to != 0x1010154 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v = 0x4u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = 0xbu32; cpu.eax = v; }
  { let v = 0x1196e6cu32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x117b858u32, v); }
  cpu.push(0x101016f); f_01106880(cpu); if cpu.returned_to != 0x101016f { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v = 0x4u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x1196e88u32; cpu.push(v); }
  cpu.push(0x1010180); f_01106880(cpu); if cpu.returned_to != 0x1010180 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x3cu32; cpu.push(v); }
  { let v = 0x1196ea4u32; cpu.push(v); }
  cpu.push(0x1010191); f_011068db(cpu); if cpu.returned_to != 0x1010191 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0xcu32; cpu.edx = v; }
  { let v = 0x1196fd0u32; cpu.push(v); }
  { let v: u32 = cpu.edx; cpu.w32(0x117b858u32, v); }
  cpu.push(0x10101a9); f_010dbca0(cpu); if cpu.returned_to != 0x10101a9 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = 0xdu32; cpu.ebx = v; }
  { let v = 0x1197064u32; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x117b858u32, v); }
  cpu.push(0x10101c1); f_010d1e60(cpu); if cpu.returned_to != 0x10101c1 { return; }
  { let v: u32 = 0xeu32; cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x117b858u32, v); }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1010170 => {
  { let at = 0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.ebp.wrapping_mul(2)); let selector = cpu.r16(at.wrapping_add(4)); let v: u32 = cpu.r32(at); cpu.ecx = v; cpu.set_segment(0, selector); }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x6au8); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u8 = cpu.add8(cpu.r8(0xffffff88u32.wrapping_add(cpu.eax)), ((cpu.ecx >> 8) as u8)); cpu.w8(0xffffff88u32.wrapping_add(cpu.eax), v); }
  cpu.unimplemented(0x1010178, "Outsb");
  { let v: u32 = cpu.sbb32(cpu.r32(0x0u32.wrapping_add(cpu.ecx)), cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  cpu.push(0x1010180); f_01106880(cpu); if cpu.returned_to != 0x1010180 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x3cu32; cpu.push(v); }
  { let v = 0x1196ea4u32; cpu.push(v); }
  cpu.push(0x1010191); f_011068db(cpu); if cpu.returned_to != 0x1010191 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0xcu32; cpu.edx = v; }
  { let v = 0x1196fd0u32; cpu.push(v); }
  { let v: u32 = cpu.edx; cpu.w32(0x117b858u32, v); }
  cpu.push(0x10101a9); f_010dbca0(cpu); if cpu.returned_to != 0x10101a9 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = 0xdu32; cpu.ebx = v; }
  { let v = 0x1197064u32; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x117b858u32, v); }
  cpu.push(0x10101c1); f_010d1e60(cpu); if cpu.returned_to != 0x10101c1 { return; }
  { let v: u32 = 0xeu32; cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x117b858u32, v); }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_010101da(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x10101da); } r_010101da(cpu, 0x10101da); }
pub fn f_010101e0(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x10101e0); } r_010101da(cpu, 0x10101e0); }
fn r_010101da(cpu: &mut Cpu, start: u32) {
 let mut pc: u32 = start;
 loop { match pc {
 0x10101da => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x10101e0; continue;
 }
 0x10101e0 => {
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x10101ec); f_010db110(cpu); if cpu.returned_to != 0x10101ec { return; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_010101f0(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x10101f0); } r_010101f0(cpu, 0x10101f0); }
pub fn f_01010202(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x1010202); } r_010101f0(cpu, 0x1010202); }
pub fn f_01010203(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x1010203); } r_010101f0(cpu, 0x1010203); }
fn r_010101f0(cpu: &mut Cpu, start: u32) {
 let mut pc: u32 = start;
 loop { match pc {
 0x10101f0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x3cu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x1010200); f_011068db(cpu); if cpu.returned_to != 0x1010200 { return; }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  pc = 0x1010203; continue;
 }
 0x1010202 => {
  { let v: u8 = cpu.or8((cpu.eax as u8), 0x5du8); Cpu::set_low8(&mut cpu.eax, v); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1010203 => {
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01010201(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1010201); }
 let mut pc: u32 = 0x1010201;
 loop { match pc {
 0x1010201 => {
  { let at = 0x408dc3u32.wrapping_add(cpu.ebx.wrapping_mul(2)); let selector = cpu.r16(at.wrapping_add(4)); let v: u32 = cpu.r32(at); cpu.ecx = v; cpu.set_segment(0, selector); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v = 0x117531cu32; cpu.push(v); }
  { let v = 0x15u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x1010221); f_01107060(cpu); if cpu.returned_to != 0x1010221 { return; }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01010230(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x1010230); } r_01010230(cpu, 0x1010230); }
pub fn f_01010232(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x1010232); } r_01010230(cpu, 0x1010232); }
fn r_01010230(cpu: &mut Cpu, start: u32) {
 let mut pc: u32 = start;
 loop { match pc {
 0x1010230 => {
  { let v = 0x1u32; cpu.push(v); }
  pc = 0x1010232; continue;
 }
 0x1010232 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x101023c); f_011069e7(cpu); if cpu.returned_to != 0x101023c { return; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01010240(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1010240); }
 let mut pc: u32 = 0x1010240;
 loop { match pc {
 0x1010240 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = 0x117531cu32; cpu.push(v); }
  { let v = 0x15u32; cpu.push(v); }
  { let v: u32 = cpu.eax.wrapping_add(0x10u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1010254); f_01107060(cpu); if cpu.returned_to != 0x1010254 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = cpu.eax.wrapping_sub(0x10u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1010262); f_011069e7(cpu); if cpu.returned_to != 0x1010262 { return; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01010270(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1010270); }
 let mut pc: u32 = 0x1010270;
 loop { match pc {
 0x1010270 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x101027b); f_0101def4(cpu); if cpu.returned_to != 0x101027b { return; }
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01010290(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1010290); }
 let mut pc: u32 = 0x1010290;
 loop { match pc {
 0x1010290 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = cpu.eax.wrapping_add(0x88u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x10102a1); f_011069e7(cpu); if cpu.returned_to != 0x10102a1 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.sub32(cpu.eax, 0x88u32); cpu.eax = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_010102b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x10102b0); }
 let mut pc: u32 = 0x10102b0;
 loop { match pc {
 0x10102b0 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.eax.wrapping_add(0x28u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x10102bf); f_01106866(cpu); if cpu.returned_to != 0x10102bf { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.sub32(cpu.eax, 0x28u32); cpu.eax = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_010102c8(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x10102c8); } r_010102c8(cpu, 0x10102c8); }
pub fn f_010102c9(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x10102c9); } r_010102c8(cpu, 0x10102c9); }
pub fn f_010102ca(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x10102ca); } r_010102c8(cpu, 0x10102ca); }
pub fn f_010102cb(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x10102cb); } r_010102c8(cpu, 0x10102cb); }
pub fn f_010102cc(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x10102cc); } r_010102c8(cpu, 0x10102cc); }
pub fn f_010102cd(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x10102cd); } r_010102c8(cpu, 0x10102cd); }
pub fn f_010102ce(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x10102ce); } r_010102c8(cpu, 0x10102ce); }
pub fn f_010102cf(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x10102cf); } r_010102c8(cpu, 0x10102cf); }
pub fn f_010102d0(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x10102d0); } r_010102c8(cpu, 0x10102d0); }
pub fn f_010102d1(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x10102d1); } r_010102c8(cpu, 0x10102d1); }
pub fn f_010102d2(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x10102d2); } r_010102c8(cpu, 0x10102d2); }
pub fn f_010102d3(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x10102d3); } r_010102c8(cpu, 0x10102d3); }
pub fn f_010102d4(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x10102d4); } r_010102c8(cpu, 0x10102d4); }
pub fn f_01010303(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x1010303); } r_010102c8(cpu, 0x1010303); }
fn r_010102c8(cpu: &mut Cpu, start: u32) {
 let mut pc: u32 = start;
 loop { match pc {
 0x10102c8 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x10102ca; continue;
 }
 0x10102c9 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x10102cb; continue;
 }
 0x10102ca => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x10102cc; continue;
 }
 0x10102cb => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x10102cd; continue;
 }
 0x10102cc => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x10102ce; continue;
 }
 0x10102cd => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x10102cf; continue;
 }
 0x10102ce => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x10102d0; continue;
 }
 0x10102cf => {
  { let v: u8 = cpu.r8(0x56u32.wrapping_add(cpu.ebx)).wrapping_add((cpu.edx as u8)); cpu.w8(0x56u32.wrapping_add(cpu.ebx), v); }
  pc = 0x10102d2; continue;
 }
 0x10102d0 => {
  { let v = cpu.ebx; cpu.push(v); }
  pc = 0x10102d1; continue;
 }
 0x10102d1 => {
  { let v = cpu.esi; cpu.push(v); }
  pc = 0x10102d2; continue;
 }
 0x10102d2 => {
  { let v = cpu.edi; cpu.push(v); }
  pc = 0x10102d3; continue;
 }
 0x10102d3 => {
  { let v = cpu.ebp; cpu.push(v); }
  pc = 0x10102d4; continue;
 }
 0x10102d4 => {
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x46fcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = 0x40u32; cpu.push(v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.eax.wrapping_sub(0x2u32); cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u16 = (cpu.eax as u16); Cpu::set_low16(&mut cpu.ebx, v); }
  { let v: u32 = 0xfffff0ecu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xfffffcecu32.wrapping_add(cpu.ebp); cpu.edi = v; }
  { let v: u32 = 0xfffff0ecu32.wrapping_add(cpu.ebp); cpu.esi = v; }
  cpu.push(0x1010303); f_010d4bd4(cpu); if cpu.returned_to != 0x1010303 { return; }
  pc = 0x1010303; continue;
 }
 0x1010303 => {
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0xffffefecu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = 0x40u32; cpu.ecx = v; }
  { let v = 0x40u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0xfffffcecu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { cpu.movs(4, true); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xffffefecu32.wrapping_add(cpu.ebp); cpu.edi = v; }
  { let v: u32 = 0xfffffcecu32.wrapping_add(cpu.ebp); cpu.esi = v; }
  cpu.push(0x1010331); f_010d4954(cpu); if cpu.returned_to != 0x1010331 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = 0x40u32; cpu.push(v); }
  { let v: u32 = 0x40u32; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u16 = (cpu.eax as u16); Cpu::set_low16(&mut cpu.ebx, v); }
  { let v: u32 = 0xfffffeecu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { cpu.movs(4, true); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xfffff5ecu32.wrapping_add(cpu.ebp); cpu.edi = v; }
  { let v: u32 = 0xfffffeecu32.wrapping_add(cpu.ebp); cpu.esi = v; }
  cpu.push(0x1010360); f_010d4bd4(cpu); if cpu.returned_to != 0x1010360 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0xfffff1ecu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = 0x40u32; cpu.ecx = v; }
  { let v = 0x40u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0xfffff5ecu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { cpu.movs(4, true); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xfffff1ecu32.wrapping_add(cpu.ebp); cpu.edi = v; }
  cpu.push(0x1010388); f_010d4954(cpu); if cpu.returned_to != 0x1010388 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0xfffff5ecu32.wrapping_add(cpu.ebp); cpu.esi = v; }
  { let v: u32 = 0xfffff7ecu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = 0x40u32; cpu.push(v); }
  { let v: u32 = 0x40u32; cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = 0xfffffaecu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { cpu.movs(4, true); }
  cpu.push(0x10103b4); f_010d4bd4(cpu); if cpu.returned_to != 0x10103b4 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v = 0x40u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = 0xfffffaecu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x10103ca); f_010d4ea4(cpu); if cpu.returned_to != 0x10103ca { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  { let v: u32 = 0xfffff7ecu32.wrapping_add(cpu.ebp); cpu.edi = v; }
  { let v = 0x40u32; cpu.push(v); }
  { let v: u32 = 0xfffffaecu32.wrapping_add(cpu.ebp); cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x127df78u32, v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = 0xfffff2ecu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = 0x40u32; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { cpu.movs(4, true); }
  cpu.push(0x10103f5); f_010d4bd4(cpu); if cpu.returned_to != 0x10103f5 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v = 0x40u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = 0xfffff4ecu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1010408); f_010d4bd4(cpu); if cpu.returned_to != 0x1010408 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x101040b; continue;
 }
 0x101040b => {
  { let v = 0x40u32; cpu.push(v); }
  { let v: u32 = 0xfffff7ecu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xffffefecu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0xfffff2ecu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x101042b); f_010d9204(cpu); if cpu.returned_to != 0x101042b { return; }
  { let v: u8 = cpu.r8(0xfffff2ecu32.wrapping_add(cpu.ebp)); Cpu::set_high8(&mut cpu.eax, v); }
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  { let v: u8 = ((cpu.eax >> 8) as u8) | 0x1u8; Cpu::set_high8(&mut cpu.eax, v); }
  { let v = 0x40u32; cpu.push(v); }
  { let v: u8 = ((cpu.eax >> 8) as u8); cpu.w8(0xfffff2ecu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0xfffff3ecu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0xfffff9ecu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1010456); f_010d4bd4(cpu); if cpu.returned_to != 0x1010456 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v = 0x40u32; cpu.push(v); }
  { let v = 0x2u32; cpu.push(v); }
  { let v: u32 = 0xfffff2ecu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xfffff9ecu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xfffff3ecu32.wrapping_add(cpu.ebp); cpu.edi = v; }
  cpu.push(0x1010476); f_010d51bc(cpu); if cpu.returned_to != 0x1010476 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = 0xfffff9ecu32.wrapping_add(cpu.ebp); cpu.esi = v; }
  { let v: u32 = 0x40u32; cpu.ecx = v; }
  { let v = 0x40u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x127df7cu32, v); }
  { let v: u32 = 0xfffffbecu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0xfffff8ecu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { cpu.movs(4, true); }
  cpu.push(0x10104a7); f_010d4bd4(cpu); if cpu.returned_to != 0x10104a7 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v = 0x40u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = 0xfffff8ecu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xfffffbecu32.wrapping_add(cpu.ebp); cpu.edi = v; }
  { let v: u32 = 0xfffff8ecu32.wrapping_add(cpu.ebp); cpu.esi = v; }
  cpu.push(0x10104c9); f_010d4df4(cpu); if cpu.returned_to != 0x10104c9 { return; }
  { let v: u32 = 0x40u32; cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = 0x40u32; cpu.ecx = v; }
  { let v: u32 = 0xfffff4ecu32.wrapping_add(cpu.ebp); cpu.edi = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x127df80u32, v); }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.ebx; cpu.w32(0xffffb904u32.wrapping_add(cpu.ebp), v); }
  pc = 0x10104f0; continue;
 }
 0x10104f0 => {
  { let v = 0x40u32; cpu.push(v); }
  { let v: u16 = cpu.r16(0x117ff70u32.wrapping_add(cpu.ebx)); Cpu::set_low16(&mut cpu.eax, v); }
  { let v: u32 = cpu.eax & 0xffffu32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xfffff2ecu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x127de78u32; cpu.push(v); }
  { let v: u32 = cpu.ebx.wrapping_add(0x2u32); cpu.ebx = v; }
  cpu.push(0x1010513); f_010d5d08(cpu); if cpu.returned_to != 0x1010513 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0xffffb906u32.wrapping_add(cpu.ebx).wrapping_add(cpu.ebp.wrapping_mul(1)), v); }
  { cpu.sub32(cpu.ebx, 0x1b6eu32); }
  if !cpu.zf { cpu.poll(); pc = 0x10104f0; continue; }
  pc = 0x1010526; continue;
 }
 0x1010526 => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xffffd478u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1010530; continue;
 }
 0x1010530 => {
  { let v = 0x40u32; cpu.push(v); }
  { let v: u16 = cpu.r16(0x117ff70u32.wrapping_add(cpu.ebx)); Cpu::set_low16(&mut cpu.eax, v); }
  { let v: u32 = cpu.eax & 0xffffu32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xfffff4ecu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x127de78u32; cpu.push(v); }
  { let v: u32 = cpu.ebx.wrapping_add(0x2u32); cpu.ebx = v; }
  cpu.push(0x1010553); f_010d5d08(cpu); if cpu.returned_to != 0x1010553 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0xffffd47au32.wrapping_add(cpu.ebx).wrapping_add(cpu.ebp.wrapping_mul(1)), v); }
  { cpu.sub32(cpu.ebx, 0x1b6eu32); }
  if !cpu.zf { cpu.poll(); pc = 0x1010530; continue; }
  pc = 0x1010566; continue;
 }
 0x1010566 => {
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u32 = 0x2u32; cpu.edi = v; }
  pc = 0x101056d; continue;
 }
 0x101056d => {
  { let v: u32 = cpu.r32(0xffffb904u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  if !cpu.zf { pc = 0x10105ad; continue; }
  pc = 0x1010577; continue;
 }
 0x1010577 => {
  { cpu.sub32(cpu.eax, cpu.r32(0xffffd478u32.wrapping_add(cpu.ebp))); }
  if !cpu.zf { pc = 0x10105ad; continue; }
  pc = 0x101057f; continue;
 }
 0x101057f => {
  { let v = 0x40u32; cpu.push(v); }
  { let v: u32 = 0xfffff2ecu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x101058d); f_010d9524(cpu); if cpu.returned_to != 0x101058d { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x10105ad; continue; }
  pc = 0x1010594; continue;
 }
 0x1010594 => {
  { let v = 0x40u32; cpu.push(v); }
  { let v: u32 = 0xfffff4ecu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x10105a2); f_010d9524(cpu); if cpu.returned_to != 0x10105a2 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1010726; continue; }
  pc = 0x10105ad; continue;
 }
 0x10105ad => {
  { let v = 0x40u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0xfffffdecu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x10105bc); f_010d4bd4(cpu); if cpu.returned_to != 0x10105bc { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v = 0x40u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = 0xfffffdecu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xfffff2ecu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x10105d6); f_010d4da4(cpu); if cpu.returned_to != 0x10105d6 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  { let v = 0x40u32; cpu.push(v); }
  { let v = 0x4u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x127df80u32, v); }
  { let v: u32 = 0xfffff6ecu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x10105ee); f_010d4bd4(cpu); if cpu.returned_to != 0x10105ee { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v = 0x40u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = 0xfffff6ecu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xfffff4ecu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1010608); f_010d4da4(cpu); if cpu.returned_to != 0x1010608 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  { let v = 0x40u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x127df80u32, v); }
  { let v: u32 = 0xfffff7ecu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xfffff2ecu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1010625); f_010d4d48(cpu); if cpu.returned_to != 0x1010625 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u8 = ((!cpu.zf && cpu.sf == cpu.of)) as u8; Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.and32(cpu.eax, 0xffu32); cpu.eax = v; }
  if !cpu.zf { pc = 0x1010726; continue; }
  pc = 0x1010638; continue;
 }
 0x1010638 => {
  { let v: u32 = cpu.esi; cpu.ebx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xffffb904u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  pc = 0x1010657; continue;
 }
 0x1010644 => {
  { let v: u32 = cpu.esi; cpu.edx = v; }
  pc = 0x1010646; continue;
 }
 0x1010646 => {
  { let v: u32 = cpu.ebx.wrapping_add(0x2u32); cpu.ebx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xffffb904u32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.ebx, 0x1b6eu32); }
  if cpu.zf { pc = 0x10106ad; continue; }
  pc = 0x1010657; continue;
 }
 0x1010657 => {
  { let v: u16 = cpu.r16(0xffffb908u32.wrapping_add(cpu.ebx).wrapping_add(cpu.ebp.wrapping_mul(1))); Cpu::set_low16(&mut cpu.edx, v); }
  { let v: u32 = cpu.edx.wrapping_add(cpu.ecx); cpu.edx = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u16 = (cpu.edx as u16); cpu.w16(0xffffb908u32.wrapping_add(cpu.ebx).wrapping_add(cpu.ebp.wrapping_mul(1)), v); }
  { cpu.sub16((cpu.edx as u16), cpu.r16(0x117ff70u32.wrapping_add(cpu.ebx))); }
  if cpu.cf { pc = 0x1010694; continue; }
  pc = 0x1010674; continue;
 }
 0x1010674 => {
  { let v: u16 = cpu.r16(0x117ff70u32.wrapping_add(cpu.eax)); Cpu::set_low16(&mut cpu.edx, v); }
  { let v: u16 = cpu.r16(0xffffb908u32.wrapping_add(cpu.eax).wrapping_add(cpu.ebp.wrapping_mul(1))).wrapping_sub((cpu.edx as u16)); cpu.w16(0xffffb908u32.wrapping_add(cpu.eax).wrapping_add(cpu.ebp.wrapping_mul(1)), v); }
  { let v: u16 = cpu.r16(0xffffb908u32.wrapping_add(cpu.eax).wrapping_add(cpu.ebp.wrapping_mul(1))); Cpu::set_low16(&mut cpu.edx, v); }
  { cpu.sub16((cpu.edx as u16), cpu.r16(0x117ff70u32.wrapping_add(cpu.eax))); }
  if !cpu.cf { cpu.poll(); pc = 0x1010674; continue; }
  pc = 0x1010694; continue;
 }
 0x1010694 => {
  { cpu.sub32(cpu.esi, cpu.r32(0xffffb904u32.wrapping_add(cpu.ebp))); }
  if !cpu.zf { pc = 0x10106a6; continue; }
  pc = 0x101069c; continue;
 }
 0x101069c => {
  { cpu.sub16((cpu.esi as u16), cpu.r16(0xffffb908u32.wrapping_add(cpu.eax).wrapping_add(cpu.ebp.wrapping_mul(1)))); }
  if !cpu.zf { cpu.poll(); pc = 0x1010644; continue; }
  pc = 0x10106a6; continue;
 }
 0x10106a6 => {
  { let v: u32 = 0x1u32; cpu.edx = v; }
  cpu.poll(); pc = 0x1010646; continue;
 }
 0x10106ad => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.ebx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xffffd478u32.wrapping_add(cpu.ebp), v); }
  pc = 0x10106d1; continue;
 }
 0x10106b9 => {
  { let v: u32 = cpu.esi; cpu.edx = v; }
  pc = 0x10106bb; continue;
 }
 0x10106bb => {
  { let v: u32 = cpu.edx; cpu.w32(0xffffd478u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ebx.wrapping_add(0x2u32); cpu.ebx = v; }
  { cpu.sub32(cpu.ecx, 0xdb7u32); }
  if !cpu.cf { cpu.poll(); pc = 0x101056d; continue; }
  pc = 0x10106d1; continue;
 }
 0x10106d1 => {
  { let v: u16 = cpu.r16(0xffffd47cu32.wrapping_add(cpu.ebx).wrapping_add(cpu.ebp.wrapping_mul(1))).wrapping_add(0x4u16); cpu.w16(0xffffd47cu32.wrapping_add(cpu.ebx).wrapping_add(cpu.ebp.wrapping_mul(1)), v); }
  { let v: u16 = cpu.r16(0xffffd47cu32.wrapping_add(cpu.ebx).wrapping_add(cpu.ebp.wrapping_mul(1))); Cpu::set_low16(&mut cpu.edx, v); }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { cpu.sub16((cpu.edx as u16), cpu.r16(0x117ff70u32.wrapping_add(cpu.ebx))); }
  if cpu.cf { pc = 0x101070d; continue; }
  pc = 0x10106ed; continue;
 }
 0x10106ed => {
  { let v: u16 = cpu.r16(0x117ff70u32.wrapping_add(cpu.eax)); Cpu::set_low16(&mut cpu.edx, v); }
  { let v: u16 = cpu.r16(0xffffd47cu32.wrapping_add(cpu.eax).wrapping_add(cpu.ebp.wrapping_mul(1))).wrapping_sub((cpu.edx as u16)); cpu.w16(0xffffd47cu32.wrapping_add(cpu.eax).wrapping_add(cpu.ebp.wrapping_mul(1)), v); }
  { let v: u16 = cpu.r16(0xffffd47cu32.wrapping_add(cpu.eax).wrapping_add(cpu.ebp.wrapping_mul(1))); Cpu::set_low16(&mut cpu.edx, v); }
  { cpu.sub16((cpu.edx as u16), cpu.r16(0x117ff70u32.wrapping_add(cpu.eax))); }
  if !cpu.cf { cpu.poll(); pc = 0x10106ed; continue; }
  pc = 0x101070d; continue;
 }
 0x101070d => {
  { cpu.sub32(cpu.esi, cpu.r32(0xffffd478u32.wrapping_add(cpu.ebp))); }
  if !cpu.zf { pc = 0x101071f; continue; }
  pc = 0x1010715; continue;
 }
 0x1010715 => {
  { cpu.sub16((cpu.esi as u16), cpu.r16(0xffffd47cu32.wrapping_add(cpu.eax).wrapping_add(cpu.ebp.wrapping_mul(1)))); }
  if !cpu.zf { cpu.poll(); pc = 0x10106b9; continue; }
  pc = 0x101071f; continue;
 }
 0x101071f => {
  { let v: u32 = 0x1u32; cpu.edx = v; }
  cpu.poll(); pc = 0x10106bb; continue;
 }
 0x1010726 => {
  { let v = 0x40u32; cpu.push(v); }
  { let v: u32 = 0xfffff7ecu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xfffff2ecu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x101073b); f_010d4d48(cpu); if cpu.returned_to != 0x101073b { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u8 = ((!cpu.zf && cpu.sf == cpu.of)) as u8; Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.and32(cpu.eax, 0xffu32); cpu.eax = v; }
  if !cpu.zf { cpu.poll(); pc = 0x101040b; continue; }
  pc = 0x101074e; continue;
 }
 0x101074e => {
  { let v: u32 = 0x40u32; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = 0xfffff4ecu32.wrapping_add(cpu.ebp); cpu.esi = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01010889(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1010889); }
 let mut pc: u32 = 0x1010889;
 loop { match pc {
 0x10107cf => {
  { let v: u32 = 0x3u32; cpu.esi = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v = cpu.esi; cpu.div32(v); }
  { let v: u32 = 0xfffffaf8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.edx, 8u32); cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.edx); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), 0x0u32); }
  if !cpu.zf { pc = 0x1010801; continue; }
  pc = 0x10107ea; continue;
 }
 0x10107ea => {
  { let v = 0x40u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x10107f2); f_010d4478(cpu); if cpu.returned_to != 0x10107f2 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, 0x1u32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x1010801; continue; }
  pc = 0x10107fa; continue;
 }
 0x10107fa => {
  { let v: u32 = 0x1u32; cpu.edi = v; }
  pc = 0x1010803; continue;
 }
 0x1010801 => {
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  pc = 0x1010803; continue;
 }
 0x1010803 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = 0x3u32; cpu.esi = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v = cpu.esi; cpu.div32(v); }
  { let v: u32 = 0xfffffaf8u32.wrapping_add(cpu.ebp); cpu.esi = v; }
  { let v: u32 = cpu.shl32(cpu.edx, 8u32); cpu.edx = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.edx); cpu.esi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if !cpu.zf { pc = 0x10108ac; continue; }
  pc = 0x1010822; continue;
 }
 0x1010822 => {
  { let v: u32 = 0x3u32; cpu.edi = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v = cpu.edi; cpu.div32(v); }
  { let v = 0x40u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = 0xfffffef8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = 0xfffffaf8u32.wrapping_add(cpu.ebp); cpu.edi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0xfffffdf8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.edx, 8u32); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.edi.wrapping_add(cpu.edx); cpu.edi = v; }
  cpu.push(0x1010851); f_010d4bd4(cpu); if cpu.returned_to != 0x1010851 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v = 0x40u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x127de78u32; cpu.push(v); }
  { let v: u32 = 0xfffffdf8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xfffffef8u32.wrapping_add(cpu.ebp); cpu.edi = v; }
  { let v: u32 = 0xfffffdf8u32.wrapping_add(cpu.ebp); cpu.esi = v; }
  cpu.push(0x1010876); f_010d6274(cpu); if cpu.returned_to != 0x1010876 { return; }
  { let v: u32 = 0x40u32; cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = 0x3u32; cpu.esi = v; }
  { let v = cpu.esi; cpu.div32(v); }
  { let v: u32 = 0xfffffaf8u32.wrapping_add(cpu.ebp); cpu.edi = v; }
  { let v: u32 = 0x40u32; cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.edx, 8u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.edi.wrapping_add(cpu.edx); cpu.edi = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.poll(); pc = 0x10107cf; continue;
 }
 0x1010889 => {
  { let v: u32 = 0xfffffaf8u32; cpu.ebp = v; }
  { let v: u32 = 0x40u32; cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.edx, 8u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.edi.wrapping_add(cpu.edx); cpu.edi = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.poll(); pc = 0x10107cf; continue;
 }
 0x10108ac => {
  { let v: u32 = 0x40u32; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_010108c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x10108c0); }
 let mut pc: u32 = 0x10108c0;
 loop { match pc {
 0x10108c0 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { cpu.sub16((cpu.eax as u16), (cpu.edx as u16)); }
  if (cpu.cf || cpu.zf) { pc = 0x10108ce; continue; }
  pc = 0x10108cd; continue;
 }
 0x10108cd => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x10108ce => {
  { let v: u32 = cpu.edx; cpu.eax = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_010108e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x10108e0); }
 let mut pc: u32 = 0x10108e0;
 loop { match pc {
 0x10108e0 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { cpu.sub32(cpu.eax, cpu.edx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x10108ed; continue; }
  pc = 0x10108ec; continue;
 }
 0x10108ec => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x10108ed => {
  { let v: u32 = cpu.edx; cpu.eax = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_010108f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x10108f0); }
 let mut pc: u32 = 0x10108f0;
 loop { match pc {
 0x10108f0 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { cpu.sub32(cpu.eax, cpu.edx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x10108fd; continue; }
  pc = 0x10108fc; continue;
 }
 0x10108fc => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x10108fd => {
  { let v: u32 = cpu.edx; cpu.eax = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01010900(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1010900); }
 let mut pc: u32 = 0x1010900;
 loop { match pc {
 0x1010900 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { cpu.sub16((cpu.eax as u16), (cpu.edx as u16)); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x101090e; continue; }
  pc = 0x101090d; continue;
 }
 0x101090d => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x101090e => {
  { let v: u32 = cpu.edx; cpu.eax = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01010920(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1010920); }
 let mut pc: u32 = 0x1010920;
 loop { match pc {
 0x1010920 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { cpu.sub32(cpu.eax, cpu.edx); }
  if (cpu.sf == cpu.of) { pc = 0x101092d; continue; }
  pc = 0x101092c; continue;
 }
 0x101092c => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x101092d => {
  { let v: u32 = cpu.edx; cpu.eax = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01010930(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1010930); }
 let mut pc: u32 = 0x1010930;
 loop { match pc {
 0x1010930 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { cpu.sub32(cpu.eax, cpu.edx); }
  if (cpu.sf == cpu.of) { pc = 0x101093d; continue; }
  pc = 0x101093c; continue;
 }
 0x101093c => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x101093d => {
  { let v: u32 = cpu.edx; cpu.eax = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01010940(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1010940); }
 let mut pc: u32 = 0x1010940;
 loop { match pc {
 0x1010940 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { cpu.sub16((cpu.eax as u16), (cpu.edx as u16)); }
  if (cpu.sf == cpu.of) { pc = 0x101094e; continue; }
  pc = 0x101094d; continue;
 }
 0x101094d => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x101094e => {
  { let v: u32 = cpu.edx; cpu.eax = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01010960(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1010960); }
 let mut pc: u32 = 0x1010960;
 loop { match pc {
 0x1010960 => {
  { let v: u32 = cpu.r32(0x1u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 24u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x101096d; continue; }
  pc = 0x101096b; continue;
 }
 0x101096b => {
  { let v: u32 = cpu.neg32(cpu.eax); cpu.eax = v; }
  pc = 0x101096d; continue;
 }
 0x101096d => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01010990(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1010990); }
 let mut pc: u32 = 0x1010990;
 loop { match pc {
 0x1010990 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x101099a; continue; }
  pc = 0x1010998; continue;
 }
 0x1010998 => {
  { let v: u32 = cpu.neg32(cpu.eax); cpu.eax = v; }
  pc = 0x101099a; continue;
 }
 0x101099a => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_010109a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x10109a0); }
 let mut pc: u32 = 0x10109a0;
 loop { match pc {
 0x10109a0 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_010109b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x10109b0); }
 let mut pc: u32 = 0x10109b0;
 loop { match pc {
 0x10109b0 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { cpu.and8(cpu.r8(0xcu32.wrapping_add(cpu.esp)), 0x4u8); }
  if cpu.zf { pc = 0x10109d2; continue; }
  pc = 0x10109bc; continue;
 }
 0x10109bc => {
  { let v = 0x1175448u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x10109c7); f_01106fa4(cpu); if cpu.returned_to != 0x10109c7 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x10109d0); f_0110704c(cpu); if cpu.returned_to != 0x10109d0 { return; }
  pc = 0x10109ee; continue;
 }
 0x10109d2 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x10109da); f_01065b04(cpu); if cpu.returned_to != 0x10109da { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u8 = cpu.r8(0xcu32.wrapping_add(cpu.esp)); Cpu::set_low8(&mut cpu.edx, v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { cpu.and8((cpu.edx as u8), 0x2u8); }
  if cpu.zf { pc = 0x10109f1; continue; }
  pc = 0x10109e8; continue;
 }
 0x10109e8 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x10109ee); f_01107038(cpu); if cpu.returned_to != 0x10109ee { return; }
  pc = 0x10109ee; continue;
 }
 0x10109ee => {
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  pc = 0x10109f1; continue;
 }
 0x10109f1 => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01010a00(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1010a00); }
 let mut pc: u32 = 0x1010a00;
 loop { match pc {
 0x1010a00 => {
  { let v: u32 = cpu.r32(0x1206a7cu32); cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x1010a13; continue; }
  pc = 0x1010a0a; continue;
 }
 0x1010a0a => {
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x1010a10); f_01106d94(cpu); if cpu.returned_to != 0x1010a10 { return; }
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  pc = 0x1010a13; continue;
 }
 0x1010a13 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01010a20(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1010a20); }
 let mut pc: u32 = 0x1010a20;
 loop { match pc {
 0x1010a20 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1010a2d); f_010634ec(cpu); if cpu.returned_to != 0x1010a2d { return; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01010a40(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1010a40); }
 let mut pc: u32 = 0x1010a40;
 loop { match pc {
 0x1010a40 => {
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x78u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x1010a4e); f_01106998(cpu); if cpu.returned_to != 0x1010a4e { return; }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01010a60(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1010a60); }
 let mut pc: u32 = 0x1010a60;
 loop { match pc {
 0x1010a60 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x1010a6c); f_011069e7(cpu); if cpu.returned_to != 0x1010a6c { return; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01010a70(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1010a70); }
 let mut pc: u32 = 0x1010a70;
 loop { match pc {
 0x1010a70 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.imul2_32(cpu.eax, cpu.r32(0x2cu32.wrapping_add(cpu.esp))); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.edx; cpu.edi = v; }
  cpu.push(0x1010a93); f_01106880(cpu); if cpu.returned_to != 0x1010a93 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1010a9c); f_010cf910(cpu); if cpu.returned_to != 0x1010a9c { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1010bde; continue; }
  pc = 0x1010aa7; continue;
 }
 0x1010aa7 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1010aaf); f_010cf70c(cpu); if cpu.returned_to != 0x1010aaf { return; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1010abc); f_010cfb4c(cpu); if cpu.returned_to != 0x1010abc { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ebp = v; }
  cpu.push(0x1010ac7); f_01106fe8(cpu); if cpu.returned_to != 0x1010ac7 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ebp.wrapping_mul(1)); cpu.esi = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  { let v = cpu.ebp; cpu.push(v); }
  cpu.push(0x1010adf); f_010cf7fc(cpu); if cpu.returned_to != 0x1010adf { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v = cpu.ebp; cpu.push(v); }
  cpu.push(0x1010ae8); f_010cf7b0(cpu); if cpu.returned_to != 0x1010ae8 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.ebx; cpu.edx = v; }
  pc = 0x1010aed; continue;
 }
 0x1010aed => {
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.edx)) as i8 as i32 as u32; cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0xdu32); }
  if cpu.zf { pc = 0x1010aff; continue; }
  pc = 0x1010af5; continue;
 }
 0x1010af5 => {
  { cpu.sub32(cpu.edx, cpu.esi); }
  if !cpu.cf { pc = 0x1010aff; continue; }
  pc = 0x1010af9; continue;
 }
 0x1010af9 => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.edx)), 0x2cu8); }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  cpu.poll(); pc = 0x1010aed; continue;
 }
 0x1010aff => {
  { let v: u32 = cpu.edx.wrapping_add(0x2u32); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.esi); }
  if !cpu.cf { pc = 0x1010bd1; continue; }
  pc = 0x1010b0a; continue;
 }
 0x1010b0a => {
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x1010b32; continue; }
  pc = 0x1010b18; continue;
 }
 0x1010b18 => {
  pc = 0x1010bd1; continue;
 }
 0x1010b1d => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.ebp, cpu.ebx); }
  if (cpu.sf == cpu.of) { pc = 0x1010bd1; continue; }
  pc = 0x1010b32; continue;
 }
 0x1010b32 => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.edx)), 0x2cu8); }
  if cpu.zf { pc = 0x1010b3e; continue; }
  pc = 0x1010b37; continue;
 }
 0x1010b37 => {
  { cpu.sub32(cpu.edx, cpu.esi); }
  if !cpu.cf { pc = 0x1010b3e; continue; }
  pc = 0x1010b3b; continue;
 }
 0x1010b3b => {
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  cpu.poll(); pc = 0x1010b32; continue;
 }
 0x1010b3e => {
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x1010b5d; continue; }
  pc = 0x1010b48; continue;
 }
 0x1010b48 => {
  pc = 0x1010bb9; continue;
 }
 0x1010b4d => {
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { cpu.sub32(cpu.ebp, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x1010bb9; continue; }
  pc = 0x1010b5d; continue;
 }
 0x1010b5d => {
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.esi); }
  if !cpu.cf { pc = 0x1010bd1; continue; }
  pc = 0x1010b66; continue;
 }
 0x1010b66 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edx)); Cpu::set_low8(&mut cpu.ecx, v); }
  { let v: u32 = cpu.edx; cpu.ebx = v; }
  { cpu.sub8((cpu.ecx as u8), 0x2cu8); }
  if cpu.zf { pc = 0x1010b84; continue; }
  pc = 0x1010b6f; continue;
 }
 0x1010b6f => {
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.ebx)) as i8 as i32 as u32; cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0xdu32); }
  if cpu.zf { pc = 0x1010b84; continue; }
  pc = 0x1010b77; continue;
 }
 0x1010b77 => {
  { cpu.sub32(cpu.ebx, cpu.esi); }
  if !cpu.cf { pc = 0x1010b84; continue; }
  pc = 0x1010b7b; continue;
 }
 0x1010b7b => {
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.ebx)); Cpu::set_high8(&mut cpu.ecx, v); }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { cpu.sub8(((cpu.ecx >> 8) as u8), 0x2cu8); }
  if !cpu.zf { cpu.poll(); pc = 0x1010b6f; continue; }
  pc = 0x1010b84; continue;
 }
 0x1010b84 => {
  { cpu.sub32(cpu.ebx, cpu.esi); }
  if !cpu.cf { pc = 0x1010bd1; continue; }
  pc = 0x1010b88; continue;
 }
 0x1010b88 => {
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.ebx)) as i8 as i32 as u32; cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0xdu32); }
  if !cpu.zf { pc = 0x1010ba3; continue; }
  pc = 0x1010b90; continue;
 }
 0x1010b90 => {
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if cpu.zf { pc = 0x1010ba3; continue; }
  pc = 0x1010b9b; continue;
 }
 0x1010b9b => {
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  { let v: u32 = cpu.ebp.wrapping_sub(cpu.eax); cpu.ebp = v; }
  { let v: u32 = cpu.edi.wrapping_add(cpu.ebp); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  pc = 0x1010ba3; continue;
 }
 0x1010ba3 => {
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edx)); Cpu::set_low8(&mut cpu.eax, v); }
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if cpu.zf { pc = 0x1010bb5; continue; }
  pc = 0x1010bac; continue;
 }
 0x1010bac => {
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x1010bb2); f_011070b0(cpu); if cpu.returned_to != 0x1010bb2 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x1010bb5; continue;
 }
 0x1010bb5 => {
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  cpu.poll(); pc = 0x1010b4d; continue;
 }
 0x1010bb9 => {
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.edx)) as i8 as i32 as u32; cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0xau32); }
  if cpu.zf { pc = 0x1010bc8; continue; }
  pc = 0x1010bc1; continue;
 }
 0x1010bc1 => {
  { cpu.sub32(cpu.edx, cpu.esi); }
  if !cpu.cf { pc = 0x1010bc8; continue; }
  pc = 0x1010bc5; continue;
 }
 0x1010bc5 => {
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  cpu.poll(); pc = 0x1010bb9; continue;
 }
 0x1010bc8 => {
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.esi); }
  if cpu.cf { cpu.poll(); pc = 0x1010b1d; continue; }
  pc = 0x1010bd1; continue;
 }
 0x1010bd1 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1010bdb); f_0110704c(cpu); if cpu.returned_to != 0x1010bdb { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x1010bde; continue;
 }
 0x1010bde => {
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
pub fn f_01010be8(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x1010be8); } r_01010be8(cpu, 0x1010be8); }
pub fn f_01010d34(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x1010d34); } r_01010be8(cpu, 0x1010d34); }
fn r_01010be8(cpu: &mut Cpu, start: u32) {
 let mut pc: u32 = start;
 loop { match pc {
 0x1010be8 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x110u32); cpu.esp = v; }
  { let v: u32 = cpu.ebp.wrapping_sub(0x18eu32); cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x1a2u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x1a6u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = 0x2078u32.wrapping_add(cpu.ebx); cpu.edi = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.edx; cpu.esi = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x4u32.wrapping_add(cpu.ebx), v); }
  { let v = cpu.edi; cpu.push(v); }
  pc = 0x1010c1c; continue;
 }
 0x1010c1c => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { cpu.sub8((cpu.eax as u8), 0x0u8); }
  if cpu.zf { pc = 0x1010c34; continue; }
  pc = 0x1010c24; continue;
 }
 0x1010c24 => {
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.esi)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.esi.wrapping_add(0x2u32); cpu.esi = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x1u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x2u32); cpu.edi = v; }
  { cpu.sub8((cpu.eax as u8), 0x0u8); }
  if !cpu.zf { cpu.poll(); pc = 0x1010c1c; continue; }
  pc = 0x1010c34; continue;
 }
 0x1010c34 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x1170004u32; cpu.push(v); }
  { let v: u32 = 0x7eu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x0u32; cpu.w32(0x2088u32.wrapping_add(cpu.ebx), v); }
  cpu.push(0x1010c4e); f_01107134(cpu); if cpu.returned_to != 0x1010c4e { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x20u32; cpu.push(v); }
  { let v: u32 = 0x8u32.wrapping_add(cpu.ebx); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u8 = 0x17u8; cpu.w8(0x28u32.wrapping_add(cpu.ebx), v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = 0x7eu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u8 = 0x22u8; cpu.w8(0x2acu32.wrapping_add(cpu.ebx), v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u8 = 0x4cu8; cpu.w8(0x55eu32.wrapping_add(cpu.ebx), v); }
  { let v = 0x1170011u32; cpu.push(v); }
  { let v: u8 = 0x5cu8; cpu.w8(0xc2au32.wrapping_add(cpu.ebx), v); }
  cpu.push(0x1010c82); f_0101804c(cpu); if cpu.returned_to != 0x1010c82 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1010c8b); f_01010a70(cpu); if cpu.returned_to != 0x1010c8b { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v = 0xeu32; cpu.push(v); }
  { let v = 0x2eu32; cpu.push(v); }
  { let v: u32 = 0x28u32.wrapping_add(cpu.ebx); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = 0x7eu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x117001au32; cpu.push(v); }
  cpu.push(0x1010ca6); f_0101804c(cpu); if cpu.returned_to != 0x1010ca6 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1010caf); f_01010a70(cpu); if cpu.returned_to != 0x1010caf { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v = 0xfu32; cpu.push(v); }
  { let v = 0x2eu32; cpu.push(v); }
  { let v: u32 = 0x2acu32.wrapping_add(cpu.ebx); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = 0x7eu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1170024u32; cpu.push(v); }
  cpu.push(0x1010ccd); f_0101804c(cpu); if cpu.returned_to != 0x1010ccd { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1010cd6); f_01010a70(cpu); if cpu.returned_to != 0x1010cd6 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v = 0x1eu32; cpu.push(v); }
  { let v = 0x3au32; cpu.push(v); }
  { let v: u32 = 0x55eu32.wrapping_add(cpu.ebx); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = 0x7eu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1170030u32; cpu.push(v); }
  cpu.push(0x1010cf4); f_0101804c(cpu); if cpu.returned_to != 0x1010cf4 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1010cfd); f_01010a70(cpu); if cpu.returned_to != 0x1010cfd { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v = 0x71u32; cpu.push(v); }
  { let v = 0x2eu32; cpu.push(v); }
  { let v: u32 = 0xc2au32.wrapping_add(cpu.ebx); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = 0x7eu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x117003du32; cpu.push(v); }
  cpu.push(0x1010d1b); f_0101804c(cpu); if cpu.returned_to != 0x1010d1b { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1010d24); f_01010a70(cpu); if cpu.returned_to != 0x1010d24 { return; }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = 0x18eu32.wrapping_add(cpu.ebp); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  pc = 0x1010d31; continue;
 }
 0x1010d31 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1010d34 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xdu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.sar32(cpu.edx, 24u32); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 4u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x4u32); cpu.edx = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  pc = 0x1010d6a; continue;
 }
 0x1010d57 => {
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x1010d60; continue; }
  pc = 0x1010d5b; continue;
 }
 0x1010d5b => {
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x1010d62; continue;
 }
 0x1010d60 => {
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x1010d62; continue;
 }
 0x1010d62 => {
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub32(cpu.ecx, 0x1eu32); }
  if (cpu.sf == cpu.of) { cpu.poll(); pc = 0x1010d31; continue; }
  pc = 0x1010d6a; continue;
 }
 0x1010d6a => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.edx)), 0x0u8); }
  if cpu.zf { cpu.poll(); pc = 0x1010d62; continue; }
  pc = 0x1010d6f; continue;
 }
 0x1010d6f => {
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.edx)) as i8 as i32 as u32; cpu.esi = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); Cpu::set_low8(&mut cpu.ebx, v); }
  { let v: u32 = cpu.ebx.wrapping_add(cpu.esi); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, 0xffu32); }
  if (cpu.zf || cpu.sf != cpu.of) { cpu.poll(); pc = 0x1010d57; continue; }
  pc = 0x1010d80; continue;
 }
 0x1010d80 => {
  { let v: u8 = 0xffu8; cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  cpu.poll(); pc = 0x1010d62; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01010d88(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x1010d88); } r_01010d88(cpu, 0x1010d88); }
pub fn f_01010e19(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x1010e19); } r_01010d88(cpu, 0x1010e19); }
fn r_01010d88(cpu: &mut Cpu, start: u32) {
 let mut pc: u32 = start;
 loop { match pc {
 0x1010d88 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x44u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x60u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v = 0x38u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = 0x8u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.flat_ds(0x1010d9c); cpu.push(0x1010da1); f_01106880(cpu); if cpu.returned_to != 0x1010da1 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v = 0x38u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x119714cu32; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ebp = v; }
  cpu.flat_ds(0x1010daf); cpu.push(0x1010db4); f_01106880(cpu); if cpu.returned_to != 0x1010db4 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.ebx.wrapping_add(0x1eu32); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x58u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x38u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esi.wrapping_add(0x28u32); cpu.esi = v; }
  pc = 0x1010dd0; continue;
 }
 0x1010dc7 => {
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { cpu.sub32(cpu.ebp, cpu.edx); }
  if cpu.zf { pc = 0x1010e29; continue; }
  pc = 0x1010dd0; continue;
 }
 0x1010dd0 => {
  { let v: u32 = cpu.esp; cpu.edx = v; }
  { let v: u32 = 0xffu32; cpu.ebx = v; }
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.ebp)) as u32; cpu.edi = v; }
  { let v: u32 = 0x119714cu32; cpu.eax = v; }
  { let v: u32 = cpu.ebx.wrapping_sub(cpu.edi); cpu.ebx = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x40u32.wrapping_add(cpu.esp), v); }
  pc = 0x1010e17; continue;
 }
 0x1010dea => {
  { cpu.sub32(cpu.ebx, 0xffffff9cu32); }
  if (cpu.sf == cpu.of) { pc = 0x1010e01; continue; }
  pc = 0x1010def; continue;
 }
 0x1010def => {
  { let v: u32 = cpu.shl32(cpu.ebx, 2u32); cpu.ebx = v; }
  { let v: u32 = cpu.ebx.wrapping_add(0x190u32); cpu.ebx = v; }
  { let v: u32 = cpu.imul2_32(cpu.ebx, cpu.edi); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.bases[3])).wrapping_add(cpu.ebx); cpu.w32(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.bases[3]), v); }
  { let v: u32 = cpu.inc32(cpu.r32(0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.bases[3]))); cpu.w32(0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.bases[3]), v); }
  pc = 0x1010e0a; continue;
 }
 0x1010e01 => {
  { let v: u32 = cpu.imul2_32(cpu.ebx, cpu.r32(0x40u32.wrapping_add(cpu.esp))); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.bases[3])).wrapping_sub(cpu.ebx); cpu.w32(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.bases[3]), v); }
  { let v: u32 = cpu.inc32(cpu.r32(0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.bases[3]))); cpu.w32(0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.bases[3]), v); }
  pc = 0x1010e0a; continue;
 }
 0x1010e0a => {
  { let v: u32 = cpu.edx.wrapping_add(0x4u32); cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { cpu.sub32(cpu.ecx, 0xeu32); }
  if (cpu.sf == cpu.of) { cpu.poll(); pc = 0x1010dc7; continue; }
  pc = 0x1010e17; continue;
 }
 0x1010e17 => {
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.bases[3])) as i8 as i32 as u32; cpu.ebx = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { cpu.poll(); pc = 0x1010e0a; continue; }
  pc = 0x1010e1e; continue;
 }
 0x1010e19 => {
  { cpu.push(cpu.segments[3] as u32); }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { cpu.poll(); pc = 0x1010e0a; continue; }
  pc = 0x1010e1e; continue;
 }
 0x1010e1e => {
  if (cpu.zf || cpu.sf != cpu.of) { cpu.poll(); pc = 0x1010dea; continue; }
  pc = 0x1010e20; continue;
 }
 0x1010e20 => {
  { let v: u32 = cpu.imul2_32(cpu.ebx, cpu.edi); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.bases[3])).wrapping_add(cpu.ebx); cpu.w32(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.bases[3]), v); }
  { let v: u32 = cpu.inc32(cpu.r32(0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.bases[3]))); cpu.w32(0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.bases[3]), v); }
  cpu.poll(); pc = 0x1010e0a; continue;
 }
 0x1010e29 => {
  { let v: u32 = 0x119714cu32; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x59u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x58u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.esp; cpu.edi = v; }
  { let v: u32 = cpu.sar32(cpu.edx, 24u32); cpu.edx = v; }
  { let v: u32 = cpu.ebx.wrapping_add(0x1e8u32); cpu.ebx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edx.wrapping_mul(8)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x3cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax.wrapping_add(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.esi ^ cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.ebx.wrapping_add(cpu.eax); cpu.ebx = v; }
  pc = 0x1010e8f; continue;
 }
 0x1010e58 => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.ebx).wrapping_add(cpu.bases[3])), 0x0u8); }
  if cpu.zf { pc = 0x1010e67; continue; }
  pc = 0x1010e5d; continue;
 }
 0x1010e5d => {
  { let v: u32 = cpu.shl32(cpu.eax, 7u32); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ebp.wrapping_mul(1)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.bases[3]), v); }
  { let v: u32 = cpu.inc32(cpu.r32(0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.bases[3]))); cpu.w32(0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.bases[3]), v); }
  pc = 0x1010e67; continue;
 }
 0x1010e67 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.bases[3])); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.bases[3])); cpu.ebp = v; }
  { let v: u32 = cpu.sar32(cpu.edx, 31u32); cpu.edx = v; }
  { let v = cpu.ebp; cpu.idiv32(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.bases[3]), v); }
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.bases[3])); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.r32(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.bases[3]))); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1010e82; continue; }
  pc = 0x1010e7e; continue;
 }
 0x1010e7e => {
  { let v: u32 = cpu.ecx; cpu.w32(0x3cu32.wrapping_add(cpu.esp), v); }
  pc = 0x1010e82; continue;
 }
 0x1010e82 => {
  { let v: u32 = cpu.ecx.wrapping_add(0x4u32); cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_add(0x4u32); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { cpu.sub32(cpu.esi, 0xeu32); }
  if (cpu.sf == cpu.of) { pc = 0x1010ea5; continue; }
  pc = 0x1010e8f; continue;
 }
 0x1010e8f => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.bases[3])); cpu.ebp = v; }
  { cpu.and32(cpu.ebp, cpu.ebp); }
  if cpu.zf { cpu.poll(); pc = 0x1010e82; continue; }
  pc = 0x1010e95; continue;
 }
 0x1010e95 => {
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.ebx).wrapping_add(cpu.bases[3])) as i8 as i32 as u32; cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0xffffff81u32); }
  if !cpu.zf { cpu.poll(); pc = 0x1010e58; continue; }
  pc = 0x1010e9d; continue;
 }
 0x1010e9d => {
  { let v: u32 = 0xffffd8f1u32; cpu.w32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.bases[3]), v); }
  cpu.poll(); pc = 0x1010e82; continue;
 }
 0x1010ea5 => {
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_sub(0x119714cu32); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.edx, 31u32); cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.edx, 2u32); cpu.edx = v; }
  { let v: u32 = cpu.sbb32(cpu.eax, cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 2u32); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x44u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.flat_ds(0x1010ec3); cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01010ec4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1010ec4); }
 let mut pc: u32 = 0x1010ec4;
 loop { match pc {
 0x1010ec4 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x48u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x64u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v = 0x3cu32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = 0x8u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1010edd); f_01106880(cpu); if cpu.returned_to != 0x1010edd { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v = 0x3cu32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x1197110u32; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ebp = v; }
  cpu.push(0x1010ef0); f_01106880(cpu); if cpu.returned_to != 0x1010ef0 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.ebx.wrapping_add(0x1eu32); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x5cu32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x3cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esi.wrapping_add(0x2acu32); cpu.esi = v; }
  pc = 0x1010f0f; continue;
 }
 0x1010f06 => {
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { cpu.sub32(cpu.ebp, cpu.edx); }
  if cpu.zf { pc = 0x1010f68; continue; }
  pc = 0x1010f0f; continue;
 }
 0x1010f0f => {
  { let v: u32 = cpu.esp; cpu.edx = v; }
  { let v: u32 = 0xffu32; cpu.ebx = v; }
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.ebp)) as u32; cpu.edi = v; }
  { let v: u32 = 0x1197110u32; cpu.eax = v; }
  { let v: u32 = cpu.ebx.wrapping_sub(cpu.edi); cpu.ebx = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x44u32.wrapping_add(cpu.esp), v); }
  pc = 0x1010f56; continue;
 }
 0x1010f29 => {
  { cpu.sub32(cpu.ebx, 0xffffff9cu32); }
  if (cpu.sf == cpu.of) { pc = 0x1010f40; continue; }
  pc = 0x1010f2e; continue;
 }
 0x1010f2e => {
  { let v: u32 = cpu.shl32(cpu.ebx, 2u32); cpu.ebx = v; }
  { let v: u32 = cpu.ebx.wrapping_add(0x190u32); cpu.ebx = v; }
  { let v: u32 = cpu.imul2_32(cpu.ebx, cpu.edi); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)).wrapping_add(cpu.ebx); cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.inc32(cpu.r32(0x0u32.wrapping_add(cpu.edx))); cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  pc = 0x1010f49; continue;
 }
 0x1010f40 => {
  { let v: u32 = cpu.imul2_32(cpu.ebx, cpu.r32(0x44u32.wrapping_add(cpu.esp))); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)).wrapping_sub(cpu.ebx); cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.inc32(cpu.r32(0x0u32.wrapping_add(cpu.edx))); cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  pc = 0x1010f49; continue;
 }
 0x1010f49 => {
  { let v: u32 = cpu.edx.wrapping_add(0x4u32); cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { cpu.sub32(cpu.ecx, 0xfu32); }
  if (cpu.sf == cpu.of) { cpu.poll(); pc = 0x1010f06; continue; }
  pc = 0x1010f56; continue;
 }
 0x1010f56 => {
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.esi)) as i8 as i32 as u32; cpu.ebx = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { cpu.poll(); pc = 0x1010f49; continue; }
  pc = 0x1010f5d; continue;
 }
 0x1010f5d => {
  if (cpu.zf || cpu.sf != cpu.of) { cpu.poll(); pc = 0x1010f29; continue; }
  pc = 0x1010f5f; continue;
 }
 0x1010f5f => {
  { let v: u32 = cpu.imul2_32(cpu.ebx, cpu.edi); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)).wrapping_add(cpu.ebx); cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.inc32(cpu.r32(0x0u32.wrapping_add(cpu.edx))); cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  cpu.poll(); pc = 0x1010f49; continue;
 }
 0x1010f68 => {
  { let v: u32 = 0x1197110u32; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x5du32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x5cu32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.esp; cpu.edi = v; }
  { let v: u32 = cpu.sar32(cpu.edx, 24u32); cpu.edx = v; }
  { let v: u32 = cpu.ebx.wrapping_add(0x48cu32); cpu.ebx = v; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 4u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x40u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.esi ^ cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.ebx.wrapping_add(cpu.eax); cpu.ebx = v; }
  pc = 0x1010fca; continue;
 }
 0x1010f93 => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.ebx)), 0x0u8); }
  if cpu.zf { pc = 0x1010fa2; continue; }
  pc = 0x1010f98; continue;
 }
 0x1010f98 => {
  { let v: u32 = cpu.shl32(cpu.eax, 7u32); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ebp.wrapping_mul(1)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.inc32(cpu.r32(0x0u32.wrapping_add(cpu.edi))); cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  pc = 0x1010fa2; continue;
 }
 0x1010fa2 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ebp = v; }
  { let v: u32 = cpu.sar32(cpu.edx, 31u32); cpu.edx = v; }
  { let v = cpu.ebp; cpu.idiv32(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x40u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.r32(0x0u32.wrapping_add(cpu.eax))); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1010fbd; continue; }
  pc = 0x1010fb9; continue;
 }
 0x1010fb9 => {
  { let v: u32 = cpu.ecx; cpu.w32(0x40u32.wrapping_add(cpu.esp), v); }
  pc = 0x1010fbd; continue;
 }
 0x1010fbd => {
  { let v: u32 = cpu.ecx.wrapping_add(0x4u32); cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_add(0x4u32); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { cpu.sub32(cpu.esi, 0xfu32); }
  if (cpu.sf == cpu.of) { pc = 0x1010fe0; continue; }
  pc = 0x1010fca; continue;
 }
 0x1010fca => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.ebp = v; }
  { cpu.and32(cpu.ebp, cpu.ebp); }
  if cpu.zf { cpu.poll(); pc = 0x1010fbd; continue; }
  pc = 0x1010fd0; continue;
 }
 0x1010fd0 => {
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.ebx)) as i8 as i32 as u32; cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0xffffff81u32); }
  if !cpu.zf { cpu.poll(); pc = 0x1010f93; continue; }
  pc = 0x1010fd8; continue;
 }
 0x1010fd8 => {
  { let v: u32 = 0xffffd8f1u32; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  cpu.poll(); pc = 0x1010fbd; continue;
 }
 0x1010fe0 => {
  { let v: u32 = cpu.r32(0x40u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_sub(0x1197110u32); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.edx, 31u32); cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.edx, 2u32); cpu.edx = v; }
  { let v: u32 = cpu.sbb32(cpu.eax, cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 2u32); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x48u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01011000(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x1011000); } r_01011000(cpu, 0x1011000); }
pub fn f_0101113b(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x101113b); } r_01011000(cpu, 0x101113b); }
pub fn f_0101117c(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x101117c); } r_01011000(cpu, 0x101117c); }
pub fn f_010111a0(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x10111a0); } r_01011000(cpu, 0x10111a0); }
pub fn f_010111d0(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x10111d0); } r_01011000(cpu, 0x10111d0); }
fn r_01011000(cpu: &mut Cpu, start: u32) {
 let mut pc: u32 = start;
 loop { match pc {
 0x1011000 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x1ccu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x1e8u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v = 0x1c4u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = 0x8u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1011022); f_01106880(cpu); if cpu.returned_to != 0x1011022 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v = 0x1c4u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x1197184u32; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ebp = v; }
  { let v: u32 = cpu.ebx.wrapping_add(0x1eu32); cpu.ebx = v; }
  cpu.push(0x101103b); f_01106880(cpu); if cpu.returned_to != 0x101103b { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u8 = ((cpu.eax >> 8) as u8) ^ ((cpu.eax >> 8) as u8); Cpu::set_high8(&mut cpu.eax, v); }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x1e0u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u8 = ((cpu.eax >> 8) as u8); cpu.w8(0x11973b9u32, v); }
  { let v: u32 = cpu.edx; cpu.w32(0x11973bcu32, v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x1c4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esi.wrapping_add(0xc2au32); cpu.esi = v; }
  pc = 0x1011070; continue;
 }
 0x1011064 => {
  { let v: u32 = cpu.r32(0x1c4u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { cpu.sub32(cpu.ebp, cpu.ebx); }
  if cpu.zf { pc = 0x10110cf; continue; }
  pc = 0x1011070; continue;
 }
 0x1011070 => {
  { let v: u32 = cpu.esp; cpu.eax = v; }
  { let v: u32 = 0xffu32; cpu.ebx = v; }
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.ebp)) as u32; cpu.edi = v; }
  { let v: u32 = 0x1197184u32; cpu.edx = v; }
  { let v: u32 = cpu.ebx.wrapping_sub(cpu.edi); cpu.ebx = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x1c8u32.wrapping_add(cpu.esp), v); }
  pc = 0x10110bd; continue;
 }
 0x101108d => {
  { cpu.sub32(cpu.ebx, 0xffffff9cu32); }
  if (cpu.sf == cpu.of) { pc = 0x10110a4; continue; }
  pc = 0x1011092; continue;
 }
 0x1011092 => {
  { let v: u32 = cpu.shl32(cpu.ebx, 2u32); cpu.ebx = v; }
  { let v: u32 = cpu.ebx.wrapping_add(0x190u32); cpu.ebx = v; }
  { let v: u32 = cpu.imul2_32(cpu.ebx, cpu.edi); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)).wrapping_add(cpu.ebx); cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.inc32(cpu.r32(0x0u32.wrapping_add(cpu.eax))); cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x10110b0; continue;
 }
 0x10110a4 => {
  { let v: u32 = cpu.imul2_32(cpu.ebx, cpu.r32(0x1c8u32.wrapping_add(cpu.esp))); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)).wrapping_sub(cpu.ebx); cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.inc32(cpu.r32(0x0u32.wrapping_add(cpu.eax))); cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x10110b0; continue;
 }
 0x10110b0 => {
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x4u32); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { cpu.sub32(cpu.ecx, 0x71u32); }
  if (cpu.sf == cpu.of) { cpu.poll(); pc = 0x1011064; continue; }
  pc = 0x10110bd; continue;
 }
 0x10110bd => {
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.esi)) as i8 as i32 as u32; cpu.ebx = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { cpu.poll(); pc = 0x10110b0; continue; }
  pc = 0x10110c4; continue;
 }
 0x10110c4 => {
  if (cpu.zf || cpu.sf != cpu.of) { cpu.poll(); pc = 0x101108d; continue; }
  pc = 0x10110c6; continue;
 }
 0x10110c6 => {
  { let v: u32 = cpu.imul2_32(cpu.ebx, cpu.edi); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)).wrapping_add(cpu.ebx); cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.inc32(cpu.r32(0x0u32.wrapping_add(cpu.eax))); cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  cpu.poll(); pc = 0x10110b0; continue;
 }
 0x10110cf => {
  { let v: u32 = cpu.r32(0x1e1u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.sar32(cpu.edx, 24u32); cpu.edx = v; }
  { let v: u32 = 0x1197184u32; cpu.edi = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edx.wrapping_mul(8)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x1e0u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.esp; cpu.ebx = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 4u32); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x1a4au32); cpu.esi = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.eax); cpu.esi = v; }
  pc = 0x1011152; continue;
 }
 0x1011101 => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.esi)), 0x0u8); }
  if cpu.zf { pc = 0x1011110; continue; }
  pc = 0x1011106; continue;
 }
 0x1011106 => {
  { let v: u32 = cpu.shl32(cpu.eax, 7u32); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ebp.wrapping_mul(1)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.inc32(cpu.r32(0x0u32.wrapping_add(cpu.ebx))); cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  pc = 0x1011110; continue;
 }
 0x1011110 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ebp = v; }
  { let v: u32 = cpu.sar32(cpu.edx, 31u32); cpu.edx = v; }
  { let v = cpu.ebp; cpu.idiv32(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1011145; continue; }
  pc = 0x1011121; continue;
 }
 0x1011121 => {
  { cpu.sub32(cpu.eax, cpu.r32(0x11973bcu32)); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x101112e; continue; }
  pc = 0x1011129; continue;
 }
 0x1011129 => {
  { let v: u32 = cpu.eax; cpu.w32(0x11973bcu32, v); }
  pc = 0x101112e; continue;
 }
 0x101112e => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x11973b9u32); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u8 = (cpu.eax as u8); Cpu::set_high8(&mut cpu.edx, v); }
  { let v: u8 = cpu.inc8(((cpu.edx >> 8) as u8)); Cpu::set_high8(&mut cpu.edx, v); }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x1197348u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = ((cpu.edx >> 8) as u8); cpu.w8(0x11973b9u32, v); }
  pc = 0x1011145; continue;
 }
 0x101113b => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if !cpu.cf { pc = 0x1011157; continue; }
  pc = 0x101113e; continue;
 }
 0x101113e => {
  { let v: u32 = cpu.r32(0x1973b935u32.wrapping_add(cpu.eax)).wrapping_add(cpu.ecx); cpu.w32(0x1973b935u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0xc38304c7u32.wrapping_add(cpu.ebx)).wrapping_add(cpu.eax); cpu.w32(0xc38304c7u32.wrapping_add(cpu.ebx), v); }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x41u8); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { cpu.sub32(cpu.ecx, 0x71u32); }
  if (cpu.sf == cpu.of) { pc = 0x1011168; continue; }
  pc = 0x1011152; continue;
 }
 0x1011145 => {
  { let v: u32 = cpu.edi.wrapping_add(0x4u32); cpu.edi = v; }
  { let v: u32 = cpu.ebx.wrapping_add(0x4u32); cpu.ebx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { cpu.sub32(cpu.ecx, 0x71u32); }
  if (cpu.sf == cpu.of) { pc = 0x1011168; continue; }
  pc = 0x1011152; continue;
 }
 0x1011152 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ebp = v; }
  { cpu.and32(cpu.ebp, cpu.ebp); }
  if cpu.zf { cpu.poll(); pc = 0x1011145; continue; }
  pc = 0x1011158; continue;
 }
 0x1011157 => {
  { let v: u32 = cpu.port_in((cpu.edx as u16), 4) as u32; cpu.eax = v; }
  pc = 0x1011158; continue;
 }
 0x1011158 => {
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.esi)) as i8 as i32 as u32; cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0xffffff81u32); }
  if !cpu.zf { cpu.poll(); pc = 0x1011101; continue; }
  pc = 0x1011160; continue;
 }
 0x1011160 => {
  { let v: u32 = 0xffffd8f1u32; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  cpu.poll(); pc = 0x1011145; continue;
 }
 0x1011168 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x11973b9u32); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x1ccu32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  pc = 0x1011177; continue;
 }
 0x1011177 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x101117c => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xdu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.sar32(cpu.edx, 24u32); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 4u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x55eu32); cpu.edx = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  pc = 0x10111a0; continue;
 }
 0x10111a0 => {
  pc = 0x10111b5; continue;
 }
 0x10111a2 => {
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x10111ab; continue; }
  pc = 0x10111a6; continue;
 }
 0x10111a6 => {
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x10111ad; continue;
 }
 0x10111ab => {
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x10111ad; continue;
 }
 0x10111ad => {
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub32(cpu.ecx, 0x1eu32); }
  if (cpu.sf == cpu.of) { cpu.poll(); pc = 0x1011177; continue; }
  pc = 0x10111b5; continue;
 }
 0x10111b5 => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.edx)), 0x0u8); }
  if cpu.zf { cpu.poll(); pc = 0x10111ad; continue; }
  pc = 0x10111ba; continue;
 }
 0x10111ba => {
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.edx)) as i8 as i32 as u32; cpu.esi = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); Cpu::set_low8(&mut cpu.ebx, v); }
  { let v: u32 = cpu.ebx.wrapping_add(cpu.esi); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, 0xffu32); }
  if (cpu.zf || cpu.sf != cpu.of) { cpu.poll(); pc = 0x10111a2; continue; }
  pc = 0x10111cb; continue;
 }
 0x10111cb => {
  { let v: u8 = 0xffu8; cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  cpu.poll(); pc = 0x10111ad; continue;
 }
 0x10111d0 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xdu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.sar32(cpu.edx, 24u32); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 4u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x66cu32); cpu.edx = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  pc = 0x101120d; continue;
 }
 0x10111f6 => {
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x10111ff; continue; }
  pc = 0x10111fa; continue;
 }
 0x10111fa => {
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x1011201; continue;
 }
 0x10111ff => {
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x1011201; continue;
 }
 0x1011201 => {
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub32(cpu.ecx, 0x1eu32); }
  if (cpu.sf == cpu.of) { cpu.poll(); pc = 0x1011177; continue; }
  pc = 0x101120d; continue;
 }
 0x101120d => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.edx)), 0x0u8); }
  if cpu.zf { cpu.poll(); pc = 0x1011201; continue; }
  pc = 0x1011212; continue;
 }
 0x1011212 => {
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.edx)) as i8 as i32 as u32; cpu.esi = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); Cpu::set_low8(&mut cpu.ebx, v); }
  { let v: u32 = cpu.ebx.wrapping_add(cpu.esi); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, 0xffu32); }
  if (cpu.zf || cpu.sf != cpu.of) { cpu.poll(); pc = 0x10111f6; continue; }
  pc = 0x1011223; continue;
 }
 0x1011223 => {
  { let v: u8 = 0xffu8; cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  cpu.poll(); pc = 0x1011201; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01011228(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1011228); }
 let mut pc: u32 = 0x1011228;
 loop { match pc {
 0x1011228 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x1a8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0101123c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x101123c); }
 let mut pc: u32 = 0x101123c;
 loop { match pc {
 0x101123c => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01011244(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x1011244); } r_01011244(cpu, 0x1011244); }
pub fn f_01011247(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x1011247); } r_01011244(cpu, 0x1011247); }
fn r_01011244(cpu: &mut Cpu, start: u32) {
 let mut pc: u32 = start;
 loop { match pc {
 0x1011244 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  pc = 0x1011247; continue;
 }
 0x1011247 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { cpu.sub8(cpu.r8(0x1a8u32.wrapping_add(cpu.edi)), 0x0u8); }
  if !cpu.zf { pc = 0x1011274; continue; }
  pc = 0x1011258; continue;
 }
 0x1011258 => {
  { let v = 0x1eu32; cpu.push(v); }
  { let v = 0xeu32; cpu.push(v); }
  { let v: u32 = 0x4u32.wrapping_add(cpu.edi); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1170048u32; cpu.push(v); }
  { let v: u8 = 0x1u8; cpu.w8(0x1a8u32.wrapping_add(cpu.edi), v); }
  cpu.push(0x1011271); f_01010a70(cpu); if cpu.returned_to != 0x1011271 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  pc = 0x1011274; continue;
 }
 0x1011274 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ebx = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x101129e; continue; }
  pc = 0x101127a; continue;
 }
 0x101127a => {
  { let v: u32 = 0x2078u32.wrapping_add(cpu.ebx); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1011287); f_01107167(cpu); if cpu.returned_to != 0x1011287 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u8 = (cpu.zf) as u8; Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.and32(cpu.eax, 0xffu32); cpu.eax = v; }
  if !cpu.zf { pc = 0x101129e; continue; }
  pc = 0x1011296; continue;
 }
 0x1011296 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { cpu.poll(); pc = 0x101127a; continue; }
  pc = 0x101129e; continue;
 }
 0x101129e => {
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if !cpu.zf { pc = 0x10112d3; continue; }
  pc = 0x10112a2; continue;
 }
 0x10112a2 => {
  { let v = 0x208cu32; cpu.push(v); }
  cpu.push(0x10112ac); f_01106fd0(cpu); if cpu.returned_to != 0x10112ac { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x10112bd; continue; }
  pc = 0x10112b3; continue;
 }
 0x10112b3 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x10112ba); f_01010be8(cpu); if cpu.returned_to != 0x10112ba { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x10112bd; continue;
 }
 0x10112bd => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x10112d1; continue; }
  pc = 0x10112c5; continue;
 }
 0x10112c5 => {
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x10112cc); f_01056dd0(cpu); if cpu.returned_to != 0x10112cc { return; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  pc = 0x10112d3; continue;
 }
 0x10112d1 => {
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  pc = 0x10112d3; continue;
 }
 0x10112d3 => {
  { let v: u32 = cpu.r32(0x2088u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x2088u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_010112e8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x10112e8); }
 let mut pc: u32 = 0x10112e8;
 loop { match pc {
 0x10112e8 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x2088u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x2088u32.wrapping_add(cpu.ebx), v); }
  if !cpu.zf { pc = 0x101131d; continue; }
  pc = 0x1011301; continue;
 }
 0x1011301 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edi = v; }
  { cpu.sub32(cpu.ebx, cpu.edi); }
  if !cpu.zf { pc = 0x101130b; continue; }
  pc = 0x1011307; continue;
 }
 0x1011307 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  pc = 0x101130b; continue;
 }
 0x101130b => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1011311); f_01056df0(cpu); if cpu.returned_to != 0x1011311 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x101131a); f_01107038(cpu); if cpu.returned_to != 0x101131a { return; }
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  pc = 0x101131d; continue;
 }
 0x101131d => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01011320(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1011320); }
 let mut pc: u32 = 0x1011320;
 loop { match pc {
 0x1011320 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u8 = cpu.r8(0xcu32.wrapping_add(cpu.esp)); Cpu::set_low8(&mut cpu.ecx, v); }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x1011352; continue; }
  pc = 0x101132f; continue;
 }
 0x101132f => {
  { let v: u32 = (cpu.ecx as u8) as i8 as i32 as u32; cpu.ebx = v; }
  pc = 0x1011332; continue;
 }
 0x1011332 => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.eax)); Cpu::set_low8(&mut cpu.edx, v); }
  { cpu.sub32(cpu.edx, cpu.ebx); }
  if (cpu.sf == cpu.of) { pc = 0x1011352; continue; }
  pc = 0x101133b; continue;
 }
 0x101133b => {
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x1011344; continue; }
  pc = 0x101133f; continue;
 }
 0x101133f => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0x0u8); }
  if !cpu.zf { pc = 0x1011348; continue; }
  pc = 0x1011344; continue;
 }
 0x1011344 => {
  { let v: u32 = cpu.xor32(cpu.edx, cpu.edx); cpu.edx = v; }
  pc = 0x101134e; continue;
 }
 0x1011348 => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); Cpu::set_low8(&mut cpu.edx, v); }
  { let v: u32 = cpu.add32(cpu.edx, cpu.eax); cpu.edx = v; }
  pc = 0x101134e; continue;
 }
 0x101134e => {
  { let v: u32 = cpu.edx; cpu.eax = v; }
  if !cpu.zf { cpu.poll(); pc = 0x1011332; continue; }
  pc = 0x1011352; continue;
 }
 0x1011352 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1011362; continue; }
  pc = 0x1011356; continue;
 }
 0x1011356 => {
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = (cpu.ecx as u8) as i8 as i32 as u32; cpu.edx = v; }
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.eax)); Cpu::set_low8(&mut cpu.ebx, v); }
  { cpu.sub32(cpu.ebx, cpu.edx); }
  if cpu.zf { pc = 0x1011364; continue; }
  pc = 0x1011362; continue;
 }
 0x1011362 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x1011364; continue;
 }
 0x1011364 => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01011370(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x1011370); } r_01011370(cpu, 0x1011370); }
pub fn f_01011374(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x1011374); } r_01011370(cpu, 0x1011374); }
pub fn f_010113f0(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x10113f0); } r_01011370(cpu, 0x10113f0); }
fn r_01011370(cpu: &mut Cpu, start: u32) {
 let mut pc: u32 = start;
 loop { match pc {
 0x1011370 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x144u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x150u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v = 0x8u32; cpu.push(v); }
  { let v: u32 = 0x140u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x101138f); f_010cf7fc(cpu); if cpu.returned_to != 0x101138f { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x13cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.shl32(cpu.edx, 3u32); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x10113a5); f_010cfbc8(cpu); if cpu.returned_to != 0x10113a5 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v = 0x118u32; cpu.push(v); }
  { let v: u32 = 0x4u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x10113b8); f_010cf7fc(cpu); if cpu.returned_to != 0x10113b8 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v = 0x24u32; cpu.push(v); }
  { let v: u32 = 0x11cu32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x10113cb); f_010cf7fc(cpu); if cpu.returned_to != 0x10113cb { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x110u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = cpu.edx.wrapping_sub(0x1cu32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x114u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.esi.wrapping_sub(0x24u32); cpu.esi = v; }
  cpu.push(0x10113ea); f_01106bbc(cpu); if cpu.returned_to != 0x10113ea { return; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x11973c0u32, v); }
  { let v: u16 = 0x228u16; cpu.w16(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.edx.wrapping_add(0x8u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x118u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0xfffffffau32.wrapping_add(cpu.edx), v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x124u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0xfffffffcu32.wrapping_add(cpu.edx), v); }
  cpu.push(0x101141a); f_010cf7fc(cpu); if cpu.returned_to != 0x101141a { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x144u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1011374 => {
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x150249cu32.wrapping_add(cpu.ebx)).wrapping_add((cpu.ecx as u8)); cpu.w8(0x150249cu32.wrapping_add(cpu.ebx), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v = 0x8u32; cpu.push(v); }
  { let v: u32 = 0x140u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x101138f); f_010cf7fc(cpu); if cpu.returned_to != 0x101138f { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x13cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.shl32(cpu.edx, 3u32); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x10113a5); f_010cfbc8(cpu); if cpu.returned_to != 0x10113a5 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v = 0x118u32; cpu.push(v); }
  { let v: u32 = 0x4u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x10113b8); f_010cf7fc(cpu); if cpu.returned_to != 0x10113b8 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v = 0x24u32; cpu.push(v); }
  { let v: u32 = 0x11cu32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x10113cb); f_010cf7fc(cpu); if cpu.returned_to != 0x10113cb { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x110u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = cpu.edx.wrapping_sub(0x1cu32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x114u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.esi.wrapping_sub(0x24u32); cpu.esi = v; }
  cpu.push(0x10113ea); f_01106bbc(cpu); if cpu.returned_to != 0x10113ea { return; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x11973c0u32, v); }
  { let v: u16 = 0x228u16; cpu.w16(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.edx.wrapping_add(0x8u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x118u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0xfffffffau32.wrapping_add(cpu.edx), v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x124u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0xfffffffcu32.wrapping_add(cpu.edx), v); }
  cpu.push(0x101141a); f_010cf7fc(cpu); if cpu.returned_to != 0x101141a { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x144u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x10113f0 => {
  { let v: u8 = cpu.shl8(cpu.r8(0x19u32.wrapping_add(cpu.ebx)), 1u32); cpu.w8(0x19u32.wrapping_add(cpu.ebx), v); }
  { let v: u16 = 0x228u16; cpu.w16(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.edx.wrapping_add(0x8u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x118u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0xfffffffau32.wrapping_add(cpu.edx), v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x124u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0xfffffffcu32.wrapping_add(cpu.edx), v); }
  cpu.push(0x101141a); f_010cf7fc(cpu); if cpu.returned_to != 0x101141a { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x144u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01011428(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1011428); }
 let mut pc: u32 = 0x1011428;
 loop { match pc {
 0x1011428 => {
  { let v: u32 = cpu.r32(0x11973c0u32); cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x1011443; continue; }
  pc = 0x1011432; continue;
 }
 0x1011432 => {
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x1011438); f_01106d94(cpu); if cpu.returned_to != 0x1011438 { return; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x11973c0u32, v); }
  pc = 0x1011443; continue;
 }
 0x1011443 => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01011444(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x1011444); } r_01011444(cpu, 0x1011444); }
pub fn f_01011515(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x1011515); } r_01011444(cpu, 0x1011515); }
fn r_01011444(cpu: &mut Cpu, start: u32) {
 let mut pc: u32 = start;
 loop { match pc {
 0x1011444 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x48u32); cpu.esp = v; }
  { let v: u32 = 0x11927f1u32; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x11927f5u32); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x34u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x11927fdu32); cpu.edx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(1)); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x40u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x5cu32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x1192801u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x1192805u32); cpu.ebp = v; }
  { let v: u32 = cpu.ebx.wrapping_sub(cpu.edx); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x5cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x38u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x11923f0u32); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.ebx, 16u32); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.ebp); cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 16u32); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.ebp = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 16u32); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.edx, 16u32); cpu.edx = v; }
  { let v = cpu.ebx; cpu.idiv32(v); }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x3cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x11923f0u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x11927f9u32); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.ebx, 16u32); cpu.ebx = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 16u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 16u32); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.edx, 16u32); cpu.edx = v; }
  { let v = cpu.ebx; cpu.idiv32(v); }
  { let v: u8 = cpu.r8(0x11923e4u32); Cpu::set_low8(&mut cpu.edx, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x44u32.wrapping_add(cpu.esp), v); }
  { cpu.and8((cpu.edx as u8), (cpu.edx as u8)); }
  if cpu.zf { pc = 0x10114e1; continue; }
  pc = 0x10114d5; continue;
 }
 0x10114d5 => {
  { let v: u32 = cpu.sar32(cpu.eax, 1u32); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.esi, 1u32); cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x44u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x3cu32.wrapping_add(cpu.esp), v); }
  pc = 0x10114e1; continue;
 }
 0x10114e1 => {
  { let v: u32 = cpu.r32(0x1192825u32); cpu.edx = v; }
  { let v: u32 = cpu.edx & 0xffffu32; cpu.edx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edx.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.imul2_32(cpu.eax, cpu.ebx); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.edx, 8u32); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x11973c0u32); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x30u32.wrapping_add(cpu.esp), v); }
  { let v: u16 = cpu.r16(0x4u32.wrapping_add(cpu.eax)); Cpu::set_low16(&mut cpu.eax, v); }
  { let v: u32 = cpu.r32(0x44u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x11973c4u32); cpu.ecx = v; }
  { let v: u32 = cpu.esi & 0xffffu32; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x1192cb1u32); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_sub(0x64u32); cpu.esi = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 1u32); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_sub(cpu.ecx); cpu.esi = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 16u32); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.esi, 16u32); cpu.esi = v; }
  { let v = cpu.edx; cpu.imul32(v); }
  { let v: u32 = cpu.shrd32(cpu.eax, cpu.edx, 16u32); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.eax); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x44u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.imul2_32(cpu.eax, cpu.ebp); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.eax); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x11973c0u32); cpu.eax = v; }
  { let v: u16 = cpu.r16(0x4u32.wrapping_add(cpu.eax)); Cpu::set_low16(&mut cpu.eax, v); }
  { let v: u32 = cpu.eax & 0xffffu32; cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 16u32); cpu.eax = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x1011671; continue; }
  pc = 0x1011561; continue;
 }
 0x1011515 => {
  { let v: u8 = (cpu.eax as u8) & 0x44u8; Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x11973c4u32); cpu.ecx = v; }
  { let v: u32 = cpu.esi & 0xffffu32; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x1192cb1u32); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_sub(0x64u32); cpu.esi = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 1u32); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_sub(cpu.ecx); cpu.esi = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 16u32); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.esi, 16u32); cpu.esi = v; }
  { let v = cpu.edx; cpu.imul32(v); }
  { let v: u32 = cpu.shrd32(cpu.eax, cpu.edx, 16u32); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.eax); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x44u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.imul2_32(cpu.eax, cpu.ebp); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.eax); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x11973c0u32); cpu.eax = v; }
  { let v: u16 = cpu.r16(0x4u32.wrapping_add(cpu.eax)); Cpu::set_low16(&mut cpu.eax, v); }
  { let v: u32 = cpu.eax & 0xffffu32; cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 16u32); cpu.eax = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x1011671; continue; }
  pc = 0x1011561; continue;
 }
 0x1011561 => {
  { let v: u32 = cpu.r32(0x40u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.imul2_32(cpu.eax, cpu.ebp); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ebx = v; }
  { let v: u32 = cpu.ebx.wrapping_add(cpu.eax); cpu.ebx = v; }
  { let v: u32 = cpu.ebp; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.neg32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.ebx.wrapping_add(cpu.edi); cpu.ebx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ebp.wrapping_mul(1)); cpu.edi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if (cpu.sf == cpu.of) { pc = 0x10115bd; continue; }
  pc = 0x1011581; continue;
 }
 0x1011581 => {
  { let v: u32 = cpu.r32(0x5cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.edi, cpu.r32(0xcu32.wrapping_add(cpu.eax))); }
  if (cpu.sf == cpu.of) { pc = 0x1011671; continue; }
  pc = 0x101158e; continue;
 }
 0x101158e => {
  { let v: u32 = cpu.r32(0x5cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x11973c0u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x5u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.sar32(cpu.eax, 24u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  cpu.push(0x10115a9); f_01106880(cpu); if cpu.returned_to != 0x10115a9 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x44u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x40u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.eax); cpu.esi = v; }
  { let v: u32 = cpu.ebx.wrapping_add(cpu.ecx); cpu.ebx = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if (cpu.sf != cpu.of) { cpu.poll(); pc = 0x1011581; continue; }
  pc = 0x10115bd; continue;
 }
 0x10115bd => {
  { let v: u32 = cpu.r32(0x11973c0u32); cpu.eax = v; }
  { let v: u16 = cpu.r16(0x4u32.wrapping_add(cpu.eax)); Cpu::set_low16(&mut cpu.eax, v); }
  { let v: u32 = cpu.eax & 0xffffu32; cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 16u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x44u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 16u32); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.edx, 16u32); cpu.edx = v; }
  { let v = cpu.ebx; cpu.idiv32(v); }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x5cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.edx, 16u32); cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.edi); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.ebx = v; }
  { cpu.sub32(cpu.edx, cpu.eax); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x10115f4; continue; }
  pc = 0x10115f2; continue;
 }
 0x10115f2 => {
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  pc = 0x10115f4; continue;
 }
 0x10115f4 => {
  { cpu.sub32(cpu.ebx, 0x1u32); }
  if (cpu.sf != cpu.of) { pc = 0x1011671; continue; }
  pc = 0x10115f9; continue;
 }
 0x10115f9 => {
  { let v: u32 = cpu.r32(0x11973c0u32); cpu.ecx = v; }
  { let v: u32 = 0x1u32; cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x101160e); f_010dcfa0(cpu); if cpu.returned_to != 0x101160e { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x5cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x44u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x40u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.imul2_32(cpu.ebp, cpu.eax); cpu.ebp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.ebp.wrapping_add(cpu.eax); cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esp; cpu.eax = v; }
  { let v: u32 = 0x500u32; cpu.edi = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.w32(0x30u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x101166e); f_010e16a0(cpu); if cpu.returned_to != 0x101166e { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x1011671; continue;
 }
 0x1011671 => {
  { let v: u32 = cpu.add32(cpu.esp, 0x48u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01011680(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x1011680); } r_01011680(cpu, 0x1011680); }
pub fn f_01011707(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x1011707); } r_01011680(cpu, 0x1011707); }
pub fn f_0101170d(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x101170d); } r_01011680(cpu, 0x101170d); }
pub fn f_0101170e(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x101170e); } r_01011680(cpu, 0x101170e); }
pub fn f_0101171f(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x101171f); } r_01011680(cpu, 0x101171f); }
pub fn f_01011722(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x1011722); } r_01011680(cpu, 0x1011722); }
pub fn f_0101172a(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x101172a); } r_01011680(cpu, 0x101172a); }
pub fn f_0101172e(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x101172e); } r_01011680(cpu, 0x101172e); }
pub fn f_01011734(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x1011734); } r_01011680(cpu, 0x1011734); }
pub fn f_0101173f(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x101173f); } r_01011680(cpu, 0x101173f); }
pub fn f_0101174d(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x101174d); } r_01011680(cpu, 0x101174d); }
pub fn f_01011751(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x1011751); } r_01011680(cpu, 0x1011751); }
pub fn f_01011757(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x1011757); } r_01011680(cpu, 0x1011757); }
pub fn f_0101175b(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x101175b); } r_01011680(cpu, 0x101175b); }
pub fn f_0101175d(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x101175d); } r_01011680(cpu, 0x101175d); }
pub fn f_0101175e(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x101175e); } r_01011680(cpu, 0x101175e); }
pub fn f_010117b5(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x10117b5); } r_01011680(cpu, 0x10117b5); }
pub fn f_010117d4(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x10117d4); } r_01011680(cpu, 0x10117d4); }
pub fn f_010117d5(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x10117d5); } r_01011680(cpu, 0x10117d5); }
pub fn f_01011818(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x1011818); } r_01011680(cpu, 0x1011818); }
pub fn f_0101181b(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x101181b); } r_01011680(cpu, 0x101181b); }
pub fn f_01011855(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x1011855); } r_01011680(cpu, 0x1011855); }
pub fn f_01011866(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x1011866); } r_01011680(cpu, 0x1011866); }
fn r_01011680(cpu: &mut Cpu, start: u32) {
 let mut pc: u32 = start;
 loop { match pc {
 0x1011680 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { cpu.sub32(cpu.r32(0x28u32.wrapping_add(cpu.esp)), 0x0u32); }
  if !cpu.zf { pc = 0x1011699; continue; }
  pc = 0x1011692; continue;
 }
 0x1011692 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x1011880; continue;
 }
 0x1011699 => {
  { cpu.sub32(cpu.r32(0x11973c8u32), 0x0u32); }
  if cpu.zf { pc = 0x10116b1; continue; }
  pc = 0x10116a2; continue;
 }
 0x10116a2 => {
  { let v = 0x1170060u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x10116ae); f_011071c8(cpu); if cpu.returned_to != 0x10116ae { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x10116b1; continue;
 }
 0x10116b1 => {
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.ebx = v; }
  { let v: u32 = cpu.shl32(cpu.ebx, 4u32); cpu.ebx = v; }
  { let v: u32 = cpu.ebx.wrapping_sub(cpu.edx); cpu.ebx = v; }
  { let v: u32 = cpu.shl32(cpu.ebx, 2u32); cpu.ebx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x10116c5); f_01106fe8(cpu); if cpu.returned_to != 0x10116c5 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x10116d4); f_010cf7fc(cpu); if cpu.returned_to != 0x10116d4 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v = 0x4u32; cpu.push(v); }
  { let v: u32 = 0x4u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x10116e4); f_010cf7fc(cpu); if cpu.returned_to != 0x10116e4 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x10116f1); f_010118c0(cpu); if cpu.returned_to != 0x10116f1 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x11973c8u32, v); }
  { let v = 0x4u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = 0x8u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1011708); f_010cf7fc(cpu); if cpu.returned_to != 0x1011708 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x1011746; continue; }
  pc = 0x1011713; continue;
 }
 0x1011707 => {
  { let v: u8 = cpu.r8(0x7c8b0cc4u32.wrapping_add(cpu.ebx)).wrapping_add((cpu.eax as u8)); cpu.w8(0x7c8b0cc4u32.wrapping_add(cpu.ebx), v); }
  pc = 0x101170d; continue;
 }
 0x101170d => {
  { let v: u8 = (cpu.eax as u8) & 0x4u8; Cpu::set_low8(&mut cpu.eax, v); }
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x1011746; continue; }
  pc = 0x1011713; continue;
 }
 0x101170e => {
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x85u8); Cpu::set_low8(&mut cpu.eax, v); }
  { let v = cpu.r32(0x6au32.wrapping_add(cpu.ebx).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.push(v); }
  { let v: u8 = (cpu.ecx as u8).wrapping_add((cpu.eax as u8)); Cpu::set_low8(&mut cpu.ecx, v); }
  { cpu.port_out(0x2u16, 4, cpu.eax as u32); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x101171e); f_01106bbc(cpu); if cpu.returned_to != 0x101171e { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = cpu.edi; cpu.push(v); }
  pc = 0x1011722; continue;
 }
 0x1011713 => {
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = cpu.shl32(cpu.edi, 2u32); cpu.edi = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x101171e); f_01106bbc(cpu); if cpu.returned_to != 0x101171e { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = cpu.edi; cpu.push(v); }
  pc = 0x1011722; continue;
 }
 0x101171f => {
  { let at = 0x0u32.wrapping_add(cpu.eax); let selector = cpu.r16(at.wrapping_add(4)); let v: u32 = cpu.r32(at); cpu.ecx = v; cpu.set_segment(0, selector); }
  { let v = cpu.edi; cpu.push(v); }
  pc = 0x1011722; continue;
 }
 0x1011722 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x11973ccu32, v); }
  cpu.push(0x101172e); f_010cf7fc(cpu); if cpu.returned_to != 0x101172e { return; }
  pc = 0x101172e; continue;
 }
 0x101172a => {
  cpu.unimplemented(0x101172a, "Into");
  if { cpu.ecx = cpu.ecx.wrapping_sub(1); cpu.ecx != 0 && !cpu.zf } { pc = 0x1011738; continue; }
  pc = 0x101172d; continue;
 }
 0x101172d => {
  { let v: u8 = cpu.r8(0x448b0cc4u32.wrapping_add(cpu.ebx)).wrapping_add((cpu.eax as u8)); cpu.w8(0x448b0cc4u32.wrapping_add(cpu.ebx), v); }
  { let v: u8 = (cpu.eax as u8) & 0x4u8; Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.shl32(cpu.eax, 2u32); cpu.eax = v; }
  pc = 0x1011738; continue;
 }
 0x101172e => {
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 2u32); cpu.eax = v; }
  pc = 0x1011738; continue;
 }
 0x1011734 => {
  { let v: u8 = cpu.add8((cpu.eax as u8), 0xc1u8); Cpu::set_low8(&mut cpu.eax, v); }
  if { cpu.ecx = cpu.ecx.wrapping_sub(1); cpu.ecx != 0 && !cpu.zf } { pc = 0x101173a; continue; }
  pc = 0x1011738; continue;
 }
 0x1011738 => {
  { let v: u32 = cpu.r32(0x11973ccu32); cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_sub(0x4u32); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.ebp = v; }
  pc = 0x1011759; continue;
 }
 0x101173a => {
  cpu.unimplemented(0x101173a, "Int3");
  if !cpu.cf { pc = 0x1011756; continue; }
  pc = 0x101173d; continue;
 }
 0x101173d => {
  { let v: u32 = cpu.r32(0x2c8d04e8u32.wrapping_add(cpu.ebx)).wrapping_add(cpu.eax); cpu.w32(0x2c8d04e8u32.wrapping_add(cpu.ebx), v); }
  { let v: u8 = cpu.add8(((cpu.ecx >> 8) as u8), (cpu.ebx as u8)); Cpu::set_high8(&mut cpu.ecx, v); }
  { let v: u32 = cpu.adc32(cpu.ebp, cpu.r32(0x2u32.wrapping_add(cpu.edx))); cpu.ebp = v; }
  { let v = 0x4u32; cpu.push(v); }
  cpu.push(0x101174f); f_01106bbc(cpu); if cpu.returned_to != 0x101174f { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x11973ccu32, v); }
  pc = 0x1011757; continue;
 }
 0x101173f => {
  cpu.push(0x1011744); cpu.call(0x32da448); if cpu.returned_to != 0x1011744 { return; }
  pc = 0x1011759; continue;
 }
 0x1011746 => {
  { let v = 0x2u32; cpu.push(v); }
  { let v = 0x4u32; cpu.push(v); }
  cpu.push(0x101174f); f_01106bbc(cpu); if cpu.returned_to != 0x101174f { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x11973ccu32, v); }
  pc = 0x1011757; continue;
 }
 0x101174d => {
  cpu.unimplemented(0x101174d, "Sldt");
  if !cpu.cf { pc = 0x101176f; continue; }
  pc = 0x1011756; continue;
 }
 0x1011751 => {
  { let v: u8 = cpu.r8(0x11973ccu32.wrapping_add(cpu.ebx)) | ((cpu.eax >> 8) as u8); cpu.w8(0x11973ccu32.wrapping_add(cpu.ebx), v); }
  pc = 0x1011757; continue;
 }
 0x1011756 => {
  { let v: u32 = cpu.r32(0x8d046ac5u32.wrapping_add(cpu.ecx)).wrapping_add(cpu.ecx); cpu.w32(0x8d046ac5u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  pc = 0x101175d; continue;
 }
 0x1011757 => {
  { let v: u32 = cpu.eax; cpu.ebp = v; }
  pc = 0x1011759; continue;
 }
 0x1011759 => {
  { let v = 0x4u32; cpu.push(v); }
  pc = 0x101175b; continue;
 }
 0x101175b => {
  { let v: u32 = 0xcu32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u8 = 0xffu8; cpu.w8(0x0u32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x101176a); f_010cf7fc(cpu); if cpu.returned_to != 0x101176a { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1011797; continue; }
  pc = 0x1011775; continue;
 }
 0x101175d => {
  { let v: u8 = (cpu.eax as u8) & 0xcu8; Cpu::set_low8(&mut cpu.eax, v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u8 = 0xffu8; cpu.w8(0x0u32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x101176a); f_010cf7fc(cpu); if cpu.returned_to != 0x101176a { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1011797; continue; }
  pc = 0x1011775; continue;
 }
 0x101175e => {
  { let v: u8 = (cpu.eax as u8) | 0x50u8; Cpu::set_low8(&mut cpu.eax, v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u8 = 0xffu8; cpu.w8(0x0u32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x101176a); f_010cf7fc(cpu); if cpu.returned_to != 0x101176a { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1011797; continue; }
  pc = 0x1011775; continue;
 }
 0x101176f => {
  { let v: u8 = (cpu.eax as u8) & 0x8u8; Cpu::set_low8(&mut cpu.eax, v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1011797; continue; }
  pc = 0x1011775; continue;
 }
 0x1011775 => {
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax.wrapping_mul(4)); cpu.edi = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1011784); f_01106bbc(cpu); if cpu.returned_to != 0x1011784 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x11973d0u32, v); }
  cpu.push(0x1011794); f_010cf7fc(cpu); if cpu.returned_to != 0x1011794 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x1011797; continue;
 }
 0x1011797 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edi = v; }
  pc = 0x101179b; continue;
 }
 0x101179b => {
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.edx, 0xffffffffu32); }
  if cpu.zf { pc = 0x101187c; continue; }
  pc = 0x10117ad; continue;
 }
 0x10117ad => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x2du32.wrapping_add(cpu.edi)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.sar32(cpu.edx, 4u32); cpu.edx = v; }
  { let v: u8 = (cpu.edx as u8) & 0x3u8; Cpu::set_low8(&mut cpu.edx, v); }
  pc = 0x10117ba; continue;
 }
 0x10117b5 => {
  {  }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x80u8); Cpu::set_low8(&mut cpu.eax, v); }
  if { cpu.ecx = cpu.ecx.wrapping_sub(1); cpu.ecx != 0 } { pc = 0x10117bd; continue; }
  pc = 0x10117ba; continue;
 }
 0x10117ba => {
  { let v: u32 = cpu.ebx; cpu.w32(0x14u32.wrapping_add(cpu.edi), v); }
  pc = 0x10117bd; continue;
 }
 0x10117bd => {
  { cpu.sub8((cpu.edx as u8), 0x30u8); }
  if cpu.zf { pc = 0x10117c8; continue; }
  pc = 0x10117c2; continue;
 }
 0x10117c2 => {
  { let v: u8 = (cpu.eax as u8) & 0x3u8; Cpu::set_low8(&mut cpu.eax, v); }
  { cpu.sub8((cpu.eax as u8), 0x3u8); }
  if !cpu.zf { pc = 0x101181d; continue; }
  pc = 0x10117c8; continue;
 }
 0x10117c8 => {
  { let v: u32 = 0xffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x10117fd; continue;
 }
 0x10117d1 => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u8 = cpu.r8(0x39u32.wrapping_add(cpu.ebx)); Cpu::set_low8(&mut cpu.edx, v); }
  pc = 0x10117d6; continue;
 }
 0x10117d4 => {
  { let v = cpu.ebx; cpu.push(v); }
  pc = 0x10117d5; continue;
 }
 0x10117d5 => {
  { cpu.sub32(cpu.r32(0x8ad231d6u32.wrapping_add(cpu.ecx)), cpu.ecx); }
  { let v = cpu.ebx; cpu.push(v); }
  { cpu.sub32(cpu.eax, cpu.r32(0x87502fau32.wrapping_add(cpu.ebx))); }
  pc = 0x10117e2; continue;
 }
 0x10117d6 => {
  { let v: u32 = cpu.edx; cpu.esi = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u8 = cpu.r8(0x3bu32.wrapping_add(cpu.ebx)); Cpu::set_low8(&mut cpu.edx, v); }
  { cpu.sub32(cpu.edx, 0x2u32); }
  if !cpu.zf { pc = 0x10117ea; continue; }
  pc = 0x10117e2; continue;
 }
 0x10117e2 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.sar32(cpu.edx, 16u32); cpu.edx = v; }
  pc = 0x10117ef; continue;
 }
 0x10117ea => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u8 = cpu.r8(0x38u32.wrapping_add(cpu.ebx)); Cpu::set_low8(&mut cpu.edx, v); }
  pc = 0x10117ef; continue;
 }
 0x10117ef => {
  { let v: u32 = cpu.esi.wrapping_sub(cpu.edx); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.edx = v; }
  { cpu.sub32(cpu.esi, cpu.ecx); }
  if (cpu.sf == cpu.of) { pc = 0x10117f9; continue; }
  pc = 0x10117f7; continue;
 }
 0x10117f7 => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  pc = 0x10117f9; continue;
 }
 0x10117f9 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.ebx.wrapping_add(0x3cu32); cpu.ebx = v; }
  pc = 0x10117fd; continue;
 }
 0x10117fd => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u8 = cpu.r8(0x32u32.wrapping_add(cpu.edi)); Cpu::set_low8(&mut cpu.edx, v); }
  { cpu.sub32(cpu.eax, cpu.edx); }
  if (cpu.sf == cpu.of) { pc = 0x1011818; continue; }
  pc = 0x1011806; continue;
 }
 0x1011806 => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u8 = cpu.r8(0x3bu32.wrapping_add(cpu.ebx)); Cpu::set_low8(&mut cpu.edx, v); }
  { cpu.sub32(cpu.edx, 0x2u32); }
  if !cpu.zf { cpu.poll(); pc = 0x10117d1; continue; }
  pc = 0x1011810; continue;
 }
 0x1011810 => {
  { let v: u32 = cpu.r32(0x36u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.sar32(cpu.edx, 16u32); cpu.edx = v; }
  cpu.poll(); pc = 0x10117d6; continue;
 }
 0x1011818 => {
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x38u32.wrapping_add(cpu.edi), v); }
  pc = 0x101181b; continue;
 }
 0x101181b => {
  pc = 0x101182d; continue;
 }
 0x101181d => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x32u32.wrapping_add(cpu.edi)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.imul2_32(cpu.eax, 0x3cu32); cpu.eax = v; }
  { let v: u32 = cpu.ebx.wrapping_add(cpu.eax); cpu.ebx = v; }
  { let v: u8 = cpu.r8(0x31u32.wrapping_add(cpu.edi)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x38u32.wrapping_add(cpu.edi), v); }
  pc = 0x101182d; continue;
 }
 0x101182d => {
  { cpu.sub8(cpu.r8(0x38u32.wrapping_add(cpu.edi)), 0x0u8); }
  if !cpu.zf { pc = 0x1011837; continue; }
  pc = 0x1011833; continue;
 }
 0x1011833 => {
  { let v: u8 = 0x1u8; cpu.w8(0x38u32.wrapping_add(cpu.edi), v); }
  pc = 0x1011837; continue;
 }
 0x1011837 => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { cpu.sub32(cpu.esi, 0xffffffffu32); }
  if !cpu.zf { pc = 0x1011844; continue; }
  pc = 0x101183f; continue;
 }
 0x101183f => {
  { let v: u32 = cpu.ebp; cpu.w32(0x18u32.wrapping_add(cpu.edi), v); }
  pc = 0x101184f; continue;
 }
 0x1011844 => {
  { let v: u32 = cpu.r32(0x11973ccu32); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x18u32.wrapping_add(cpu.edi), v); }
  pc = 0x101184f; continue;
 }
 0x101184f => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x30u32.wrapping_add(cpu.edi)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v = cpu.eax; cpu.push(v); }
  pc = 0x1011855; continue;
 }
 0x1011855 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x2fu32.wrapping_add(cpu.edi)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  cpu.push(0x1011864); f_010ed570(cpu); if cpu.returned_to != 0x1011864 { return; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  pc = 0x1011866; continue;
 }
 0x1011866 => {
  { let v: u32 = cpu.sar32(cpu.edx, 31u32); cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 1u32); cpu.eax = v; }
  { let v: u32 = cpu.edi.wrapping_add(0x3cu32); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0xfffffff9u32.wrapping_add(cpu.edi), v); }
  cpu.poll(); pc = 0x101179b; continue;
 }
 0x101187c => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  pc = 0x1011880; continue;
 }
 0x1011880 => {
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01011888(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x1011888); } r_01011888(cpu, 0x1011888); }
pub fn f_01011897(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x1011897); } r_01011888(cpu, 0x1011897); }
pub fn f_0101189a(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x101189a); } r_01011888(cpu, 0x101189a); }
fn r_01011888(cpu: &mut Cpu, start: u32) {
 let mut pc: u32 = start;
 loop { match pc {
 0x1011888 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  pc = 0x1011897; continue;
 }
 0x1011897 => {
  { let v: u8 = cpu.r8(0x32u32.wrapping_add(cpu.eax)); Cpu::set_low8(&mut cpu.eax, v); }
  pc = 0x101189a; continue;
 }
 0x101189a => {
  { let v: u32 = 0x1u32; cpu.esi = v; }
  { let v: u32 = cpu.eax & 0xffu32; cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.esi, (cpu.ecx & 0xff)); cpu.esi = v; }
  pc = 0x10118a6; continue;
 }
 0x10118a6 => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if cpu.zf { pc = 0x10118b9; continue; }
  pc = 0x10118ac; continue;
 }
 0x10118ac => {
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.and32(cpu.ecx, cpu.esi); cpu.ecx = v; }
  if cpu.zf { pc = 0x10118b4; continue; }
  pc = 0x10118b3; continue;
 }
 0x10118b3 => {
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  pc = 0x10118b4; continue;
 }
 0x10118b4 => {
  { let v: u32 = cpu.edx.wrapping_add(0x3cu32); cpu.edx = v; }
  cpu.poll(); pc = 0x10118a6; continue;
 }
 0x10118b9 => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_010118c0(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x10118c0); } r_010118c0(cpu, 0x10118c0); }
pub fn f_010118c6(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x10118c6); } r_010118c0(cpu, 0x10118c6); }
pub fn f_010118c9(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x10118c9); } r_010118c0(cpu, 0x10118c9); }
pub fn f_010118ca(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x10118ca); } r_010118c0(cpu, 0x10118ca); }
pub fn f_01011903(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x1011903); } r_010118c0(cpu, 0x1011903); }
pub fn f_0101195c(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x101195c); } r_010118c0(cpu, 0x101195c); }
pub fn f_01011969(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x1011969); } r_010118c0(cpu, 0x1011969); }
pub fn f_0101196e(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x101196e); } r_010118c0(cpu, 0x101196e); }
pub fn f_01011983(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x1011983); } r_010118c0(cpu, 0x1011983); }
pub fn f_0101198b(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x101198b); } r_010118c0(cpu, 0x101198b); }
fn r_010118c0(cpu: &mut Cpu, start: u32) {
 let mut pc: u32 = start;
 loop { match pc {
 0x10118c0 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.edi = v; }
  pc = 0x10118ca; continue;
 }
 0x10118c6 => {
  { let v: u8 = (cpu.eax as u8) & 0x18u8; Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.esi; cpu.edi = v; }
  pc = 0x10118ca; continue;
 }
 0x10118c9 => {
  { cpu.and32(cpu.ecx, 0xf72904e7u32); }
  { let v: u32 = cpu.shl32(cpu.edi, 2u32); cpu.edi = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.flat_ds(0x10118d3); cpu.push(0x10118d8); f_01106fe8(cpu); if cpu.returned_to != 0x10118d8 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ebp = v; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  cpu.flat_ds(0x10118e6); cpu.push(0x10118eb); f_010cf7fc(cpu); if cpu.returned_to != 0x10118eb { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x10118ee; continue;
 }
 0x10118ca => {
  { let v: u32 = cpu.shl32(cpu.edi, 4u32); cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.esi); cpu.edi = v; }
  { let v: u32 = cpu.shl32(cpu.edi, 2u32); cpu.edi = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.flat_ds(0x10118d3); cpu.push(0x10118d8); f_01106fe8(cpu); if cpu.returned_to != 0x10118d8 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ebp = v; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  cpu.flat_ds(0x10118e6); cpu.push(0x10118eb); f_010cf7fc(cpu); if cpu.returned_to != 0x10118eb { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x10118ee; continue;
 }
 0x10118ee => {
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { cpu.sub32(cpu.esi, 0xffffffffu32); }
  if cpu.zf { pc = 0x1011911; continue; }
  pc = 0x10118f4; continue;
 }
 0x10118f4 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x3bu32.wrapping_add(cpu.ebx).wrapping_add(cpu.bases[3])); Cpu::set_low8(&mut cpu.eax, v); }
  { cpu.sub32(cpu.eax, 0x1u32); }
  if !cpu.zf { pc = 0x101190c; continue; }
  pc = 0x10118fe; continue;
 }
 0x10118f7 => {
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0xe7501f8u32.wrapping_add(cpu.ebx).wrapping_add(cpu.bases[3]))); }
  pc = 0x10118fe; continue;
 }
 0x10118fe => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx).wrapping_add(cpu.bases[3])); cpu.eax = v; }
  { let v: u32 = cpu.imul2_32(cpu.eax, 0x37u32); cpu.edx = v; }
  pc = 0x1011903; continue;
 }
 0x1011903 => {
  { let v: u32 = cpu.r32(0x1192d48u32.wrapping_add(cpu.bases[3])); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ebx).wrapping_add(cpu.bases[3]), v); }
  pc = 0x101190c; continue;
 }
 0x101190c => {
  { let v: u32 = cpu.ebx.wrapping_add(0x3cu32); cpu.ebx = v; }
  cpu.poll(); pc = 0x10118ee; continue;
 }
 0x1011911 => {
  { let v: u32 = cpu.ebp; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.flat_ds(0x1011917); cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x101195c => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x88u32); cpu.esp = v; }
  { let v: u32 = cpu.ebp.wrapping_sub(0x7eu32); cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x92u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edx).wrapping_add(cpu.bases[3])); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.bases[3])); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x36u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx).wrapping_add(cpu.bases[3])); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x3au32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edx).wrapping_add(cpu.bases[3])); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x92u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x3eu32.wrapping_add(cpu.ebp), v); }
  pc = 0x101198b; continue;
 }
 0x1011969 => {
  { let v: u32 = cpu.port_in((cpu.edx as u16), 4) as u32; cpu.eax = v; }
  if (cpu.zf || cpu.sf != cpu.of) { cpu.poll(); pc = 0x10118f7; continue; }
  pc = 0x101196c; continue;
 }
 0x101196c => {
  { let a = cpu.ebp; let b = cpu.eax; { let v: u32 = b; cpu.ebp = v; } { let v: u32 = a; cpu.eax = v; } }
  { let a = cpu.edx; let b = cpu.eax; { let v: u32 = b; cpu.edx = v; } { let v: u32 = a; cpu.eax = v; } }
  pc = 0x101196e; continue;
 }
 0x101196e => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.bases[3])).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.bases[3]), v); }
  { let v: u8 = cpu.r8(0x28b0852u32.wrapping_add(cpu.ebx).wrapping_add(cpu.bases[3])).wrapping_add((cpu.ecx as u8)); cpu.w8(0x28b0852u32.wrapping_add(cpu.ebx).wrapping_add(cpu.bases[3]), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x36u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx).wrapping_add(cpu.bases[3])); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x3au32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edx).wrapping_add(cpu.bases[3])); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x92u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x3eu32.wrapping_add(cpu.ebp), v); }
  pc = 0x101198b; continue;
 }
 0x1011983 => {
  { let v = cpu.pop(); cpu.set_flags(v); }
  { let a = cpu.edx; let b = cpu.eax; { let v: u32 = b; cpu.edx = v; } { let v: u32 = a; cpu.eax = v; } }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.bases[3])).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.bases[3]), v); }
  { let v: u8 = cpu.r8(0x5b8b3e45u32.wrapping_add(cpu.ecx).wrapping_add(cpu.bases[3])).wrapping_add((cpu.ecx as u8)); cpu.w8(0x5b8b3e45u32.wrapping_add(cpu.ecx).wrapping_add(cpu.bases[3]), v); }
  { let v: u8 = (cpu.eax as u8) | 0x31u8; Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u8 = cpu.ror8(cpu.r8(0x8b663e4du32.wrapping_add(cpu.ebx).wrapping_add(cpu.bases[3])), (cpu.ecx & 0xff)); cpu.w8(0x8b663e4du32.wrapping_add(cpu.ebx).wrapping_add(cpu.bases[3]), v); }
  { let v = cpu.ebx; cpu.push(v); }
  { cpu.push(cpu.segments[3] as u32); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx).wrapping_add(cpu.bases[3])); cpu.eax = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.eax); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = 0x36u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x92u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi).wrapping_add(cpu.bases[3])); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x3eu32.wrapping_add(cpu.ebp), v); }
  cpu.flat_ds(0x10119ae); cpu.push(0x10119b3); f_010c8c88(cpu); if cpu.returned_to != 0x10119b3 { return; }
  { let v: u32 = cpu.r32(0x92u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x36u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.edx).wrapping_add(cpu.bases[3]), v); }
  { let v: u32 = cpu.r32(0x3eu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.edx).wrapping_add(cpu.bases[3]), v); }
  { let v: u32 = cpu.r32(0x3au32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x18u32.wrapping_add(cpu.edx).wrapping_add(cpu.bases[3]), v); }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.ebx).wrapping_add(cpu.bases[3])); cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u8 = cpu.r8(0x30u32.wrapping_add(cpu.eax).wrapping_add(cpu.bases[3])); Cpu::set_low8(&mut cpu.edx, v); }
  { let v: u8 = cpu.r8(0x2fu32.wrapping_add(cpu.eax).wrapping_add(cpu.bases[3])); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.eax & 0xffu32; cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 16u32); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 1u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x26u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x2eu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.shl32(cpu.eax, 16u32); cpu.eax = v; }
  { let v: u32 = cpu.neg32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 1u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x26u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x2au32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.neg32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x32u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x2au32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esi).wrapping_add(cpu.bases[3])); cpu.eax = v; }
  let t = cpu.r32(0x8u32.wrapping_add(cpu.eax).wrapping_add(cpu.bases[3])); cpu.flat_ds(0x1011a0a); cpu.push(0x1011a0d); cpu.call(t); if cpu.returned_to != 0x1011a0d { return; }
  { let v: u32 = cpu.r32(0x92u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.edx).wrapping_add(cpu.bases[3])); cpu.edx = v; }
  { let v: u32 = cpu.sar32(cpu.edx, 16u32); cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x92u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0x38u32.wrapping_add(cpu.edx).wrapping_add(cpu.bases[3]), v); }
  { let v: u32 = cpu.r32(0x29u32.wrapping_add(cpu.edx).wrapping_add(cpu.bases[3])); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 24u32); cpu.eax = v; }
  { let v: u8 = 0x1u8; cpu.w8(0x2fu32.wrapping_add(cpu.edx).wrapping_add(cpu.bases[3]), v); }
  { cpu.and8((cpu.eax as u8), 0xfu8); }
  if cpu.zf { pc = 0x1011b62; continue; }
  pc = 0x1011a3b; continue;
 }
 0x101198b => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebx).wrapping_add(cpu.bases[3])); cpu.ebx = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x3eu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u16 = cpu.r16(0x1eu32.wrapping_add(cpu.ebx).wrapping_add(cpu.bases[3])); Cpu::set_low16(&mut cpu.edx, v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx).wrapping_add(cpu.bases[3])); cpu.eax = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.eax); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = 0x36u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x92u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi).wrapping_add(cpu.bases[3])); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x3eu32.wrapping_add(cpu.ebp), v); }
  cpu.flat_ds(0x10119ae); cpu.push(0x10119b3); f_010c8c88(cpu); if cpu.returned_to != 0x10119b3 { return; }
  { let v: u32 = cpu.r32(0x92u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x36u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.edx).wrapping_add(cpu.bases[3]), v); }
  { let v: u32 = cpu.r32(0x3eu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.edx).wrapping_add(cpu.bases[3]), v); }
  { let v: u32 = cpu.r32(0x3au32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x18u32.wrapping_add(cpu.edx).wrapping_add(cpu.bases[3]), v); }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.ebx).wrapping_add(cpu.bases[3])); cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u8 = cpu.r8(0x30u32.wrapping_add(cpu.eax).wrapping_add(cpu.bases[3])); Cpu::set_low8(&mut cpu.edx, v); }
  { let v: u8 = cpu.r8(0x2fu32.wrapping_add(cpu.eax).wrapping_add(cpu.bases[3])); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.eax & 0xffu32; cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 16u32); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 1u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x26u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x2eu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.shl32(cpu.eax, 16u32); cpu.eax = v; }
  { let v: u32 = cpu.neg32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 1u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x26u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x2au32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.neg32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x32u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x2au32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esi).wrapping_add(cpu.bases[3])); cpu.eax = v; }
  let t = cpu.r32(0x8u32.wrapping_add(cpu.eax).wrapping_add(cpu.bases[3])); cpu.flat_ds(0x1011a0a); cpu.push(0x1011a0d); cpu.call(t); if cpu.returned_to != 0x1011a0d { return; }
  { let v: u32 = cpu.r32(0x92u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.edx).wrapping_add(cpu.bases[3])); cpu.edx = v; }
  { let v: u32 = cpu.sar32(cpu.edx, 16u32); cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x92u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0x38u32.wrapping_add(cpu.edx).wrapping_add(cpu.bases[3]), v); }
  { let v: u32 = cpu.r32(0x29u32.wrapping_add(cpu.edx).wrapping_add(cpu.bases[3])); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 24u32); cpu.eax = v; }
  { let v: u8 = 0x1u8; cpu.w8(0x2fu32.wrapping_add(cpu.edx).wrapping_add(cpu.bases[3]), v); }
  { cpu.and8((cpu.eax as u8), 0xfu8); }
  if cpu.zf { pc = 0x1011b62; continue; }
  pc = 0x1011a3b; continue;
 }
 0x1011a3b => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esi).wrapping_add(cpu.bases[3])); cpu.eax = v; }
  let t = cpu.r32(0x14u32.wrapping_add(cpu.eax).wrapping_add(cpu.bases[3])); cpu.flat_ds(0x1011a3f); cpu.push(0x1011a42); cpu.call(t); if cpu.returned_to != 0x1011a42 { return; }
  { let v: u32 = cpu.r32(0x92u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x36u32.wrapping_add(cpu.edx).wrapping_add(cpu.bases[3]), v); }
  { let v: u8 = (cpu.eax as u8); Cpu::set_high8(&mut cpu.eax, v); }
  { let v: u8 = cpu.neg8(((cpu.eax >> 8) as u8)); Cpu::set_high8(&mut cpu.eax, v); }
  { let v: u8 = ((cpu.eax >> 8) as u8); cpu.w8(0x36u32.wrapping_add(cpu.edx).wrapping_add(cpu.bases[3]), v); }
  { let v: u8 = ((cpu.eax >> 8) as u8); cpu.w8(0x34u32.wrapping_add(cpu.edx).wrapping_add(cpu.bases[3]), v); }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x37u32.wrapping_add(cpu.edx).wrapping_add(cpu.bases[3]), v); }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x35u32.wrapping_add(cpu.edx).wrapping_add(cpu.bases[3]), v); }
  { let v: u32 = cpu.r32(0x76u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x26u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, cpu.edx); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x1011a8a; continue; }
  pc = 0x1011a69; continue;
 }
 0x1011a69 => {
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x92u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = 0xfff60000u32; cpu.w32(0x20u32.wrapping_add(cpu.edx).wrapping_add(cpu.bases[3]), v); }
  { let v: u32 = 0xa0000u32; cpu.w32(0x28u32.wrapping_add(cpu.edx).wrapping_add(cpu.bases[3]), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x1cu32.wrapping_add(cpu.edx).wrapping_add(cpu.bases[3]), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x24u32.wrapping_add(cpu.edx).wrapping_add(cpu.bases[3]), v); }
  pc = 0x1011e57; continue;
 }
 0x1011a8a => {
  { let v: u32 = cpu.r32(0x7au32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x2eu32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if (cpu.sf != cpu.of) { pc = 0x1011ab6; continue; }
  pc = 0x1011a94; continue;
 }
 0x1011a94 => {
  { let v: u32 = cpu.r32(0x92u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = 0xfff60000u32; cpu.w32(0x20u32.wrapping_add(cpu.edx).wrapping_add(cpu.bases[3]), v); }
  { let v: u32 = 0xa0000u32; cpu.w32(0x28u32.wrapping_add(cpu.edx).wrapping_add(cpu.bases[3]), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x1cu32.wrapping_add(cpu.edx).wrapping_add(cpu.bases[3]), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x24u32.wrapping_add(cpu.edx).wrapping_add(cpu.bases[3]), v); }
  { let v: u32 = 0x7eu32.wrapping_add(cpu.ebp); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.flat_ds(0x1011ab5); cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1011ab6 => {
  { let v: u32 = cpu.r32(0x32u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { cpu.sub32(cpu.edi, cpu.ecx); }
  if (cpu.sf != cpu.of) { pc = 0x1011adf; continue; }
  pc = 0x1011abd; continue;
 }
 0x1011abd => {
  { let v: u32 = cpu.r32(0x92u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = 0xfff60000u32; cpu.w32(0x1cu32.wrapping_add(cpu.edx).wrapping_add(cpu.bases[3]), v); }
  { let v: u32 = 0xa0000u32; cpu.w32(0x24u32.wrapping_add(cpu.edx).wrapping_add(cpu.bases[3]), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x20u32.wrapping_add(cpu.edx).wrapping_add(cpu.bases[3]), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x28u32.wrapping_add(cpu.edx).wrapping_add(cpu.bases[3]), v); }
  { let v: u32 = 0x7eu32.wrapping_add(cpu.ebp); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.flat_ds(0x1011ade); cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1011adf => {
  { let v: u32 = cpu.r32(0x72u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x2au32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x1011b0b; continue; }
  pc = 0x1011ae9; continue;
 }
 0x1011ae9 => {
  { let v: u32 = cpu.r32(0x92u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = 0xfff60000u32; cpu.w32(0x1cu32.wrapping_add(cpu.edx).wrapping_add(cpu.bases[3]), v); }
  { let v: u32 = 0xa0000u32; cpu.w32(0x24u32.wrapping_add(cpu.edx).wrapping_add(cpu.bases[3]), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x20u32.wrapping_add(cpu.edx).wrapping_add(cpu.bases[3]), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x28u32.wrapping_add(cpu.edx).wrapping_add(cpu.bases[3]), v); }
  { let v: u32 = 0x7eu32.wrapping_add(cpu.ebp); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.flat_ds(0x1011b0a); cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1011b0b => {
  { let v: u32 = cpu.r32(0x72u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x92u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.edi); cpu.edx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x2fu32.wrapping_add(cpu.eax).wrapping_add(cpu.bases[3]), v); }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.edx, 31u32); cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 1u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x76u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x7au32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.edx, 31u32); cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 1u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x7au32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x92u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.esi = v; }
  { let v: u32 = cpu.edi.wrapping_add(cpu.ebx); cpu.edi = v; }
  { let v: u32 = cpu.esi.wrapping_sub(cpu.ebx); cpu.esi = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.ebx); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x1cu32.wrapping_add(cpu.ecx).wrapping_add(cpu.bases[3]), v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.esi = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x24u32.wrapping_add(cpu.ecx).wrapping_add(cpu.bases[3]), v); }
  { let v: u32 = cpu.sub32(cpu.edi, cpu.eax); cpu.edi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x20u32.wrapping_add(cpu.ecx).wrapping_add(cpu.bases[3]), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x28u32.wrapping_add(cpu.ecx).wrapping_add(cpu.bases[3]), v); }
  { let v: u32 = 0x7eu32.wrapping_add(cpu.ebp); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.flat_ds(0x1011b61); cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1011b62 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edx).wrapping_add(cpu.bases[3])); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.edx).wrapping_add(cpu.bases[3])); cpu.eax = v; }
  { let v: u32 = cpu.r8(0x30u32.wrapping_add(cpu.eax).wrapping_add(cpu.bases[3])) as u32; cpu.esi = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u8 = cpu.r8(0x2fu32.wrapping_add(cpu.eax).wrapping_add(cpu.bases[3])); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.eax & 0xffu32; cpu.eax = v; }
  { let v: u16 = cpu.r16(0x1eu32.wrapping_add(cpu.ebx).wrapping_add(cpu.bases[3])); Cpu::set_low16(&mut cpu.ebx, v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.ebx & 0xffffu32; cpu.ebx = v; }
  { let v: u16 = cpu.r16(0x1eu32.wrapping_add(cpu.edx).wrapping_add(cpu.bases[3])); Cpu::set_low16(&mut cpu.eax, v); }
  { let v: u32 = cpu.ebx.wrapping_sub(cpu.eax); cpu.ebx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = 0x36u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xfffffff6u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.flat_ds(0x1011b91); cpu.push(0x1011b96); f_01094930(cpu); if cpu.returned_to != 0x1011b96 { return; }
  { let v: u32 = cpu.r32(0x6u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x6u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x42u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xeu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if (cpu.sf == cpu.of) { pc = 0x1011bad; continue; }
  pc = 0x1011ba9; continue;
 }
 0x1011ba9 => {
  { let v: u32 = cpu.eax; cpu.edx = v; }
  pc = 0x1011baf; continue;
 }
 0x1011bad => {
  { let v: u32 = cpu.ebx; cpu.edx = v; }
  pc = 0x1011baf; continue;
 }
 0x1011baf => {
  { let v: u32 = cpu.r32(0xfffffffeu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x46u32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.edx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x1011bbb; continue; }
  pc = 0x1011bb9; continue;
 }
 0x1011bb9 => {
  { let v: u32 = cpu.eax; cpu.edx = v; }
  pc = 0x1011bbb; continue;
 }
 0x1011bbb => {
  { let v: u32 = cpu.r32(0xfffffff6u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4au32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.edx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x1011bc7; continue; }
  pc = 0x1011bc5; continue;
 }
 0x1011bc5 => {
  { let v: u32 = cpu.eax; cpu.edx = v; }
  pc = 0x1011bc7; continue;
 }
 0x1011bc7 => {
  { let v: u32 = cpu.r32(0x92u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.eax).wrapping_add(cpu.bases[3])); cpu.ebx = v; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.ebx); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.edi = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 16u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x92u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u8 = cpu.inc8((cpu.eax as u8)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x34u32.wrapping_add(cpu.edx).wrapping_add(cpu.bases[3]), v); }
  { let v: u32 = cpu.r32(0x6u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x6u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4eu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xeu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1011bf8; continue; }
  pc = 0x1011bf4; continue;
 }
 0x1011bf4 => {
  { let v: u32 = cpu.eax; cpu.edx = v; }
  pc = 0x1011bfa; continue;
 }
 0x1011bf8 => {
  { let v: u32 = cpu.ecx; cpu.edx = v; }
  pc = 0x1011bfa; continue;
 }
 0x1011bfa => {
  { let v: u32 = cpu.r32(0xfffffffeu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x52u32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.edx, cpu.eax); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x1011c06; continue; }
  pc = 0x1011c04; continue;
 }
 0x1011c04 => {
  { let v: u32 = cpu.eax; cpu.edx = v; }
  pc = 0x1011c06; continue;
 }
 0x1011c06 => {
  { let v: u32 = cpu.r32(0xfffffff6u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x56u32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.edx, cpu.eax); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x1011c12; continue; }
  pc = 0x1011c10; continue;
 }
 0x1011c10 => {
  { let v: u32 = cpu.eax; cpu.edx = v; }
  pc = 0x1011c12; continue;
 }
 0x1011c12 => {
  { let v: u32 = cpu.r32(0x92u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.eax).wrapping_add(cpu.bases[3])); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.ecx); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.ebx = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 16u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x92u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u8 = cpu.dec8((cpu.eax as u8)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x35u32.wrapping_add(cpu.edx).wrapping_add(cpu.bases[3]), v); }
  { let v: u32 = cpu.r32(0xau32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xau32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x5au32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x12u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if (cpu.sf == cpu.of) { pc = 0x1011c43; continue; }
  pc = 0x1011c3f; continue;
 }
 0x1011c3f => {
  { let v: u32 = cpu.eax; cpu.edx = v; }
  pc = 0x1011c45; continue;
 }
 0x1011c43 => {
  { let v: u32 = cpu.esi; cpu.edx = v; }
  pc = 0x1011c45; continue;
 }
 0x1011c45 => {
  { let v: u32 = cpu.r32(0x2u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x5eu32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.edx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x1011c51; continue; }
  pc = 0x1011c4f; continue;
 }
 0x1011c4f => {
  { let v: u32 = cpu.eax; cpu.edx = v; }
  pc = 0x1011c51; continue;
 }
 0x1011c51 => {
  { let v: u32 = cpu.r32(0xfffffffau32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x62u32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.edx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x1011c5d; continue; }
  pc = 0x1011c5b; continue;
 }
 0x1011c5b => {
  { let v: u32 = cpu.eax; cpu.edx = v; }
  pc = 0x1011c5d; continue;
 }
 0x1011c5d => {
  { let v: u32 = cpu.r32(0x92u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.eax).wrapping_add(cpu.bases[3])); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.ecx); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.esi = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 16u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x92u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u8 = cpu.inc8((cpu.eax as u8)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x36u32.wrapping_add(cpu.edx).wrapping_add(cpu.bases[3]), v); }
  { let v: u32 = cpu.r32(0xau32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xau32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x66u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x12u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.edx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1011c8c; continue; }
  pc = 0x1011c8a; continue;
 }
 0x1011c8a => {
  { let v: u32 = cpu.eax; cpu.edx = v; }
  pc = 0x1011c8c; continue;
 }
 0x1011c8c => {
  { let v: u32 = cpu.r32(0x2u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x6au32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.edx, cpu.eax); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x1011c98; continue; }
  pc = 0x1011c96; continue;
 }
 0x1011c96 => {
  { let v: u32 = cpu.eax; cpu.edx = v; }
  pc = 0x1011c98; continue;
 }
 0x1011c98 => {
  { let v: u32 = cpu.r32(0xfffffffau32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x6eu32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.edx, cpu.eax); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1011ca4; continue; }
  pc = 0x1011ca2; continue;
 }
 0x1011ca2 => {
  { let v: u32 = cpu.edx; cpu.eax = v; }
  pc = 0x1011ca4; continue;
 }
 0x1011ca4 => {
  { let v: u32 = cpu.r32(0x92u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.r32(0x18u32.wrapping_add(cpu.ecx).wrapping_add(cpu.bases[3]))); cpu.edx = v; }
  { let v: u32 = cpu.sar32(cpu.edx, 16u32); cpu.edx = v; }
  { let v: u8 = cpu.dec8((cpu.edx as u8)); Cpu::set_low8(&mut cpu.edx, v); }
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x37u32.wrapping_add(cpu.ecx).wrapping_add(cpu.bases[3]), v); }
  { let v: u32 = cpu.r32(0x26u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.sub32(cpu.ebx, cpu.edx); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x1011cda; continue; }
  pc = 0x1011cbe; continue;
 }
 0x1011cbe => {
  { let v: u32 = 0xfff60000u32; cpu.w32(0x20u32.wrapping_add(cpu.ecx).wrapping_add(cpu.bases[3]), v); }
  { let v: u32 = 0xa0000u32; cpu.w32(0x28u32.wrapping_add(cpu.ecx).wrapping_add(cpu.bases[3]), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x1cu32.wrapping_add(cpu.ecx).wrapping_add(cpu.bases[3]), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x24u32.wrapping_add(cpu.ecx).wrapping_add(cpu.bases[3]), v); }
  { let v: u32 = 0x7eu32.wrapping_add(cpu.ebp); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.flat_ds(0x1011cd9); cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1011cda => {
  { let v: u32 = cpu.r32(0x2eu32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if (cpu.sf != cpu.of) { pc = 0x1011cfd; continue; }
  pc = 0x1011ce1; continue;
 }
 0x1011ce1 => {
  { let v: u32 = 0xfff60000u32; cpu.w32(0x20u32.wrapping_add(cpu.ecx).wrapping_add(cpu.bases[3]), v); }
  { let v: u32 = 0xa0000u32; cpu.w32(0x28u32.wrapping_add(cpu.ecx).wrapping_add(cpu.bases[3]), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x1cu32.wrapping_add(cpu.ecx).wrapping_add(cpu.bases[3]), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x24u32.wrapping_add(cpu.ecx).wrapping_add(cpu.bases[3]), v); }
  { let v: u32 = 0x7eu32.wrapping_add(cpu.ebp); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.flat_ds(0x1011cfc); cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1011cfd => {
  { let v: u32 = cpu.r32(0x32u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { cpu.sub32(cpu.esi, cpu.ecx); }
  if (cpu.sf != cpu.of) { pc = 0x1011d26; continue; }
  pc = 0x1011d04; continue;
 }
 0x1011d04 => {
  { let v: u32 = cpu.r32(0x92u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = 0xfff60000u32; cpu.w32(0x1cu32.wrapping_add(cpu.edx).wrapping_add(cpu.bases[3]), v); }
  { let v: u32 = 0xa0000u32; cpu.w32(0x24u32.wrapping_add(cpu.edx).wrapping_add(cpu.bases[3]), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x20u32.wrapping_add(cpu.edx).wrapping_add(cpu.bases[3]), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x28u32.wrapping_add(cpu.edx).wrapping_add(cpu.bases[3]), v); }
  { let v: u32 = 0x7eu32.wrapping_add(cpu.ebp); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.flat_ds(0x1011d25); cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1011d26 => {
  { let v: u32 = cpu.r32(0x2au32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x1011d5d; continue; }
  pc = 0x1011d2d; continue;
 }
 0x1011d2d => {
  { let v: u32 = cpu.r32(0x92u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = 0xfff60000u32; cpu.w32(0x1cu32.wrapping_add(cpu.edx).wrapping_add(cpu.bases[3]), v); }
  { let v: u32 = 0xa0000u32; cpu.w32(0x24u32.wrapping_add(cpu.edx).wrapping_add(cpu.bases[3]), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x20u32.wrapping_add(cpu.edx).wrapping_add(cpu.bases[3]), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x28u32.wrapping_add(cpu.edx).wrapping_add(cpu.bases[3]), v); }
  { let v: u32 = 0x7eu32.wrapping_add(cpu.ebp); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.flat_ds(0x1011d4e); cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1011d4f => {
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.edi.wrapping_add(0x4u32); cpu.edi = v; }
  { cpu.sub32(cpu.esi, 0x4u32); }
  if (cpu.sf != cpu.of) { pc = 0x1011d62; continue; }
  pc = 0x1011d58; continue;
 }
 0x1011d58 => {
  pc = 0x1011ddf; continue;
 }
 0x1011d5d => {
  { let v: u32 = 0x16u32.wrapping_add(cpu.ebp); cpu.edi = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  pc = 0x1011d62; continue;
 }
 0x1011d62 => {
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.bases[3]), v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x2au32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x26u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0xfffffff6u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ebx = v; }
  cpu.flat_ds(0x1011d77); cpu.push(0x1011d7c); f_01094a94(cpu); if cpu.returned_to != 0x1011d7c { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x1011d85; continue; }
  pc = 0x1011d83; continue;
 }
 0x1011d83 => {
  { let v: u32 = cpu.inc32(cpu.r32(0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.bases[3]))); cpu.w32(0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.bases[3]), v); }
  pc = 0x1011d85; continue;
 }
 0x1011d85 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x2au32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x2eu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0xfffffff6u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.flat_ds(0x1011d92); cpu.push(0x1011d97); f_01094a94(cpu); if cpu.returned_to != 0x1011d97 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x1011da0; continue; }
  pc = 0x1011d9e; continue;
 }
 0x1011d9e => {
  { let v: u32 = cpu.inc32(cpu.r32(0x0u32.wrapping_add(cpu.ebx).wrapping_add(cpu.bases[3]))); cpu.w32(0x0u32.wrapping_add(cpu.ebx).wrapping_add(cpu.bases[3]), v); }
  pc = 0x1011da0; continue;
 }
 0x1011da0 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x32u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x26u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0xfffffff6u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.flat_ds(0x1011dad); cpu.push(0x1011db2); f_01094a94(cpu); if cpu.returned_to != 0x1011db2 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x1011dbb; continue; }
  pc = 0x1011db9; continue;
 }
 0x1011db9 => {
  { let v: u32 = cpu.inc32(cpu.r32(0x0u32.wrapping_add(cpu.ebx).wrapping_add(cpu.bases[3]))); cpu.w32(0x0u32.wrapping_add(cpu.ebx).wrapping_add(cpu.bases[3]), v); }
  pc = 0x1011dbb; continue;
 }
 0x1011dbb => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x32u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x2eu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0xfffffff6u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.flat_ds(0x1011dc8); cpu.push(0x1011dcd); f_01094a94(cpu); if cpu.returned_to != 0x1011dcd { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x1011dd6; continue; }
  pc = 0x1011dd4; continue;
 }
 0x1011dd4 => {
  { let v: u32 = cpu.inc32(cpu.r32(0x0u32.wrapping_add(cpu.ebx).wrapping_add(cpu.bases[3]))); cpu.w32(0x0u32.wrapping_add(cpu.ebx).wrapping_add(cpu.bases[3]), v); }
  pc = 0x1011dd6; continue;
 }
 0x1011dd6 => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.ebx).wrapping_add(cpu.bases[3])), 0x4u32); }
  if !cpu.zf { cpu.poll(); pc = 0x1011d4f; continue; }
  pc = 0x1011ddf; continue;
 }
 0x1011ddf => {
  { cpu.sub32(cpu.esi, 0x4u32); }
  if (cpu.sf != cpu.of) { pc = 0x1011e10; continue; }
  pc = 0x1011de4; continue;
 }
 0x1011de4 => {
  { let v: u32 = cpu.r32(0x16u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0x1au32.wrapping_add(cpu.ebp))); }
  { let v: u8 = ((cpu.sf != cpu.of)) as u8; Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.eax & 0xffu32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x1eu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { cpu.sub32(cpu.ecx, cpu.r32(0x16u32.wrapping_add(cpu.ebp).wrapping_add(cpu.eax.wrapping_mul(4)))); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1011e02; continue; }
  pc = 0x1011dfd; continue;
 }
 0x1011dfd => {
  { let v: u32 = 0x2u32; cpu.esi = v; }
  pc = 0x1011e02; continue;
 }
 0x1011e02 => {
  { let v: u32 = cpu.r32(0x22u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { cpu.sub32(cpu.edi, cpu.r32(0x16u32.wrapping_add(cpu.ebp).wrapping_add(cpu.esi.wrapping_mul(4)))); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1011e10; continue; }
  pc = 0x1011e0b; continue;
 }
 0x1011e0b => {
  { let v: u32 = 0x3u32; cpu.esi = v; }
  pc = 0x1011e10; continue;
 }
 0x1011e10 => {
  { cpu.sub32(cpu.r32(0x16u32.wrapping_add(cpu.ebp).wrapping_add(cpu.esi.wrapping_mul(4))), 0x4u32); }
  if cpu.zf { pc = 0x1011e21; continue; }
  pc = 0x1011e17; continue;
 }
 0x1011e17 => {
  { let v: u32 = cpu.r32(0x92u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x2fu32.wrapping_add(cpu.eax).wrapping_add(cpu.bases[3]), v); }
  pc = 0x1011e21; continue;
 }
 0x1011e21 => {
  { let v: u32 = 0xfffffff6u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.esi.wrapping_mul(8)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x92u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.bases[3])); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x1cu32.wrapping_add(cpu.ebx).wrapping_add(cpu.bases[3]), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax).wrapping_add(cpu.bases[3])); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x20u32.wrapping_add(cpu.ebx).wrapping_add(cpu.bases[3]), v); }
  { let v: u32 = 0x1u32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.eax & 0x3u32; cpu.eax = v; }
  { let v: u32 = 0xfffffff6u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 3u32); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.eax, cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.bases[3])); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x24u32.wrapping_add(cpu.ebx).wrapping_add(cpu.bases[3]), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax).wrapping_add(cpu.bases[3])); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x28u32.wrapping_add(cpu.ebx).wrapping_add(cpu.bases[3]), v); }
  pc = 0x1011e57; continue;
 }
 0x1011e57 => {
  { let v: u32 = 0x7eu32.wrapping_add(cpu.ebp); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.flat_ds(0x1011e5e); cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01011918(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x1011918); } r_01011918(cpu, 0x1011918); }
pub fn f_01011927(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x1011927); } r_01011918(cpu, 0x1011927); }
pub fn f_01011928(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x1011928); } r_01011918(cpu, 0x1011928); }
pub fn f_0101192d(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x101192d); } r_01011918(cpu, 0x101192d); }
fn r_01011918(cpu: &mut Cpu, start: u32) {
 let mut pc: u32 = start;
 loop { match pc {
 0x1011918 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x30u32.wrapping_add(cpu.ebx), v); }
  pc = 0x1011928; continue;
 }
 0x1011927 => {
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0x0u32.wrapping_add(cpu.edx))); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.ebx), v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  let t = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.push(0x101193c); cpu.call(t); if cpu.returned_to != 0x101193c { return; }
  { let v: u32 = 0x0u32; cpu.w32(0x4u32.wrapping_add(cpu.ebx), v); }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x2cu32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  cpu.push(0x1011954); f_0101195c(cpu); if cpu.returned_to != 0x1011954 { return; }
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1011928 => {
  { let v: u8 = 0x2u8; cpu.w8(0x3bu32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.ebx), v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  let t = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.push(0x101193c); cpu.call(t); if cpu.returned_to != 0x101193c { return; }
  { let v: u32 = 0x0u32; cpu.w32(0x4u32.wrapping_add(cpu.ebx), v); }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x2cu32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  cpu.push(0x1011954); f_0101195c(cpu); if cpu.returned_to != 0x1011954 { return; }
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x101192d => {
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  { let v: u8 = (cpu.eax as u8) & 0xcu8; Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.ebx), v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  let t = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.push(0x101193c); cpu.call(t); if cpu.returned_to != 0x101193c { return; }
  { let v: u32 = 0x0u32; cpu.w32(0x4u32.wrapping_add(cpu.ebx), v); }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x2cu32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  cpu.push(0x1011954); f_0101195c(cpu); if cpu.returned_to != 0x1011954 { return; }
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01011e60(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1011e60); }
 let mut pc: u32 = 0x1011e60;
 loop { match pc {
 0x1011e60 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x1011e76; continue; }
  pc = 0x1011e6f; continue;
 }
 0x1011e6f => {
  { let v: u32 = cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  pc = 0x1011e76; continue;
 }
 0x1011e76 => {
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01011e7c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1011e7c); }
 let mut pc: u32 = 0x1011e7c;
 loop { match pc {
 0x1011e7c => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x1011e92; continue; }
  pc = 0x1011e8c; continue;
 }
 0x1011e8c => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  pc = 0x1011e92; continue;
 }
 0x1011e92 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ebx = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x1011e9d; continue; }
  pc = 0x1011e99; continue;
 }
 0x1011e99 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  pc = 0x1011e9d; continue;
 }
 0x1011e9d => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.esi = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if !cpu.zf { pc = 0x1011ea7; continue; }
  pc = 0x1011ea3; continue;
 }
 0x1011ea3 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  pc = 0x1011ea7; continue;
 }
 0x1011ea7 => {
  { let v: u32 = 0x0u32; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01011eb8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1011eb8); }
 let mut pc: u32 = 0x1011eb8;
 loop { match pc {
 0x1011eb8 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1011ed0; continue; }
  pc = 0x1011ec4; continue;
 }
 0x1011ec4 => {
  { cpu.sub32(cpu.edx, cpu.r32(0x8u32.wrapping_add(cpu.eax))); }
  if !cpu.zf { pc = 0x1011eca; continue; }
  pc = 0x1011ec9; continue;
 }
 0x1011ec9 => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1011eca => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { cpu.poll(); pc = 0x1011ec4; continue; }
  pc = 0x1011ed0; continue;
 }
 0x1011ed0 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01011ed4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1011ed4); }
 let mut pc: u32 = 0x1011ed4;
 loop { match pc {
 0x1011ed4 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1011ef5; continue; }
  pc = 0x1011ee6; continue;
 }
 0x1011ee6 => {
  { cpu.sub32(cpu.edx, cpu.r32(0x8u32.wrapping_add(cpu.eax))); }
  if !cpu.zf { pc = 0x1011eef; continue; }
  pc = 0x1011eeb; continue;
 }
 0x1011eeb => {
  { let v: u32 = cpu.eax; cpu.edx = v; }
  pc = 0x1011ef7; continue;
 }
 0x1011eef => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { cpu.poll(); pc = 0x1011ee6; continue; }
  pc = 0x1011ef5; continue;
 }
 0x1011ef5 => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  pc = 0x1011ef7; continue;
 }
 0x1011ef7 => {
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x1011f34; continue; }
  pc = 0x1011efd; continue;
 }
 0x1011efd => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.esi = v; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x1011f0b; continue; }
  pc = 0x1011f05; continue;
 }
 0x1011f05 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  pc = 0x1011f0b; continue;
 }
 0x1011f0b => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x1011f16; continue; }
  pc = 0x1011f12; continue;
 }
 0x1011f12 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  pc = 0x1011f16; continue;
 }
 0x1011f16 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ebp = v; }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  if !cpu.zf { pc = 0x1011f21; continue; }
  pc = 0x1011f1c; continue;
 }
 0x1011f1c => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  pc = 0x1011f21; continue;
 }
 0x1011f21 => {
  { let v: u32 = 0x0u32; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1011f34 => {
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
pub fn f_01011f3c(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x1011f3c); } r_01011f3c(cpu, 0x1011f3c); }
pub fn f_01011f54(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x1011f54); } r_01011f3c(cpu, 0x1011f54); }
fn r_01011f3c(cpu: &mut Cpu, start: u32) {
 let mut pc: u32 = start;
 loop { match pc {
 0x1011f3c => {
  { let v: u8 = ((cpu.eax >> 8) as u8) & cpu.r8(0x0u32.wrapping_add(cpu.eax)); Cpu::set_high8(&mut cpu.eax, v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = 0xf5010120u32; cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)) & (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)).wrapping_add(cpu.esi); cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)) & cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x71010121u32.wrapping_add(cpu.esi)).wrapping_add(cpu.ebp); cpu.w32(0x71010121u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)) & cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x22u32.wrapping_add(cpu.eax)).wrapping_add(cpu.ebx); cpu.w32(0x22u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edx)) & 0x1u8; cpu.w8(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.esi.wrapping_add(cpu.esi); cpu.esi = v; }
  { let v: u8 = (cpu.eax as u8) & cpu.r8(0x0u32.wrapping_add(cpu.ecx)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.r32(0x231a0101u32.wrapping_add(cpu.edx)).wrapping_add(cpu.ebp); cpu.w32(0x231a0101u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u8 = cpu.shl8(cpu.r8(0x0u32.wrapping_add(cpu.edx)), 1u32); cpu.w8(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.add32(cpu.r32(0x0u32.wrapping_add(cpu.ecx)), cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  f_01011f6c(cpu); return;
 }
 0x1011f54 => {
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u8 = (cpu.eax as u8) & cpu.r8(0x0u32.wrapping_add(cpu.ecx)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.r32(0xf6010122u32.wrapping_add(cpu.edx)).wrapping_add(cpu.eax); cpu.w32(0xf6010122u32.wrapping_add(cpu.edx), v); }
  { let v: u8 = (cpu.eax as u8) & cpu.r8(0x0u32.wrapping_add(cpu.ecx)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.r32(0x231a0101u32.wrapping_add(cpu.edx)).wrapping_add(cpu.ebp); cpu.w32(0x231a0101u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u8 = cpu.shl8(cpu.r8(0x0u32.wrapping_add(cpu.edx)), 1u32); cpu.w8(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.add32(cpu.r32(0x0u32.wrapping_add(cpu.ecx)), cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  f_01011f6c(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01011f6c(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x1011f6c); } r_01011f6c(cpu, 0x1011f6c); }
pub fn f_01012022(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x1012022); } r_01011f6c(cpu, 0x1012022); }
pub fn f_01012068(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x1012068); } r_01011f6c(cpu, 0x1012068); }
pub fn f_010120b9(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x10120b9); } r_01011f6c(cpu, 0x10120b9); }
pub fn f_010120f5(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x10120f5); } r_01011f6c(cpu, 0x10120f5); }
pub fn f_01012133(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x1012133); } r_01011f6c(cpu, 0x1012133); }
pub fn f_01012171(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x1012171); } r_01011f6c(cpu, 0x1012171); }
pub fn f_010121ae(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x10121ae); } r_01011f6c(cpu, 0x10121ae); }
pub fn f_01012258(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x1012258); } r_01011f6c(cpu, 0x1012258); }
pub fn f_01012282(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x1012282); } r_01011f6c(cpu, 0x1012282); }
pub fn f_010122ac(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x10122ac); } r_01011f6c(cpu, 0x10122ac); }
pub fn f_010122d0(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x10122d0); } r_01011f6c(cpu, 0x10122d0); }
pub fn f_010122f6(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x10122f6); } r_01011f6c(cpu, 0x10122f6); }
pub fn f_0101231a(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x101231a); } r_01011f6c(cpu, 0x101231a); }
pub fn f_010124b4(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x10124b4); } r_01011f6c(cpu, 0x10124b4); }
pub fn f_010124f6(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x10124f6); } r_01011f6c(cpu, 0x10124f6); }
pub fn f_010124fe(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x10124fe); } r_01011f6c(cpu, 0x10124fe); }
pub fn f_0101251b(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x101251b); } r_01011f6c(cpu, 0x101251b); }
pub fn f_01012535(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x1012535); } r_01011f6c(cpu, 0x1012535); }
fn r_01011f6c(cpu: &mut Cpu, start: u32) {
 let mut pc: u32 = start;
 loop { match pc {
 0x1011f6c => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x94u32); cpu.esp = v; }
  { let v: u32 = cpu.ebp.wrapping_sub(0x7au32); cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x8eu32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u8 = cpu.r8(0x3bu32.wrapping_add(cpu.ebx)); Cpu::set_low8(&mut cpu.eax, v); }
  { cpu.sub8((cpu.eax as u8), 0x1u8); }
  if cpu.cf { pc = 0x10125e6; continue; }
  pc = 0x1011f8c; continue;
 }
 0x1011f8c => {
  if (cpu.cf || cpu.zf) { pc = 0x10124c0; continue; }
  pc = 0x1011f92; continue;
 }
 0x1011f92 => {
  { cpu.sub8((cpu.eax as u8), 0x2u8); }
  if cpu.zf { pc = 0x101254d; continue; }
  pc = 0x1011f9a; continue;
 }
 0x1011f9a => {
  { let v: u32 = cpu.xor32(cpu.edx, cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = 0x7au32.wrapping_add(cpu.ebp); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1011fa6 => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x66u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x62u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x5au32.wrapping_add(cpu.ebp), v); }
  pc = 0x1011fb1; continue;
 }
 0x1011fb1 => {
  { let v: u32 = cpu.r32(0x11927adu32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x66u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x1011fd5; continue; }
  pc = 0x1011fbe; continue;
 }
 0x1011fbe => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x6u32.wrapping_add(cpu.edx)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x4eu32.wrapping_add(cpu.ebp), v); }
  { cpu.and8(cpu.r8(0x4eu32.wrapping_add(cpu.ebp)), 0x2u8); }
  if cpu.zf { pc = 0x1011fd5; continue; }
  pc = 0x1011fcc; continue;
 }
 0x1011fcc => {
  { let v: u32 = 0x1u32; cpu.w32(0x5eu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1011fda; continue;
 }
 0x1011fd5 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x5eu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1011fda; continue;
 }
 0x1011fda => {
  { let v: u32 = cpu.r32(0x5eu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x56u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x66u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r16(0x0u32.wrapping_add(cpu.eax)) as i16 as i32 as u32; cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x10121eb; continue; }
  pc = 0x1011fee; continue;
 }
 0x1011fee => {
  { cpu.sub32(cpu.r32(0x5eu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if !cpu.zf { pc = 0x10121eb; continue; }
  pc = 0x1011ff8; continue;
 }
 0x1011ff8 => {
  { let v: u32 = cpu.r32(0x62u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x5au32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x66u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x4u32); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x8u32); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x62u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x5au32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x66u32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.eax, 0x6u32); }
  if cpu.cf { cpu.poll(); pc = 0x1011fb1; continue; }
  pc = 0x1012016; continue;
 }
 0x1012016 => {
  { let v: u32 = cpu.xor32(cpu.edx, cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = 0x7au32.wrapping_add(cpu.ebp); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1012022 => {
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 24u32); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 16u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x76u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x32u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x31u32.wrapping_add(cpu.ebx)); cpu.edi = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 24u32); cpu.eax = v; }
  { let v: u32 = cpu.r8(0x39u32.wrapping_add(cpu.ebx)) as u32; cpu.esi = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 16u32); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.edi, 24u32); cpu.edi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x6eu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x33u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.esi, 16u32); cpu.esi = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 24u32); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.edi, 16u32); cpu.edi = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 16u32); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x6au32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1012059; continue;
 }
 0x1012059 => {
  { let v: u32 = cpu.r32(0x5au32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x1012069; continue; }
  pc = 0x1012060; continue;
 }
 0x1012060 => {
  { cpu.sub32(cpu.ecx, 0x1u32); }
  if !cpu.zf { pc = 0x10121ff; continue; }
  pc = 0x1012069; continue;
 }
 0x1012068 => {
  { let v: u8 = cpu.r8(0x45897645u32.wrapping_add(cpu.ebx)).wrapping_add((cpu.ecx as u8)); cpu.w8(0x45897645u32.wrapping_add(cpu.ebx), v); }
  { cpu.port_out((cpu.edx as u16), 1, (cpu.eax as u8) as u32); }
  { let v: u32 = cpu.r32(0x72u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xffffffeau32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffau32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x6eu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xfffffff2u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffeu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x72u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xfffffff6u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x6u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x6eu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x2u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xau32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x76u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xeu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x12u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xffffffe6u32.wrapping_add(cpu.ebp), v); }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0x24u32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.r32(0x5au32.wrapping_add(cpu.ebp)), 0x5u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x101233e; continue; }
  pc = 0x10120af; continue;
 }
 0x1012069 => {
  { let v: u32 = cpu.r32(0x76u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffeeu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x72u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xffffffeau32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffau32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x6eu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xfffffff2u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffeu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x72u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xfffffff6u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x6u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x6eu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x2u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xau32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x76u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xeu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x12u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xffffffe6u32.wrapping_add(cpu.ebp), v); }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0x24u32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.r32(0x5au32.wrapping_add(cpu.ebp)), 0x5u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x101233e; continue; }
  pc = 0x10120af; continue;
 }
 0x10120af => {
  { let v: u32 = cpu.r32(0x62u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  cpu.poll(); pc = cpu.r32(0x1011f54u32.wrapping_add(cpu.eax)); continue;
 }
 0x10120b9 => {
  { let v: u32 = cpu.r32(0x33u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 24u32); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 16u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x76u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x32u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x31u32.wrapping_add(cpu.ebx)); cpu.edi = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 24u32); cpu.eax = v; }
  { let v: u32 = cpu.r8(0x38u32.wrapping_add(cpu.ebx)) as u32; cpu.esi = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 16u32); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.edi, 24u32); cpu.edi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x6eu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.esi, 16u32); cpu.esi = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 24u32); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.edi, 16u32); cpu.edi = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 16u32); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x6au32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72u32.wrapping_add(cpu.ebp), v); }
  cpu.poll(); pc = 0x1012059; continue;
 }
 0x10120f5 => {
  { let v: u32 = cpu.r32(0x31u32.wrapping_add(cpu.ebx)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x32u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.edi, 24u32); cpu.edi = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 24u32); cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x39u32.wrapping_add(cpu.ebx)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.shl32(cpu.edi, 16u32); cpu.edi = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.shl32(cpu.esi, 16u32); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x33u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.ecx, 16u32); cpu.ecx = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 24u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x6eu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 16u32); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x38u32.wrapping_add(cpu.ebx)); Cpu::set_low8(&mut cpu.ecx, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x76u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.shl32(cpu.ecx, 16u32); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x72u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x6au32.wrapping_add(cpu.ebp), v); }
  cpu.poll(); pc = 0x1012059; continue;
 }
 0x1012133 => {
  { let v: u32 = cpu.r32(0x32u32.wrapping_add(cpu.ebx)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x31u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.edi, 24u32); cpu.edi = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 24u32); cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x39u32.wrapping_add(cpu.ebx)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.shl32(cpu.edi, 16u32); cpu.edi = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.shl32(cpu.esi, 16u32); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.ecx, 16u32); cpu.ecx = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 24u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x6eu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 16u32); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x38u32.wrapping_add(cpu.ebx)); Cpu::set_low8(&mut cpu.ecx, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x76u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.shl32(cpu.ecx, 16u32); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x72u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x6au32.wrapping_add(cpu.ebp), v); }
  cpu.poll(); pc = 0x1012059; continue;
 }
 0x1012171 => {
  { let v: u32 = cpu.r32(0x31u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 24u32); cpu.eax = v; }
  { let v: u32 = cpu.r8(0x39u32.wrapping_add(cpu.ebx)) as u32; cpu.esi = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 16u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x6eu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.esi, 16u32); cpu.esi = v; }
  { let v: u8 = cpu.r8(0x38u32.wrapping_add(cpu.ebx)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.sar32(cpu.ecx, 24u32); cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 16u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x6au32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x33u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.ecx, 16u32); cpu.ecx = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 24u32); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 16u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x76u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72u32.wrapping_add(cpu.ebp), v); }
  cpu.poll(); pc = 0x1012059; continue;
 }
 0x10121ae => {
  { let v: u32 = cpu.r32(0x32u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 24u32); cpu.eax = v; }
  { let v: u32 = cpu.r8(0x39u32.wrapping_add(cpu.ebx)) as u32; cpu.esi = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 16u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x33u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x6eu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.esi, 16u32); cpu.esi = v; }
  { let v: u8 = cpu.r8(0x38u32.wrapping_add(cpu.ebx)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.sar32(cpu.ecx, 24u32); cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 16u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x6au32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.ecx, 16u32); cpu.ecx = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 24u32); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 16u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x76u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x72u32.wrapping_add(cpu.ebp), v); }
  cpu.poll(); pc = 0x1012059; continue;
 }
 0x10121eb => {
  { cpu.sub32(cpu.r32(0x5au32.wrapping_add(cpu.ebp)), 0x5u32); }
  if (!cpu.cf && !cpu.zf) { cpu.poll(); pc = 0x1012059; continue; }
  pc = 0x10121f5; continue;
 }
 0x10121f5 => {
  { let v: u32 = cpu.r32(0x62u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  cpu.poll(); pc = cpu.r32(0x1011f3cu32.wrapping_add(cpu.eax)); continue;
 }
 0x10121ff => {
  { let v: u32 = cpu.r32(0x76u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffeeu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x6eu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff2u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x72u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = 0x100u32; cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffau32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x6eu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xffffffeau32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffeu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x6au32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xfffffff6u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x2u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x72u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xau32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x6u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x6au32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xffffffe6u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xeu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x76u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u16 = (cpu.ecx as u16); cpu.w16(0x24u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x12u32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.r32(0x5au32.wrapping_add(cpu.ebp)), 0x5u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x101233e; continue; }
  pc = 0x101224e; continue;
 }
 0x101224e => {
  { let v: u32 = cpu.r32(0x62u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  cpu.poll(); pc = cpu.r32(0x1011f54u32.wrapping_add(cpu.eax)); continue;
 }
 0x1012258 => {
  { let v: u32 = cpu.r32(0x92u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xffffffeau32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0x8u32.wrapping_add(cpu.ecx))); }
  if (cpu.sf == cpu.of) { cpu.poll(); pc = 0x1011ff8; continue; }
  pc = 0x101226a; continue;
 }
 0x101226a => {
  { let v: u32 = 0x7fffu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u16 = (cpu.ecx as u16); cpu.w16(0x1au32.wrapping_add(cpu.ebp), v); }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0x1cu32.wrapping_add(cpu.ebp), v); }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0x18u32.wrapping_add(cpu.ebp), v); }
  pc = 0x101233e; continue;
 }
 0x1012282 => {
  { let v: u32 = cpu.r32(0x92u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xffffffeau32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0x8u32.wrapping_add(cpu.ecx))); }
  if (cpu.zf || cpu.sf != cpu.of) { cpu.poll(); pc = 0x1011ff8; continue; }
  pc = 0x1012294; continue;
 }
 0x1012294 => {
  { let v: u32 = 0xffff8000u32; cpu.eax = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0x1au32.wrapping_add(cpu.ebp), v); }
  { let v: u16 = (cpu.ecx as u16); cpu.w16(0x1cu32.wrapping_add(cpu.ebp), v); }
  { let v: u16 = (cpu.ecx as u16); cpu.w16(0x18u32.wrapping_add(cpu.ebp), v); }
  pc = 0x101233e; continue;
 }
 0x10122ac => {
  { let v: u32 = cpu.r32(0x92u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xffffffeeu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0x4u32.wrapping_add(cpu.ecx))); }
  if (cpu.sf == cpu.of) { cpu.poll(); pc = 0x1011ff8; continue; }
  pc = 0x10122be; continue;
 }
 0x10122be => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u16 = (cpu.ecx as u16); cpu.w16(0x1au32.wrapping_add(cpu.ebp), v); }
  { let v: u16 = (cpu.ecx as u16); cpu.w16(0x18u32.wrapping_add(cpu.ebp), v); }
  { let v: u16 = 0x7fffu16; cpu.w16(0x1cu32.wrapping_add(cpu.ebp), v); }
  pc = 0x101233e; continue;
 }
 0x10122d0 => {
  { let v: u32 = cpu.r32(0x92u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xffffffe6u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0x0u32.wrapping_add(cpu.ecx))); }
  if (cpu.zf || cpu.sf != cpu.of) { cpu.poll(); pc = 0x1011ff8; continue; }
  pc = 0x10122e1; continue;
 }
 0x10122e1 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = 0xffff8000u32; cpu.ecx = v; }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0x1au32.wrapping_add(cpu.ebp), v); }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0x1cu32.wrapping_add(cpu.ebp), v); }
  { let v: u16 = (cpu.ecx as u16); cpu.w16(0x18u32.wrapping_add(cpu.ebp), v); }
  pc = 0x101233e; continue;
 }
 0x10122f6 => {
  { let v: u32 = cpu.r32(0x92u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xffffffeeu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0x4u32.wrapping_add(cpu.ecx))); }
  if (cpu.zf || cpu.sf != cpu.of) { cpu.poll(); pc = 0x1011ff8; continue; }
  pc = 0x1012308; continue;
 }
 0x1012308 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0x1au32.wrapping_add(cpu.ebp), v); }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0x18u32.wrapping_add(cpu.ebp), v); }
  { let v: u16 = 0x8000u16; cpu.w16(0x1cu32.wrapping_add(cpu.ebp), v); }
  pc = 0x101233e; continue;
 }
 0x101231a => {
  { let v: u32 = cpu.r32(0x92u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xffffffe6u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0x0u32.wrapping_add(cpu.ecx))); }
  if (cpu.sf == cpu.of) { cpu.poll(); pc = 0x1011ff8; continue; }
  pc = 0x101232b; continue;
 }
 0x101232b => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = 0x7fffu32; cpu.eax = v; }
  { let v: u16 = (cpu.ecx as u16); cpu.w16(0x1au32.wrapping_add(cpu.ebp), v); }
  { let v: u16 = (cpu.ecx as u16); cpu.w16(0x1cu32.wrapping_add(cpu.ebp), v); }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0x18u32.wrapping_add(cpu.ebp), v); }
  pc = 0x101233e; continue;
 }
 0x101233e => {
  { cpu.sub32(cpu.r32(0x56u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x101236a; continue; }
  pc = 0x1012344; continue;
 }
 0x1012344 => {
  { let v: u32 = cpu.r32(0x117e890u32); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x24u32.wrapping_add(cpu.eax)), 0x0u32); }
  if cpu.zf { pc = 0x1012462; continue; }
  pc = 0x1012353; continue;
 }
 0x1012353 => {
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x2u32; cpu.push(v); }
  { let v = 0x3u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = 0xffffffe6u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x24u32.wrapping_add(cpu.edx)); cpu.push(0x1012362); cpu.call(t); if cpu.returned_to != 0x1012362 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  pc = 0x1012462; continue;
 }
 0x101236a => {
  { let v: u8 = ((cpu.eax >> 8) as u8) ^ ((cpu.eax >> 8) as u8); Cpu::set_high8(&mut cpu.eax, v); }
  { let v: u8 = cpu.r8(0x6u32.wrapping_add(cpu.edx)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u8 = (cpu.eax as u8) & 0xfdu8; Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.ecx | cpu.eax; cpu.ecx = v; }
  { let v: u16 = (cpu.ecx as u16); cpu.w16(0x24u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = cpu.r8(0x2u32.wrapping_add(cpu.edx)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x16u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = cpu.r8(0x4u32.wrapping_add(cpu.edx)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x17u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = cpu.r8(0x126d8a8u32); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x26u32.wrapping_add(cpu.ebp), v); }
  { cpu.sub8(cpu.r8(0x3au32.wrapping_add(cpu.ebx)), 0x0u8); }
  if cpu.zf { pc = 0x10123e8; continue; }
  pc = 0x1012394; continue;
 }
 0x1012394 => {
  { let v: u32 = cpu.r32(0x37u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 24u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x5au32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if !cpu.zf { pc = 0x10123e8; continue; }
  pc = 0x10123a2; continue;
 }
 0x10123a2 => {
  { let v: u32 = cpu.r32(0x11973f8u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x10123e8; continue; }
  pc = 0x10123ab; continue;
 }
 0x10123ab => {
  { let v: u16 = cpu.r16(0x6u32.wrapping_add(cpu.eax)); Cpu::set_low16(&mut cpu.edx, v); }
  { cpu.and8(((cpu.edx >> 8) as u8), 0x1u8); }
  if cpu.zf { pc = 0x10123d3; continue; }
  pc = 0x10123b4; continue;
 }
 0x10123b4 => {
  { let v: u32 = cpu.r32(0x117e890u32); cpu.edx = v; }
  { cpu.sub32(cpu.r32(0x28u32.wrapping_add(cpu.edx)), 0x0u32); }
  if cpu.zf { pc = 0x1012462; continue; }
  pc = 0x10123c4; continue;
 }
 0x10123c4 => {
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xffffffe6u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x28u32.wrapping_add(cpu.edx)); cpu.push(0x10123ce); cpu.call(t); if cpu.returned_to != 0x10123ce { return; }
  pc = 0x101245f; continue;
 }
 0x10123d3 => {
  { let v: u32 = cpu.r32(0x117e890u32); cpu.edx = v; }
  { cpu.sub32(cpu.r32(0x2cu32.wrapping_add(cpu.edx)), 0x0u32); }
  if cpu.zf { pc = 0x1012462; continue; }
  pc = 0x10123e3; continue;
 }
 0x10123e3 => {
  pc = 0x1012455; continue;
 }
 0x10123e8 => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.r16(0x0u32.wrapping_add(cpu.edx)) as i16 as i32 as u32; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x7u32.wrapping_add(cpu.edx)); Cpu::set_low8(&mut cpu.ecx, v); }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x52u32.wrapping_add(cpu.ebp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x101241c; continue; }
  pc = 0x10123f9; continue;
 }
 0x10123f9 => {
  { let v: u32 = cpu.neg32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x1192d54u32); cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 3u32); cpu.eax = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v: u32 = 0x52u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1012417; continue; }
  pc = 0x101240f; continue;
 }
 0x101240f => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x7u32.wrapping_add(cpu.edx)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x52u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1012417; continue;
 }
 0x1012417 => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.ecx)); Cpu::set_low16(&mut cpu.edx, v); }
  pc = 0x101241c; continue;
 }
 0x101241c => {
  { let v: u32 = cpu.edx.wrapping_add(cpu.r32(0x52u32.wrapping_add(cpu.ebp))); cpu.edx = v; }
  { let v: u32 = cpu.imul2_32(cpu.edx, 0xcu32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x1192d78u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.and8(((cpu.edx >> 8) as u8), 0x1u8); }
  if cpu.zf { pc = 0x1012449; continue; }
  pc = 0x1012431; continue;
 }
 0x1012431 => {
  { let v: u32 = cpu.r32(0x117e890u32); cpu.edx = v; }
  { cpu.sub32(cpu.r32(0x28u32.wrapping_add(cpu.edx)), 0x0u32); }
  if cpu.zf { pc = 0x1012462; continue; }
  pc = 0x101243d; continue;
 }
 0x101243d => {
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xffffffe6u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x28u32.wrapping_add(cpu.edx)); cpu.push(0x1012447); cpu.call(t); if cpu.returned_to != 0x1012447 { return; }
  pc = 0x101245f; continue;
 }
 0x1012449 => {
  { let v: u32 = cpu.r32(0x117e890u32); cpu.edx = v; }
  { cpu.sub32(cpu.r32(0x2cu32.wrapping_add(cpu.edx)), 0x0u32); }
  if cpu.zf { pc = 0x1012462; continue; }
  pc = 0x1012455; continue;
 }
 0x1012455 => {
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xffffffe6u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x2cu32.wrapping_add(cpu.edx)); cpu.push(0x101245f); cpu.call(t); if cpu.returned_to != 0x101245f { return; }
  pc = 0x101245f; continue;
 }
 0x101245f => {
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x1012462; continue;
 }
 0x1012462 => {
  { let v: u32 = cpu.r32(0x11927adu32); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { cpu.poll(); pc = 0x1011ff8; continue; }
  pc = 0x1012470; continue;
 }
 0x1012470 => {
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)) as i8 as i32 as u32; cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x2u32); }
  if cpu.zf { cpu.poll(); pc = 0x1011ff8; continue; }
  pc = 0x101247c; continue;
 }
 0x101247c => {
  { let v: u32 = 0xffffffe6u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x11973d4u32); cpu.edi = v; }
  { let v: u32 = cpu.ebx; cpu.edx = v; }
  { let v: u32 = 0x3cu32; cpu.ebx = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.edi); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.edx, 31u32); cpu.edx = v; }
  { let v = cpu.ebx; cpu.idiv32(v); }
  { let v: u32 = cpu.r32(0x5au32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x11927a9u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x10124a6); f_010c8174(cpu); if cpu.returned_to != 0x10124a6 { return; }
  { let v: u32 = cpu.r32(0x11927adu32); cpu.eax = v; }
  { let v: u32 = 0x1u32; cpu.edx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  { let v: u8 = 0x2u8; cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = 0x7au32.wrapping_add(cpu.ebp); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x10124b4 => {
  { let v: u8 = cpu.add8(cpu.r8(0x0u32.wrapping_add(cpu.edx)), (cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = 0x7au32.wrapping_add(cpu.ebp); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x10124c0 => {
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x42u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x46u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x4au32.wrapping_add(cpu.ebp), v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = 0x42u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edi = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x10124f0); f_010a8a70(cpu); if cpu.returned_to != 0x10124f0 { return; }
  { let v: u32 = cpu.r32(0x11927adu32); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x24u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x10125ee; continue; }
  pc = 0x1012500; continue;
 }
 0x10124f6 => {
  { let at = 0xee840fc0u32.wrapping_add(cpu.eax.wrapping_mul(4)); let selector = cpu.r16(at.wrapping_add(4)); let v: u32 = cpu.r32(at); cpu.esp = v; cpu.set_segment(0, selector); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.add8(cpu.r8(0x0u32.wrapping_add(cpu.edi)), (cpu.ecx as u8)); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = 0x2f88300u32; cpu.esi = v; }
  if cpu.zf { pc = 0x10125ee; continue; }
  pc = 0x101250c; continue;
 }
 0x10124fe => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x1012500; continue;
 }
 0x1012500 => {
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) as i8 as i32 as u32; cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x2u32); }
  if cpu.zf { pc = 0x10125ee; continue; }
  pc = 0x101250c; continue;
 }
 0x101250c => {
  { let v: u32 = cpu.r32(0x11973d4u32); cpu.edx = v; }
  { let v: u32 = cpu.ebx.wrapping_sub(cpu.edx); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.edx = v; }
  { let v: u32 = 0x3cu32; cpu.ebx = v; }
  pc = 0x101251b; continue;
 }
 0x101251b => {
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.edx, 31u32); cpu.edx = v; }
  { let v = cpu.ebx; cpu.idiv32(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x11927a9u32); cpu.ebx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1012533); f_010c8174(cpu); if cpu.returned_to != 0x1012533 { return; }
  { let v: u32 = cpu.r32(0x11927adu32); cpu.eax = v; }
  { let v: u32 = 0x1u32; cpu.edx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  { let v: u8 = 0x2u8; cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = 0x7au32.wrapping_add(cpu.ebp); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1012535 => {
  cpu.unimplemented(0x1012535, "Daa");
  { let v: u32 = cpu.sbb32(cpu.r32(0x0u32.wrapping_add(cpu.ecx)), cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = 0x1u32; cpu.edx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  { let v: u8 = 0x2u8; cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = 0x7au32.wrapping_add(cpu.ebp); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x101254d => {
  { let v: u32 = 0x2au32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1012556); f_010ea84c(cpu); if cpu.returned_to != 0x1012556 { return; }
  { let v: u32 = cpu.r32(0x1228668u32); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x25u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1012567); f_010ea810(cpu); if cpu.returned_to != 0x1012567 { return; }
  { let v: u32 = cpu.r32(0x11927adu32); cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x10125c1; continue; }
  pc = 0x1012574; continue;
 }
 0x1012574 => {
  { let v: u32 = cpu.r32(0x11927a9u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.eax)); cpu.esi = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x24u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  let t = cpu.r32(0x30u32.wrapping_add(cpu.edx)); cpu.push(0x101258b); cpu.call(t); if cpu.returned_to != 0x101258b { return; }
  { let v: u32 = cpu.r32(0x11927a9u32); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x24u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x11927adu32); cpu.eax = v; }
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) as i8 as i32 as u32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.sub32(cpu.edx, 0x2u32); }
  if cpu.zf { pc = 0x10125ce; continue; }
  pc = 0x10125a3; continue;
 }
 0x10125a3 => {
  { let v: u8 = 0x2u8; cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = 0x2au32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x10125af); f_010ea810(cpu); if cpu.returned_to != 0x10125af { return; }
  { let v: u32 = 0x1u32; cpu.edx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = 0x7au32.wrapping_add(cpu.ebp); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x10125c1 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  let t = cpu.r32(0x30u32.wrapping_add(cpu.edx)); cpu.push(0x10125cb); cpu.call(t); if cpu.returned_to != 0x10125cb { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x10125ce; continue;
 }
 0x10125ce => {
  { let v: u32 = 0x2au32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x10125d7); f_010ea810(cpu); if cpu.returned_to != 0x10125d7 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.edx, cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = 0x7au32.wrapping_add(cpu.ebp); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x10125e6 => {
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if cpu.zf { cpu.poll(); pc = 0x1011fa6; continue; }
  pc = 0x10125ee; continue;
 }
 0x10125ee => {
  { let v: u32 = cpu.xor32(cpu.edx, cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = 0x7au32.wrapping_add(cpu.ebp); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0101227e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x101227e); }
 let mut pc: u32 = 0x101227e;
 loop { match pc {
 0x101227e => {
  { let v: u32 = 0x8b000000u32; cpu.esp = v; }
  { let v: u32 = 0x8b000000u32.wrapping_add(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  cpu.call(0x0); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01012600(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1012600); }
 let mut pc: u32 = 0x1012600;
 loop { match pc {
 0x1012600 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01012610(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1012610); }
 let mut pc: u32 = 0x1012610;
 loop { match pc {
 0x1012610 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1012622); f_0106596c(cpu); if cpu.returned_to != 0x1012622 { return; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = 0x1175484u32; cpu.w32(0x28u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u8 = cpu.r8(0x20u32.wrapping_add(cpu.eax)); Cpu::set_low8(&mut cpu.edx, v); }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 4u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x1192d4cu32); cpu.edx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x3du32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.shl32(cpu.eax, 2u32); cpu.eax = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x3au32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.eax.wrapping_add(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x2cu32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x3au32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 24u32); cpu.eax = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x30u32.wrapping_add(cpu.ebx), v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x3eu32.wrapping_add(cpu.ebx), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u8 = 0x0u8; cpu.w8(0x3fu32.wrapping_add(cpu.ebx), v); }
  cpu.push(0x1012675); f_01011888(cpu); if cpu.returned_to != 0x1012675 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x3bu32.wrapping_add(cpu.ebx), v); }
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x101268f; continue; }
  pc = 0x1012683; continue;
 }
 0x1012683 => {
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.r32(0x18u32.wrapping_add(cpu.eax)); cpu.push(0x101268c); cpu.call(t); if cpu.returned_to != 0x101268c { return; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  pc = 0x101268f; continue;
 }
 0x101268f => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01012698(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x1012698); } r_01012698(cpu, 0x1012698); }
pub fn f_010126e4(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x10126e4); } r_01012698(cpu, 0x10126e4); }
pub fn f_010126e5(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x10126e5); } r_01012698(cpu, 0x10126e5); }
fn r_01012698(cpu: &mut Cpu, start: u32) {
 let mut pc: u32 = start;
 loop { match pc {
 0x1012698 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { cpu.and8(cpu.r8(0xcu32.wrapping_add(cpu.esp)), 0x4u8); }
  if cpu.zf { pc = 0x10126bf; continue; }
  pc = 0x10126a4; continue;
 }
 0x10126a4 => {
  { let v = 0x1175470u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x10126af); f_01106fa4(cpu); if cpu.returned_to != 0x10126af { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x10126b8); f_0110704c(cpu); if cpu.returned_to != 0x10126b8 { return; }
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x10126bf => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = 0x1175484u32; cpu.w32(0x28u32.wrapping_add(cpu.ebx), v); }
  cpu.push(0x10126ce); f_01065b04(cpu); if cpu.returned_to != 0x10126ce { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u8 = cpu.r8(0xcu32.wrapping_add(cpu.esp)); Cpu::set_low8(&mut cpu.edx, v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { cpu.and8((cpu.edx as u8), 0x2u8); }
  if cpu.zf { pc = 0x10126ec; continue; }
  pc = 0x10126dc; continue;
 }
 0x10126dc => {
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x11973e0u32); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  pc = 0x10126e4; continue;
 }
 0x10126e4 => {
  cpu.push(0x10126e9); f_0101680c(cpu); if cpu.returned_to != 0x10126e9 { return; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  pc = 0x10126ec; continue;
 }
 0x10126e5 => {
  { let v: u32 = cpu.eax & cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u8 = cpu.add8(cpu.r8(0xd88908c4u32.wrapping_add(cpu.ebx)), (cpu.eax as u8)); cpu.w8(0xd88908c4u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x10126ec => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_010126f0(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x10126f0); } r_010126f0(cpu, 0x10126f0); }
pub fn f_010126f6(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x10126f6); } r_010126f0(cpu, 0x10126f6); }
pub fn f_010127a4(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x10127a4); } r_010126f0(cpu, 0x10127a4); }
pub fn f_010127a5(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x10127a5); } r_010126f0(cpu, 0x10127a5); }
pub fn f_010127a9(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x10127a9); } r_010126f0(cpu, 0x10127a9); }
fn r_010126f0(cpu: &mut Cpu, start: u32) {
 let mut pc: u32 = start;
 loop { match pc {
 0x10126f0 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x28u32); cpu.esp = v; }
  pc = 0x10126f6; continue;
 }
 0x10126f6 => {
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  pc = 0x10126fe; continue;
 }
 0x10126fe => {
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { cpu.sub32(cpu.edi, 0xffffffffu32); }
  if cpu.zf { pc = 0x1012779; continue; }
  pc = 0x1012708; continue;
 }
 0x1012708 => {
  { let v = 0x21u32; cpu.push(v); }
  { let v: u32 = 0x4u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x40u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x1012719); f_010cf7fc(cpu); if cpu.returned_to != 0x1012719 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v = 0x40u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x11973e0u32); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x101272a); f_0101679c(cpu); if cpu.returned_to != 0x101272a { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1012741; continue; }
  pc = 0x1012731; continue;
 }
 0x1012731 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x4u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x101273e); f_01012610(cpu); if cpu.returned_to != 0x101273e { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x1012741; continue;
 }
 0x1012741 => {
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u8 = cpu.r8(0x33u32.wrapping_add(cpu.ecx)); Cpu::set_low8(&mut cpu.ecx, v); }
  { let v: u32 = cpu.and32(cpu.ecx, 0xffu32); cpu.ecx = v; }
  if cpu.zf { pc = 0x1012760; continue; }
  pc = 0x1012751; continue;
 }
 0x1012751 => {
  { let v: u32 = cpu.shl32(cpu.ecx, 2u32); cpu.ecx = v; }
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x36u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ebx.wrapping_add(cpu.ecx); cpu.ebx = v; }
  { let v: u8 = cpu.r8(0x17u32.wrapping_add(cpu.eax)) | 0x80u8; cpu.w8(0x17u32.wrapping_add(cpu.eax), v); }
  pc = 0x1012766; continue;
 }
 0x1012760 => {
  { let v: u16 = 0xffffu16; cpu.w16(0x36u32.wrapping_add(cpu.eax), v); }
  pc = 0x1012766; continue;
 }
 0x1012766 => {
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u16 = (cpu.esi as u16); cpu.w16(0x34u32.wrapping_add(cpu.edx), v); }
  { let v: u8 = cpu.r8(0x32u32.wrapping_add(cpu.eax)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.eax & 0xffu32; cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.eax); cpu.esi = v; }
  cpu.poll(); pc = 0x10126fe; continue;
 }
 0x1012779 => {
  { let v = 0x4u32; cpu.push(v); }
  { let v: u32 = 0x28u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x40u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x101278a); f_010cf7fc(cpu); if cpu.returned_to != 0x101278a { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = 0x2u32; cpu.push(v); }
  { let v: u32 = cpu.shl32(cpu.eax, 2u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x101279c); f_01106bbc(cpu); if cpu.returned_to != 0x101279c { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.edx, 2u32); cpu.edx = v; }
  pc = 0x10127a6; continue;
 }
 0x10127a4 => {
  if { cpu.ecx = cpu.ecx.wrapping_sub(1); cpu.ecx != 0 } { pc = 0x10127a8; continue; }
  pc = 0x10127a6; continue;
 }
 0x10127a5 => {
  { let v: u8 = (cpu.edx as u8).wrapping_add(cpu.r8(0x50u32.wrapping_add(cpu.edx))); Cpu::set_low8(&mut cpu.edx, v); }
  pc = 0x10127a8; continue;
 }
 0x10127a6 => {
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  pc = 0x10127a8; continue;
 }
 0x10127a8 => {
  { let v = cpu.esi; cpu.push(v); }
  pc = 0x10127a9; continue;
 }
 0x10127a9 => {
  { let v: u32 = cpu.eax; cpu.w32(0x11973e4u32, v); }
  cpu.push(0x10127b3); f_010cf7fc(cpu); if cpu.returned_to != 0x10127b3 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v = 0x4u32; cpu.push(v); }
  { let v = 0x11973f0u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x11973e8u32, v); }
  cpu.push(0x10127cc); f_010cf7fc(cpu); if cpu.returned_to != 0x10127cc { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x11973f0u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x10127dc); f_01106bbc(cpu); if cpu.returned_to != 0x10127dc { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x11973f0u32); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x11973ecu32, v); }
  cpu.push(0x10127f2); f_010cf7fc(cpu); if cpu.returned_to != 0x10127f2 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x28u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01012800(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1012800); }
 let mut pc: u32 = 0x1012800;
 loop { match pc {
 0x1012800 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u8 = cpu.r8(0x2fu32.wrapping_add(cpu.eax)); Cpu::set_low8(&mut cpu.edx, v); }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.shr32(cpu.edx, 1u32); cpu.edx = v; }
  { let v: u8 = cpu.r8(0x30u32.wrapping_add(cpu.eax)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.shl32(cpu.edx, 16u32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.ebx & 0xffu32; cpu.ebx = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.shr32(cpu.ebx, 1u32); cpu.ebx = v; }
  { let v: u32 = 0x8000u32.wrapping_add(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.ebx, 16u32); cpu.ebx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1227cadu32, v); }
  { let v: u32 = 0x8000u32.wrapping_add(cpu.ebx); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1227cb5u32, v); }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x1227ca9u32, v); }
  { let v: u32 = cpu.edx; cpu.w32(0x1227cb1u32, v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u16 = cpu.r16(0x1eu32.wrapping_add(cpu.edx)); Cpu::set_low16(&mut cpu.eax, v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.neg32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.neg32(cpu.ebx); cpu.ebx = v; }
  { let v = 0x1227c75u32; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x1227ca5u32, v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x1227cb9u32, v); }
  { let v = 0x1227ca5u32; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x1227cbdu32, v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x1227cc1u32, v); }
  cpu.push(0x1012880); f_01094b68(cpu); if cpu.returned_to != 0x1012880 { return; }
  { let v: u32 = cpu.r32(0x1227ca5u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.sar32(cpu.edx, 16u32); cpu.edx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x1012895; continue; }
  pc = 0x1012891; continue;
 }
 0x1012891 => {
  { let v: u32 = cpu.edx; cpu.eax = v; }
  pc = 0x1012898; continue;
 }
 0x1012895 => {
  { let v: u32 = 0x1u32.wrapping_add(cpu.edx); cpu.eax = v; }
  pc = 0x1012898; continue;
 }
 0x1012898 => {
  { let v: u32 = cpu.r32(0x1227ca9u32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1227ca5u32, v); }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 16u32); cpu.eax = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if (cpu.sf == cpu.of) { pc = 0x10128ad; continue; }
  pc = 0x10128ac; continue;
 }
 0x10128ac => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  pc = 0x10128ad; continue;
 }
 0x10128ad => {
  { let v: u32 = cpu.eax; cpu.w32(0x1227ca9u32, v); }
  { let v: u32 = cpu.r32(0x1227cadu32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.sar32(cpu.edx, 16u32); cpu.edx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x10128c4; continue; }
  pc = 0x10128c0; continue;
 }
 0x10128c0 => {
  { let v: u32 = cpu.edx; cpu.eax = v; }
  pc = 0x10128c7; continue;
 }
 0x10128c4 => {
  { let v: u32 = 0x1u32.wrapping_add(cpu.edx); cpu.eax = v; }
  pc = 0x10128c7; continue;
 }
 0x10128c7 => {
  { let v: u32 = cpu.eax; cpu.w32(0x1227cadu32, v); }
  { let v: u32 = cpu.r32(0x1227cb1u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.sar32(cpu.edx, 16u32); cpu.edx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x10128de; continue; }
  pc = 0x10128da; continue;
 }
 0x10128da => {
  { let v: u32 = cpu.edx; cpu.eax = v; }
  pc = 0x10128e1; continue;
 }
 0x10128de => {
  { let v: u32 = 0x1u32.wrapping_add(cpu.edx); cpu.eax = v; }
  pc = 0x10128e1; continue;
 }
 0x10128e1 => {
  { let v: u32 = cpu.eax; cpu.w32(0x1227cb1u32, v); }
  { let v: u32 = cpu.r32(0x1227cb5u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.sar32(cpu.edx, 16u32); cpu.edx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x10128f8; continue; }
  pc = 0x10128f4; continue;
 }
 0x10128f4 => {
  { let v: u32 = cpu.edx; cpu.eax = v; }
  pc = 0x10128fb; continue;
 }
 0x10128f8 => {
  { let v: u32 = 0x1u32.wrapping_add(cpu.edx); cpu.eax = v; }
  pc = 0x10128fb; continue;
 }
 0x10128fb => {
  { let v: u32 = cpu.eax; cpu.w32(0x1227cb5u32, v); }
  { let v: u32 = cpu.r32(0x1227cb9u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.sar32(cpu.edx, 16u32); cpu.edx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x1012912; continue; }
  pc = 0x101290e; continue;
 }
 0x101290e => {
  { let v: u32 = cpu.edx; cpu.eax = v; }
  pc = 0x1012915; continue;
 }
 0x1012912 => {
  { let v: u32 = 0x1u32.wrapping_add(cpu.edx); cpu.eax = v; }
  pc = 0x1012915; continue;
 }
 0x1012915 => {
  { let v: u32 = cpu.eax; cpu.w32(0x1227cb9u32, v); }
  { let v: u32 = cpu.r32(0x1227cbdu32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.sar32(cpu.edx, 16u32); cpu.edx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x101292c; continue; }
  pc = 0x1012928; continue;
 }
 0x1012928 => {
  { let v: u32 = cpu.edx; cpu.eax = v; }
  pc = 0x101292f; continue;
 }
 0x101292c => {
  { let v: u32 = 0x1u32.wrapping_add(cpu.edx); cpu.eax = v; }
  pc = 0x101292f; continue;
 }
 0x101292f => {
  { let v: u32 = cpu.r32(0x1227cc1u32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1227cbdu32, v); }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 16u32); cpu.eax = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if (cpu.sf == cpu.of) { pc = 0x1012944; continue; }
  pc = 0x1012943; continue;
 }
 0x1012943 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  pc = 0x1012944; continue;
 }
 0x1012944 => {
  { let v: u32 = cpu.eax; cpu.w32(0x1227cc1u32, v); }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01012950(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1012950); }
 let mut pc: u32 = 0x1012950;
 loop { match pc {
 0x1012950 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x24u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x40u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 2u32); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x11983a0u32, v); }
  { let v: u32 = cpu.edx; cpu.w32(0x11973f4u32, v); }
  pc = 0x1012985; continue;
 }
 0x1012985 => {
  { let v: u32 = cpu.r32(0x40u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  { let v: u32 = cpu.dec32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x40u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.ebp, 0xffffffffu32); }
  if cpu.zf { pc = 0x1012ad8; continue; }
  pc = 0x1012997; continue;
 }
 0x1012997 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.ebp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1012ace; continue; }
  pc = 0x10129a9; continue;
 }
 0x10129a9 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.and32(cpu.edx, 0x80u32); cpu.edx = v; }
  if cpu.zf { pc = 0x1012ac1; continue; }
  pc = 0x10129bd; continue;
 }
 0x10129bd => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.and32(cpu.edx, 0x2000000u32); cpu.edx = v; }
  if !cpu.zf { pc = 0x1012ac1; continue; }
  pc = 0x10129cc; continue;
 }
 0x10129cc => {
  { let v: u8 = cpu.r8(0x17u32.wrapping_add(cpu.eax)) | 0x2u8; cpu.w8(0x17u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edi.wrapping_add(0x4u32); cpu.edi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1227c9du32, v); }
  let t = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.push(0x10129e0); cpu.call(t); if cpu.returned_to != 0x10129e0 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x1227d13u32, v); }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x20u32.wrapping_add(cpu.esp), v); }
  { cpu.sub8((cpu.eax as u8), 0x20u8); }
  if !cpu.zf { pc = 0x10129fc; continue; }
  pc = 0x10129f0; continue;
 }
 0x10129f0 => {
  { cpu.sub8((cpu.eax as u8), cpu.r8(0x1227d4du32)); }
  if cpu.zf { pc = 0x1012ac1; continue; }
  pc = 0x10129fc; continue;
 }
 0x10129fc => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1012a03); f_01012d6c(cpu); if cpu.returned_to != 0x1012a03 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1012a54; continue; }
  pc = 0x1012a0a; continue;
 }
 0x1012a0a => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x20u32.wrapping_add(cpu.esp)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u8 = cpu.r8(0x1227d0fu32); Cpu::set_high8(&mut cpu.ecx, v); }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x1227c74u32, v); }
  { cpu.and8(((cpu.ecx >> 8) as u8), ((cpu.ecx >> 8) as u8)); }
  if cpu.zf { pc = 0x1012a33; continue; }
  pc = 0x1012a26; continue;
 }
 0x1012a26 => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1012a2c); f_0106ac8c(cpu); if cpu.returned_to != 0x1012a2c { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1012a54; continue; }
  pc = 0x1012a33; continue;
 }
 0x1012a33 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.r32(0x40u32.wrapping_add(cpu.eax)); cpu.push(0x1012a3c); cpu.call(t); if cpu.returned_to != 0x1012a3c { return; }
  { let v: u8 = cpu.r8(0x1227d62u32); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if !cpu.zf { pc = 0x1012a54; continue; }
  pc = 0x1012a48; continue;
 }
 0x1012a48 => {
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.r32(0x40u32.wrapping_add(cpu.eax)); cpu.push(0x1012a51); cpu.call(t); if cpu.returned_to != 0x1012a51 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x1012a54; continue;
 }
 0x1012a54 => {
  { cpu.sub32(cpu.r32(0x11973f4u32), 0x0u32); }
  if cpu.zf { pc = 0x1012ac1; continue; }
  pc = 0x1012a5d; continue;
 }
 0x1012a5d => {
  { cpu.sub8(cpu.r8(0x1227d8cu32), 0x0u8); }
  if !cpu.zf { pc = 0x1012ab9; continue; }
  pc = 0x1012a66; continue;
 }
 0x1012a66 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.r32(0xb8u32.wrapping_add(cpu.eax)); cpu.push(0x1012a71); cpu.call(t); if cpu.returned_to != 0x1012a71 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1012a7a); f_010657b4(cpu); if cpu.returned_to != 0x1012a7a { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.r32(0xb8u32.wrapping_add(cpu.eax)); cpu.push(0x1012a88); cpu.call(t); if cpu.returned_to != 0x1012a88 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1012a91); f_010657b4(cpu); if cpu.returned_to != 0x1012a91 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.sub32(cpu.esi, 0x1192574u32); }
  if !cpu.zf { pc = 0x1012ab9; continue; }
  pc = 0x1012a9c; continue;
 }
 0x1012a9c => {
  { let v = 0xffu32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.r32(0xb8u32.wrapping_add(cpu.eax)); cpu.push(0x1012aad); cpu.call(t); if cpu.returned_to != 0x1012aad { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1012ab6); f_010648bc(cpu); if cpu.returned_to != 0x1012ab6 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x1012ab9; continue;
 }
 0x1012ab9 => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x11973f4u32, v); }
  pc = 0x1012ac1; continue;
 }
 0x1012ac1 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.ebp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { cpu.poll(); pc = 0x10129a9; continue; }
  pc = 0x1012ace; continue;
 }
 0x1012ace => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)).wrapping_add(0x4u32); cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  cpu.poll(); pc = 0x1012985; continue;
 }
 0x1012ad8 => {
  { cpu.sub32(cpu.edi, cpu.r32(0x18u32.wrapping_add(cpu.esp))); }
  if (cpu.cf || cpu.zf) { pc = 0x1012aef; continue; }
  pc = 0x1012ade; continue;
 }
 0x1012ade => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x17u32.wrapping_add(cpu.eax)); Cpu::set_low8(&mut cpu.edx, v); }
  { let v: u8 = (cpu.edx as u8) & 0xfdu8; Cpu::set_low8(&mut cpu.edx, v); }
  { let v: u32 = cpu.edi.wrapping_sub(0x4u32); cpu.edi = v; }
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x17u32.wrapping_add(cpu.eax), v); }
  cpu.poll(); pc = 0x1012ad8; continue;
 }
 0x1012aef => {
  { cpu.sub8(cpu.r8(0x1227d63u32), 0x0u8); }
  if !cpu.zf { pc = 0x1012b77; continue; }
  pc = 0x1012afc; continue;
 }
 0x1012afc => {
  { cpu.sub32(cpu.r32(0x1cu32.wrapping_add(cpu.esp)), 0x0u32); }
  if cpu.zf { pc = 0x1012b84; continue; }
  pc = 0x1012b07; continue;
 }
 0x1012b07 => {
  { cpu.sub8(cpu.r8(0x1227d62u32), 0x0u8); }
  if !cpu.zf { pc = 0x1012b71; continue; }
  pc = 0x1012b10; continue;
 }
 0x1012b10 => {
  { let v: u32 = cpu.r32(0x1227d0au32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x1227ca1u32); cpu.esi = v; }
  { let v: u32 = cpu.sar32(cpu.edx, 24u32); cpu.edx = v; }
  { cpu.sub32(cpu.ebx, cpu.esi); }
  if !cpu.zf { pc = 0x1012b46; continue; }
  pc = 0x1012b23; continue;
 }
 0x1012b23 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u8 = 0x1u8; Cpu::set_low8(&mut cpu.ecx, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x1227c75u32, v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x1227d63u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x1227c79u32, v); }
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x1012b46; continue; }
  pc = 0x1012b3e; continue;
 }
 0x1012b3e => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1227d35u32, v); }
  pc = 0x1012b46; continue;
 }
 0x1012b46 => {
  { let v: u32 = cpu.r32(0x1227d0au32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x1227ca1u32); cpu.edi = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 24u32); cpu.eax = v; }
  { cpu.sub32(cpu.ebx, cpu.edi); }
  if !cpu.zf { pc = 0x1012b6a; continue; }
  pc = 0x1012b58; continue;
 }
 0x1012b58 => {
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x1227c95u32, v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1012b6a; continue; }
  pc = 0x1012b64; continue;
 }
 0x1012b64 => {
  { let v: u32 = cpu.ebp; cpu.w32(0x1227c99u32, v); }
  pc = 0x1012b6a; continue;
 }
 0x1012b6a => {
  { let v: u8 = 0x1u8; cpu.w8(0x1227d0du32, v); }
  pc = 0x1012b71; continue;
 }
 0x1012b71 => {
  { let v: u8 = cpu.inc8(cpu.r8(0x1227d62u32)); cpu.w8(0x1227d62u32, v); }
  pc = 0x1012b77; continue;
 }
 0x1012b77 => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x24u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1012b84 => {
  { let v: u32 = cpu.r32(0x11983a0u32); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { cpu.poll(); pc = 0x1012b77; continue; }
  pc = 0x1012b8e; continue;
 }
 0x1012b8e => {
  { cpu.sub32(cpu.r32(0x1227c99u32), 0x0u32); }
  if !cpu.zf { cpu.poll(); pc = 0x1012b77; continue; }
  pc = 0x1012b97; continue;
 }
 0x1012b97 => {
  { cpu.sub32(cpu.r32(0x1227c95u32), 0x0u32); }
  if !cpu.zf { cpu.poll(); pc = 0x1012b77; continue; }
  pc = 0x1012ba0; continue;
 }
 0x1012ba0 => {
  { let v: u32 = cpu.r32(0x1227cd1u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u16 = cpu.r16(0x1eu32.wrapping_add(cpu.ebx)); Cpu::set_low16(&mut cpu.edx, v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.esi.wrapping_mul(4)); cpu.eax = v; }
  { cpu.sub32(cpu.edx, cpu.ecx); }
  if !cpu.zf { pc = 0x1012c27; continue; }
  pc = 0x1012bb9; continue;
 }
 0x1012bb9 => {
  { let v: u32 = cpu.eax; cpu.ebp = v; }
  pc = 0x1012bbb; continue;
 }
 0x1012bbb => {
  { let v: u32 = cpu.ebp.wrapping_sub(0x4u32); cpu.ebp = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { cpu.sub32(cpu.ebp, 0xfffffffcu32); }
  if cpu.zf { cpu.poll(); pc = 0x1012b77; continue; }
  pc = 0x1012bc4; continue;
 }
 0x1012bc4 => {
  { let v: u32 = cpu.r32(0x1227d35u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x1227d56u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x1227c89u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x11973fcu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.edx); cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x22u32.wrapping_add(cpu.ebx)); Cpu::set_low8(&mut cpu.edx, v); }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0x20u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x1au32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.ecx); cpu.eax = v; }
  { let v: u16 = cpu.r16(0x16u32.wrapping_add(cpu.esi)); Cpu::set_low16(&mut cpu.ecx, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x1au32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ecx | 0x1001u32; cpu.ecx = v; }
  { let v: u16 = (cpu.ecx as u16); cpu.w16(0x16u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x23u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.and32(cpu.eax, 0x20000000u32); cpu.eax = v; }
  if !cpu.zf { cpu.poll(); pc = 0x1012bbb; continue; }
  pc = 0x1012c07; continue;
 }
 0x1012c07 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1227d70u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1012c14); f_0106aae0(cpu); if cpu.returned_to != 0x1012c14 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v = 0x1227d6cu32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1012c22); f_0106aaa0(cpu); if cpu.returned_to != 0x1012c22 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  cpu.poll(); pc = 0x1012bbb; continue;
 }
 0x1012c27 => {
  { let v: u32 = cpu.eax; cpu.ebp = v; }
  pc = 0x1012c29; continue;
 }
 0x1012c29 => {
  { let v: u32 = cpu.ebp.wrapping_sub(0x4u32); cpu.ebp = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { cpu.sub32(cpu.ebp, 0xfffffffcu32); }
  if cpu.zf { cpu.poll(); pc = 0x1012b77; continue; }
  pc = 0x1012c36; continue;
 }
 0x1012c36 => {
  { let v: u32 = cpu.r32(0x11973fcu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x1227cd1u32); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x1227d4eu32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x8u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1012c5e); f_010c8c88(cpu); if cpu.returned_to != 0x1012c5e { return; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u16 = cpu.r16(0x1eu32.wrapping_add(cpu.ebx)); Cpu::set_low16(&mut cpu.eax, v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1227c75u32; cpu.push(v); }
  { let v: u32 = 0x8u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1012c77); f_010c8d44(cpu); if cpu.returned_to != 0x1012c77 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esp)).wrapping_sub(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.r32(0x4u32.wrapping_add(cpu.esi))); cpu.edx = v; }
  { let v: u32 = cpu.esp; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xcu32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.edx; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  cpu.push(0x1012c97); f_010c8c10(cpu); if cpu.returned_to != 0x1012c97 { return; }
  { let v: u32 = cpu.r32(0x1227d35u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x1227d56u32); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.ecx); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x8u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1012cb5); f_010c8918(cpu); if cpu.returned_to != 0x1012cb5 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u16 = (cpu.edx as u16); cpu.w16(0x20u32.wrapping_add(cpu.esi), v); }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x23u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x1au32.wrapping_add(cpu.esi)).wrapping_add(cpu.eax); cpu.w32(0x1au32.wrapping_add(cpu.esi), v); }
  { let v: u16 = cpu.r16(0x16u32.wrapping_add(cpu.esi)) | 0x1001u16; cpu.w16(0x16u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.and32(cpu.eax, 0x20000000u32); cpu.eax = v; }
  if !cpu.zf { pc = 0x1012cf8; continue; }
  pc = 0x1012cda; continue;
 }
 0x1012cda => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1227d70u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1012ce7); f_0106aae0(cpu); if cpu.returned_to != 0x1012ce7 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v = 0x1227d6cu32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1012cf5); f_0106aaa0(cpu); if cpu.returned_to != 0x1012cf5 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x1012cf8; continue;
 }
 0x1012cf8 => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x1227cd1u32); cpu.ecx = v; }
  { let v: u16 = cpu.r16(0x1eu32.wrapping_add(cpu.ebx)); Cpu::set_low16(&mut cpu.edx, v); }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.ecx); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.r32(0x7cu32.wrapping_add(cpu.eax)); cpu.push(0x1012d0e); cpu.call(t); if cpu.returned_to != 0x1012d0e { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  cpu.poll(); pc = 0x1012c29; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01012d18(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x1012d18); } r_01012d18(cpu, 0x1012d18); }
pub fn f_01012d34(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x1012d34); } r_01012d18(cpu, 0x1012d34); }
pub fn f_01012d50(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x1012d50); } r_01012d18(cpu, 0x1012d50); }
pub fn f_01012d6c(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x1012d6c); } r_01012d18(cpu, 0x1012d6c); }
fn r_01012d18(cpu: &mut Cpu, start: u32) {
 let mut pc: u32 = start;
 loop { match pc {
 0x1012d18 => {
  { let v: u8 = 0x33u8; Cpu::set_high8(&mut cpu.ecx, v); }
  { let v: u32 = cpu.add32(cpu.r32(0x0u32.wrapping_add(cpu.ecx)), cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1012d4d; continue; }
  pc = 0x1012d1e; continue;
 }
 0x1012d1e => {
  { let v: u32 = cpu.add32(cpu.r32(0x0u32.wrapping_add(cpu.ecx)), cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  cpu.unimplemented(0x1012d20, "Outsd");
  cpu.unimplemented(0x1012d21, "Das");
  { let v: u32 = cpu.add32(cpu.r32(0x0u32.wrapping_add(cpu.ecx)), cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  cpu.unimplemented(0x1012d25, "Das");
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { cpu.cf = true; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.xor32(cpu.eax, 0x5801012fu32); cpu.eax = v; }
  cpu.unimplemented(0x1012d31, "Das");
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  pc = 0x1012d34; continue;
 }
 0x1012d34 => {
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)) ^ cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)) ^ cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x9c010131u32.wrapping_add(cpu.edx)).wrapping_add(cpu.ebp); cpu.w32(0x9c010131u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)) ^ cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x31u32.wrapping_add(cpu.ebx)).wrapping_add(cpu.ebp); cpu.w32(0x31u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.add32(cpu.r32(0x0u32.wrapping_add(cpu.ecx)), cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v = cpu.flags(); cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)) ^ cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0xb5010131u32.wrapping_add(cpu.esi)).wrapping_add(cpu.esi); cpu.w32(0xb5010131u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax ^ cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xac010133u32.wrapping_add(cpu.ebp)).wrapping_add(cpu.esi); cpu.w32(0xac010133u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = (cpu.eax as u8) ^ cpu.r8(0x0u32.wrapping_add(cpu.ecx)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.r32(0x2fu32.wrapping_add(cpu.edi)).wrapping_add(cpu.eax); cpu.w32(0x2fu32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.add32(cpu.r32(0x0u32.wrapping_add(cpu.ecx)), cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  if !cpu.zf { pc = 0x1012d94; continue; }
  pc = 0x1012d62; continue;
 }
 0x1012d4d => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)) ^ cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0xb5010133u32.wrapping_add(cpu.ebp)).wrapping_add(cpu.esi); cpu.w32(0xb5010133u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x2f470101u32.wrapping_add(cpu.edx).wrapping_add(cpu.esi.wrapping_mul(1))).wrapping_add(cpu.ebp); cpu.w32(0x2f470101u32.wrapping_add(cpu.edx).wrapping_add(cpu.esi.wrapping_mul(1)), v); }
  { let v: u32 = cpu.add32(cpu.r32(0x0u32.wrapping_add(cpu.ecx)), cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  if !cpu.zf { pc = 0x1012d94; continue; }
  pc = 0x1012d62; continue;
 }
 0x1012d50 => {
  { let v: u8 = 0x33u8; Cpu::set_high8(&mut cpu.ecx, v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u8 = 0x33u8; Cpu::set_high8(&mut cpu.ecx, v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { cpu.lods(1, false); }
  { let v: u8 = (cpu.eax as u8) ^ cpu.r8(0x0u32.wrapping_add(cpu.ecx)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.r32(0x2fu32.wrapping_add(cpu.edi)).wrapping_add(cpu.eax); cpu.w32(0x2fu32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.add32(cpu.r32(0x0u32.wrapping_add(cpu.ecx)), cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  if !cpu.zf { pc = 0x1012d94; continue; }
  pc = 0x1012d62; continue;
 }
 0x1012d62 => {
  { let v: u32 = cpu.add32(cpu.r32(0x0u32.wrapping_add(cpu.ecx)), cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  cpu.unimplemented(0x1012d65, "Das");
  { let v: u32 = cpu.add32(cpu.r32(0x0u32.wrapping_add(cpu.ecx)), cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  cpu.unimplemented(0x1012d68, "Aas");
  { let v: u32 = cpu.eax ^ cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x56u32.wrapping_add(cpu.ebx)).wrapping_add(cpu.edx); cpu.w32(0x56u32.wrapping_add(cpu.ebx), v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x84u32); cpu.esp = v; }
  { let v: u32 = cpu.ebp.wrapping_sub(0x7au32); cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x92u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4eu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x66u32.wrapping_add(cpu.ebp), v); }
  let t = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.push(0x1012d91); cpu.call(t); if cpu.returned_to != 0x1012d91 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x1012d94; continue;
 }
 0x1012d6c => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x84u32); cpu.esp = v; }
  { let v: u32 = cpu.ebp.wrapping_sub(0x7au32); cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x92u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4eu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x66u32.wrapping_add(cpu.ebp), v); }
  let t = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.push(0x1012d91); cpu.call(t); if cpu.returned_to != 0x1012d91 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x1012d94; continue;
 }
 0x1012d94 => {
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x76u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { cpu.sub8((cpu.eax as u8), 0x1u8); }
  { let v: u8 = (cpu.zf) as u8; Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u8 = (cpu.eax as u8); Cpu::set_low8(&mut cpu.edx, v); }
  { let v: u32 = cpu.r32(0x8eu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x1012db7; continue; }
  pc = 0x1012dad; continue;
 }
 0x1012dad => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u8 = cpu.r8(0x2du32.wrapping_add(cpu.eax)); Cpu::set_low8(&mut cpu.edx, v); }
  { let v: u32 = cpu.sar32(cpu.edx, 4u32); cpu.edx = v; }
  pc = 0x1012dba; continue;
 }
 0x1012db7 => {
  { let v: u8 = cpu.r8(0x2du32.wrapping_add(cpu.eax)); Cpu::set_low8(&mut cpu.edx, v); }
  pc = 0x1012dba; continue;
 }
 0x1012dba => {
  { let v: u8 = (cpu.edx as u8); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u8 = (cpu.eax as u8) & 0x3u8; Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = (cpu.eax as u8) as i8 as i32 as u32; cpu.ebx = v; }
  { cpu.and8(cpu.r8(0x76u32.wrapping_add(cpu.ebp)), 0x70u8); }
  if cpu.zf { pc = 0x1012dda; continue; }
  pc = 0x1012dc7; continue;
 }
 0x1012dc7 => {
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x2du32.wrapping_add(cpu.eax)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u8 = (cpu.eax as u8) & 0x3u8; Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = (cpu.eax as u8) as i8 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x52u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x5au32.wrapping_add(cpu.ebp), v); }
  pc = 0x1012de7; continue;
 }
 0x1012dda => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x5au32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x52u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1012de7; continue;
 }
 0x1012de7 => {
  { cpu.sub32(cpu.r32(0x5au32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x1013459; continue; }
  pc = 0x1012df1; continue;
 }
 0x1012df1 => {
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x1013459; continue; }
  pc = 0x1012df9; continue;
 }
 0x1012df9 => {
  { cpu.sub32(cpu.ebx, 0x1u32); }
  if !cpu.zf { pc = 0x1012e13; continue; }
  pc = 0x1012dfe; continue;
 }
 0x1012dfe => {
  { let v: u32 = cpu.r32(0x8eu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1012e0b); f_01069748(cpu); if cpu.returned_to != 0x1012e0b { return; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  pc = 0x101345b; continue;
 }
 0x1012e13 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x3eu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8eu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x42u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u16 = cpu.r16(0x1eu32.wrapping_add(cpu.edx)); Cpu::set_low16(&mut cpu.eax, v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1227c75u32; cpu.push(v); }
  { let v: u32 = 0x3eu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1012e39); f_010c8c88(cpu); if cpu.returned_to != 0x1012e39 { return; }
  { let v: u32 = cpu.r32(0x8eu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u8 = cpu.r8(0x30u32.wrapping_add(cpu.eax)); Cpu::set_low8(&mut cpu.edx, v); }
  { let v: u8 = cpu.r8(0x2fu32.wrapping_add(cpu.eax)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.eax & 0xffu32; cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 16u32); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 1u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x16u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1eu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 16u32); cpu.eax = v; }
  { let v: u32 = cpu.neg32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 1u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x16u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1au32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.neg32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x22u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x1au32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  let t = cpu.r32(0x14u32.wrapping_add(cpu.eax)); cpu.push(0x1012e7f); cpu.call(t); if cpu.returned_to != 0x1012e7f { return; }
  { let v: u8 = cpu.r8(0x76u32.wrapping_add(cpu.ebp)); Cpu::set_low8(&mut cpu.edx, v); }
  { let v: u32 = cpu.shl32(cpu.eax, 16u32); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x56u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x5eu32.wrapping_add(cpu.ebp), v); }
  { cpu.and8((cpu.edx as u8), 0x70u8); }
  if cpu.zf { pc = 0x1012ed8; continue; }
  pc = 0x1012e93; continue;
 }
 0x1012e93 => {
  { let v: u32 = cpu.r32(0x8eu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x8eu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  let t = cpu.r32(0x14u32.wrapping_add(cpu.eax)); cpu.push(0x1012ea6); cpu.call(t); if cpu.returned_to != 0x1012ea6 { return; }
  { let v: u32 = cpu.r32(0x56u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x42u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 16u32); cpu.eax = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x3eu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = cpu.edx; cpu.w32(0x46u32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x1012ec5); f_010ed570(cpu); if cpu.returned_to != 0x1012ec5 { return; }
  { let v: u32 = cpu.r32(0x46u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, cpu.edx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x10133a2; continue; }
  pc = 0x1012ed3; continue;
 }
 0x1012ed3 => {
  pc = 0x1013459; continue;
 }
 0x1012ed8 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x3eu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x16u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1012ee6); f_010968b0(cpu); if cpu.returned_to != 0x1012ee6 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x10133a2; continue; }
  pc = 0x1012ef1; continue;
 }
 0x1012ef1 => {
  { let v: u32 = 0x7au32.wrapping_add(cpu.ebp); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1012ef9 => {
  { let v: u32 = 0x1u32; cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x11973f4u32, v); }
  let t = cpu.r32(0x28u32.wrapping_add(cpu.eax)); cpu.push(0x1012f0b); cpu.call(t); if cpu.returned_to != 0x1012f0b { return; }
  { let v: u32 = cpu.shl32(cpu.eax, 16u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x1227d41u32); cpu.ebx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x1227d35u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.ebx); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.sub32(cpu.edx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x1012f2d; continue; }
  pc = 0x1012f27; continue;
 }
 0x1012f27 => {
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  pc = 0x10133b5; continue;
 }
 0x1012f2d => {
  { let v: u32 = cpu.inc32(cpu.r32(0x4eu32.wrapping_add(cpu.ebp))); cpu.w32(0x4eu32.wrapping_add(cpu.ebp), v); }
  pc = 0x10133b5; continue;
 }
 0x1012f35 => {
  { let v: u32 = 0x1u32; cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x11973f4u32, v); }
  { let v: u32 = cpu.edi.wrapping_add(cpu.ebx); cpu.edi = v; }
  pc = 0x10133b5; continue;
 }
 0x1012f47 => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x11973f4u32, v); }
  { let v: u32 = cpu.edi.wrapping_add(cpu.eax); cpu.edi = v; }
  pc = 0x10133b5; continue;
 }
 0x1012f58 => {
  { let v: u32 = cpu.r32(0x66u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x11973f4u32, v); }
  { let v: u32 = cpu.edx; cpu.w32(0x66u32.wrapping_add(cpu.ebp), v); }
  pc = 0x10133b5; continue;
 }
 0x1012f6f => {
  { let v: u32 = 0x1u32; cpu.w32(0x11973f4u32, v); }
  pc = 0x10133b5; continue;
 }
 0x1012f7e => {
  { let v: u32 = cpu.inc32(cpu.r32(0x66u32.wrapping_add(cpu.ebp))); cpu.w32(0x66u32.wrapping_add(cpu.ebp), v); }
  pc = 0x10133b5; continue;
 }
 0x1012f86 => {
  { let v: u32 = cpu.r32(0x1227d41u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x1227d35u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.ebx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.push(0x1012f9f); cpu.call(t); if cpu.returned_to != 0x1012f9f { return; }
  { let v: u32 = cpu.shl32(cpu.eax, 16u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.ecx); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1012fb0); f_01068d34(cpu); if cpu.returned_to != 0x1012fb0 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { cpu.sub8((cpu.eax as u8), 0x6u8); }
  if (!cpu.cf && !cpu.zf) { pc = 0x10133b5; continue; }
  pc = 0x1012fbb; continue;
 }
 0x1012fbb => {
  { let v: u32 = cpu.and32(cpu.eax, 0xffu32); cpu.eax = v; }
  cpu.poll(); pc = cpu.r32(0x1012d18u32.wrapping_add(cpu.eax.wrapping_mul(4))); continue;
 }
 0x1012fc8 => {
  { let v: u32 = cpu.r32(0x8eu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.eax)); cpu.ebx = v; }
  { let v: u8 = cpu.r8(0x32u32.wrapping_add(cpu.eax)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.eax & 0xffu32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x72u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1012fdf; continue;
 }
 0x1012fdf => {
  { let v: u32 = cpu.r32(0x72u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x72u32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if cpu.zf { pc = 0x10133b5; continue; }
  pc = 0x1012fef; continue;
 }
 0x1012fef => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x3bu32.wrapping_add(cpu.ebx)); Cpu::set_low8(&mut cpu.eax, v); }
  { cpu.sub32(cpu.eax, 0x2u32); }
  if !cpu.zf { pc = 0x1013009; continue; }
  pc = 0x1012ff9; continue;
 }
 0x1012ff9 => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 16u32); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 24u32); cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.ecx); cpu.eax = v; }
  pc = 0x101300f; continue;
 }
 0x1013009 => {
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 24u32); cpu.eax = v; }
  pc = 0x101300f; continue;
 }
 0x101300f => {
  { let v: u32 = cpu.eax; cpu.w32(0x62u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x3bu32.wrapping_add(cpu.ebx)); Cpu::set_low8(&mut cpu.eax, v); }
  { cpu.sub32(cpu.eax, 0x2u32); }
  if !cpu.zf { pc = 0x101302c; continue; }
  pc = 0x101301c; continue;
 }
 0x101301c => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x32u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 16u32); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 24u32); cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.ecx); cpu.eax = v; }
  pc = 0x1013032; continue;
 }
 0x101302c => {
  { let v: u32 = cpu.r32(0x32u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 24u32); cpu.eax = v; }
  pc = 0x1013032; continue;
 }
 0x1013032 => {
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x3bu32.wrapping_add(cpu.ebx)); Cpu::set_low8(&mut cpu.eax, v); }
  { cpu.sub32(cpu.eax, 0x2u32); }
  if !cpu.zf { pc = 0x101304e; continue; }
  pc = 0x101303e; continue;
 }
 0x101303e => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x33u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 16u32); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 24u32); cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.ecx); cpu.eax = v; }
  pc = 0x1013054; continue;
 }
 0x101304e => {
  { let v: u32 = cpu.r32(0x33u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 24u32); cpu.eax = v; }
  pc = 0x1013054; continue;
 }
 0x1013054 => {
  { let v: u32 = cpu.eax; cpu.w32(0x4au32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x3bu32.wrapping_add(cpu.ebx)); Cpu::set_low8(&mut cpu.eax, v); }
  { cpu.sub32(cpu.eax, 0x2u32); }
  if !cpu.zf { pc = 0x1013077; continue; }
  pc = 0x1013061; continue;
 }
 0x1013061 => {
  { let v: u32 = cpu.r32(0x31u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 24u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x46u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x46u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 16u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.ecx); cpu.eax = v; }
  pc = 0x101307d; continue;
 }
 0x1013077 => {
  { let v: u32 = cpu.r32(0x31u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 24u32); cpu.eax = v; }
  pc = 0x101307d; continue;
 }
 0x101307d => {
  { let v: u32 = cpu.shl32(cpu.eax, 16u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x26u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x4au32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 16u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8eu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x2au32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x62u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.edx, 16u32); cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 16u32); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x2eu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x32u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x3au32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 24u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.eax, (cpu.ecx & 0xff)); cpu.eax = v; }
  { let v: u32 = cpu.and32(cpu.eax, cpu.edx); cpu.eax = v; }
  if cpu.zf { pc = 0x10131c9; continue; }
  pc = 0x10130b9; continue;
 }
 0x10130b9 => {
  { let v: u32 = cpu.r32(0x5eu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x3eu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x26u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x10130ca); f_010968b0(cpu); if cpu.returned_to != 0x10130ca { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x10131c9; continue; }
  pc = 0x10130d5; continue;
 }
 0x10130d5 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x3bu32.wrapping_add(cpu.ebx)); Cpu::set_low8(&mut cpu.eax, v); }
  { cpu.sub32(cpu.eax, 0x2u32); }
  if !cpu.zf { pc = 0x10130e7; continue; }
  pc = 0x10130df; continue;
 }
 0x10130df => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 16u32); cpu.eax = v; }
  pc = 0x10130ec; continue;
 }
 0x10130e7 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x38u32.wrapping_add(cpu.ebx)); Cpu::set_low8(&mut cpu.eax, v); }
  pc = 0x10130ec; continue;
 }
 0x10130ec => {
  { let v: u32 = cpu.r32(0x1227d35u32); cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 16u32); cpu.eax = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x3bu32.wrapping_add(cpu.ebx)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.edx; cpu.w32(0x6au32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.eax, 0x2u32); }
  if !cpu.zf { pc = 0x101310c; continue; }
  pc = 0x1013104; continue;
 }
 0x1013104 => {
  { let v: u32 = cpu.r32(0x36u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 16u32); cpu.eax = v; }
  pc = 0x1013111; continue;
 }
 0x101310c => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x39u32.wrapping_add(cpu.ebx)); Cpu::set_low8(&mut cpu.eax, v); }
  pc = 0x1013111; continue;
 }
 0x1013111 => {
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x3bu32.wrapping_add(cpu.ebx)); Cpu::set_low8(&mut cpu.eax, v); }
  { cpu.sub32(cpu.eax, 0x2u32); }
  if !cpu.zf { pc = 0x1013125; continue; }
  pc = 0x101311d; continue;
 }
 0x101311d => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 16u32); cpu.eax = v; }
  pc = 0x101312a; continue;
 }
 0x1013125 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x38u32.wrapping_add(cpu.ebx)); Cpu::set_low8(&mut cpu.eax, v); }
  pc = 0x101312a; continue;
 }
 0x101312a => {
  { let v: u32 = cpu.edx.wrapping_sub(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 16u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x6au32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x6eu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.push(0x1013146); cpu.call(t); if cpu.returned_to != 0x1013146 { return; }
  { let v: u32 = cpu.shl32(cpu.eax, 16u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.edx); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1013157); f_01068d34(cpu); if cpu.returned_to != 0x1013157 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { cpu.sub8((cpu.eax as u8), 0x6u8); }
  if (!cpu.cf && !cpu.zf) { pc = 0x10131c9; continue; }
  pc = 0x101315e; continue;
 }
 0x101315e => {
  { let v: u32 = cpu.and32(cpu.eax, 0xffu32); cpu.eax = v; }
  cpu.poll(); pc = cpu.r32(0x1012d34u32.wrapping_add(cpu.eax.wrapping_mul(4))); continue;
 }
 0x101316b => {
  { let v: u32 = 0x1u32; cpu.edx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x11973f4u32, v); }
  let t = cpu.r32(0x28u32.wrapping_add(cpu.eax)); cpu.push(0x101317d); cpu.call(t); if cpu.returned_to != 0x101317d { return; }
  { let v: u32 = cpu.shl32(cpu.eax, 16u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x6eu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.eax); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x6au32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x1013197; continue; }
  pc = 0x1013194; continue;
 }
 0x1013194 => {
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  pc = 0x10131c9; continue;
 }
 0x1013197 => {
  { let v: u32 = cpu.inc32(cpu.r32(0x4eu32.wrapping_add(cpu.ebp))); cpu.w32(0x4eu32.wrapping_add(cpu.ebp), v); }
  pc = 0x10131c9; continue;
 }
 0x101319c => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x11973f4u32, v); }
  { let v: u32 = cpu.edi.wrapping_add(cpu.eax); cpu.edi = v; }
  pc = 0x10131c9; continue;
 }
 0x10131aa => {
  { let v: u32 = 0x1u32; cpu.w32(0x11973f4u32, v); }
  pc = 0x10131c9; continue;
 }
 0x10131b6 => {
  { let v: u32 = cpu.r32(0x66u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = 0x1u32; cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.ecx); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x11973f4u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x66u32.wrapping_add(cpu.ebp), v); }
  pc = 0x10131c9; continue;
 }
 0x10131c9 => {
  { let v: u32 = cpu.ebx.wrapping_add(0x3cu32); cpu.ebx = v; }
  cpu.poll(); pc = 0x1012fdf; continue;
 }
 0x10131d1 => {
  { cpu.sub32(cpu.ebx, 0x2u32); }
  if cpu.cf { pc = 0x10133b5; continue; }
  pc = 0x10131da; continue;
 }
 0x10131da => {
  if (cpu.cf || cpu.zf) { cpu.poll(); pc = 0x1012f86; continue; }
  pc = 0x10131e0; continue;
 }
 0x10131e0 => {
  { cpu.sub32(cpu.ebx, 0x3u32); }
  if cpu.zf { cpu.poll(); pc = 0x1012fc8; continue; }
  pc = 0x10131e9; continue;
 }
 0x10131e9 => {
  pc = 0x10133b5; continue;
 }
 0x10131ee => {
  { let v: u32 = cpu.r32(0x52u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u8 = cpu.r8(0x30u32.wrapping_add(cpu.eax)); Cpu::set_low8(&mut cpu.edx, v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u8 = cpu.r8(0x2fu32.wrapping_add(cpu.eax)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.eax & 0xffu32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8eu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x52u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u16 = cpu.r16(0x1eu32.wrapping_add(cpu.eax)); Cpu::set_low16(&mut cpu.edx, v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u16 = cpu.r16(0x1eu32.wrapping_add(cpu.ebx)); Cpu::set_low16(&mut cpu.eax, v); }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.eax); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x3eu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xfffffff6u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1013228); f_01094930(cpu); if cpu.returned_to != 0x1013228 { return; }
  { let v: u32 = cpu.r32(0x8eu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if !cpu.zf { pc = 0x101324e; continue; }
  pc = 0x1013239; continue;
 }
 0x1013239 => {
  { let v: u32 = cpu.r32(0x8eu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.r32(0x4u32.wrapping_add(cpu.eax))); }
  if !cpu.zf { pc = 0x101324e; continue; }
  pc = 0x1013247; continue;
 }
 0x1013247 => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  pc = 0x1013250; continue;
 }
 0x101324e => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x1013250; continue;
 }
 0x1013250 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1013354; continue; }
  pc = 0x1013258; continue;
 }
 0x1013258 => {
  { let v: u32 = 0xfffffff6u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x16u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1013265); f_01096a5c(cpu); if cpu.returned_to != 0x1013265 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1013354; continue; }
  pc = 0x1013270; continue;
 }
 0x1013270 => {
  pc = 0x10133b5; continue;
 }
 0x1013275 => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x11973f4u32, v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  let t = cpu.r32(0x28u32.wrapping_add(cpu.eax)); cpu.push(0x1013286); cpu.call(t); if cpu.returned_to != 0x1013286 { return; }
  { let v: u32 = cpu.shl32(cpu.eax, 16u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x1227d41u32); cpu.ebx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x1227d35u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.ebx); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.sub32(cpu.edx, cpu.eax); }
  if (cpu.sf != cpu.of) { cpu.poll(); pc = 0x1012f2d; continue; }
  pc = 0x10132a6; continue;
 }
 0x10132a6 => {
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  pc = 0x10133b5; continue;
 }
 0x10132ac => {
  { let v: u32 = 0x1u32; cpu.w32(0x11973f4u32, v); }
  { cpu.sub8(cpu.r8(0x1227d0fu32), 0x0u8); }
  if !cpu.zf { pc = 0x10133b5; continue; }
  pc = 0x10132c3; continue;
 }
 0x10132c3 => {
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  pc = 0x10132c5; continue;
 }
 0x10132c5 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = 0xfffffff6u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x10132d3); f_01094a94(cpu); if cpu.returned_to != 0x10132d3 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1013337; continue; }
  pc = 0x10132da; continue;
 }
 0x10132da => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = 0xfffffff6u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x10132e4); f_01094ae0(cpu); if cpu.returned_to != 0x10132e4 { return; }
  { let v: u32 = cpu.eax.wrapping_sub(0x4000u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8eu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x36u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u16 = cpu.r16(0x1eu32.wrapping_add(cpu.edx)); Cpu::set_low16(&mut cpu.eax, v); }
  { let v: u32 = cpu.r32(0x36u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v: u32 = 0x36u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = 0x10000u32; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.edx; cpu.w32(0x36u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v = 0x1227cc5u32; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x3au32.wrapping_add(cpu.ebp), v); }
  { let v: u16 = (cpu.edx as u16); cpu.w16(0x38u32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x101331f); f_010c8948(cpu); if cpu.returned_to != 0x101331f { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x1013322; continue;
 }
 0x1013322 => {
  { cpu.sub32(cpu.ebx, 0x4u32); }
  if !cpu.zf { pc = 0x10133b5; continue; }
  pc = 0x101332b; continue;
 }
 0x101332b => {
  { let v: u8 = 0x1u8; cpu.w8(0x1227ccdu32, v); }
  pc = 0x10133b5; continue;
 }
 0x1013337 => {
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, 0x4u32); }
  if (cpu.sf != cpu.of) { cpu.poll(); pc = 0x10132c5; continue; }
  pc = 0x101333d; continue;
 }
 0x101333d => {
  cpu.poll(); pc = 0x1013322; continue;
 }
 0x101333f => {
  { let v: u32 = cpu.r32(0x66u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = 0x1u32; cpu.ebx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.ebx); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x11973f4u32, v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x66u32.wrapping_add(cpu.ebp), v); }
  pc = 0x10133b5; continue;
 }
 0x1013354 => {
  { let v: u32 = cpu.r32(0x1227d41u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x1227d35u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.push(0x101336d); cpu.call(t); if cpu.returned_to != 0x101336d { return; }
  { let v: u32 = cpu.shl32(cpu.eax, 16u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.edx); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x101337e); f_01068d34(cpu); if cpu.returned_to != 0x101337e { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { cpu.sub8((cpu.eax as u8), 0x6u8); }
  if (!cpu.cf && !cpu.zf) { pc = 0x10133b5; continue; }
  pc = 0x1013385; continue;
 }
 0x1013385 => {
  { let v: u32 = cpu.and32(cpu.eax, 0xffu32); cpu.eax = v; }
  cpu.poll(); pc = cpu.r32(0x1012d50u32.wrapping_add(cpu.eax.wrapping_mul(4))); continue;
 }
 0x1013392 => {
  { cpu.sub32(cpu.ebx, 0x2u32); }
  if cpu.cf { pc = 0x10133b5; continue; }
  pc = 0x1013397; continue;
 }
 0x1013397 => {
  { cpu.sub32(cpu.ebx, 0x3u32); }
  if (cpu.cf || cpu.zf) { cpu.poll(); pc = 0x10131ee; continue; }
  pc = 0x10133a0; continue;
 }
 0x10133a0 => {
  pc = 0x10133b5; continue;
 }
 0x10133a2 => {
  { let v: u32 = cpu.r32(0x5au32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, 0x1u32); }
  if cpu.cf { pc = 0x10133b5; continue; }
  pc = 0x10133aa; continue;
 }
 0x10133aa => {
  if (cpu.cf || cpu.zf) { cpu.poll(); pc = 0x10131d1; continue; }
  pc = 0x10133b0; continue;
 }
 0x10133b0 => {
  { cpu.sub32(cpu.ecx, 0x3u32); }
  if (cpu.cf || cpu.zf) { cpu.poll(); pc = 0x1013392; continue; }
  pc = 0x10133b5; continue;
 }
 0x10133b5 => {
  { cpu.and32(cpu.edi, cpu.edi); }
  if !cpu.zf { pc = 0x10133ce; continue; }
  pc = 0x10133b9; continue;
 }
 0x10133b9 => {
  { cpu.sub32(cpu.r32(0x66u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x1013417; continue; }
  pc = 0x10133bf; continue;
 }
 0x10133bf => {
  { cpu.and8(cpu.r8(0x15u32.wrapping_add(cpu.esi)), 0x20u8); }
  if cpu.zf { pc = 0x1013417; continue; }
  pc = 0x10133c5; continue;
 }
 0x10133c5 => {
  { cpu.sub32(cpu.r32(0x1227c70u32), 0x0u32); }
  if (cpu.sf == cpu.of) { pc = 0x1013417; continue; }
  pc = 0x10133ce; continue;
 }
 0x10133ce => {
  { let v: u8 = cpu.r8(0x16u32.wrapping_add(cpu.esi)) | 0x1u8; cpu.w8(0x16u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.and32(cpu.eax, 0x20000000u32); cpu.eax = v; }
  if !cpu.zf { pc = 0x10133fa; continue; }
  pc = 0x10133dc; continue;
 }
 0x10133dc => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1227d70u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x10133e9); f_0106aae0(cpu); if cpu.returned_to != 0x10133e9 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v = 0x1227d6cu32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x10133f7); f_0106aaa0(cpu); if cpu.returned_to != 0x10133f7 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x10133fa; continue;
 }
 0x10133fa => {
  { let v: u32 = cpu.r32(0x11983a0u32); cpu.edi = v; }
  { cpu.sub32(cpu.edi, 0x3e8u32); }
  if (cpu.sf == cpu.of) { pc = 0x1013417; continue; }
  pc = 0x1013408; continue;
 }
 0x1013408 => {
  { let v: u32 = 0x1u32.wrapping_add(cpu.edi); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x11973fcu32.wrapping_add(cpu.edi.wrapping_mul(4)), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x11983a0u32, v); }
  pc = 0x1013417; continue;
 }
 0x1013417 => {
  { cpu.sub8(cpu.r8(0x1227d63u32), 0x0u8); }
  if !cpu.zf { pc = 0x1013459; continue; }
  pc = 0x1013420; continue;
 }
 0x1013420 => {
  { cpu.sub32(cpu.r32(0x4eu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x1013459; continue; }
  pc = 0x1013426; continue;
 }
 0x1013426 => {
  { let v: u32 = cpu.r32(0x1227c6cu32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1227c91u32, v); }
  { let v: u32 = cpu.r32(0x1227c68u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1227c8du32, v); }
  { let v: u32 = cpu.r32(0x1227c8du32); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.ebx, 0x8000u32); cpu.ebx = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x1227c8du32, v); }
  { let v: u32 = 0x7au32.wrapping_add(cpu.ebp); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1013459 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x101345b; continue;
 }
 0x101345b => {
  { let v: u32 = 0x7au32.wrapping_add(cpu.ebp); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01013464(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x1013464); } r_01013464(cpu, 0x1013464); }
pub fn f_01013480(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x1013480); } r_01013464(cpu, 0x1013480); }
pub fn f_0101349c(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x101349c); } r_01013464(cpu, 0x101349c); }
fn r_01013464(cpu: &mut Cpu, start: u32) {
 let mut pc: u32 = start;
 loop { match pc {
 0x1013464 => {
  cpu.unimplemented(0x1013464, "Aas");
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u8 = ((cpu.ebx >> 8) as u8); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax ^ 0x363f0101u32; cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.r32(0x0u32.wrapping_add(cpu.ecx)), cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  if (cpu.sf != cpu.of) { pc = 0x10134ab; continue; }
  pc = 0x1013476; continue;
 }
 0x1013476 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u8 = ((cpu.ebx >> 8) as u8); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.add32(cpu.r32(0x0u32.wrapping_add(cpu.ecx)), cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  cpu.unimplemented(0x101347c, "Aas");
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  pc = 0x1013480; continue;
 }
 0x1013480 => {
  { let v = cpu.eax; cpu.push(v); }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.ecx)), cpu.eax); }
  { let v: u32 = cpu.r32(0x1u32.wrapping_add(cpu.ecx).wrapping_add(cpu.edi.wrapping_mul(1))).wrapping_add(cpu.edi); cpu.w32(0x1u32.wrapping_add(cpu.ecx).wrapping_add(cpu.edi.wrapping_mul(1)), v); }
  { let v: u32 = cpu.r32(0x50010139u32).wrapping_add(cpu.ecx); cpu.w32(0x50010139u32, v); }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.ecx)), cpu.eax); }
  { let v: u32 = cpu.r32(0x7c010138u32.wrapping_add(cpu.edx)).wrapping_add(cpu.ecx); cpu.w32(0x7c010138u32.wrapping_add(cpu.edx), v); }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.ecx)), cpu.eax); }
  { let v: u32 = cpu.r32(0x39u32.wrapping_add(cpu.eax)).wrapping_add(cpu.edx); cpu.w32(0x39u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  pc = 0x101349c; continue;
 }
 0x101349c => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x70u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u8 = cpu.r8(0x1227d4du32); Cpu::set_high8(&mut cpu.eax, v); }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { cpu.sub8(((cpu.eax >> 8) as u8), 0x1u8); }
  { let v: u8 = (cpu.zf) as u8; Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.and32(cpu.edx, 0xffu32); cpu.edx = v; }
  if cpu.zf { pc = 0x10134d6; continue; }
  pc = 0x10134c6; continue;
 }
 0x10134ab => {
  { let v: u32 = cpu.eax & 0x1227d4du32; cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { cpu.sub8(((cpu.eax >> 8) as u8), 0x1u8); }
  { let v: u8 = (cpu.zf) as u8; Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.and32(cpu.edx, 0xffu32); cpu.edx = v; }
  if cpu.zf { pc = 0x10134d6; continue; }
  pc = 0x10134c6; continue;
 }
 0x10134c6 => {
  { let v: u8 = cpu.r8(0x2du32.wrapping_add(cpu.eax)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.eax & 0xffu32; cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 4u32); cpu.eax = v; }
  pc = 0x10134de; continue;
 }
 0x10134d6 => {
  { let v: u8 = cpu.r8(0x2du32.wrapping_add(cpu.eax)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.eax & 0xffu32; cpu.eax = v; }
  pc = 0x10134de; continue;
 }
 0x10134de => {
  { let v: u8 = (cpu.eax as u8) & 0x3u8; Cpu::set_low8(&mut cpu.eax, v); }
  { cpu.sub8((cpu.eax as u8), 0x1u8); }
  if cpu.cf { pc = 0x1013984; continue; }
  pc = 0x10134e8; continue;
 }
 0x10134e8 => {
  { cpu.sub8((cpu.eax as u8), 0x2u8); }
  if (cpu.cf || cpu.zf) { pc = 0x10134f9; continue; }
  pc = 0x10134ec; continue;
 }
 0x10134ec => {
  { cpu.sub8((cpu.eax as u8), 0x3u8); }
  if cpu.zf { pc = 0x10136b6; continue; }
  pc = 0x10134f4; continue;
 }
 0x10134f4 => {
  pc = 0x1013988; continue;
 }
 0x10134f9 => {
  { let v: u32 = cpu.r32(0x1227c75u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x1227c79u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u16 = cpu.r16(0x1eu32.wrapping_add(cpu.esi)); Cpu::set_low16(&mut cpu.eax, v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = 0xffffffe8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x101351a); f_010c8c88(cpu); if cpu.returned_to != 0x101351a { return; }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u8 = cpu.r8(0x30u32.wrapping_add(cpu.eax)); Cpu::set_low8(&mut cpu.edx, v); }
  { let v: u8 = cpu.r8(0x2fu32.wrapping_add(cpu.eax)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.eax & 0xffu32; cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 16u32); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 1u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffa0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffa8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x1227d3du32); cpu.ebx = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 16u32); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.ebx, 16u32); cpu.ebx = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 1u32); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffa4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffacu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0xffffffe8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = cpu.neg32(cpu.edi); cpu.edi = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xffffffa0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = cpu.neg32(cpu.edx); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.w32(0xffffffa0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffa4u32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x101356a); f_010968b0(cpu); if cpu.returned_to != 0x101356a { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1013674; continue; }
  pc = 0x1013575; continue;
 }
 0x1013575 => {
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x101357c => {
  { cpu.sub8(cpu.r8(0x1227d63u32), 0x0u8); }
  if !cpu.zf { pc = 0x1013988; continue; }
  pc = 0x1013589; continue;
 }
 0x1013589 => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffccu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffd0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffd4u32.wrapping_add(cpu.ebp), v); }
  { let v: u16 = cpu.r16(0x1eu32.wrapping_add(cpu.esi)); Cpu::set_low16(&mut cpu.edx, v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xffffffd4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.eax); cpu.ecx = v; }
  { let v: u32 = 0xffffffccu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xffffffd4u32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x10135bf); f_010c8c88(cpu); if cpu.returned_to != 0x10135bf { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v = 0x1227c8du32; cpu.push(v); }
  { let v: u32 = 0xffffffccu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = 0xffffffe8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xffffffa0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x10135d9); f_01096928(cpu); if cpu.returned_to != 0x10135d9 { return; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u16 = cpu.r16(0x1eu32.wrapping_add(cpu.esi)); Cpu::set_low16(&mut cpu.eax, v); }
  { let v: u32 = cpu.r32(0x1227c8du32); cpu.esi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  { let v: u32 = cpu.add32(cpu.esi, cpu.eax); cpu.esi = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x1227c8du32, v); }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x10135fc => {
  { let v: u32 = 0xffffffd8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xffffffe8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xffffffa0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = 0x1u32; cpu.edi = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x1013617); f_01096928(cpu); if cpu.returned_to != 0x1013617 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1013988; continue; }
  pc = 0x1013622; continue;
 }
 0x1013622 => {
  { let v: u32 = 0x10000u32; cpu.w32(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0xffffffd8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1227cc5u32; cpu.push(v); }
  cpu.push(0x1013637); f_010c8948(cpu); if cpu.returned_to != 0x1013637 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x1013988; continue;
 }
 0x101363f => {
  { let v: u8 = cpu.r8(0x16u32.wrapping_add(cpu.esi)) | 0x1u8; cpu.w8(0x16u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.and32(cpu.eax, 0x20000000u32); cpu.eax = v; }
  if !cpu.zf { pc = 0x1013988; continue; }
  pc = 0x1013651; continue;
 }
 0x1013651 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1227d70u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x101365e); f_0106aae0(cpu); if cpu.returned_to != 0x101365e { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v = 0x1227d6cu32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x101366c); f_0106aaa0(cpu); if cpu.returned_to != 0x101366c { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x1013988; continue;
 }
 0x1013674 => {
  { let v: u32 = cpu.r32(0x1227d41u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x1227d35u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.push(0x101368d); cpu.call(t); if cpu.returned_to != 0x101368d { return; }
  { let v: u32 = cpu.shl32(cpu.eax, 16u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.edi); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x101369e); f_01068d34(cpu); if cpu.returned_to != 0x101369e { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { cpu.sub8((cpu.eax as u8), 0x6u8); }
  if (!cpu.cf && !cpu.zf) { pc = 0x1013988; continue; }
  pc = 0x10136a9; continue;
 }
 0x10136a9 => {
  { let v: u32 = cpu.and32(cpu.eax, 0xffu32); cpu.eax = v; }
  cpu.poll(); pc = cpu.r32(0x1013464u32.wrapping_add(cpu.eax.wrapping_mul(4))); continue;
 }
 0x10136b6 => {
  { let v: u32 = cpu.r32(0x1227c75u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x1227c79u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u16 = cpu.r16(0x1eu32.wrapping_add(cpu.esi)); Cpu::set_low16(&mut cpu.eax, v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x10136d7); f_010c8c88(cpu); if cpu.returned_to != 0x10136d7 { return; }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u8 = cpu.r8(0x30u32.wrapping_add(cpu.eax)); Cpu::set_low8(&mut cpu.edx, v); }
  { let v: u8 = cpu.r8(0x2fu32.wrapping_add(cpu.eax)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.eax & 0xffu32; cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 16u32); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 1u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffb0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffb8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 16u32); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 1u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffb4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffbcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x1227d3du32); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 16u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = cpu.neg32(cpu.ebx); cpu.ebx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xffffffb0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = cpu.neg32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffb0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xffffffb4u32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x1013729); f_010968b0(cpu); if cpu.returned_to != 0x1013729 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x10139a4; continue; }
  pc = 0x1013734; continue;
 }
 0x1013734 => {
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.eax)); cpu.ebx = v; }
  { let v: u32 = cpu.r8(0x32u32.wrapping_add(cpu.eax)) as u32; cpu.edi = v; }
  pc = 0x101373e; continue;
 }
 0x101373e => {
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { cpu.sub32(cpu.edi, 0xffffffffu32); }
  if cpu.zf { pc = 0x1013988; continue; }
  pc = 0x1013748; continue;
 }
 0x1013748 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x3bu32.wrapping_add(cpu.ebx)); Cpu::set_low8(&mut cpu.eax, v); }
  { cpu.sub32(cpu.eax, 0x2u32); }
  if !cpu.zf { pc = 0x1013762; continue; }
  pc = 0x1013752; continue;
 }
 0x1013752 => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 16u32); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 24u32); cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.ecx); cpu.eax = v; }
  pc = 0x1013768; continue;
 }
 0x1013762 => {
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 24u32); cpu.eax = v; }
  pc = 0x1013768; continue;
 }
 0x1013768 => {
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x3bu32.wrapping_add(cpu.ebx)); Cpu::set_low8(&mut cpu.eax, v); }
  { cpu.sub32(cpu.eax, 0x2u32); }
  if !cpu.zf { pc = 0x1013784; continue; }
  pc = 0x1013774; continue;
 }
 0x1013774 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x32u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 16u32); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 24u32); cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.ecx); cpu.eax = v; }
  pc = 0x101378a; continue;
 }
 0x1013784 => {
  { let v: u32 = cpu.r32(0x32u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 24u32); cpu.eax = v; }
  pc = 0x101378a; continue;
 }
 0x101378a => {
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x3bu32.wrapping_add(cpu.ebx)); Cpu::set_low8(&mut cpu.eax, v); }
  { cpu.sub32(cpu.eax, 0x2u32); }
  if !cpu.zf { pc = 0x10137a7; continue; }
  pc = 0x1013797; continue;
 }
 0x1013797 => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x33u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 16u32); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 24u32); cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.ecx); cpu.eax = v; }
  pc = 0x10137ad; continue;
 }
 0x10137a7 => {
  { let v: u32 = cpu.r32(0x33u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 24u32); cpu.eax = v; }
  pc = 0x10137ad; continue;
 }
 0x10137ad => {
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x3bu32.wrapping_add(cpu.ebx)); Cpu::set_low8(&mut cpu.eax, v); }
  { cpu.sub32(cpu.eax, 0x2u32); }
  if !cpu.zf { pc = 0x10137ca; continue; }
  pc = 0x10137ba; continue;
 }
 0x10137ba => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x31u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 16u32); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 24u32); cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.ecx); cpu.eax = v; }
  pc = 0x10137d0; continue;
 }
 0x10137ca => {
  { let v: u32 = cpu.r32(0x31u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 24u32); cpu.eax = v; }
  pc = 0x10137d0; continue;
 }
 0x10137d0 => {
  { let v: u32 = cpu.shl32(cpu.eax, 16u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffff90u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 16u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffff94u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.edx, 16u32); cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 16u32); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xffffff9cu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xffffff98u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x3au32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 24u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.eax, (cpu.ecx & 0xff)); cpu.eax = v; }
  { let v: u32 = cpu.and32(cpu.eax, cpu.edx); cpu.eax = v; }
  if cpu.zf { pc = 0x101397c; continue; }
  pc = 0x1013806; continue;
 }
 0x1013806 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xffffff90u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1013817); f_010968b0(cpu); if cpu.returned_to != 0x1013817 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x101397c; continue; }
  pc = 0x1013822; continue;
 }
 0x1013822 => {
  { let v: u32 = cpu.r32(0x1227d41u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x1227d35u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x3bu32.wrapping_add(cpu.ebx)); Cpu::set_low8(&mut cpu.eax, v); }
  { cpu.sub32(cpu.eax, 0x2u32); }
  if !cpu.zf { pc = 0x1013840; continue; }
  pc = 0x1013838; continue;
 }
 0x1013838 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 16u32); cpu.eax = v; }
  pc = 0x1013845; continue;
 }
 0x1013840 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x38u32.wrapping_add(cpu.ebx)); Cpu::set_low8(&mut cpu.eax, v); }
  pc = 0x1013845; continue;
 }
 0x1013845 => {
  { let v: u32 = cpu.shl32(cpu.eax, 16u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x8u32.wrapping_add(cpu.esi))); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x3bu32.wrapping_add(cpu.ebx)); Cpu::set_low8(&mut cpu.eax, v); }
  { cpu.sub32(cpu.eax, 0x2u32); }
  if !cpu.zf { pc = 0x1013861; continue; }
  pc = 0x1013856; continue;
 }
 0x1013856 => {
  { let v: u32 = cpu.r32(0x36u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 16u32); cpu.eax = v; }
  pc = 0x1013866; continue;
 }
 0x1013861 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x39u32.wrapping_add(cpu.ebx)); Cpu::set_low8(&mut cpu.eax, v); }
  pc = 0x1013866; continue;
 }
 0x1013866 => {
  { let v: u32 = cpu.shl32(cpu.eax, 16u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x8u32.wrapping_add(cpu.esi))); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1013872); f_01068d34(cpu); if cpu.returned_to != 0x1013872 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { cpu.sub8((cpu.eax as u8), 0x6u8); }
  if (!cpu.cf && !cpu.zf) { pc = 0x101397c; continue; }
  pc = 0x101387d; continue;
 }
 0x101387d => {
  { let v: u32 = cpu.and32(cpu.eax, 0xffu32); cpu.eax = v; }
  cpu.poll(); pc = cpu.r32(0x1013480u32.wrapping_add(cpu.eax.wrapping_mul(4))); continue;
 }
 0x101388a => {
  { cpu.sub8(cpu.r8(0x1227d63u32), 0x0u8); }
  if !cpu.zf { pc = 0x101397c; continue; }
  pc = 0x1013897; continue;
 }
 0x1013897 => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffc0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffc4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffc8u32.wrapping_add(cpu.ebp), v); }
  { let v: u16 = cpu.r16(0x1eu32.wrapping_add(cpu.esi)); Cpu::set_low16(&mut cpu.edx, v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xffffffc8u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.eax); cpu.edi = v; }
  { let v: u32 = 0xffffffc0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.w32(0xffffffc8u32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x10138cd); f_010c8c88(cpu); if cpu.returned_to != 0x10138cd { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v = 0x1227c8du32; cpu.push(v); }
  { let v: u32 = 0xffffffc0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xffffff90u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x10138ea); f_01096928(cpu); if cpu.returned_to != 0x10138ea { return; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x1227c8du32); cpu.edx = v; }
  { let v: u16 = cpu.r16(0x1eu32.wrapping_add(cpu.esi)); Cpu::set_low16(&mut cpu.eax, v); }
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  { let v: u32 = cpu.add32(cpu.edx, cpu.eax); cpu.edx = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x1227c8du32, v); }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x101390d => {
  { let v: u32 = 0xffffffd8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xffffffb0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = 0x1u32; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x101392e); f_01096928(cpu); if cpu.returned_to != 0x101392e { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x101397c; continue; }
  pc = 0x1013935; continue;
 }
 0x1013935 => {
  { let v: u32 = 0xffffffd8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x10000u32; cpu.edx = v; }
  { let v = 0x1227cc5u32; cpu.push(v); }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x101394b); f_010c8948(cpu); if cpu.returned_to != 0x101394b { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x101397c; continue;
 }
 0x1013950 => {
  { let v: u8 = cpu.r8(0x16u32.wrapping_add(cpu.esi)) | 0x1u8; cpu.w8(0x16u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.and32(cpu.eax, 0x20000000u32); cpu.eax = v; }
  if !cpu.zf { pc = 0x101397c; continue; }
  pc = 0x101395e; continue;
 }
 0x101395e => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1227d70u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x101396b); f_0106aae0(cpu); if cpu.returned_to != 0x101396b { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v = 0x1227d6cu32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1013979); f_0106aaa0(cpu); if cpu.returned_to != 0x1013979 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x101397c; continue;
 }
 0x101397c => {
  { let v: u32 = cpu.ebx.wrapping_add(0x3cu32); cpu.ebx = v; }
  cpu.poll(); pc = 0x101373e; continue;
 }
 0x1013984 => {
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if cpu.zf { pc = 0x10139a2; continue; }
  pc = 0x1013988; continue;
 }
 0x1013988 => {
  { cpu.sub32(cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x10139a2; continue; }
  pc = 0x101398e; continue;
 }
 0x101398e => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  let t = cpu.r32(0xc0u32.wrapping_add(cpu.eax)); cpu.push(0x101399f); cpu.call(t); if cpu.returned_to != 0x101399f { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x10139a2; continue;
 }
 0x10139a2 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x10139a4; continue;
 }
 0x10139a4 => {
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_010139ac(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x10139ac); }
 let mut pc: u32 = 0x10139ac;
 loop { match pc {
 0x10139ac => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x1cu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { cpu.and8(cpu.r8(0x15u32.wrapping_add(cpu.esi)), 0x10u8); }
  { let v: u8 = (cpu.zf) as u8; Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.and32(cpu.eax, 0xffu32); cpu.eax = v; }
  if cpu.zf { pc = 0x1013b5e; continue; }
  pc = 0x10139c9; continue;
 }
 0x10139c9 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  let t = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.push(0x10139cf); cpu.call(t); if cpu.returned_to != 0x10139cf { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and8((cpu.eax as u8), 0x70u8); }
  if cpu.zf { pc = 0x10139da; continue; }
  pc = 0x10139d6; continue;
 }
 0x10139d6 => {
  { let v: u32 = cpu.esi; cpu.ebp = v; }
  pc = 0x10139dc; continue;
 }
 0x10139da => {
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  pc = 0x10139dc; continue;
 }
 0x10139dc => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  let t = cpu.r32(0x10u32.wrapping_add(cpu.eax)); cpu.push(0x10139e3); cpu.call(t); if cpu.returned_to != 0x10139e3 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 16u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1013b5e; continue; }
  pc = 0x10139fb; continue;
 }
 0x10139fb => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u16 = cpu.r16(0x28u32.wrapping_add(cpu.eax)); Cpu::set_low16(&mut cpu.ebx, v); }
  { let v: u32 = cpu.and32(cpu.ebx, 0x4u32); cpu.ebx = v; }
  if cpu.zf { pc = 0x1013b4d; continue; }
  pc = 0x1013a10; continue;
 }
 0x1013a10 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1013b4d; continue; }
  pc = 0x1013a1e; continue;
 }
 0x1013a1e => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.ebx = v; }
  { cpu.sub32(cpu.edi, cpu.esi); }
  if cpu.zf { pc = 0x1013b3a; continue; }
  pc = 0x1013a2e; continue;
 }
 0x1013a2e => {
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  let t = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.push(0x1013a34); cpu.call(t); if cpu.returned_to != 0x1013a34 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and8((cpu.eax as u8), 0x70u8); }
  if cpu.zf { pc = 0x1013a3f; continue; }
  pc = 0x1013a3b; continue;
 }
 0x1013a3b => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
  pc = 0x1013a41; continue;
 }
 0x1013a3f => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x1013a41; continue;
 }
 0x1013a41 => {
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { cpu.and32(cpu.ebp, cpu.ebp); }
  if !cpu.zf { pc = 0x1013a4f; continue; }
  pc = 0x1013a47; continue;
 }
 0x1013a47 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1013b3a; continue; }
  pc = 0x1013a4f; continue;
 }
 0x1013a4f => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x1013a62); f_010ed570(cpu); if cpu.returned_to != 0x1013a62 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.r32(0xcu32.wrapping_add(cpu.esp))); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  let t = cpu.r32(0x10u32.wrapping_add(cpu.eax)); cpu.push(0x1013a74); cpu.call(t); if cpu.returned_to != 0x1013a74 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 16u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.eax); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x1013b3a; continue; }
  pc = 0x1013a8c; continue;
 }
 0x1013a8c => {
  { cpu.and32(cpu.ebp, cpu.ebp); }
  if cpu.zf { pc = 0x1013ae8; continue; }
  pc = 0x1013a90; continue;
 }
 0x1013a90 => {
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x1013aa2); f_01011eb8(cpu); if cpu.returned_to != 0x1013aa2 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1013ae8; continue; }
  pc = 0x1013aa9; continue;
 }
 0x1013aa9 => {
  { let v = 0x3cu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x11973d8u32); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x1013ab7); f_0101679c(cpu); if cpu.returned_to != 0x1013ab7 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1013ac9; continue; }
  pc = 0x1013abe; continue;
 }
 0x1013abe => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1013ac6); f_01011918(cpu); if cpu.returned_to != 0x1013ac6 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x1013ac9; continue;
 }
 0x1013ac9 => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.ebx.wrapping_add(0x30u32); cpu.ebx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1013ad7); f_01011e60(cpu); if cpu.returned_to != 0x1013ad7 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u8 = cpu.inc8(cpu.r8(0x27u32.wrapping_add(cpu.eax))); cpu.w8(0x27u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u8 = cpu.inc8(cpu.r8(0x3eu32.wrapping_add(cpu.eax))); cpu.w8(0x3eu32.wrapping_add(cpu.eax), v); }
  pc = 0x1013ae8; continue;
 }
 0x1013ae8 => {
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x1013b3a; continue; }
  pc = 0x1013aec; continue;
 }
 0x1013aec => {
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ebx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  cpu.push(0x1013afc); f_01011eb8(cpu); if cpu.returned_to != 0x1013afc { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1013b3a; continue; }
  pc = 0x1013b03; continue;
 }
 0x1013b03 => {
  { let v = 0x3cu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x11973d8u32); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x1013b11); f_0101679c(cpu); if cpu.returned_to != 0x1013b11 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1013b23; continue; }
  pc = 0x1013b18; continue;
 }
 0x1013b18 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1013b20); f_01011918(cpu); if cpu.returned_to != 0x1013b20 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x1013b23; continue;
 }
 0x1013b23 => {
  { let v: u32 = 0x30u32.wrapping_add(cpu.ebx); cpu.edi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1013b2d); f_01011e60(cpu); if cpu.returned_to != 0x1013b2d { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u8 = cpu.inc8(cpu.r8(0x27u32.wrapping_add(cpu.eax))); cpu.w8(0x27u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.inc8(cpu.r8(0x3eu32.wrapping_add(cpu.ebx))); cpu.w8(0x3eu32.wrapping_add(cpu.ebx), v); }
  pc = 0x1013b3a; continue;
 }
 0x1013b3a => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { cpu.poll(); pc = 0x1013a1e; continue; }
  pc = 0x1013b4d; continue;
 }
 0x1013b4d => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { cpu.poll(); pc = 0x10139fb; continue; }
  pc = 0x1013b5e; continue;
 }
 0x1013b5e => {
  { let v: u32 = cpu.add32(cpu.esp, 0x1cu32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01013b68(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x1013b68); } r_01013b68(cpu, 0x1013b68); }
pub fn f_01014b54(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x1014b54); } r_01013b68(cpu, 0x1014b54); }
fn r_01013b68(cpu: &mut Cpu, start: u32) {
 let mut pc: u32 = start;
 loop { match pc {
 0x1013b68 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { cpu.and8(cpu.r8(0x15u32.wrapping_add(cpu.esi)), 0x10u8); }
  { let v: u8 = (cpu.zf) as u8; Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.and32(cpu.eax, 0xffu32); cpu.eax = v; }
  if cpu.zf { pc = 0x1013ca1; continue; }
  pc = 0x1013b85; continue;
 }
 0x1013b85 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  let t = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.push(0x1013b8b); cpu.call(t); if cpu.returned_to != 0x1013b8b { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and8((cpu.eax as u8), 0x70u8); }
  if cpu.zf { pc = 0x1013b96; continue; }
  pc = 0x1013b92; continue;
 }
 0x1013b92 => {
  { let v: u32 = cpu.esi; cpu.ebp = v; }
  pc = 0x1013b98; continue;
 }
 0x1013b96 => {
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  pc = 0x1013b98; continue;
 }
 0x1013b98 => {
  { let v: u32 = cpu.ebp; cpu.edi = v; }
  { cpu.and32(cpu.ebp, cpu.ebp); }
  if cpu.zf { pc = 0x1013c28; continue; }
  pc = 0x1013ba2; continue;
 }
 0x1013ba2 => {
  { let v: u32 = cpu.ebp.wrapping_add(0x30u32); cpu.ebp = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  pc = 0x1013ba8; continue;
 }
 0x1013ba8 => {
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x1013ca1; continue; }
  pc = 0x1013bb3; continue;
 }
 0x1013bb3 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edx)); cpu.ebx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.ebp = v; }
  cpu.push(0x1013bc2); f_01011ed4(cpu); if cpu.returned_to != 0x1013bc2 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1013be3; continue; }
  pc = 0x1013bc9; continue;
 }
 0x1013bc9 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x11973d8u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1013bd5); f_0101680c(cpu); if cpu.returned_to != 0x1013bd5 { return; }
  { let v: u8 = cpu.dec8(cpu.r8(0x27u32.wrapping_add(cpu.ebx))); cpu.w8(0x27u32.wrapping_add(cpu.ebx), v); }
  { let v: u8 = cpu.r8(0x3eu32.wrapping_add(cpu.edi)); Cpu::set_high8(&mut cpu.edx, v); }
  { let v: u8 = cpu.dec8(((cpu.edx >> 8) as u8)); Cpu::set_high8(&mut cpu.edx, v); }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u8 = ((cpu.edx >> 8) as u8); cpu.w8(0x3eu32.wrapping_add(cpu.edi), v); }
  pc = 0x1013be3; continue;
 }
 0x1013be3 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  let t = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.push(0x1013be9); cpu.call(t); if cpu.returned_to != 0x1013be9 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and8((cpu.eax as u8), 0x70u8); }
  if cpu.zf { pc = 0x1013bf4; continue; }
  pc = 0x1013bf0; continue;
 }
 0x1013bf0 => {
  { let v: u32 = cpu.ebp; cpu.ebx = v; }
  pc = 0x1013bf6; continue;
 }
 0x1013bf4 => {
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  pc = 0x1013bf6; continue;
 }
 0x1013bf6 => {
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { cpu.poll(); pc = 0x1013ba8; continue; }
  pc = 0x1013bfa; continue;
 }
 0x1013bfa => {
  { let v: u32 = 0x30u32.wrapping_add(cpu.ebx); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1013c04); f_01011ed4(cpu); if cpu.returned_to != 0x1013c04 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { cpu.poll(); pc = 0x1013ba8; continue; }
  pc = 0x1013c0b; continue;
 }
 0x1013c0b => {
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x11973d8u32); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x1013c18); f_0101680c(cpu); if cpu.returned_to != 0x1013c18 { return; }
  { let v: u8 = cpu.dec8(cpu.r8(0x27u32.wrapping_add(cpu.esi))); cpu.w8(0x27u32.wrapping_add(cpu.esi), v); }
  { let v: u8 = cpu.r8(0x3eu32.wrapping_add(cpu.ebx)); Cpu::set_high8(&mut cpu.ecx, v); }
  { let v: u8 = cpu.dec8(((cpu.ecx >> 8) as u8)); Cpu::set_high8(&mut cpu.ecx, v); }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u8 = ((cpu.ecx >> 8) as u8); cpu.w8(0x3eu32.wrapping_add(cpu.ebx), v); }
  cpu.poll(); pc = 0x1013ba8; continue;
 }
 0x1013c28 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.ebp = v; }
  { cpu.and32(cpu.ebp, cpu.ebp); }
  if cpu.zf { pc = 0x1013ca1; continue; }
  pc = 0x1013c33; continue;
 }
 0x1013c33 => {
  { cpu.sub8(cpu.r8(0x27u32.wrapping_add(cpu.esi)), 0x0u8); }
  if cpu.zf { pc = 0x1013ca1; continue; }
  pc = 0x1013c3d; continue;
 }
 0x1013c3d => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1013c98; continue; }
  pc = 0x1013c48; continue;
 }
 0x1013c48 => {
  { cpu.sub8(cpu.r8(0x27u32.wrapping_add(cpu.esi)), 0x0u8); }
  if cpu.zf { pc = 0x1013c98; continue; }
  pc = 0x1013c4e; continue;
 }
 0x1013c4e => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ebx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  let t = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.push(0x1013c56); cpu.call(t); if cpu.returned_to != 0x1013c56 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and8((cpu.eax as u8), 0x70u8); }
  if !cpu.zf { pc = 0x1013c5f; continue; }
  pc = 0x1013c5d; continue;
 }
 0x1013c5d => {
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  pc = 0x1013c5f; continue;
 }
 0x1013c5f => {
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x1013c8f; continue; }
  pc = 0x1013c63; continue;
 }
 0x1013c63 => {
  { let v: u32 = 0x30u32.wrapping_add(cpu.ebx); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1013c6d); f_01011ed4(cpu); if cpu.returned_to != 0x1013c6d { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1013c8f; continue; }
  pc = 0x1013c74; continue;
 }
 0x1013c74 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x11973d8u32); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x1013c81); f_0101680c(cpu); if cpu.returned_to != 0x1013c81 { return; }
  { let v: u8 = cpu.dec8(cpu.r8(0x27u32.wrapping_add(cpu.esi))); cpu.w8(0x27u32.wrapping_add(cpu.esi), v); }
  { let v: u8 = cpu.r8(0x3eu32.wrapping_add(cpu.ebx)); Cpu::set_high8(&mut cpu.edx, v); }
  { let v: u8 = cpu.dec8(((cpu.edx >> 8) as u8)); Cpu::set_high8(&mut cpu.edx, v); }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u8 = ((cpu.edx >> 8) as u8); cpu.w8(0x3eu32.wrapping_add(cpu.ebx), v); }
  pc = 0x1013c8f; continue;
 }
 0x1013c8f => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { cpu.poll(); pc = 0x1013c48; continue; }
  pc = 0x1013c98; continue;
 }
 0x1013c98 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.ebp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { cpu.poll(); pc = 0x1013c33; continue; }
  pc = 0x1013ca1; continue;
 }
 0x1013ca1 => {
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1014b54 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  let t = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.push(0x1014b69); cpu.call(t); if cpu.returned_to != 0x1014b69 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.sub8((cpu.eax as u8), 0x10u8); }
  if !cpu.zf { pc = 0x1014bb5; continue; }
  pc = 0x1014b70; continue;
 }
 0x1014b70 => {
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u16 = cpu.r16(0x28u32.wrapping_add(cpu.eax)); Cpu::set_low16(&mut cpu.edx, v); }
  { cpu.and16((cpu.edx as u16), (cpu.edx as u16)); }
  if cpu.zf { pc = 0x1014bb5; continue; }
  pc = 0x1014b7c; continue;
 }
 0x1014b7c => {
  { let v: u32 = cpu.r32(0x117bb54u32); cpu.ecx = v; }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v: u32 = cpu.r8(0x36u32.wrapping_add(cpu.eax)) as u32; cpu.esi = v; }
  { let v: u16 = (cpu.edx as u16); Cpu::set_low16(&mut cpu.edi, v); }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x1u32; cpu.edx = v; }
  { let v: u32 = cpu.ebx; cpu.esi = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u8 = (cpu.eax as u8) ^ (cpu.eax as u8); Cpu::set_low8(&mut cpu.eax, v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x5u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x4u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x1193c68u32; cpu.push(v); }
  cpu.push(0x1014bb2); f_0109a900(cpu); if cpu.returned_to != 0x1014bb2 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  pc = 0x1014bb5; continue;
 }
 0x1014bb5 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1014bc1); f_0106ada8(cpu); if cpu.returned_to != 0x1014bc1 { return; }
  { let v: u32 = cpu.r32(0x11983a0u32); cpu.ebx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { cpu.poll(); pc = 0x1013ca1; continue; }
  pc = 0x1014bd2; continue;
 }
 0x1014bd2 => {
  { let v: u32 = cpu.ebx; cpu.edi = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ebx.wrapping_mul(4)); cpu.esi = v; }
  pc = 0x1014bdb; continue;
 }
 0x1014bdb => {
  { let v: u32 = cpu.esi.wrapping_sub(0x4u32); cpu.esi = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { cpu.sub32(cpu.esi, 0xfffffffcu32); }
  if cpu.zf { cpu.poll(); pc = 0x1013ca1; continue; }
  pc = 0x1014be8; continue;
 }
 0x1014be8 => {
  { let v: u32 = cpu.r32(0x11973fcu32.wrapping_add(cpu.esi)); cpu.ebx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  let t = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.push(0x1014bf4); cpu.call(t); if cpu.returned_to != 0x1014bf4 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and8((cpu.eax as u8), 0x70u8); }
  if !cpu.zf { cpu.poll(); pc = 0x1014bdb; continue; }
  pc = 0x1014bfb; continue;
 }
 0x1014bfb => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.r32(0x4cu32.wrapping_add(cpu.eax)); cpu.push(0x1014c08); cpu.call(t); if cpu.returned_to != 0x1014c08 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  cpu.poll(); pc = 0x1014bdb; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01013cac(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1013cac); }
 let mut pc: u32 = 0x1013cac;
 loop { match pc {
 0x1013cac => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1013cc0); f_01011eb8(cpu); if cpu.returned_to != 0x1013cc0 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1013cff; continue; }
  pc = 0x1013cc7; continue;
 }
 0x1013cc7 => {
  { let v = 0x3cu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x11973d8u32); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x1013cd5); f_0101679c(cpu); if cpu.returned_to != 0x1013cd5 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1013ce7; continue; }
  pc = 0x1013cdc; continue;
 }
 0x1013cdc => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1013ce4); f_01011918(cpu); if cpu.returned_to != 0x1013ce4 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x1013ce7; continue;
 }
 0x1013ce7 => {
  { let v: u32 = 0x30u32.wrapping_add(cpu.ebx); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1013cf1); f_01011e60(cpu); if cpu.returned_to != 0x1013cf1 { return; }
  { let v: u8 = cpu.inc8(cpu.r8(0x27u32.wrapping_add(cpu.esi))); cpu.w8(0x27u32.wrapping_add(cpu.esi), v); }
  { let v: u8 = cpu.r8(0x3eu32.wrapping_add(cpu.ebx)); Cpu::set_low8(&mut cpu.edx, v); }
  { let v: u8 = cpu.inc8((cpu.edx as u8)); Cpu::set_low8(&mut cpu.edx, v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x3eu32.wrapping_add(cpu.ebx), v); }
  pc = 0x1013cff; continue;
 }
 0x1013cff => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01013d40(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1013d40); }
 let mut pc: u32 = 0x1013d40;
 loop { match pc {
 0x1013d40 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x18u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u16 = cpu.r16(0x1eu32.wrapping_add(cpu.ebx)); Cpu::set_low16(&mut cpu.edx, v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.eax); cpu.ecx = v; }
  { let v: u32 = 0x8u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x1013d85); f_010c8c88(cpu); if cpu.returned_to != 0x1013d85 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u16 = cpu.r16(0x1eu32.wrapping_add(cpu.ebx)); Cpu::set_low16(&mut cpu.edx, v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ebp.wrapping_sub(cpu.eax); cpu.ebp = v; }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x1013dbb); f_010c8c88(cpu); if cpu.returned_to != 0x1013dbb { return; }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u8 = cpu.r8(0x2fu32.wrapping_add(cpu.eax)); Cpu::set_low8(&mut cpu.edx, v); }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.shr32(cpu.edx, 1u32); cpu.edx = v; }
  { let v: u8 = cpu.r8(0x30u32.wrapping_add(cpu.eax)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.shl32(cpu.edx, 16u32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.ebp = v; }
  { let v: u32 = cpu.ebp & 0xffu32; cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.shr32(cpu.ebp, 1u32); cpu.ebp = v; }
  { let v: u32 = 0x8000u32.wrapping_add(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.ebp, 16u32); cpu.ebp = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = 0x8000u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = cpu.neg32(cpu.ecx); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.r32(0x0u32.wrapping_add(cpu.esp))); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1013dff; continue; }
  pc = 0x1013df2; continue;
 }
 0x1013df2 => {
  { cpu.sub32(cpu.ecx, cpu.r32(0xcu32.wrapping_add(cpu.esp))); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1013dff; continue; }
  pc = 0x1013df8; continue;
 }
 0x1013df8 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x1013e97; continue;
 }
 0x1013dff => {
  { cpu.sub32(cpu.eax, cpu.r32(0x0u32.wrapping_add(cpu.esp))); }
  if (cpu.sf == cpu.of) { pc = 0x1013e14; continue; }
  pc = 0x1013e04; continue;
 }
 0x1013e04 => {
  { cpu.sub32(cpu.eax, cpu.r32(0xcu32.wrapping_add(cpu.esp))); }
  if (cpu.sf == cpu.of) { pc = 0x1013e14; continue; }
  pc = 0x1013e0a; continue;
 }
 0x1013e0a => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x18u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1013e14 => {
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.neg32(cpu.eax); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1013e30; continue; }
  pc = 0x1013e20; continue;
 }
 0x1013e20 => {
  { cpu.sub32(cpu.eax, cpu.r32(0x10u32.wrapping_add(cpu.esp))); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1013e30; continue; }
  pc = 0x1013e26; continue;
 }
 0x1013e26 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x18u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1013e30 => {
  { cpu.sub32(cpu.edx, cpu.r32(0x4u32.wrapping_add(cpu.esp))); }
  if (cpu.sf == cpu.of) { pc = 0x1013e46; continue; }
  pc = 0x1013e36; continue;
 }
 0x1013e36 => {
  { cpu.sub32(cpu.edx, cpu.r32(0x10u32.wrapping_add(cpu.esp))); }
  if (cpu.sf == cpu.of) { pc = 0x1013e46; continue; }
  pc = 0x1013e3c; continue;
 }
 0x1013e3c => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x18u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1013e46 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  let t = cpu.r32(0x60u32.wrapping_add(cpu.eax)); cpu.push(0x1013e4d); cpu.call(t); if cpu.returned_to != 0x1013e4d { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x1013e68; continue; }
  pc = 0x1013e5a; continue;
 }
 0x1013e5a => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if (cpu.sf == cpu.of) { pc = 0x1013e68; continue; }
  pc = 0x1013e5e; continue;
 }
 0x1013e5e => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x18u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1013e68 => {
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x31u32.wrapping_add(cpu.eax)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.ebx & 0xffu32; cpu.ebx = v; }
  { let v: u32 = cpu.shr32(cpu.ebx, 1u32); cpu.ebx = v; }
  { let v: u32 = cpu.shl32(cpu.ebx, 16u32); cpu.ebx = v; }
  { cpu.sub32(cpu.edx, cpu.ebx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1013e92; continue; }
  pc = 0x1013e7f; continue;
 }
 0x1013e7f => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  let t = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.push(0x1013e88); cpu.call(t); if cpu.returned_to != 0x1013e88 { return; }
  { let v: u32 = cpu.shl32(cpu.eax, 16u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  pc = 0x1013e92; continue;
 }
 0x1013e92 => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  pc = 0x1013e97; continue;
 }
 0x1013e97 => {
  { let v: u32 = cpu.add32(cpu.esp, 0x18u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01013ea0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1013ea0); }
 let mut pc: u32 = 0x1013ea0;
 loop { match pc {
 0x1013ea0 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1013ec6; continue; }
  pc = 0x1013eb0; continue;
 }
 0x1013eb0 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.ebx); }
  if !cpu.zf { pc = 0x1013ebe; continue; }
  pc = 0x1013eb7; continue;
 }
 0x1013eb7 => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1013ebe => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if !cpu.zf { cpu.poll(); pc = 0x1013eb0; continue; }
  pc = 0x1013ec6; continue;
 }
 0x1013ec6 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01013ecc(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1013ecc); }
 let mut pc: u32 = 0x1013ecc;
 loop { match pc {
 0x1013ecc => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x35u32.wrapping_add(cpu.eax)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.and32(cpu.eax, 0xffu32); cpu.eax = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01013edc(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1013edc); }
 let mut pc: u32 = 0x1013edc;
 loop { match pc {
 0x1013edc => {
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u8 = cpu.r8(0x2fu32.wrapping_add(cpu.eax)); Cpu::set_low8(&mut cpu.edx, v); }
  { let v: u8 = cpu.r8(0x30u32.wrapping_add(cpu.eax)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.eax & 0xffu32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.edx, cpu.eax); }
  if !cpu.cf { pc = 0x1013efc; continue; }
  pc = 0x1013efa; continue;
 }
 0x1013efa => {
  { let v: u32 = cpu.edx; cpu.eax = v; }
  pc = 0x1013efc; continue;
 }
 0x1013efc => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1013f05; continue; }
  pc = 0x1013f00; continue;
 }
 0x1013f00 => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  pc = 0x1013f05; continue;
 }
 0x1013f05 => {
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01013f0c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1013f0c); }
 let mut pc: u32 = 0x1013f0c;
 loop { match pc {
 0x1013f0c => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x38u32.wrapping_add(cpu.eax)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.eax & 0xffu32; cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 16u32); cpu.eax = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01013f20(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1013f20); }
 let mut pc: u32 = 0x1013f20;
 loop { match pc {
 0x1013f20 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x31u32.wrapping_add(cpu.eax)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.and32(cpu.eax, 0xffu32); cpu.eax = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01013f30(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1013f30); }
 let mut pc: u32 = 0x1013f30;
 loop { match pc {
 0x1013f30 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x2eu32.wrapping_add(cpu.eax)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.and32(cpu.eax, 0xffu32); cpu.eax = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01013f40(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1013f40); }
 let mut pc: u32 = 0x1013f40;
 loop { match pc {
 0x1013f40 => {
  { let v: u8 = 0x10u8; Cpu::set_low8(&mut cpu.eax, v); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01013f44(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1013f44); }
 let mut pc: u32 = 0x1013f44;
 loop { match pc {
 0x1013f44 => {
  cpu.call(0x0); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01013f64(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x1013f64); } r_01013f64(cpu, 0x1013f64); }
pub fn f_01014001(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x1014001); } r_01013f64(cpu, 0x1014001); }
fn r_01013f64(cpu: &mut Cpu, start: u32) {
 let mut pc: u32 = start;
 loop { match pc {
 0x1013f64 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x24u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u16 = cpu.r16(0x36u32.wrapping_add(cpu.edi)); Cpu::set_low16(&mut cpu.eax, v); }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, 0xffffu32); }
  if !cpu.zf { pc = 0x1013f94; continue; }
  pc = 0x1013f8d; continue;
 }
 0x1013f8d => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x10144e1; continue;
 }
 0x1013f94 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  let t = cpu.r32(0xf8u32.wrapping_add(cpu.eax)); cpu.push(0x1013f9e); cpu.call(t); if cpu.returned_to != 0x1013f9e { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x11973d0u32); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.eax)); cpu.ebp = v; }
  { let v: u8 = cpu.r8(0x33u32.wrapping_add(cpu.eax)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.esi.wrapping_add(cpu.ebp); cpu.esi = v; }
  { let v: u32 = cpu.eax & 0xffu32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  pc = 0x1013fbf; continue;
 }
 0x1013fbf => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if cpu.zf { pc = 0x10144dc; continue; }
  pc = 0x1013fd1; continue;
 }
 0x1013fd1 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u8 = cpu.r8(0x3u32.wrapping_add(cpu.edx)); Cpu::set_low8(&mut cpu.eax, v); }
  { cpu.and8((cpu.eax as u8), 0x1u8); }
  if cpu.zf { pc = 0x1013ffb; continue; }
  pc = 0x1013fe0; continue;
 }
 0x1013fe0 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.esi)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.r32(0x3au32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v: u32 = cpu.eax & 0xf8u32; cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.edx, 24u32); cpu.edx = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 3u32); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.edx); }
  if cpu.zf { pc = 0x1014114; continue; }
  pc = 0x1013ffb; continue;
 }
 0x1013ffb => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x4u32); cpu.edx = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x4u32); cpu.esi = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  cpu.poll(); pc = 0x1013fbf; continue;
 }
 0x1014001 => {
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x83u8); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u8 = 0x54u8; cpu.w8(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  { let v: u8 = (cpu.eax as u8) & 0xcu8; Cpu::set_low8(&mut cpu.eax, v); }
  cpu.poll(); pc = 0x1013fbf; continue;
 }
 0x101400b => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u16 = cpu.r16(0x1192c58u32); Cpu::set_low16(&mut cpu.eax, v); }
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.edx)); Cpu::set_low16(&mut cpu.ecx, v); }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.eax); cpu.ecx = v; }
  { let v: u32 = (cpu.ecx as u16) as i16 as i32 as u32; cpu.eax = v; }
  { let v: u16 = (cpu.ecx as u16); cpu.w16(0x0u32.wrapping_add(cpu.edx), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x1014149; continue; }
  pc = 0x1014028; continue;
 }
 0x1014028 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x3u32.wrapping_add(cpu.esi)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.shl32(cpu.eax, 8u32); cpu.eax = v; }
  { cpu.eax = cpu.eax as u16 as i16 as i32 as u32; }
  { let v: u32 = cpu.shl32(cpu.eax, 5u32); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x11921d8u32; cpu.push(v); }
  cpu.push(0x1014041); f_010db138(cpu); if cpu.returned_to != 0x1014041 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 5u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = 0x1u32; cpu.ebx = v; }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0x0u32.wrapping_add(cpu.edx), v); }
  pc = 0x1014149; continue;
 }
 0x1014059 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x1192c5au32); cpu.eax = v; }
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.edx)); Cpu::set_low16(&mut cpu.ecx, v); }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.eax); cpu.ecx = v; }
  { let v: u32 = (cpu.ecx as u16) as i16 as i32 as u32; cpu.eax = v; }
  { let v: u16 = (cpu.ecx as u16); cpu.w16(0x0u32.wrapping_add(cpu.edx), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x1014149; continue; }
  pc = 0x1014075; continue;
 }
 0x1014075 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x11923a8u32); cpu.ebx = v; }
  { let v: u8 = cpu.r8(0x3u32.wrapping_add(cpu.esi)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.imul2_32(cpu.eax, cpu.ebx); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 5u32); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x11921d8u32; cpu.push(v); }
  cpu.push(0x1014094); f_010db138(cpu); if cpu.returned_to != 0x1014094 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 5u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = 0x1u32; cpu.ebx = v; }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0x0u32.wrapping_add(cpu.edx), v); }
  pc = 0x1014149; continue;
 }
 0x10140ac => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u16 = cpu.r16(0x1192c58u32); Cpu::set_low16(&mut cpu.eax, v); }
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.edx)).wrapping_sub((cpu.eax as u16)); cpu.w16(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  pc = 0x10140bd; continue;
 }
 0x10140bd => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r16(0x0u32.wrapping_add(cpu.eax)) as i16 as i32 as u32; cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x1014149; continue; }
  pc = 0x10140cc; continue;
 }
 0x10140cc => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x3u32.wrapping_add(cpu.esi)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.edx)); Cpu::set_low16(&mut cpu.ecx, v); }
  { let v: u32 = cpu.shl32(cpu.eax, 8u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.eax); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u16 = (cpu.ecx as u16); cpu.w16(0x0u32.wrapping_add(cpu.edx), v); }
  cpu.poll(); pc = 0x10140bd; continue;
 }
 0x10140df => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x1192c5au32); cpu.eax = v; }
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.edx)).wrapping_sub((cpu.eax as u16)); cpu.w16(0x0u32.wrapping_add(cpu.edx), v); }
  pc = 0x10140eb; continue;
 }
 0x10140eb => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r16(0x0u32.wrapping_add(cpu.eax)) as i16 as i32 as u32; cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x1014149; continue; }
  pc = 0x10140f6; continue;
 }
 0x10140f6 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u16 = cpu.r16(0x11923a8u32); Cpu::set_low16(&mut cpu.edx, v); }
  { let v: u8 = cpu.r8(0x3u32.wrapping_add(cpu.esi)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.imul2_32(cpu.eax, cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.edx)); Cpu::set_low16(&mut cpu.ecx, v); }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.eax); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u16 = (cpu.ecx as u16); cpu.w16(0x0u32.wrapping_add(cpu.edx), v); }
  cpu.poll(); pc = 0x10140eb; continue;
 }
 0x1014114 => {
  { let v: u8 = cpu.r8(0x3fu32.wrapping_add(cpu.edi)) | 0x2u8; cpu.w8(0x3fu32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x2u32.wrapping_add(cpu.esi)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.eax & 0xf0u32; cpu.eax = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { cpu.sub32(cpu.eax, 0x10u32); }
  if cpu.cf { pc = 0x1014141; continue; }
  pc = 0x1014129; continue;
 }
 0x1014129 => {
  if (cpu.cf || cpu.zf) { cpu.poll(); pc = 0x1014059; continue; }
  pc = 0x101412f; continue;
 }
 0x101412f => {
  { cpu.sub32(cpu.eax, 0x20u32); }
  if cpu.cf { pc = 0x1014149; continue; }
  pc = 0x1014134; continue;
 }
 0x1014134 => {
  if (cpu.cf || cpu.zf) { cpu.poll(); pc = 0x10140ac; continue; }
  pc = 0x101413a; continue;
 }
 0x101413a => {
  { cpu.sub32(cpu.eax, 0x30u32); }
  if cpu.zf { cpu.poll(); pc = 0x10140df; continue; }
  pc = 0x101413f; continue;
 }
 0x101413f => {
  pc = 0x1014149; continue;
 }
 0x1014141 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { cpu.poll(); pc = 0x101400b; continue; }
  pc = 0x1014149; continue;
 }
 0x1014149 => {
  { let v: u32 = cpu.dec32(cpu.ebx); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, 0xffffffffu32); }
  if cpu.zf { cpu.poll(); pc = 0x1013ffb; continue; }
  pc = 0x1014153; continue;
 }
 0x1014153 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.imul2_32(cpu.eax, 0x3cu32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u8 = cpu.r8(0x3bu32.wrapping_add(cpu.eax)); Cpu::set_low8(&mut cpu.ecx, v); }
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.esi)); Cpu::set_low8(&mut cpu.edx, v); }
  { let v: u32 = cpu.edx & 0x7u32; cpu.edx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if !cpu.zf { pc = 0x101417b; continue; }
  pc = 0x1014175; continue;
 }
 0x1014175 => {
  { let v: u32 = cpu.r16(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(8))) as i16 as i32 as u32; cpu.eax = v; }
  pc = 0x1014188; continue;
 }
 0x101417b => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x1014185); f_010a8ecc(cpu); if cpu.returned_to != 0x1014185 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x1014188; continue;
 }
 0x1014188 => {
  { let v: u32 = cpu.ebp; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x10141b7; continue; }
  pc = 0x1014192; continue;
 }
 0x1014192 => {
  { let v: u32 = cpu.neg32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x1192d54u32); cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 3u32); cpu.eax = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x10141b2; continue; }
  pc = 0x10141a9; continue;
 }
 0x10141a9 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x7u32.wrapping_add(cpu.edx)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  pc = 0x10141b2; continue;
 }
 0x10141b2 => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.ecx)); Cpu::set_low16(&mut cpu.edx, v); }
  pc = 0x10141b7; continue;
 }
 0x10141b7 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.imul2_32(cpu.eax, 0xcu32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x1192d78u32); cpu.edx = v; }
  { let v: u8 = cpu.r8(0x8u32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1))); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.eax & 0xffu32; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x2u32.wrapping_add(cpu.ecx)); Cpu::set_low8(&mut cpu.edx, v); }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x10144b6; continue; }
  pc = 0x10141e5; continue;
 }
 0x10141e5 => {
  cpu.poll(); pc = 0x1014149; continue;
 }
 0x10141ea => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x3u32.wrapping_add(cpu.ecx)); Cpu::set_low8(&mut cpu.edx, v); }
  { cpu.and8((cpu.edx as u8), 0x2u8); }
  if cpu.zf { pc = 0x10142ac; continue; }
  pc = 0x10141fa; continue;
 }
 0x10141fa => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { cpu.sub32(cpu.eax, cpu.edx); }
  if !cpu.zf { pc = 0x101422a; continue; }
  pc = 0x1014202; continue;
 }
 0x1014202 => {
  { let v: u32 = cpu.eax ^ cpu.edx; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x2u32.wrapping_add(cpu.esi)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.eax & 0xfu32; cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x1u32); }
  if !cpu.zf { pc = 0x101421a; continue; }
  pc = 0x101420f; continue;
 }
 0x101420f => {
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  pc = 0x10144cc; continue;
 }
 0x101421a => {
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x3u32.wrapping_add(cpu.ecx)); Cpu::set_high8(&mut cpu.ecx, v); }
  { let v: u8 = ((cpu.ecx >> 8) as u8) & 0xfeu8; Cpu::set_high8(&mut cpu.ecx, v); }
  { let v: u8 = ((cpu.ecx >> 8) as u8); cpu.w8(0x3u32.wrapping_add(cpu.eax), v); }
  pc = 0x10144cc; continue;
 }
 0x101422a => {
  { let v: u32 = 0x1u32.wrapping_add(cpu.edx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if !cpu.zf { pc = 0x10144cc; continue; }
  pc = 0x1014239; continue;
 }
 0x1014239 => {
  { let v: u32 = cpu.eax ^ cpu.ecx; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x2u32.wrapping_add(cpu.esi)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.eax & 0xfu32; cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x1u32); }
  if !cpu.zf { pc = 0x101426e; continue; }
  pc = 0x1014246; continue;
 }
 0x1014246 => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.esp)), 0x0u32); }
  if !cpu.zf { pc = 0x1014296; continue; }
  pc = 0x101424c; continue;
 }
 0x101424c => {
  { let v = 0x3u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  let t = cpu.r32(0xb8u32.wrapping_add(cpu.eax)); cpu.push(0x1014258); cpu.call(t); if cpu.returned_to != 0x1014258 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1014261); f_01064dbc(cpu); if cpu.returned_to != 0x1014261 { return; }
  { let v: u32 = 0x1u32; cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  pc = 0x1014296; continue;
 }
 0x101426e => {
  { cpu.sub32(cpu.r32(0x1cu32.wrapping_add(cpu.esp)), 0x0u32); }
  if !cpu.zf { pc = 0x1014296; continue; }
  pc = 0x1014275; continue;
 }
 0x1014275 => {
  { let v = 0x2u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  let t = cpu.r32(0xb8u32.wrapping_add(cpu.eax)); cpu.push(0x1014281); cpu.call(t); if cpu.returned_to != 0x1014281 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x101428a); f_01064dbc(cpu); if cpu.returned_to != 0x101428a { return; }
  { let v: u32 = 0x1u32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  pc = 0x1014296; continue;
 }
 0x1014296 => {
  { let v: u8 = cpu.r8(0x3fu32.wrapping_add(cpu.edi)) | 0x1u8; cpu.w8(0x3fu32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u8 = cpu.r8(0x8u32.wrapping_add(cpu.esp)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x2u32.wrapping_add(cpu.edx), v); }
  cpu.poll(); pc = 0x1014149; continue;
 }
 0x10142ac => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  { cpu.and32(cpu.ebp, cpu.ebp); }
  if cpu.zf { pc = 0x1014338; continue; }
  pc = 0x10142b8; continue;
 }
 0x10142b8 => {
  { let v: u32 = 0xffffffffu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x10144cc; continue; }
  pc = 0x10142c7; continue;
 }
 0x10142c7 => {
  { let v: u8 = cpu.r8(0x2u32.wrapping_add(cpu.esi)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.eax & 0xfu32; cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x1u32); }
  if !cpu.zf { pc = 0x10142fa; continue; }
  pc = 0x10142d2; continue;
 }
 0x10142d2 => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.esp)), 0x0u32); }
  if !cpu.zf { pc = 0x1014322; continue; }
  pc = 0x10142d8; continue;
 }
 0x10142d8 => {
  { let v = 0x3u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  let t = cpu.r32(0xb8u32.wrapping_add(cpu.eax)); cpu.push(0x10142e4); cpu.call(t); if cpu.returned_to != 0x10142e4 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x10142ed); f_01064dbc(cpu); if cpu.returned_to != 0x10142ed { return; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  pc = 0x1014322; continue;
 }
 0x10142fa => {
  { cpu.sub32(cpu.r32(0x1cu32.wrapping_add(cpu.esp)), 0x0u32); }
  if !cpu.zf { pc = 0x1014322; continue; }
  pc = 0x1014301; continue;
 }
 0x1014301 => {
  { let v = 0x2u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  let t = cpu.r32(0xb8u32.wrapping_add(cpu.eax)); cpu.push(0x101430d); cpu.call(t); if cpu.returned_to != 0x101430d { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1014316); f_01064dbc(cpu); if cpu.returned_to != 0x1014316 { return; }
  { let v: u32 = 0x1u32; cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  pc = 0x1014322; continue;
 }
 0x1014322 => {
  { let v: u8 = cpu.r8(0x3fu32.wrapping_add(cpu.edi)) | 0x1u8; cpu.w8(0x3fu32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u8 = cpu.r8(0x8u32.wrapping_add(cpu.esp)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x2u32.wrapping_add(cpu.edx), v); }
  cpu.poll(); pc = 0x1014149; continue;
 }
 0x1014338 => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u8 = cpu.r8(0x2u32.wrapping_add(cpu.esi)); Cpu::set_low8(&mut cpu.edx, v); }
  { let v: u32 = cpu.edx & 0xfu32; cpu.edx = v; }
  { cpu.sub32(cpu.edx, 0x1u32); }
  if !cpu.zf { pc = 0x1014359; continue; }
  pc = 0x1014345; continue;
 }
 0x1014345 => {
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u8 = cpu.r8(0x8u32.wrapping_add(cpu.esp)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x2u32.wrapping_add(cpu.edx), v); }
  cpu.poll(); pc = 0x1014149; continue;
 }
 0x1014359 => {
  { let v: u8 = cpu.r8(0x3u32.wrapping_add(cpu.ecx)) & 0xfeu8; cpu.w8(0x3u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u8 = cpu.r8(0x8u32.wrapping_add(cpu.esp)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x2u32.wrapping_add(cpu.edx), v); }
  cpu.poll(); pc = 0x1014149; continue;
 }
 0x101436d => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  { cpu.sub32(cpu.ebp, cpu.ebp); }
  if !cpu.zf { pc = 0x10144cc; continue; }
  pc = 0x1014379; continue;
 }
 0x1014379 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 5u32); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  pc = 0x1014382; continue;
 }
 0x1014382 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x11921d8u32; cpu.push(v); }
  cpu.push(0x1014393); f_010db138(cpu); if cpu.returned_to != 0x1014393 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 5u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.ebp, cpu.eax); }
  if cpu.zf { cpu.poll(); pc = 0x1014382; continue; }
  pc = 0x10143a1; continue;
 }
 0x10143a1 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u8 = cpu.r8(0x8u32.wrapping_add(cpu.esp)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x2u32.wrapping_add(cpu.edx), v); }
  cpu.poll(); pc = 0x1014149; continue;
 }
 0x10143b1 => {
  { let v: u8 = cpu.r8(0x3u32.wrapping_add(cpu.ecx)); Cpu::set_low8(&mut cpu.edx, v); }
  { cpu.and8((cpu.edx as u8), 0x2u8); }
  if cpu.zf { pc = 0x1014438; continue; }
  pc = 0x10143bd; continue;
 }
 0x10143bd => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  { cpu.sub32(cpu.eax, cpu.ebp); }
  if !cpu.zf { pc = 0x10143e6; continue; }
  pc = 0x10143c5; continue;
 }
 0x10143c5 => {
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u8 = (cpu.edx as u8); Cpu::set_high8(&mut cpu.ecx, v); }
  { let v: u32 = 0xffffffffu32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u8 = ((cpu.ecx >> 8) as u8) & 0xfdu8; Cpu::set_high8(&mut cpu.ecx, v); }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u8 = ((cpu.ecx >> 8) as u8); cpu.w8(0x3u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u8 = cpu.r8(0x8u32.wrapping_add(cpu.esp)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x2u32.wrapping_add(cpu.edx), v); }
  cpu.poll(); pc = 0x1014149; continue;
 }
 0x10143e6 => {
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, cpu.edx); }
  if !cpu.zf { pc = 0x10144cc; continue; }
  pc = 0x10143f5; continue;
 }
 0x10143f5 => {
  { cpu.sub32(cpu.r32(0x18u32.wrapping_add(cpu.esp)), 0x0u32); }
  if !cpu.zf { pc = 0x101441d; continue; }
  pc = 0x10143fc; continue;
 }
 0x10143fc => {
  { let v = 0x5u32; cpu.push(v); }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  let t = cpu.r32(0xb8u32.wrapping_add(cpu.eax)); cpu.push(0x1014411); cpu.call(t); if cpu.returned_to != 0x1014411 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x101441a); f_01064dbc(cpu); if cpu.returned_to != 0x101441a { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x101441d; continue;
 }
 0x101441d => {
  { let v: u8 = cpu.r8(0x3fu32.wrapping_add(cpu.edi)); Cpu::set_low8(&mut cpu.ecx, v); }
  { let v: u8 = (cpu.ecx as u8) | 0x1u8; Cpu::set_low8(&mut cpu.ecx, v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x3fu32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u8 = cpu.r8(0x8u32.wrapping_add(cpu.esp)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x2u32.wrapping_add(cpu.edx), v); }
  cpu.poll(); pc = 0x1014149; continue;
 }
 0x1014438 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x1014492; continue; }
  pc = 0x1014440; continue;
 }
 0x1014440 => {
  { let v: u32 = 0xffffffffu32.wrapping_add(cpu.ecx); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x10144cc; continue; }
  pc = 0x101444f; continue;
 }
 0x101444f => {
  { cpu.sub32(cpu.r32(0x14u32.wrapping_add(cpu.esp)), 0x0u32); }
  if !cpu.zf { pc = 0x1014477; continue; }
  pc = 0x1014456; continue;
 }
 0x1014456 => {
  { let v = 0x4u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  let t = cpu.r32(0xb8u32.wrapping_add(cpu.eax)); cpu.push(0x1014462); cpu.call(t); if cpu.returned_to != 0x1014462 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x101446b); f_01064dbc(cpu); if cpu.returned_to != 0x101446b { return; }
  { let v: u32 = 0x1u32; cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  pc = 0x1014477; continue;
 }
 0x1014477 => {
  { let v: u8 = cpu.r8(0x3fu32.wrapping_add(cpu.edi)); Cpu::set_high8(&mut cpu.edx, v); }
  { let v: u8 = ((cpu.edx >> 8) as u8) | 0x1u8; Cpu::set_high8(&mut cpu.edx, v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u8 = ((cpu.edx >> 8) as u8); cpu.w8(0x3fu32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u8 = cpu.r8(0x8u32.wrapping_add(cpu.esp)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x2u32.wrapping_add(cpu.edx), v); }
  cpu.poll(); pc = 0x1014149; continue;
 }
 0x1014492 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x3u32.wrapping_add(cpu.eax)); Cpu::set_low8(&mut cpu.edx, v); }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ecx); cpu.ebp = v; }
  { let v: u8 = (cpu.edx as u8) | 0x2u8; Cpu::set_low8(&mut cpu.edx, v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x3u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u8 = cpu.r8(0x8u32.wrapping_add(cpu.esp)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x2u32.wrapping_add(cpu.edx), v); }
  cpu.poll(); pc = 0x1014149; continue;
 }
 0x10144b6 => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u8 = cpu.r8(0x2u32.wrapping_add(cpu.esi)); Cpu::set_low8(&mut cpu.edx, v); }
  { let v: u32 = cpu.edx & 0xfu32; cpu.edx = v; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  { cpu.sub32(cpu.edx, 0x7u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x10144cc; continue; }
  pc = 0x10144c4; continue;
 }
 0x10144c4 => {
  cpu.poll(); pc = cpu.r32(0x1013f44u32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x10144cc => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u8 = cpu.r8(0x8u32.wrapping_add(cpu.esp)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x2u32.wrapping_add(cpu.edx), v); }
  cpu.poll(); pc = 0x1014149; continue;
 }
 0x10144dc => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  pc = 0x10144e1; continue;
 }
 0x10144e1 => {
  { let v: u32 = cpu.add32(cpu.esp, 0x24u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_010144ec(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x10144ec); }
 let mut pc: u32 = 0x10144ec;
 loop { match pc {
 0x10144ec => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { cpu.sub32(cpu.r32(0x14u32.wrapping_add(cpu.esp)), 0x0u32); }
  if cpu.zf { pc = 0x1014505; continue; }
  pc = 0x10144fd; continue;
 }
 0x10144fd => {
  { let v: u32 = cpu.r32(0x3au32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 24u32); cpu.eax = v; }
  { let v: u32 = cpu.ebx.wrapping_add(cpu.eax); cpu.ebx = v; }
  pc = 0x1014505; continue;
 }
 0x1014505 => {
  { let v: u32 = cpu.r32(0x3au32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 24u32); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x10145a6; continue; }
  pc = 0x1014513; continue;
 }
 0x1014513 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.and32(cpu.eax, 0x400u32); cpu.eax = v; }
  if cpu.zf { pc = 0x1014534; continue; }
  pc = 0x101451d; continue;
 }
 0x101451d => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.r32(0xb8u32.wrapping_add(cpu.eax)); cpu.push(0x1014528); cpu.call(t); if cpu.returned_to != 0x1014528 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1014531); f_010647d0(cpu); if cpu.returned_to != 0x1014531 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x1014534; continue;
 }
 0x1014534 => {
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x3du32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x3au32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 24u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esi)); cpu.ebx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1014547); f_01011888(cpu); if cpu.returned_to != 0x1014547 { return; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x3bu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u16 = cpu.r16(0x36u32.wrapping_add(cpu.esi)); Cpu::set_low16(&mut cpu.eax, v); }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, 0xffffu32); }
  if cpu.zf { pc = 0x101459e; continue; }
  pc = 0x101455a; continue;
 }
 0x101455a => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  let t = cpu.r32(0xf8u32.wrapping_add(cpu.eax)); cpu.push(0x1014564); cpu.call(t); if cpu.returned_to != 0x1014564 { return; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u8 = cpu.r8(0x33u32.wrapping_add(cpu.eax)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.eax & 0xffu32; cpu.eax = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  pc = 0x1014576; continue;
 }
 0x1014576 => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if cpu.zf { pc = 0x101459e; continue; }
  pc = 0x101457c; continue;
 }
 0x101457c => {
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esi)); cpu.ebx = v; }
  { let v: u8 = cpu.r8(0x2du32.wrapping_add(cpu.ebx)); Cpu::set_low8(&mut cpu.ebx, v); }
  { let v: u32 = cpu.ebx & 0xffu32; cpu.ebx = v; }
  { cpu.and8((cpu.ebx as u8), 0x8u8); }
  { let v: u8 = (cpu.zf) as u8; Cpu::set_low8(&mut cpu.ebx, v); }
  { let v: u32 = cpu.and32(cpu.ebx, 0xffu32); cpu.ebx = v; }
  if cpu.zf { pc = 0x1014599; continue; }
  pc = 0x1014596; continue;
 }
 0x1014596 => {
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x2u32.wrapping_add(cpu.edx), v); }
  pc = 0x1014599; continue;
 }
 0x1014599 => {
  { let v: u32 = cpu.edx.wrapping_add(0x4u32); cpu.edx = v; }
  cpu.poll(); pc = 0x1014576; continue;
 }
 0x101459e => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x10145a6 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.ebx); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_010145ac(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x10145ac); } r_010145ac(cpu, 0x10145ac); }
pub fn f_010145d4(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x10145d4); } r_010145ac(cpu, 0x10145d4); }
fn r_010145ac(cpu: &mut Cpu, start: u32) {
 let mut pc: u32 = start;
 loop { match pc {
 0x10145ac => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  cpu.unimplemented(0x10145b0, "Bound");
  { let v: u32 = cpu.r32(0x46u32.wrapping_add(cpu.esi)).wrapping_add(cpu.ebp); cpu.w32(0x46u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.add32(cpu.r32(0x0u32.wrapping_add(cpu.ecx)), cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  if cpu.pf() { pc = 0x1014600; continue; }
  pc = 0x10145ba; continue;
 }
 0x10145ba => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.eax | 0x1f010147u32; cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  cpu.unimplemented(0x10145c4, "Aam");
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { cpu.and32(cpu.r32(0x1u32.wrapping_add(cpu.eax)), cpu.ecx); }
  { let v: u32 = cpu.r32(0x48a30101u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(2))).wrapping_add(cpu.edx); cpu.w32(0x48a30101u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(2)), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  pc = 0x10145d4; continue;
 }
 0x10145d4 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x2cu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x40u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u16 = cpu.r16(0x36u32.wrapping_add(cpu.edi)); Cpu::set_low16(&mut cpu.eax, v); }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  { cpu.sub32(cpu.eax, 0xffffu32); }
  if !cpu.zf { pc = 0x10145f5; continue; }
  pc = 0x10145ee; continue;
 }
 0x10145ee => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x10148d8; continue;
 }
 0x10145f5 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  let t = cpu.r32(0xf8u32.wrapping_add(cpu.eax)); cpu.push(0x10145ff); cpu.call(t); if cpu.returned_to != 0x10145ff { return; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x11973d0u32); cpu.esi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u8 = cpu.r8(0x33u32.wrapping_add(cpu.eax)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.esi.wrapping_add(cpu.edx); cpu.esi = v; }
  { let v: u32 = cpu.eax & 0xffu32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  pc = 0x101461e; continue;
 }
 0x1014600 => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x101461e => {
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.ecx, 0xffffffffu32); }
  if cpu.zf { pc = 0x10148d6; continue; }
  pc = 0x1014630; continue;
 }
 0x1014630 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.esi)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x3au32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = cpu.edx & 0xf8u32; cpu.edx = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 24u32); cpu.ecx = v; }
  { let v: u32 = cpu.sar32(cpu.edx, 3u32); cpu.edx = v; }
  { cpu.sub32(cpu.ecx, cpu.edx); }
  if cpu.zf { pc = 0x10148be; continue; }
  pc = 0x101464e; continue;
 }
 0x101464e => {
  { let v: u32 = cpu.ebx.wrapping_add(0x4u32); cpu.ebx = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x4u32); cpu.esi = v; }
  cpu.poll(); pc = 0x101461e; continue;
 }
 0x1014656 => {
  { let v: u8 = cpu.r8(0x3u32.wrapping_add(cpu.ebx)) | 0x1u8; cpu.w8(0x3u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.ebx.wrapping_add(0x4u32); cpu.ebx = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x4u32); cpu.esi = v; }
  cpu.poll(); pc = 0x101461e; continue;
 }
 0x1014662 => {
  { let v: u8 = cpu.r8(0x3u32.wrapping_add(cpu.ebx)) & 0xfeu8; cpu.w8(0x3u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.ebx.wrapping_add(0x4u32); cpu.ebx = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x4u32); cpu.esi = v; }
  cpu.poll(); pc = 0x101461e; continue;
 }
 0x101466e => {
  { let v: u8 = 0x0u8; cpu.w8(0x2u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.ebx.wrapping_add(0x4u32); cpu.ebx = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x4u32); cpu.esi = v; }
  cpu.poll(); pc = 0x101461e; continue;
 }
 0x101467a => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); Cpu::set_low8(&mut cpu.edx, v); }
  { let v: u32 = cpu.imul2_32(cpu.edx, 0x3cu32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = cpu.eax & 0x7u32; cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx.wrapping_add(cpu.ecx); cpu.edx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x3bu32.wrapping_add(cpu.edx)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x10146b1; continue; }
  pc = 0x10146a7; continue;
 }
 0x10146a7 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r16(0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(8))) as i16 as i32 as u32; cpu.eax = v; }
  pc = 0x10146be; continue;
 }
 0x10146b1 => {
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x10146bb); f_010a8ecc(cpu); if cpu.returned_to != 0x10146bb { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x10146be; continue;
 }
 0x10146be => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x10146ed; continue; }
  pc = 0x10146cb; continue;
 }
 0x10146cb => {
  { let v: u32 = cpu.neg32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x1192d54u32); cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 3u32); cpu.eax = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.esp; cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x10146e8; continue; }
  pc = 0x10146e0; continue;
 }
 0x10146e0 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x7u32.wrapping_add(cpu.edx)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  pc = 0x10146e8; continue;
 }
 0x10146e8 => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.ecx)); Cpu::set_low16(&mut cpu.edx, v); }
  pc = 0x10146ed; continue;
 }
 0x10146ed => {
  { let v: u32 = cpu.edx.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.esp))); cpu.edx = v; }
  { let v: u32 = cpu.imul2_32(cpu.edx, 0xcu32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x1192d78u32); cpu.edx = v; }
  { let v: u8 = cpu.r8(0x8u32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1))); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u8 = cpu.dec8((cpu.eax as u8)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x2u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.ebx.wrapping_add(0x4u32); cpu.ebx = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x4u32); cpu.esi = v; }
  cpu.poll(); pc = 0x101461e; continue;
 }
 0x101470d => {
  { let v: u8 = cpu.r8(0x48u32.wrapping_add(cpu.esp)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x2u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.ebx.wrapping_add(0x4u32); cpu.ebx = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x4u32); cpu.esi = v; }
  cpu.poll(); pc = 0x101461e; continue;
 }
 0x101471f => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); Cpu::set_low8(&mut cpu.edx, v); }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.imul2_32(cpu.r32(0x4u32.wrapping_add(cpu.esp)), 0x3cu32); cpu.ecx = v; }
  { let v: u32 = cpu.eax & 0x7u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.ecx); cpu.edx = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x3bu32.wrapping_add(cpu.edx)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1014754; continue; }
  pc = 0x101474a; continue;
 }
 0x101474a => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r16(0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(8))) as i16 as i32 as u32; cpu.eax = v; }
  pc = 0x1014761; continue;
 }
 0x1014754 => {
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x101475e); f_010a8ecc(cpu); if cpu.returned_to != 0x101475e { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x1014761; continue;
 }
 0x1014761 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x1014797; continue; }
  pc = 0x101476f; continue;
 }
 0x101476f => {
  { let v: u32 = cpu.neg32(cpu.eax); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax.wrapping_mul(8)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x1192d54u32); cpu.eax = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v: u32 = 0x8u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1014792; continue; }
  pc = 0x1014789; continue;
 }
 0x1014789 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x7u32.wrapping_add(cpu.edx)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  pc = 0x1014792; continue;
 }
 0x1014792 => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.ecx)); Cpu::set_low16(&mut cpu.edx, v); }
  pc = 0x1014797; continue;
 }
 0x1014797 => {
  { let v: u32 = cpu.edx.wrapping_add(cpu.r32(0x8u32.wrapping_add(cpu.esp))); cpu.edx = v; }
  { let v: u32 = cpu.imul2_32(cpu.edx, 0xcu32); cpu.edx = v; }
  { let v: u8 = cpu.r8(0x2u32.wrapping_add(cpu.ebx)); Cpu::set_low8(&mut cpu.ecx, v); }
  { let v: u32 = cpu.r32(0x1192d78u32); cpu.eax = v; }
  { let v: u8 = cpu.inc8((cpu.ecx as u8)); Cpu::set_low8(&mut cpu.ecx, v); }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x2u32.wrapping_add(cpu.ebx), v); }
  { cpu.sub8((cpu.ecx as u8), cpu.r8(0x8u32.wrapping_add(cpu.edx))); }
  if !cpu.zf { cpu.poll(); pc = 0x101464e; continue; }
  pc = 0x10147b6; continue;
 }
 0x10147b6 => {
  { let v: u32 = cpu.r32(0x48u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x10147c2; continue; }
  pc = 0x10147be; continue;
 }
 0x10147be => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x10147c6; continue;
 }
 0x10147c2 => {
  { let v: u8 = cpu.r8(0x2u32.wrapping_add(cpu.ebx)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  pc = 0x10147c6; continue;
 }
 0x10147c6 => {
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x2u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.ebx.wrapping_add(0x4u32); cpu.ebx = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x4u32); cpu.esi = v; }
  cpu.poll(); pc = 0x101461e; continue;
 }
 0x10147d4 => {
  { let v: u8 = cpu.r8(0x2u32.wrapping_add(cpu.ebx)); Cpu::set_low8(&mut cpu.edx, v); }
  { cpu.and8((cpu.edx as u8), (cpu.edx as u8)); }
  if cpu.zf { pc = 0x10147ed; continue; }
  pc = 0x10147db; continue;
 }
 0x10147db => {
  { let v: u8 = (cpu.edx as u8); Cpu::set_high8(&mut cpu.edx, v); }
  { let v: u8 = cpu.dec8(((cpu.edx >> 8) as u8)); Cpu::set_high8(&mut cpu.edx, v); }
  { let v: u8 = ((cpu.edx >> 8) as u8); cpu.w8(0x2u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.ebx.wrapping_add(0x4u32); cpu.ebx = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x4u32); cpu.esi = v; }
  cpu.poll(); pc = 0x101461e; continue;
 }
 0x10147ed => {
  { cpu.sub32(cpu.r32(0x48u32.wrapping_add(cpu.esp)), 0x0u32); }
  if cpu.zf { cpu.poll(); pc = 0x101464e; continue; }
  pc = 0x10147f8; continue;
 }
 0x10147f8 => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); Cpu::set_low8(&mut cpu.edx, v); }
  { let v: u32 = cpu.imul2_32(cpu.edx, 0x3cu32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.r32(0xcu32.wrapping_add(cpu.esp))); cpu.edx = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u8 = cpu.r8(0x3bu32.wrapping_add(cpu.edx)); Cpu::set_low8(&mut cpu.ecx, v); }
  { let v: u32 = cpu.eax & 0x7u32; cpu.eax = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if !cpu.zf { pc = 0x1014823; continue; }
  pc = 0x101481d; continue;
 }
 0x101481d => {
  { let v: u32 = cpu.r16(0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(8))) as i16 as i32 as u32; cpu.eax = v; }
  pc = 0x1014832; continue;
 }
 0x1014823 => {
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x101482f); f_010a8ecc(cpu); if cpu.returned_to != 0x101482f { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x1014832; continue;
 }
 0x1014832 => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x1014865; continue; }
  pc = 0x1014840; continue;
 }
 0x1014840 => {
  { let v: u32 = cpu.neg32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x1192d54u32); cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 3u32); cpu.eax = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1014860; continue; }
  pc = 0x1014857; continue;
 }
 0x1014857 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x7u32.wrapping_add(cpu.edx)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  pc = 0x1014860; continue;
 }
 0x1014860 => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.ecx)); Cpu::set_low16(&mut cpu.edx, v); }
  pc = 0x1014865; continue;
 }
 0x1014865 => {
  { let v: u32 = cpu.edx.wrapping_add(cpu.r32(0x10u32.wrapping_add(cpu.esp))); cpu.edx = v; }
  { let v: u32 = cpu.imul2_32(cpu.edx, 0xcu32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x1192d78u32); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x8u32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1))); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u8 = cpu.dec8((cpu.eax as u8)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x2u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.ebx.wrapping_add(0x4u32); cpu.ebx = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x4u32); cpu.esi = v; }
  cpu.poll(); pc = 0x101461e; continue;
 }
 0x1014885 => {
  { let v: u8 = cpu.r8(0x3u32.wrapping_add(cpu.ebx)) | 0x2u8; cpu.w8(0x3u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.ebx.wrapping_add(0x4u32); cpu.ebx = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x4u32); cpu.esi = v; }
  cpu.poll(); pc = 0x101461e; continue;
 }
 0x1014894 => {
  { let v: u8 = cpu.r8(0x3u32.wrapping_add(cpu.ebx)) & 0xfdu8; cpu.w8(0x3u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.ebx.wrapping_add(0x4u32); cpu.ebx = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x4u32); cpu.esi = v; }
  cpu.poll(); pc = 0x101461e; continue;
 }
 0x10148a3 => {
  { let v: u8 = cpu.r8(0x3u32.wrapping_add(cpu.ebx)) ^ 0x2u8; cpu.w8(0x3u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.ebx.wrapping_add(0x4u32); cpu.ebx = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x4u32); cpu.esi = v; }
  cpu.poll(); pc = 0x101461e; continue;
 }
 0x10148b2 => {
  { let v: u32 = cpu.dec32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.ebx.wrapping_add(0x4u32); cpu.ebx = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x4u32); cpu.esi = v; }
  cpu.poll(); pc = 0x101461e; continue;
 }
 0x10148be => {
  { let v: u8 = cpu.r8(0x44u32.wrapping_add(cpu.esp)); Cpu::set_low8(&mut cpu.edx, v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { cpu.sub8((cpu.edx as u8), 0x9u8); }
  if (!cpu.cf && !cpu.zf) { cpu.poll(); pc = 0x10148b2; continue; }
  pc = 0x10148c8; continue;
 }
 0x10148c8 => {
  { let v: u32 = cpu.xor32(cpu.edx, cpu.edx); cpu.edx = v; }
  { let v: u8 = cpu.r8(0x44u32.wrapping_add(cpu.esp)); Cpu::set_low8(&mut cpu.edx, v); }
  cpu.poll(); pc = cpu.r32(0x10145acu32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x10148d6 => {
  { let v: u32 = cpu.ebp; cpu.eax = v; }
  pc = 0x10148d8; continue;
 }
 0x10148d8 => {
  { let v: u32 = cpu.add32(cpu.esp, 0x2cu32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_010148e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x10148e0); }
 let mut pc: u32 = 0x10148e0;
 loop { match pc {
 0x10148e0 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); Cpu::set_low8(&mut cpu.eax, v); }
  { cpu.sub8((cpu.eax as u8), 0x8u8); }
  if cpu.zf { pc = 0x10148f6; continue; }
  pc = 0x10148ef; continue;
 }
 0x10148ef => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x10148f6 => {
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x22u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 16u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x101490b); f_0106b3c8(cpu); if cpu.returned_to != 0x101490b { return; }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01014910(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1014910); }
 let mut pc: u32 = 0x1014910;
 loop { match pc {
 0x1014910 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1014921); f_01013f64(cpu); if cpu.returned_to != 0x1014921 { return; }
  { let v: u32 = cpu.ebx; cpu.esi = v; }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u8 = cpu.r8(0x22u32.wrapping_add(cpu.ebx)); Cpu::set_low8(&mut cpu.ecx, v); }
  { let v: u16 = cpu.r16(0x26u32.wrapping_add(cpu.edx)); Cpu::set_low16(&mut cpu.edi, v); }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { cpu.sub32(cpu.ecx, 0x1u32); }
  { let v: u8 = ((!cpu.cf && !cpu.zf)) as u8; Cpu::set_low8(&mut cpu.ecx, v); }
  { let v: u32 = cpu.ecx & 0xffu32; cpu.ecx = v; }
  { cpu.and32(cpu.edi, cpu.ecx); }
  if cpu.zf { pc = 0x10149a0; continue; }
  pc = 0x1014946; continue;
 }
 0x1014946 => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x2cu32.wrapping_add(cpu.edx)); Cpu::set_low8(&mut cpu.ecx, v); }
  { let v: u32 = cpu.imul2_32(cpu.eax, cpu.ecx); cpu.eax = v; }
  { let v: u32 = 0xffu32; cpu.ecx = v; }
  { let v: u32 = cpu.shr32(cpu.eax, 5u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if (cpu.sf != cpu.of) { pc = 0x101495f; continue; }
  pc = 0x101495d; continue;
 }
 0x101495d => {
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  pc = 0x101495f; continue;
 }
 0x101495f => {
  { let v: u16 = cpu.r16(0x26u32.wrapping_add(cpu.edx)); Cpu::set_low16(&mut cpu.edx, v); }
  { let v: u32 = cpu.r32(0x117bb54u32); cpu.ebp = v; }
  { let v: u32 = cpu.edx; cpu.edi = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.edx = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi & 0xffffu32; cpu.edi = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x4u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x1014985; continue; }
  pc = 0x1014981; continue;
 }
 0x1014981 => {
  { let v: u8 = (cpu.eax as u8) ^ (cpu.eax as u8); Cpu::set_low8(&mut cpu.eax, v); }
  pc = 0x1014987; continue;
 }
 0x1014985 => {
  { let v: u8 = 0x4u8; Cpu::set_low8(&mut cpu.eax, v); }
  pc = 0x1014987; continue;
 }
 0x1014987 => {
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x9u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x8u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x1193c68u32; cpu.push(v); }
  cpu.push(0x101499d); f_0109a900(cpu); if cpu.returned_to != 0x101499d { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  pc = 0x10149a0; continue;
 }
 0x10149a0 => {
  { let v: u16 = cpu.r16(0x38u32.wrapping_add(cpu.ebx)); Cpu::set_low16(&mut cpu.edx, v); }
  { cpu.and16((cpu.edx as u16), (cpu.edx as u16)); }
  if cpu.zf { pc = 0x10149c0; continue; }
  pc = 0x10149a9; continue;
 }
 0x10149a9 => {
  { let v: u16 = cpu.r16(0x1eu32.wrapping_add(cpu.ebx)); Cpu::set_low16(&mut cpu.ecx, v); }
  { let v: u16 = 0x0u16; cpu.w16(0x38u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.edx); cpu.ecx = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u16 = (cpu.ecx as u16); cpu.w16(0x1eu32.wrapping_add(cpu.ebx), v); }
  pc = 0x10149c2; continue;
 }
 0x10149c0 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x10149c2; continue;
 }
 0x10149c2 => {
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_010149cc(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x10149cc); }
 let mut pc: u32 = 0x10149cc;
 loop { match pc {
 0x10149cc => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_010149d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x10149d0); }
 let mut pc: u32 = 0x10149d0;
 loop { match pc {
 0x10149d0 => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.esp)), 0x0u32); }
  if cpu.zf { pc = 0x10149fb; continue; }
  pc = 0x10149d7; continue;
 }
 0x10149d7 => {
  { cpu.sub32(cpu.r32(0x1227c9du32), 0x0u32); }
  if cpu.zf { pc = 0x10149fb; continue; }
  pc = 0x10149e0; continue;
 }
 0x10149e0 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x10149ea); f_0106a1ec(cpu); if cpu.returned_to != 0x10149ea { return; }
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u16 = cpu.r16(0x1227cd1u32); Cpu::set_low16(&mut cpu.eax, v); }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0x1eu32.wrapping_add(cpu.edx), v); }
  pc = 0x10149fb; continue;
 }
 0x10149fb => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_010149fc(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x10149fc); }
 let mut pc: u32 = 0x10149fc;
 loop { match pc {
 0x10149fc => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u16 = cpu.r16(0x36u32.wrapping_add(cpu.eax)); Cpu::set_low16(&mut cpu.edx, v); }
  { let v: u32 = cpu.r32(0x11973e4u32); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.eax, cpu.edx); cpu.eax = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01014a10(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1014a10); }
 let mut pc: u32 = 0x1014a10;
 loop { match pc {
 0x1014a10 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u16 = cpu.r16(0x34u32.wrapping_add(cpu.eax)); Cpu::set_low16(&mut cpu.edx, v); }
  { let v: u32 = cpu.r32(0x11973ecu32); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.eax, cpu.edx); cpu.eax = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01014a24(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1014a24); }
 let mut pc: u32 = 0x1014a24;
 loop { match pc {
 0x1014a24 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { cpu.and8(cpu.r8(0x15u32.wrapping_add(cpu.ebx)), 0x80u8); }
  if cpu.zf { pc = 0x1014a3d; continue; }
  pc = 0x1014a36; continue;
 }
 0x1014a36 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1014a3d => {
  { cpu.sub32(cpu.r32(0x28u32.wrapping_add(cpu.edi)), 0x1000000u32); }
  { let v: u8 = ((cpu.zf || cpu.sf != cpu.of)) as u8; Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.and32(cpu.eax, 0xffu32); cpu.eax = v; }
  if cpu.zf { pc = 0x1014a93; continue; }
  pc = 0x1014a4e; continue;
 }
 0x1014a4e => {
  { let v: u32 = cpu.r32(0x2eu32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 24u32); cpu.eax = v; }
  { let v: u32 = (cpu.eax as u8) as i8 as i32 as u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u8 = cpu.r8(0x30u32.wrapping_add(cpu.edi)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = (cpu.eax as u8) as i8 as i32 as u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x3au32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 24u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1014a72); f_01016150(cpu); if cpu.returned_to != 0x1014a72 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.r32(0xb0u32.wrapping_add(cpu.esi)); cpu.push(0x1014a82); cpu.call(t); if cpu.returned_to != 0x1014a82 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  cpu.push(0x1014a8e); f_0106bfdc(cpu); if cpu.returned_to != 0x1014a8e { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.add32(cpu.eax, cpu.esi); cpu.eax = v; }
  pc = 0x1014a93; continue;
 }
 0x1014a93 => {
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01014a98(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1014a98); }
 let mut pc: u32 = 0x1014a98;
 loop { match pc {
 0x1014a98 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.and32(cpu.eax, 0x100u32); cpu.eax = v; }
  if cpu.zf { pc = 0x1014af8; continue; }
  pc = 0x1014aac; continue;
 }
 0x1014aac => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  let t = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.push(0x1014ab2); cpu.call(t); if cpu.returned_to != 0x1014ab2 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.sub8((cpu.eax as u8), 0x20u8); }
  if cpu.zf { pc = 0x1014af8; continue; }
  pc = 0x1014ab9; continue;
 }
 0x1014ab9 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x1014aed; continue; }
  pc = 0x1014abd; continue;
 }
 0x1014abd => {
  { let v: u8 = cpu.r8(0x16u32.wrapping_add(cpu.ebx)) | 0x1u8; cpu.w8(0x16u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.and32(cpu.eax, 0x20000000u32); cpu.eax = v; }
  if !cpu.zf { pc = 0x1014ae9; continue; }
  pc = 0x1014acb; continue;
 }
 0x1014acb => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1227d70u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1014ad8); f_0106aae0(cpu); if cpu.returned_to != 0x1014ad8 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v = 0x1227d6cu32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1014ae6); f_0106aaa0(cpu); if cpu.returned_to != 0x1014ae6 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x1014ae9; continue;
 }
 0x1014ae9 => {
  { let v: u16 = cpu.r16(0x38u32.wrapping_add(cpu.ebx)).wrapping_add((cpu.esi as u16)); cpu.w16(0x38u32.wrapping_add(cpu.ebx), v); }
  pc = 0x1014aed; continue;
 }
 0x1014aed => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u16 = cpu.r16(0x1eu32.wrapping_add(cpu.ebx)); Cpu::set_low16(&mut cpu.eax, v); }
  { let v: u32 = cpu.add32(cpu.eax, cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1014af8 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u16 = cpu.r16(0x1eu32.wrapping_add(cpu.ebx)); Cpu::set_low16(&mut cpu.eax, v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01014b04(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1014b04); }
 let mut pc: u32 = 0x1014b04;
 loop { match pc {
 0x1014b04 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x26u32.wrapping_add(cpu.esi)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x22u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x26u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.esp; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = 0x1u32; cpu.w32(0x1au32.wrapping_add(cpu.ebx), v); }
  cpu.push(0x1014b39); f_01019704(cpu); if cpu.returned_to != 0x1014b39 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x26u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x26u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x1014b49); f_0106b274(cpu); if cpu.returned_to != 0x1014b49 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01014c10(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1014c10); }
 let mut pc: u32 = 0x1014c10;
 loop { match pc {
 0x1014c10 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x11983a0u32); cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x1014c60; continue; }
  pc = 0x1014c1c; continue;
 }
 0x1014c1c => {
  { cpu.sub32(cpu.r32(0x11973dcu32), 0x0u32); }
  if !cpu.zf { pc = 0x1014c60; continue; }
  pc = 0x1014c25; continue;
 }
 0x1014c25 => {
  { let v: u32 = 0x1u32; cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.esi = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edx.wrapping_mul(4)); cpu.ebx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x11973dcu32, v); }
  pc = 0x1014c39; continue;
 }
 0x1014c39 => {
  { let v: u32 = cpu.ebx.wrapping_sub(0x4u32); cpu.ebx = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { cpu.sub32(cpu.ebx, 0xfffffffcu32); }
  if cpu.zf { pc = 0x1014c58; continue; }
  pc = 0x1014c42; continue;
 }
 0x1014c42 => {
  { let v: u32 = cpu.r32(0x11973fcu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x48u32.wrapping_add(cpu.edx)); cpu.push(0x1014c53); cpu.call(t); if cpu.returned_to != 0x1014c53 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  cpu.poll(); pc = 0x1014c39; continue;
 }
 0x1014c58 => {
  { let v: u32 = cpu.xor32(cpu.esi, cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x11973dcu32, v); }
  pc = 0x1014c60; continue;
 }
 0x1014c60 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01014c64(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x1014c64); } r_01014c64(cpu, 0x1014c64); }
pub fn f_01014c9c(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x1014c9c); } r_01014c64(cpu, 0x1014c9c); }
fn r_01014c64(cpu: &mut Cpu, start: u32) {
 let mut pc: u32 = start;
 loop { match pc {
 0x1014c64 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x11973e0u32); cpu.ebx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1014c73); f_01016854(cpu); if cpu.returned_to != 0x1014c73 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1014c84; continue; }
  pc = 0x1014c7a; continue;
 }
 0x1014c7a => {
  { let v: u32 = cpu.imul2_32(cpu.r32(0xcu32.wrapping_add(cpu.ebx)), 0x0u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  pc = 0x1014c86; continue;
 }
 0x1014c84 => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  pc = 0x1014c86; continue;
 }
 0x1014c86 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.sar32(cpu.edx, 31u32); cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.edx, 6u32); cpu.edx = v; }
  { let v: u32 = cpu.sbb32(cpu.eax, cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 6u32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.eax; cpu.eax = v; }
  pc = 0x1014c9c; continue;
 }
 0x1014c9c => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01014ca0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1014ca0); }
 let mut pc: u32 = 0x1014ca0;
 loop { match pc {
 0x1014ca0 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u16 = cpu.r16(0x36u32.wrapping_add(cpu.ebp)); Cpu::set_low16(&mut cpu.eax, v); }
  { cpu.sub32(cpu.eax, 0xffffu32); }
  if cpu.zf { pc = 0x1014dcc; continue; }
  pc = 0x1014cbc; continue;
 }
 0x1014cbc => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  let t = cpu.r32(0xf8u32.wrapping_add(cpu.eax)); cpu.push(0x1014cc6); cpu.call(t); if cpu.returned_to != 0x1014cc6 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x11973d0u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x33u32.wrapping_add(cpu.edx)); Cpu::set_low8(&mut cpu.edx, v); }
  { let v: u32 = cpu.eax.wrapping_add(cpu.ecx); cpu.eax = v; }
  { let v: u32 = cpu.edx & 0xffu32; cpu.edx = v; }
  pc = 0x1014ce1; continue;
 }
 0x1014ce1 => {
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  { cpu.sub32(cpu.edx, 0xffffffffu32); }
  if cpu.zf { pc = 0x1014dba; continue; }
  pc = 0x1014ceb; continue;
 }
 0x1014ceb => {
  { let v: u8 = cpu.r8(0x3u32.wrapping_add(cpu.ebx)); Cpu::set_low8(&mut cpu.ecx, v); }
  { cpu.and8((cpu.ecx as u8), 0x1u8); }
  if cpu.zf { pc = 0x1014daf; continue; }
  pc = 0x1014cf7; continue;
 }
 0x1014cf7 => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.eax)); Cpu::set_low8(&mut cpu.ecx, v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x3au32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.esi & 0xf8u32; cpu.esi = v; }
  { let v: u32 = cpu.sar32(cpu.edi, 24u32); cpu.edi = v; }
  { let v: u32 = cpu.sar32(cpu.esi, 3u32); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.edi); }
  if !cpu.zf { pc = 0x1014daf; continue; }
  pc = 0x1014d15; continue;
 }
 0x1014d15 => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); Cpu::set_low8(&mut cpu.edx, v); }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 4u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax.wrapping_mul(4)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.ecx & 0x7u32; cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x3bu32.wrapping_add(cpu.eax)); Cpu::set_low8(&mut cpu.edx, v); }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if !cpu.zf { pc = 0x1014d43; continue; }
  pc = 0x1014d3d; continue;
 }
 0x1014d3d => {
  { let v: u32 = cpu.r16(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(8))) as i16 as i32 as u32; cpu.eax = v; }
  pc = 0x1014d50; continue;
 }
 0x1014d43 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1014d4d); f_010a8ecc(cpu); if cpu.returned_to != 0x1014d4d { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x1014d50; continue;
 }
 0x1014d50 => {
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x1014d7b; continue; }
  pc = 0x1014d59; continue;
 }
 0x1014d59 => {
  { let v: u32 = cpu.neg32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x1192d54u32); cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 3u32); cpu.eax = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.esp; cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1014d76; continue; }
  pc = 0x1014d6e; continue;
 }
 0x1014d6e => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x7u32.wrapping_add(cpu.edx)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  pc = 0x1014d76; continue;
 }
 0x1014d76 => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.ecx)); Cpu::set_low16(&mut cpu.edx, v); }
  pc = 0x1014d7b; continue;
 }
 0x1014d7b => {
  { let v: u32 = cpu.edx.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.esp))); cpu.edx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edx.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x1192d78u32); cpu.edx = v; }
  { let v: u8 = cpu.r8(0x8u32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(4))); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.eax & 0xffu32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u8 = cpu.r8(0x2u32.wrapping_add(cpu.ebx)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1014daf => {
  { let v: u32 = cpu.ebx.wrapping_add(0x4u32); cpu.ebx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  cpu.poll(); pc = 0x1014ce1; continue;
 }
 0x1014dba => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  pc = 0x1014dcc; continue;
 }
 0x1014dcc => {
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
pub fn f_01014dd4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1014dd4); }
 let mut pc: u32 = 0x1014dd4;
 loop { match pc {
 0x1014dd4 => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01014ddc(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1014ddc); }
 let mut pc: u32 = 0x1014ddc;
 loop { match pc {
 0x1014ddc => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x14u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u8 = cpu.r8(0x2fu32.wrapping_add(cpu.eax)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u8 = (cpu.eax as u8); Cpu::set_low8(&mut cpu.edx, v); }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 4u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.ebx)); cpu.ebx = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 2u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.and32(cpu.eax, 0x80000u32); cpu.eax = v; }
  if cpu.zf { pc = 0x1014e4a; continue; }
  pc = 0x1014e17; continue;
 }
 0x1014e17 => {
  { let v: u32 = cpu.r32(0x1192ce0u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x3eu32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 24u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u8 = (!cpu.zf) as u8; Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.and32(cpu.eax, 0xffu32); cpu.eax = v; }
  if cpu.zf { pc = 0x1014e4a; continue; }
  pc = 0x1014e2e; continue;
 }
 0x1014e2e => {
  { let v: u32 = cpu.r32(0x1192ce8u32); cpu.edx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edx.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x1192d78u32); cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 2u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.edx); cpu.eax = v; }
  pc = 0x1014e4c; continue;
 }
 0x1014e4a => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x1014e4c; continue;
 }
 0x1014e4c => {
  { let v: u32 = cpu.eax; cpu.w32(0x11973f8u32, v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x11973d4u32, v); }
  { let v: u8 = cpu.r8(0x33u32.wrapping_add(cpu.eax)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.and32(cpu.eax, 0xffu32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  if cpu.zf { pc = 0x1014f13; continue; }
  pc = 0x1014e71; continue;
 }
 0x1014e71 => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = 0x30u32.wrapping_add(cpu.ebx); cpu.edi = v; }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  pc = 0x1014e86; continue;
 }
 0x1014e7c => {
  { let v: u32 = cpu.ebp; cpu.w32(0x14u32.wrapping_add(cpu.ebx), v); }
  pc = 0x1014e7f; continue;
 }
 0x1014e7f => {
  { let v: u32 = cpu.eax.wrapping_add(0x8u32); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if cpu.zf { pc = 0x1014e94; continue; }
  pc = 0x1014e86; continue;
 }
 0x1014e86 => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u8 = cpu.r8(0x3bu32.wrapping_add(cpu.ebx)); Cpu::set_low8(&mut cpu.edx, v); }
  { cpu.and32(cpu.edx, cpu.edx); }
  if !cpu.zf { cpu.poll(); pc = 0x1014e7c; continue; }
  pc = 0x1014e8f; continue;
 }
 0x1014e8f => {
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x7u32.wrapping_add(cpu.eax), v); }
  cpu.poll(); pc = 0x1014e7f; continue;
 }
 0x1014e94 => {
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  let t = cpu.r32(0xf8u32.wrapping_add(cpu.eax)); cpu.push(0x1014ea6); cpu.call(t); if cpu.returned_to != 0x1014ea6 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x11973d0u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x20u32.wrapping_add(cpu.ecx))); cpu.eax = v; }
  pc = 0x1014eba; continue;
 }
 0x1014eba => {
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { cpu.sub32(cpu.esi, 0xffffffffu32); }
  if cpu.zf { pc = 0x1014f13; continue; }
  pc = 0x1014ec0; continue;
 }
 0x1014ec0 => {
  { let v: u32 = cpu.r8(0x1u32.wrapping_add(cpu.eax)) as u32; cpu.edi = v; }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x3au32.wrapping_add(cpu.ebp)); cpu.ebp = v; }
  { let v: u32 = cpu.ecx & 0xf8u32; cpu.ecx = v; }
  { let v: u32 = cpu.sar32(cpu.ebp, 24u32); cpu.ebp = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 3u32); cpu.ecx = v; }
  { cpu.sub32(cpu.ebp, cpu.ecx); }
  if !cpu.zf { pc = 0x1014f0b; continue; }
  pc = 0x1014edd; continue;
 }
 0x1014edd => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) as u32; cpu.ebp = v; }
  { let v: u8 = cpu.r8(0x10u32.wrapping_add(cpu.esp)); Cpu::set_low8(&mut cpu.ecx, v); }
  { cpu.sub32(cpu.ecx, cpu.ebp); }
  if !cpu.zf { pc = 0x1014f0b; continue; }
  pc = 0x1014eea; continue;
 }
 0x1014eea => {
  { let v: u32 = cpu.ecx ^ cpu.ebp; cpu.ecx = v; }
  { let v: u32 = cpu.edi & 0x7u32; cpu.edi = v; }
  { let v: u8 = cpu.r8(0x2u32.wrapping_add(cpu.edx)); Cpu::set_low8(&mut cpu.ecx, v); }
  { let v: u32 = cpu.r8(0x3bu32.wrapping_add(cpu.ebx)) as u32; cpu.ebp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.ebp, cpu.ebp); }
  if !cpu.zf { pc = 0x1014f08; continue; }
  pc = 0x1014efe; continue;
 }
 0x1014efe => {
  { let v: u8 = cpu.r8(0xcu32.wrapping_add(cpu.esp)); Cpu::set_low8(&mut cpu.ecx, v); }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x7u32.wrapping_add(cpu.ebx).wrapping_add(cpu.edi.wrapping_mul(8)), v); }
  pc = 0x1014f0b; continue;
 }
 0x1014f08 => {
  { let v: u32 = cpu.ecx; cpu.w32(0x14u32.wrapping_add(cpu.ebx), v); }
  pc = 0x1014f0b; continue;
 }
 0x1014f0b => {
  { let v: u32 = cpu.edx.wrapping_add(0x4u32); cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  cpu.poll(); pc = 0x1014eba; continue;
 }
 0x1014f13 => {
  { let v: u32 = cpu.r32(0x1228668u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x19u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x1du32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x21u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x19u32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u16 = cpu.r16(0x1eu32.wrapping_add(cpu.eax)); Cpu::set_low16(&mut cpu.edx, v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.eax); cpu.ecx = v; }
  { let v: u32 = 0x8u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x1014f57); f_010c8c88(cpu); if cpu.returned_to != 0x1014f57 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x8u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1014f67); f_010ea810(cpu); if cpu.returned_to != 0x1014f67 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.esp; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1014f73); f_01011f6c(cpu); if cpu.returned_to != 0x1014f73 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1014fa3; continue; }
  pc = 0x1014f7a; continue;
 }
 0x1014f7a => {
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u16 = cpu.r16(0x1eu32.wrapping_add(cpu.esi)); Cpu::set_low16(&mut cpu.ebx, v); }
  { let v: u32 = cpu.r32(0x11927a9u32); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.edi.wrapping_add(cpu.edx); cpu.edi = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  cpu.push(0x1014f98); f_010c8d44(cpu); if cpu.returned_to != 0x1014f98 { return; }
  { let v: u32 = cpu.r32(0x11927adu32); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u8 = 0x3u8; cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x1014fa3; continue;
 }
 0x1014fa3 => {
  { let v: u32 = cpu.r32(0x1228668u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x25u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1014fb1); f_010ea810(cpu); if cpu.returned_to != 0x1014fb1 { return; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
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
pub fn f_01014fc4(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x1014fc4); } r_01014fc4(cpu, 0x1014fc4); }
pub fn f_0101508a(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x101508a); } r_01014fc4(cpu, 0x101508a); }
fn r_01014fc4(cpu: &mut Cpu, start: u32) {
 let mut pc: u32 = start;
 loop { match pc {
 0x1014fc4 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x1dcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x1f0u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.and32(cpu.eax, 0x80000u32); cpu.eax = v; }
  if cpu.zf { pc = 0x1015012; continue; }
  pc = 0x1014fdf; continue;
 }
 0x1014fdf => {
  { let v: u32 = cpu.r32(0x1192ce0u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x3eu32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 24u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u8 = (!cpu.zf) as u8; Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.and32(cpu.eax, 0xffu32); cpu.eax = v; }
  if cpu.zf { pc = 0x1015012; continue; }
  pc = 0x1014ff6; continue;
 }
 0x1014ff6 => {
  { let v: u32 = cpu.r32(0x1192ce8u32); cpu.edx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edx.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x1192d78u32); cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 2u32); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.eax, cpu.edx); cpu.eax = v; }
  pc = 0x1015014; continue;
 }
 0x1015012 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x1015014; continue;
 }
 0x1015014 => {
  { let v: u32 = cpu.eax; cpu.w32(0x11973f8u32, v); }
  if cpu.zf { pc = 0x101503c; continue; }
  pc = 0x101501b; continue;
 }
 0x101501b => {
  { cpu.sub32(cpu.r32(0x1192ce0u32), 0x0u32); }
  if cpu.zf { pc = 0x101503c; continue; }
  pc = 0x1015024; continue;
 }
 0x1015024 => {
  { cpu.sub32(cpu.r32(0x1192cecu32), 0x0u32); }
  if cpu.zf { pc = 0x101503c; continue; }
  pc = 0x101502d; continue;
 }
 0x101502d => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1192cd8u32; cpu.push(v); }
  cpu.push(0x1015039); f_01055bd8(cpu); if cpu.returned_to != 0x1015039 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x101503c; continue;
 }
 0x101503c => {
  { let v: u32 = cpu.r32(0x1228668u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x19u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x1du32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x21u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x19u32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x1f0u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u16 = cpu.r16(0x1eu32.wrapping_add(cpu.eax)); Cpu::set_low16(&mut cpu.edx, v); }
  { let v: u32 = cpu.r32(0x1f0u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.eax); cpu.ecx = v; }
  { let v: u32 = 0x8u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x1015086); f_010c8c88(cpu); if cpu.returned_to != 0x1015086 { return; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u16 = cpu.r16(0x1eu32.wrapping_add(cpu.esi)); Cpu::set_low16(&mut cpu.eax, v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.ebp = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x10150a0); f_010ea618(cpu); if cpu.returned_to != 0x10150a0 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x1f4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x8u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x10150b3); f_010ea84c(cpu); if cpu.returned_to != 0x10150b3 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x8000u32); cpu.edx = v; }
  { let v: u32 = cpu.ebx.wrapping_add(0x8000u32); cpu.ebx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x8000u32); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.edx, 16u32); cpu.edx = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 16u32); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.ebx, 16u32); cpu.ebx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x11973fcu32; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x30u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u8 = cpu.r8(0x32u32.wrapping_add(cpu.eax)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.r32(0x1f4u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  { let v: u32 = cpu.eax & 0xffu32; cpu.eax = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x3cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x101516d; continue; }
  pc = 0x1015119; continue;
 }
 0x101508a => {
  { let v: u8 = (cpu.eax as u8) | 0x66u8; Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.r32(0x1eu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.ebp = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x10150a0); f_010ea618(cpu); if cpu.returned_to != 0x10150a0 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x1f4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x8u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x10150b3); f_010ea84c(cpu); if cpu.returned_to != 0x10150b3 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x8000u32); cpu.edx = v; }
  { let v: u32 = cpu.ebx.wrapping_add(0x8000u32); cpu.ebx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x8000u32); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.edx, 16u32); cpu.edx = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 16u32); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.ebx, 16u32); cpu.ebx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x11973fcu32; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x30u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u8 = cpu.r8(0x32u32.wrapping_add(cpu.eax)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.r32(0x1f4u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  { let v: u32 = cpu.eax & 0xffu32; cpu.eax = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x3cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x101516d; continue; }
  pc = 0x1015119; continue;
 }
 0x1015119 => {
  pc = 0x101512b; continue;
 }
 0x101511b => {
  { let v: u32 = cpu.inc32(cpu.r32(0x28u32.wrapping_add(cpu.esp))); cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  pc = 0x101511f; continue;
 }
 0x101511f => {
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x3cu32); cpu.edx = v; }
  { cpu.sub32(cpu.ebx, cpu.edi); }
  if (cpu.sf == cpu.of) { pc = 0x101516d; continue; }
  pc = 0x101512b; continue;
 }
 0x101512b => {
  { let v: u32 = cpu.r32(0x1f0u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x3au32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 24u32); cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.eax, (cpu.ecx & 0xff)); cpu.eax = v; }
  { let v: u32 = cpu.and32(cpu.eax, cpu.r32(0x30u32.wrapping_add(cpu.edx))); cpu.eax = v; }
  if cpu.zf { cpu.poll(); pc = 0x101511b; continue; }
  pc = 0x1015144; continue;
 }
 0x1015144 => {
  { let v: u32 = cpu.r32(0x1f4u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = 0x6u32; cpu.ecx = v; }
  { let v: u32 = 0x8u32.wrapping_add(cpu.ebp); cpu.edi = v; }
  { let v: u32 = 0x8u32.wrapping_add(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.ebp.wrapping_add(0x30u32); cpu.ebp = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.eax); cpu.edi = v; }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0xffffffffu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x30u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  cpu.poll(); pc = 0x101511f; continue;
 }
 0x101516d => {
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  { let v: u32 = cpu.ebp.wrapping_sub(cpu.eax); cpu.ebp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x1f0u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x3cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x34u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x101520f; continue; }
  pc = 0x1015197; continue;
 }
 0x1015197 => {
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.and32(cpu.eax, 0x2000000u32); cpu.eax = v; }
  if cpu.zf { pc = 0x1015201; continue; }
  pc = 0x10151a8; continue;
 }
 0x10151a8 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.ebx)); cpu.ebx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.ebx); cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.ecx); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.edi)); cpu.edi = v; }
  { let v = cpu.edx; cpu.imul32(v); }
  { let v: u32 = cpu.edx; cpu.esi = v; }
  { let v: u32 = cpu.ebp; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.ebx); cpu.eax = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.ecx); cpu.edx = v; }
  { let v = cpu.edx; cpu.imul32(v); }
  { let v: u32 = cpu.esi.wrapping_sub(cpu.edx); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v: u8 = ((!cpu.zf && cpu.sf == cpu.of)) as u8; Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x2eu32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = 0x4u32.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x30u32.wrapping_add(cpu.esp), v); }
  pc = 0x1015201; continue;
 }
 0x1015201 => {
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x34u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { cpu.poll(); pc = 0x1015197; continue; }
  pc = 0x101520f; continue;
 }
 0x101520f => {
  { let v: u32 = cpu.r32(0x1f4u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x2cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x38u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.esi, cpu.esi); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x101603b; continue; }
  pc = 0x101523a; continue;
 }
 0x101523a => {
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.ebp); cpu.esi = v; }
  { cpu.sub32(cpu.edi, cpu.eax); }
  pc = 0x101527f; continue;
 }
 0x101524a => {
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.ebx.wrapping_add(0x30u32); cpu.ebx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ebp.wrapping_add(0x4u32); cpu.ebp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x2cu32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.ecx, cpu.esi); }
  if (cpu.sf == cpu.of) { pc = 0x101603b; continue; }
  pc = 0x1015265; continue;
 }
 0x1015265 => {
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.ebp); cpu.esi = v; }
  { cpu.sub32(cpu.edi, cpu.eax); }
  pc = 0x101527f; continue;
 }
 0x1015275 => {
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x4u32); cpu.esi = v; }
  { cpu.sub32(cpu.edi, cpu.edx); }
  pc = 0x101527f; continue;
 }
 0x101527f => {
  if (cpu.sf == cpu.of) { cpu.poll(); pc = 0x101524a; continue; }
  pc = 0x1015281; continue;
 }
 0x1015281 => {
  { let v: u8 = ((cpu.eax >> 8) as u8) ^ ((cpu.eax >> 8) as u8); Cpu::set_high8(&mut cpu.eax, v); }
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u8 = ((cpu.eax >> 8) as u8); cpu.w8(0x1d8u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.edi, cpu.ecx); }
  if (cpu.sf == cpu.of) { pc = 0x101570d; continue; }
  pc = 0x1015296; continue;
 }
 0x1015296 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x32u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 24u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x178u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x31u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 24u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x32u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 24u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x16cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x31u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 24u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xd8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x16cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x184u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x40u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x178u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x48u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1a4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0x18u32.wrapping_add(cpu.esp))); }
  if !cpu.zf { pc = 0x1015316; continue; }
  pc = 0x1015306; continue;
 }
 0x1015306 => {
  { let v: u32 = cpu.r32(0x16cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0x178u32.wrapping_add(cpu.esp))); }
  if cpu.zf { pc = 0x101535c; continue; }
  pc = 0x1015316; continue;
 }
 0x1015316 => {
  { let v: u32 = cpu.r32(0x184u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0x40u32.wrapping_add(cpu.esp))); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x101533b; continue; }
  pc = 0x1015323; continue;
 }
 0x1015323 => {
  { let v: u32 = cpu.r32(0x1a4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0x184u32.wrapping_add(cpu.esp))); }
  if (cpu.sf != cpu.of) { pc = 0x1015337; continue; }
  pc = 0x1015333; continue;
 }
 0x1015333 => {
  { let v: u8 = (cpu.eax as u8) ^ (cpu.eax as u8); Cpu::set_low8(&mut cpu.eax, v); }
  pc = 0x101535e; continue;
 }
 0x1015337 => {
  { let v: u8 = 0x1u8; Cpu::set_low8(&mut cpu.eax, v); }
  pc = 0x101535e; continue;
 }
 0x101533b => {
  { let v: u32 = cpu.r32(0xd8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0x48u32.wrapping_add(cpu.esp))); }
  if (cpu.sf != cpu.of) { pc = 0x101535c; continue; }
  pc = 0x1015348; continue;
 }
 0x1015348 => {
  { let v: u32 = cpu.r32(0x1a4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0xd8u32.wrapping_add(cpu.esp))); }
  if (!cpu.zf && cpu.sf == cpu.of) { cpu.poll(); pc = 0x1015337; continue; }
  pc = 0x1015358; continue;
 }
 0x1015358 => {
  { let v: u8 = (cpu.eax as u8) ^ (cpu.eax as u8); Cpu::set_low8(&mut cpu.eax, v); }
  pc = 0x101535e; continue;
 }
 0x101535c => {
  { let v: u8 = 0x2u8; Cpu::set_low8(&mut cpu.eax, v); }
  pc = 0x101535e; continue;
 }
 0x101535e => {
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if cpu.zf { pc = 0x10154bd; continue; }
  pc = 0x1015366; continue;
 }
 0x1015366 => {
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 24u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x194u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x33u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 24u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 24u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x33u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 24u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x1a0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0xfcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x58u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x194u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x5cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x158u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0x18u32.wrapping_add(cpu.esp))); }
  if !cpu.zf { pc = 0x10153e1; continue; }
  pc = 0x10153d1; continue;
 }
 0x10153d1 => {
  { let v: u32 = cpu.r32(0xfcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0x194u32.wrapping_add(cpu.esp))); }
  if cpu.zf { pc = 0x1015427; continue; }
  pc = 0x10153e1; continue;
 }
 0x10153e1 => {
  { let v: u32 = cpu.r32(0x10cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0x58u32.wrapping_add(cpu.esp))); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x1015406; continue; }
  pc = 0x10153ee; continue;
 }
 0x10153ee => {
  { let v: u32 = cpu.r32(0x158u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0x10cu32.wrapping_add(cpu.esp))); }
  if (cpu.sf != cpu.of) { pc = 0x1015402; continue; }
  pc = 0x10153fe; continue;
 }
 0x10153fe => {
  { let v: u8 = (cpu.eax as u8) ^ (cpu.eax as u8); Cpu::set_low8(&mut cpu.eax, v); }
  pc = 0x1015429; continue;
 }
 0x1015402 => {
  { let v: u8 = 0x1u8; Cpu::set_low8(&mut cpu.eax, v); }
  pc = 0x1015429; continue;
 }
 0x1015406 => {
  { let v: u32 = cpu.r32(0x1a0u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0x5cu32.wrapping_add(cpu.esp))); }
  if (cpu.sf != cpu.of) { pc = 0x1015427; continue; }
  pc = 0x1015413; continue;
 }
 0x1015413 => {
  { let v: u32 = cpu.r32(0x158u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0x1a0u32.wrapping_add(cpu.esp))); }
  if (!cpu.zf && cpu.sf == cpu.of) { cpu.poll(); pc = 0x1015402; continue; }
  pc = 0x1015423; continue;
 }
 0x1015423 => {
  { let v: u8 = (cpu.eax as u8) ^ (cpu.eax as u8); Cpu::set_low8(&mut cpu.eax, v); }
  pc = 0x1015429; continue;
 }
 0x1015427 => {
  { let v: u8 = 0x2u8; Cpu::set_low8(&mut cpu.eax, v); }
  pc = 0x1015429; continue;
 }
 0x1015429 => {
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if cpu.zf { pc = 0x10154bd; continue; }
  pc = 0x1015431; continue;
 }
 0x1015431 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x39u32.wrapping_add(cpu.edx)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x120u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x38u32.wrapping_add(cpu.edx)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x39u32.wrapping_add(cpu.ecx)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xa8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x38u32.wrapping_add(cpu.ecx)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x54u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x120u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xa8u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x80u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xe4u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, cpu.r32(0x18u32.wrapping_add(cpu.esp))); }
  if !cpu.zf { pc = 0x101548e; continue; }
  pc = 0x1015485; continue;
 }
 0x1015485 => {
  { cpu.sub32(cpu.edx, cpu.r32(0x120u32.wrapping_add(cpu.esp))); }
  if cpu.zf { pc = 0x10154bb; continue; }
  pc = 0x101548e; continue;
 }
 0x101548e => {
  { cpu.sub32(cpu.edx, cpu.r32(0x54u32.wrapping_add(cpu.esp))); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x10154a5; continue; }
  pc = 0x1015494; continue;
 }
 0x1015494 => {
  { cpu.sub32(cpu.edx, cpu.r32(0xe4u32.wrapping_add(cpu.esp))); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x10154a1; continue; }
  pc = 0x101549d; continue;
 }
 0x101549d => {
  { let v: u8 = (cpu.eax as u8) ^ (cpu.eax as u8); Cpu::set_low8(&mut cpu.eax, v); }
  pc = 0x10154bd; continue;
 }
 0x10154a1 => {
  { let v: u8 = 0x1u8; Cpu::set_low8(&mut cpu.eax, v); }
  pc = 0x10154bd; continue;
 }
 0x10154a5 => {
  { cpu.sub32(cpu.eax, cpu.r32(0x80u32.wrapping_add(cpu.esp))); }
  if (cpu.sf != cpu.of) { pc = 0x10154bb; continue; }
  pc = 0x10154ae; continue;
 }
 0x10154ae => {
  { cpu.sub32(cpu.eax, cpu.r32(0xe4u32.wrapping_add(cpu.esp))); }
  if (cpu.sf != cpu.of) { cpu.poll(); pc = 0x10154a1; continue; }
  pc = 0x10154b7; continue;
 }
 0x10154b7 => {
  { let v: u8 = (cpu.eax as u8) ^ (cpu.eax as u8); Cpu::set_low8(&mut cpu.eax, v); }
  pc = 0x10154bd; continue;
 }
 0x10154bb => {
  { let v: u8 = 0x2u8; Cpu::set_low8(&mut cpu.eax, v); }
  pc = 0x10154bd; continue;
 }
 0x10154bd => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x1d4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x32u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 24u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x100u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x31u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 24u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x32u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 24u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xa4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x31u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 24u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x1bcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0xa4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x150u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x60u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x100u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x9cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x138u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0x18u32.wrapping_add(cpu.esp))); }
  if !cpu.zf { pc = 0x1015547; continue; }
  pc = 0x1015537; continue;
 }
 0x1015537 => {
  { let v: u32 = cpu.r32(0xa4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0x100u32.wrapping_add(cpu.esp))); }
  if cpu.zf { pc = 0x1015590; continue; }
  pc = 0x1015547; continue;
 }
 0x1015547 => {
  { let v: u32 = cpu.r32(0x150u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0x60u32.wrapping_add(cpu.esp))); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x101556c; continue; }
  pc = 0x1015554; continue;
 }
 0x1015554 => {
  { let v: u32 = cpu.r32(0x138u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0x150u32.wrapping_add(cpu.esp))); }
  if (cpu.sf != cpu.of) { pc = 0x1015568; continue; }
  pc = 0x1015564; continue;
 }
 0x1015564 => {
  { let v: u8 = (cpu.eax as u8) ^ (cpu.eax as u8); Cpu::set_low8(&mut cpu.eax, v); }
  pc = 0x1015592; continue;
 }
 0x1015568 => {
  { let v: u8 = 0x1u8; Cpu::set_low8(&mut cpu.eax, v); }
  pc = 0x1015592; continue;
 }
 0x101556c => {
  { let v: u32 = cpu.r32(0x1bcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0x9cu32.wrapping_add(cpu.esp))); }
  if (cpu.sf != cpu.of) { pc = 0x1015590; continue; }
  pc = 0x101557c; continue;
 }
 0x101557c => {
  { let v: u32 = cpu.r32(0x138u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0x1bcu32.wrapping_add(cpu.esp))); }
  if (!cpu.zf && cpu.sf == cpu.of) { cpu.poll(); pc = 0x1015568; continue; }
  pc = 0x101558c; continue;
 }
 0x101558c => {
  { let v: u8 = (cpu.eax as u8) ^ (cpu.eax as u8); Cpu::set_low8(&mut cpu.eax, v); }
  pc = 0x1015592; continue;
 }
 0x1015590 => {
  { let v: u8 = 0x2u8; Cpu::set_low8(&mut cpu.eax, v); }
  pc = 0x1015592; continue;
 }
 0x1015592 => {
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if cpu.zf { pc = 0x10156fc; continue; }
  pc = 0x101559a; continue;
 }
 0x101559a => {
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 24u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xd4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x33u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 24u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 24u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xc8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x33u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 24u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x174u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0xc8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xd0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x70u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0xd4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x44u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x130u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0x18u32.wrapping_add(cpu.esp))); }
  if !cpu.zf { pc = 0x1015615; continue; }
  pc = 0x1015605; continue;
 }
 0x1015605 => {
  { let v: u32 = cpu.r32(0xc8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0xd4u32.wrapping_add(cpu.esp))); }
  if cpu.zf { pc = 0x101565b; continue; }
  pc = 0x1015615; continue;
 }
 0x1015615 => {
  { let v: u32 = cpu.r32(0xd0u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0x70u32.wrapping_add(cpu.esp))); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x101563a; continue; }
  pc = 0x1015622; continue;
 }
 0x1015622 => {
  { let v: u32 = cpu.r32(0x130u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0xd0u32.wrapping_add(cpu.esp))); }
  if (cpu.sf != cpu.of) { pc = 0x1015636; continue; }
  pc = 0x1015632; continue;
 }
 0x1015632 => {
  { let v: u8 = (cpu.eax as u8) ^ (cpu.eax as u8); Cpu::set_low8(&mut cpu.eax, v); }
  pc = 0x101565d; continue;
 }
 0x1015636 => {
  { let v: u8 = 0x1u8; Cpu::set_low8(&mut cpu.eax, v); }
  pc = 0x101565d; continue;
 }
 0x101563a => {
  { let v: u32 = cpu.r32(0x174u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0x44u32.wrapping_add(cpu.esp))); }
  if (cpu.sf != cpu.of) { pc = 0x101565b; continue; }
  pc = 0x1015647; continue;
 }
 0x1015647 => {
  { let v: u32 = cpu.r32(0x130u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0x174u32.wrapping_add(cpu.esp))); }
  if (!cpu.zf && cpu.sf == cpu.of) { cpu.poll(); pc = 0x1015636; continue; }
  pc = 0x1015657; continue;
 }
 0x1015657 => {
  { let v: u8 = (cpu.eax as u8) ^ (cpu.eax as u8); Cpu::set_low8(&mut cpu.eax, v); }
  pc = 0x101565d; continue;
 }
 0x101565b => {
  { let v: u8 = 0x2u8; Cpu::set_low8(&mut cpu.eax, v); }
  pc = 0x101565d; continue;
 }
 0x101565d => {
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if cpu.zf { pc = 0x10156fc; continue; }
  pc = 0x1015665; continue;
 }
 0x1015665 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x39u32.wrapping_add(cpu.edx)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xf0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x38u32.wrapping_add(cpu.edx)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u8 = cpu.r8(0x38u32.wrapping_add(cpu.ecx)); Cpu::set_low8(&mut cpu.edx, v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0xacu32.wrapping_add(cpu.esp), v); }
  { let v: u8 = cpu.r8(0x39u32.wrapping_add(cpu.ecx)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x84u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0xf0u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1c0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x88u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { cpu.sub32(cpu.ecx, cpu.r32(0x1cu32.wrapping_add(cpu.esp))); }
  if !cpu.zf { pc = 0x10156c6; continue; }
  pc = 0x10156bd; continue;
 }
 0x10156bd => {
  { cpu.sub32(cpu.eax, cpu.r32(0xf0u32.wrapping_add(cpu.esp))); }
  if cpu.zf { pc = 0x10156fa; continue; }
  pc = 0x10156c6; continue;
 }
 0x10156c6 => {
  { let v: u32 = cpu.r32(0x1c0u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0x84u32.wrapping_add(cpu.esp))); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x10156e2; continue; }
  pc = 0x10156d6; continue;
 }
 0x10156d6 => {
  { cpu.sub32(cpu.edx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x10156de; continue; }
  pc = 0x10156da; continue;
 }
 0x10156da => {
  { let v: u8 = (cpu.eax as u8) ^ (cpu.eax as u8); Cpu::set_low8(&mut cpu.eax, v); }
  pc = 0x10156fc; continue;
 }
 0x10156de => {
  { let v: u8 = 0x1u8; Cpu::set_low8(&mut cpu.eax, v); }
  pc = 0x10156fc; continue;
 }
 0x10156e2 => {
  { let v: u32 = cpu.r32(0xacu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0x88u32.wrapping_add(cpu.esp))); }
  if (cpu.sf != cpu.of) { pc = 0x10156fa; continue; }
  pc = 0x10156f2; continue;
 }
 0x10156f2 => {
  { cpu.sub32(cpu.edx, cpu.eax); }
  if (!cpu.zf && cpu.sf == cpu.of) { cpu.poll(); pc = 0x10156de; continue; }
  pc = 0x10156f6; continue;
 }
 0x10156f6 => {
  { let v: u8 = (cpu.eax as u8) ^ (cpu.eax as u8); Cpu::set_low8(&mut cpu.eax, v); }
  pc = 0x10156fc; continue;
 }
 0x10156fa => {
  { let v: u8 = 0x2u8; Cpu::set_low8(&mut cpu.eax, v); }
  pc = 0x10156fc; continue;
 }
 0x10156fc => {
  { let v: u8 = (cpu.eax as u8); Cpu::set_low8(&mut cpu.edx, v); }
  { let v: u32 = cpu.imul2_32(cpu.edi, 0x30u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x1f4u32.wrapping_add(cpu.esp))); cpu.eax = v; }
  pc = 0x1015f83; continue;
 }
 0x101570d => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x3bu32.wrapping_add(cpu.eax)); Cpu::set_low8(&mut cpu.ecx, v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.sub32(cpu.ecx, 0x2u32); }
  if !cpu.zf { pc = 0x1015732; continue; }
  pc = 0x101571c; continue;
 }
 0x101571c => {
  { let v: u32 = cpu.r32(0x32u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 24u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 16u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.r32(0x1cu32.wrapping_add(cpu.esp))); cpu.ecx = v; }
  pc = 0x1015738; continue;
 }
 0x1015732 => {
  { let v: u32 = cpu.r32(0x32u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 24u32); cpu.ecx = v; }
  pc = 0x1015738; continue;
 }
 0x1015738 => {
  { let v: u32 = cpu.ecx; cpu.w32(0x19cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x19cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x1a8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x3bu32.wrapping_add(cpu.eax)); Cpu::set_low8(&mut cpu.ecx, v); }
  { cpu.sub32(cpu.ecx, 0x2u32); }
  if !cpu.zf { pc = 0x101576d; continue; }
  pc = 0x1015757; continue;
 }
 0x1015757 => {
  { let v: u32 = cpu.r32(0x31u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 24u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 16u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.r32(0x1cu32.wrapping_add(cpu.esp))); cpu.ecx = v; }
  pc = 0x1015773; continue;
 }
 0x101576d => {
  { let v: u32 = cpu.r32(0x31u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 24u32); cpu.ecx = v; }
  pc = 0x1015773; continue;
 }
 0x1015773 => {
  { let v: u32 = cpu.ecx; cpu.w32(0x134u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x134u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x1acu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x3bu32.wrapping_add(cpu.edx)); Cpu::set_low8(&mut cpu.ecx, v); }
  { cpu.sub32(cpu.ecx, 0x2u32); }
  if !cpu.zf { pc = 0x10157a8; continue; }
  pc = 0x1015792; continue;
 }
 0x1015792 => {
  { let v: u32 = cpu.r32(0x32u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 24u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 16u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.r32(0x1cu32.wrapping_add(cpu.esp))); cpu.ecx = v; }
  pc = 0x10157ae; continue;
 }
 0x10157a8 => {
  { let v: u32 = cpu.r32(0x32u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 24u32); cpu.ecx = v; }
  pc = 0x10157ae; continue;
 }
 0x10157ae => {
  { let v: u32 = cpu.ecx; cpu.w32(0x144u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x144u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x108u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x3bu32.wrapping_add(cpu.edx)); Cpu::set_low8(&mut cpu.ecx, v); }
  { cpu.sub32(cpu.ecx, 0x2u32); }
  if !cpu.zf { pc = 0x10157e3; continue; }
  pc = 0x10157cd; continue;
 }
 0x10157cd => {
  { let v: u32 = cpu.r32(0x31u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 24u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 16u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.r32(0x1cu32.wrapping_add(cpu.esp))); cpu.ecx = v; }
  pc = 0x10157e9; continue;
 }
 0x10157e3 => {
  { let v: u32 = cpu.r32(0x31u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 24u32); cpu.ecx = v; }
  pc = 0x10157e9; continue;
 }
 0x10157e9 => {
  { let v: u32 = cpu.ecx; cpu.w32(0x1ccu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x1ccu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xa0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x108u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x1b0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x1acu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x50u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x1a8u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x94u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x1b4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x1ccu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.r32(0x1acu32.wrapping_add(cpu.esp))); }
  if !cpu.zf { pc = 0x1015850; continue; }
  pc = 0x1015840; continue;
 }
 0x1015840 => {
  { let v: u32 = cpu.r32(0x108u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.r32(0x1a8u32.wrapping_add(cpu.esp))); }
  if cpu.zf { pc = 0x1015899; continue; }
  pc = 0x1015850; continue;
 }
 0x1015850 => {
  { let v: u32 = cpu.r32(0x1b0u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.r32(0x50u32.wrapping_add(cpu.esp))); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x1015875; continue; }
  pc = 0x101585d; continue;
 }
 0x101585d => {
  { let v: u32 = cpu.r32(0x1b4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.r32(0x1b0u32.wrapping_add(cpu.esp))); }
  if (cpu.sf != cpu.of) { pc = 0x1015871; continue; }
  pc = 0x101586d; continue;
 }
 0x101586d => {
  { let v: u8 = (cpu.ecx as u8) ^ (cpu.ecx as u8); Cpu::set_low8(&mut cpu.ecx, v); }
  pc = 0x101589b; continue;
 }
 0x1015871 => {
  { let v: u8 = 0x1u8; Cpu::set_low8(&mut cpu.ecx, v); }
  pc = 0x101589b; continue;
 }
 0x1015875 => {
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.r32(0x94u32.wrapping_add(cpu.esp))); }
  if (cpu.sf != cpu.of) { pc = 0x1015899; continue; }
  pc = 0x1015885; continue;
 }
 0x1015885 => {
  { let v: u32 = cpu.r32(0x1b4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.r32(0xa0u32.wrapping_add(cpu.esp))); }
  if (!cpu.zf && cpu.sf == cpu.of) { cpu.poll(); pc = 0x1015871; continue; }
  pc = 0x1015895; continue;
 }
 0x1015895 => {
  { let v: u8 = (cpu.ecx as u8) ^ (cpu.ecx as u8); Cpu::set_low8(&mut cpu.ecx, v); }
  pc = 0x101589b; continue;
 }
 0x1015899 => {
  { let v: u8 = 0x2u8; Cpu::set_low8(&mut cpu.ecx, v); }
  pc = 0x101589b; continue;
 }
 0x101589b => {
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x10158a6; continue; }
  pc = 0x101589f; continue;
 }
 0x101589f => {
  { let v: u8 = (cpu.eax as u8) ^ (cpu.eax as u8); Cpu::set_low8(&mut cpu.eax, v); }
  pc = 0x1015b27; continue;
 }
 0x10158a6 => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x3bu32.wrapping_add(cpu.eax)); Cpu::set_low8(&mut cpu.ecx, v); }
  { cpu.sub32(cpu.ecx, 0x2u32); }
  if !cpu.zf { pc = 0x10158c6; continue; }
  pc = 0x10158b0; continue;
 }
 0x10158b0 => {
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 24u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 16u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.r32(0x1cu32.wrapping_add(cpu.esp))); cpu.ecx = v; }
  pc = 0x10158cc; continue;
 }
 0x10158c6 => {
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 24u32); cpu.ecx = v; }
  pc = 0x10158cc; continue;
 }
 0x10158cc => {
  { let v: u32 = cpu.ecx; cpu.w32(0x15cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x15cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x188u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x3bu32.wrapping_add(cpu.eax)); Cpu::set_low8(&mut cpu.ecx, v); }
  { cpu.sub32(cpu.ecx, 0x2u32); }
  if !cpu.zf { pc = 0x1015901; continue; }
  pc = 0x10158eb; continue;
 }
 0x10158eb => {
  { let v: u32 = cpu.r32(0x33u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 24u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 16u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.r32(0x1cu32.wrapping_add(cpu.esp))); cpu.ecx = v; }
  pc = 0x1015907; continue;
 }
 0x1015901 => {
  { let v: u32 = cpu.r32(0x33u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 24u32); cpu.ecx = v; }
  pc = 0x1015907; continue;
 }
 0x1015907 => {
  { let v: u32 = cpu.ecx; cpu.w32(0x180u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x180u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x154u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x3bu32.wrapping_add(cpu.edx)); Cpu::set_low8(&mut cpu.ecx, v); }
  { cpu.sub32(cpu.ecx, 0x2u32); }
  if !cpu.zf { pc = 0x101593c; continue; }
  pc = 0x1015926; continue;
 }
 0x1015926 => {
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 24u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 16u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.r32(0x1cu32.wrapping_add(cpu.esp))); cpu.ecx = v; }
  pc = 0x1015942; continue;
 }
 0x101593c => {
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 24u32); cpu.ecx = v; }
  pc = 0x1015942; continue;
 }
 0x1015942 => {
  { let v: u32 = cpu.ecx; cpu.w32(0x114u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x114u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xccu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x3bu32.wrapping_add(cpu.edx)); Cpu::set_low8(&mut cpu.ecx, v); }
  { cpu.sub32(cpu.ecx, 0x2u32); }
  if !cpu.zf { pc = 0x1015977; continue; }
  pc = 0x1015961; continue;
 }
 0x1015961 => {
  { let v: u32 = cpu.r32(0x33u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 24u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 16u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.r32(0x1cu32.wrapping_add(cpu.esp))); cpu.ecx = v; }
  pc = 0x101597d; continue;
 }
 0x1015977 => {
  { let v: u32 = cpu.r32(0x33u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 24u32); cpu.ecx = v; }
  pc = 0x101597d; continue;
 }
 0x101597d => {
  { let v: u32 = cpu.ecx; cpu.w32(0x1c8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x1c8u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x110u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0xccu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x160u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x154u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x90u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x188u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x6cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xb4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x1c8u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.r32(0x154u32.wrapping_add(cpu.esp))); }
  if !cpu.zf { pc = 0x10159e4; continue; }
  pc = 0x10159d4; continue;
 }
 0x10159d4 => {
  { let v: u32 = cpu.r32(0xccu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.r32(0x188u32.wrapping_add(cpu.esp))); }
  if cpu.zf { pc = 0x1015a2d; continue; }
  pc = 0x10159e4; continue;
 }
 0x10159e4 => {
  { let v: u32 = cpu.r32(0x160u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.r32(0x90u32.wrapping_add(cpu.esp))); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x1015a0c; continue; }
  pc = 0x10159f4; continue;
 }
 0x10159f4 => {
  { let v: u32 = cpu.r32(0xb4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.r32(0x160u32.wrapping_add(cpu.esp))); }
  if (cpu.sf != cpu.of) { pc = 0x1015a08; continue; }
  pc = 0x1015a04; continue;
 }
 0x1015a04 => {
  { let v: u8 = (cpu.ecx as u8) ^ (cpu.ecx as u8); Cpu::set_low8(&mut cpu.ecx, v); }
  pc = 0x1015a2f; continue;
 }
 0x1015a08 => {
  { let v: u8 = 0x1u8; Cpu::set_low8(&mut cpu.ecx, v); }
  pc = 0x1015a2f; continue;
 }
 0x1015a0c => {
  { let v: u32 = cpu.r32(0x110u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.r32(0x6cu32.wrapping_add(cpu.esp))); }
  if (cpu.sf != cpu.of) { pc = 0x1015a2d; continue; }
  pc = 0x1015a19; continue;
 }
 0x1015a19 => {
  { let v: u32 = cpu.r32(0xb4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.r32(0x110u32.wrapping_add(cpu.esp))); }
  if (!cpu.zf && cpu.sf == cpu.of) { cpu.poll(); pc = 0x1015a08; continue; }
  pc = 0x1015a29; continue;
 }
 0x1015a29 => {
  { let v: u8 = (cpu.ecx as u8) ^ (cpu.ecx as u8); Cpu::set_low8(&mut cpu.ecx, v); }
  pc = 0x1015a2f; continue;
 }
 0x1015a2d => {
  { let v: u8 = 0x2u8; Cpu::set_low8(&mut cpu.ecx, v); }
  pc = 0x1015a2f; continue;
 }
 0x1015a2f => {
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x1015a3a; continue; }
  pc = 0x1015a33; continue;
 }
 0x1015a33 => {
  { let v: u8 = (cpu.eax as u8) ^ (cpu.eax as u8); Cpu::set_low8(&mut cpu.eax, v); }
  pc = 0x1015b27; continue;
 }
 0x1015a3a => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x3bu32.wrapping_add(cpu.eax)); Cpu::set_low8(&mut cpu.ecx, v); }
  { cpu.sub32(cpu.ecx, 0x2u32); }
  if !cpu.zf { pc = 0x1015a4c; continue; }
  pc = 0x1015a44; continue;
 }
 0x1015a44 => {
  { let v: u32 = cpu.r32(0x36u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 16u32); cpu.ecx = v; }
  pc = 0x1015a51; continue;
 }
 0x1015a4c => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x39u32.wrapping_add(cpu.eax)); Cpu::set_low8(&mut cpu.ecx, v); }
  pc = 0x1015a51; continue;
 }
 0x1015a51 => {
  { let v: u32 = cpu.ecx; cpu.w32(0x148u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x148u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x104u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x3bu32.wrapping_add(cpu.eax)); Cpu::set_low8(&mut cpu.ecx, v); }
  { cpu.sub32(cpu.ecx, 0x2u32); }
  if !cpu.zf { pc = 0x1015a78; continue; }
  pc = 0x1015a70; continue;
 }
 0x1015a70 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 16u32); cpu.eax = v; }
  pc = 0x1015a80; continue;
 }
 0x1015a78 => {
  { let v: u8 = cpu.r8(0x38u32.wrapping_add(cpu.eax)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.eax & 0xffu32; cpu.eax = v; }
  pc = 0x1015a80; continue;
 }
 0x1015a80 => {
  { let v: u32 = cpu.eax; cpu.w32(0xe8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x3bu32.wrapping_add(cpu.edx)); Cpu::set_low8(&mut cpu.eax, v); }
  { cpu.sub32(cpu.eax, 0x2u32); }
  if !cpu.zf { pc = 0x1015a99; continue; }
  pc = 0x1015a91; continue;
 }
 0x1015a91 => {
  { let v: u32 = cpu.r32(0x36u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 16u32); cpu.eax = v; }
  pc = 0x1015a9e; continue;
 }
 0x1015a99 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x39u32.wrapping_add(cpu.edx)); Cpu::set_low8(&mut cpu.eax, v); }
  pc = 0x1015a9e; continue;
 }
 0x1015a9e => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x3bu32.wrapping_add(cpu.edx)); Cpu::set_low8(&mut cpu.eax, v); }
  { cpu.sub32(cpu.eax, 0x2u32); }
  if !cpu.zf { pc = 0x1015ab2; continue; }
  pc = 0x1015aaa; continue;
 }
 0x1015aaa => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 16u32); cpu.eax = v; }
  pc = 0x1015ab7; continue;
 }
 0x1015ab2 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x38u32.wrapping_add(cpu.edx)); Cpu::set_low8(&mut cpu.eax, v); }
  pc = 0x1015ab7; continue;
 }
 0x1015ab7 => {
  { let v: u32 = cpu.r32(0xe8u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xe0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x8cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x104u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xdcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x64u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0xe8u32.wrapping_add(cpu.esp))); }
  if !cpu.zf { pc = 0x1015af4; continue; }
  pc = 0x1015aeb; continue;
 }
 0x1015aeb => {
  { cpu.sub32(cpu.ecx, cpu.r32(0x104u32.wrapping_add(cpu.esp))); }
  if cpu.zf { pc = 0x1015b25; continue; }
  pc = 0x1015af4; continue;
 }
 0x1015af4 => {
  { let v: u32 = cpu.r32(0xe0u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0x8cu32.wrapping_add(cpu.esp))); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x1015b10; continue; }
  pc = 0x1015b04; continue;
 }
 0x1015b04 => {
  { cpu.sub32(cpu.edx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x1015b0c; continue; }
  pc = 0x1015b08; continue;
 }
 0x1015b08 => {
  { let v: u8 = (cpu.eax as u8) ^ (cpu.eax as u8); Cpu::set_low8(&mut cpu.eax, v); }
  pc = 0x1015b27; continue;
 }
 0x1015b0c => {
  { let v: u8 = 0x1u8; Cpu::set_low8(&mut cpu.eax, v); }
  pc = 0x1015b27; continue;
 }
 0x1015b10 => {
  { let v: u32 = cpu.r32(0xdcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0x64u32.wrapping_add(cpu.esp))); }
  if (cpu.sf != cpu.of) { pc = 0x1015b25; continue; }
  pc = 0x1015b1d; continue;
 }
 0x1015b1d => {
  { cpu.sub32(cpu.edx, cpu.eax); }
  if (!cpu.zf && cpu.sf == cpu.of) { cpu.poll(); pc = 0x1015b0c; continue; }
  pc = 0x1015b21; continue;
 }
 0x1015b21 => {
  { let v: u8 = (cpu.eax as u8) ^ (cpu.eax as u8); Cpu::set_low8(&mut cpu.eax, v); }
  pc = 0x1015b27; continue;
 }
 0x1015b25 => {
  { let v: u8 = 0x2u8; Cpu::set_low8(&mut cpu.eax, v); }
  pc = 0x1015b27; continue;
 }
 0x1015b27 => {
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x1d4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x3bu32.wrapping_add(cpu.eax)); Cpu::set_low8(&mut cpu.ecx, v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { cpu.sub32(cpu.ecx, 0x2u32); }
  if !cpu.zf { pc = 0x1015b53; continue; }
  pc = 0x1015b3d; continue;
 }
 0x1015b3d => {
  { let v: u32 = cpu.r32(0x32u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 24u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 16u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.r32(0x1cu32.wrapping_add(cpu.esp))); cpu.ecx = v; }
  pc = 0x1015b59; continue;
 }
 0x1015b53 => {
  { let v: u32 = cpu.r32(0x32u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 24u32); cpu.ecx = v; }
  pc = 0x1015b59; continue;
 }
 0x1015b59 => {
  { let v: u32 = cpu.ecx; cpu.w32(0x198u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x198u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xbcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x3bu32.wrapping_add(cpu.eax)); Cpu::set_low8(&mut cpu.ecx, v); }
  { cpu.sub32(cpu.ecx, 0x2u32); }
  if !cpu.zf { pc = 0x1015b8e; continue; }
  pc = 0x1015b78; continue;
 }
 0x1015b78 => {
  { let v: u32 = cpu.r32(0x31u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 24u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 16u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.r32(0x1cu32.wrapping_add(cpu.esp))); cpu.ecx = v; }
  pc = 0x1015b94; continue;
 }
 0x1015b8e => {
  { let v: u32 = cpu.r32(0x31u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 24u32); cpu.ecx = v; }
  pc = 0x1015b94; continue;
 }
 0x1015b94 => {
  { let v: u32 = cpu.ecx; cpu.w32(0x168u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x168u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x12cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x3bu32.wrapping_add(cpu.edx)); Cpu::set_low8(&mut cpu.ecx, v); }
  { cpu.sub32(cpu.ecx, 0x2u32); }
  if !cpu.zf { pc = 0x1015bc9; continue; }
  pc = 0x1015bb3; continue;
 }
 0x1015bb3 => {
  { let v: u32 = cpu.r32(0x32u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 24u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 16u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.r32(0x1cu32.wrapping_add(cpu.esp))); cpu.ecx = v; }
  pc = 0x1015bcf; continue;
 }
 0x1015bc9 => {
  { let v: u32 = cpu.r32(0x32u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 24u32); cpu.ecx = v; }
  pc = 0x1015bcf; continue;
 }
 0x1015bcf => {
  { let v: u32 = cpu.ecx; cpu.w32(0xf8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0xf8u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x140u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x3bu32.wrapping_add(cpu.edx)); Cpu::set_low8(&mut cpu.ecx, v); }
  { cpu.sub32(cpu.ecx, 0x2u32); }
  if !cpu.zf { pc = 0x1015c04; continue; }
  pc = 0x1015bee; continue;
 }
 0x1015bee => {
  { let v: u32 = cpu.r32(0x31u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 24u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 16u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.r32(0x1cu32.wrapping_add(cpu.esp))); cpu.ecx = v; }
  pc = 0x1015c0a; continue;
 }
 0x1015c04 => {
  { let v: u32 = cpu.r32(0x31u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 24u32); cpu.ecx = v; }
  pc = 0x1015c0a; continue;
 }
 0x1015c0a => {
  { let v: u32 = cpu.ecx; cpu.w32(0x1c4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x1c4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xc0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x140u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xb8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x12cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x78u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0xbcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x7cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xecu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x1c4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.r32(0x12cu32.wrapping_add(cpu.esp))); }
  if !cpu.zf { pc = 0x1015c6e; continue; }
  pc = 0x1015c5e; continue;
 }
 0x1015c5e => {
  { let v: u32 = cpu.r32(0x140u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.r32(0xbcu32.wrapping_add(cpu.esp))); }
  if cpu.zf { pc = 0x1015cb4; continue; }
  pc = 0x1015c6e; continue;
 }
 0x1015c6e => {
  { let v: u32 = cpu.r32(0xb8u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.r32(0x78u32.wrapping_add(cpu.esp))); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x1015c93; continue; }
  pc = 0x1015c7b; continue;
 }
 0x1015c7b => {
  { let v: u32 = cpu.r32(0xecu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.r32(0xb8u32.wrapping_add(cpu.esp))); }
  if (cpu.sf != cpu.of) { pc = 0x1015c8f; continue; }
  pc = 0x1015c8b; continue;
 }
 0x1015c8b => {
  { let v: u8 = (cpu.ecx as u8) ^ (cpu.ecx as u8); Cpu::set_low8(&mut cpu.ecx, v); }
  pc = 0x1015cb6; continue;
 }
 0x1015c8f => {
  { let v: u8 = 0x1u8; Cpu::set_low8(&mut cpu.ecx, v); }
  pc = 0x1015cb6; continue;
 }
 0x1015c93 => {
  { let v: u32 = cpu.r32(0xc0u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.r32(0x7cu32.wrapping_add(cpu.esp))); }
  if (cpu.sf != cpu.of) { pc = 0x1015cb4; continue; }
  pc = 0x1015ca0; continue;
 }
 0x1015ca0 => {
  { let v: u32 = cpu.r32(0xecu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.r32(0xc0u32.wrapping_add(cpu.esp))); }
  if (!cpu.zf && cpu.sf == cpu.of) { cpu.poll(); pc = 0x1015c8f; continue; }
  pc = 0x1015cb0; continue;
 }
 0x1015cb0 => {
  { let v: u8 = (cpu.ecx as u8) ^ (cpu.ecx as u8); Cpu::set_low8(&mut cpu.ecx, v); }
  pc = 0x1015cb6; continue;
 }
 0x1015cb4 => {
  { let v: u8 = 0x2u8; Cpu::set_low8(&mut cpu.ecx, v); }
  pc = 0x1015cb6; continue;
 }
 0x1015cb6 => {
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x1015cc1; continue; }
  pc = 0x1015cba; continue;
 }
 0x1015cba => {
  { let v: u8 = (cpu.eax as u8) ^ (cpu.eax as u8); Cpu::set_low8(&mut cpu.eax, v); }
  pc = 0x1015f4c; continue;
 }
 0x1015cc1 => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x3bu32.wrapping_add(cpu.eax)); Cpu::set_low8(&mut cpu.ecx, v); }
  { cpu.sub32(cpu.ecx, 0x2u32); }
  if !cpu.zf { pc = 0x1015ce1; continue; }
  pc = 0x1015ccb; continue;
 }
 0x1015ccb => {
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 24u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 16u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.r32(0x1cu32.wrapping_add(cpu.esp))); cpu.ecx = v; }
  pc = 0x1015ce7; continue;
 }
 0x1015ce1 => {
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 24u32); cpu.ecx = v; }
  pc = 0x1015ce7; continue;
 }
 0x1015ce7 => {
  { let v: u32 = cpu.ecx; cpu.w32(0x124u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x124u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x170u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x3bu32.wrapping_add(cpu.eax)); Cpu::set_low8(&mut cpu.ecx, v); }
  { cpu.sub32(cpu.ecx, 0x2u32); }
  if !cpu.zf { pc = 0x1015d1c; continue; }
  pc = 0x1015d06; continue;
 }
 0x1015d06 => {
  { let v: u32 = cpu.r32(0x33u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 24u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 16u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.r32(0x1cu32.wrapping_add(cpu.esp))); cpu.ecx = v; }
  pc = 0x1015d22; continue;
 }
 0x1015d1c => {
  { let v: u32 = cpu.r32(0x33u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 24u32); cpu.ecx = v; }
  pc = 0x1015d22; continue;
 }
 0x1015d22 => {
  { let v: u32 = cpu.ecx; cpu.w32(0x17cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x17cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xf4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x3bu32.wrapping_add(cpu.edx)); Cpu::set_low8(&mut cpu.ecx, v); }
  { cpu.sub32(cpu.ecx, 0x2u32); }
  if !cpu.zf { pc = 0x1015d57; continue; }
  pc = 0x1015d41; continue;
 }
 0x1015d41 => {
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 24u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 16u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.r32(0x1cu32.wrapping_add(cpu.esp))); cpu.ecx = v; }
  pc = 0x1015d5d; continue;
 }
 0x1015d57 => {
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 24u32); cpu.ecx = v; }
  pc = 0x1015d5d; continue;
 }
 0x1015d5d => {
  { let v: u32 = cpu.ecx; cpu.w32(0x18cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x18cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x1b8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x3bu32.wrapping_add(cpu.edx)); Cpu::set_low8(&mut cpu.ecx, v); }
  { cpu.sub32(cpu.ecx, 0x2u32); }
  if !cpu.zf { pc = 0x1015d92; continue; }
  pc = 0x1015d7c; continue;
 }
 0x1015d7c => {
  { let v: u32 = cpu.r32(0x33u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 24u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 16u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.r32(0x1cu32.wrapping_add(cpu.esp))); cpu.ecx = v; }
  pc = 0x1015d98; continue;
 }
 0x1015d92 => {
  { let v: u32 = cpu.r32(0x33u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 24u32); cpu.ecx = v; }
  pc = 0x1015d98; continue;
 }
 0x1015d98 => {
  { let v: u32 = cpu.ecx; cpu.w32(0x1d0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x1d0u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x118u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x1b8u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x11cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0xf4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x74u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x170u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x98u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x128u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x1d0u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.r32(0xf4u32.wrapping_add(cpu.esp))); }
  if !cpu.zf { pc = 0x1015dff; continue; }
  pc = 0x1015def; continue;
 }
 0x1015def => {
  { let v: u32 = cpu.r32(0x1b8u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.r32(0x170u32.wrapping_add(cpu.esp))); }
  if cpu.zf { pc = 0x1015e48; continue; }
  pc = 0x1015dff; continue;
 }
 0x1015dff => {
  { let v: u32 = cpu.r32(0x11cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.r32(0x74u32.wrapping_add(cpu.esp))); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x1015e24; continue; }
  pc = 0x1015e0c; continue;
 }
 0x1015e0c => {
  { let v: u32 = cpu.r32(0x128u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.r32(0x11cu32.wrapping_add(cpu.esp))); }
  if (cpu.sf != cpu.of) { pc = 0x1015e20; continue; }
  pc = 0x1015e1c; continue;
 }
 0x1015e1c => {
  { let v: u8 = (cpu.ecx as u8) ^ (cpu.ecx as u8); Cpu::set_low8(&mut cpu.ecx, v); }
  pc = 0x1015e4a; continue;
 }
 0x1015e20 => {
  { let v: u8 = 0x1u8; Cpu::set_low8(&mut cpu.ecx, v); }
  pc = 0x1015e4a; continue;
 }
 0x1015e24 => {
  { let v: u32 = cpu.r32(0x118u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.r32(0x98u32.wrapping_add(cpu.esp))); }
  if (cpu.sf != cpu.of) { pc = 0x1015e48; continue; }
  pc = 0x1015e34; continue;
 }
 0x1015e34 => {
  { let v: u32 = cpu.r32(0x128u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.r32(0x118u32.wrapping_add(cpu.esp))); }
  if (!cpu.zf && cpu.sf == cpu.of) { cpu.poll(); pc = 0x1015e20; continue; }
  pc = 0x1015e44; continue;
 }
 0x1015e44 => {
  { let v: u8 = (cpu.ecx as u8) ^ (cpu.ecx as u8); Cpu::set_low8(&mut cpu.ecx, v); }
  pc = 0x1015e4a; continue;
 }
 0x1015e48 => {
  { let v: u8 = 0x2u8; Cpu::set_low8(&mut cpu.ecx, v); }
  pc = 0x1015e4a; continue;
 }
 0x1015e4a => {
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x1015e55; continue; }
  pc = 0x1015e4e; continue;
 }
 0x1015e4e => {
  { let v: u8 = (cpu.eax as u8) ^ (cpu.eax as u8); Cpu::set_low8(&mut cpu.eax, v); }
  pc = 0x1015f4c; continue;
 }
 0x1015e55 => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x3bu32.wrapping_add(cpu.eax)); Cpu::set_low8(&mut cpu.ecx, v); }
  { cpu.sub32(cpu.ecx, 0x2u32); }
  if !cpu.zf { pc = 0x1015e67; continue; }
  pc = 0x1015e5f; continue;
 }
 0x1015e5f => {
  { let v: u32 = cpu.r32(0x36u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 16u32); cpu.ecx = v; }
  pc = 0x1015e6c; continue;
 }
 0x1015e67 => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x39u32.wrapping_add(cpu.eax)); Cpu::set_low8(&mut cpu.ecx, v); }
  pc = 0x1015e6c; continue;
 }
 0x1015e6c => {
  { let v: u32 = cpu.ecx; cpu.w32(0xb0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0xb0u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x13cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x3bu32.wrapping_add(cpu.eax)); Cpu::set_low8(&mut cpu.ecx, v); }
  { cpu.sub32(cpu.ecx, 0x2u32); }
  if !cpu.zf { pc = 0x1015e93; continue; }
  pc = 0x1015e8b; continue;
 }
 0x1015e8b => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 16u32); cpu.eax = v; }
  pc = 0x1015e9b; continue;
 }
 0x1015e93 => {
  { let v: u8 = cpu.r8(0x38u32.wrapping_add(cpu.eax)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.eax & 0xffu32; cpu.eax = v; }
  pc = 0x1015e9b; continue;
 }
 0x1015e9b => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x3bu32.wrapping_add(cpu.edx)); Cpu::set_low8(&mut cpu.eax, v); }
  { cpu.sub32(cpu.eax, 0x2u32); }
  if !cpu.zf { pc = 0x1015eaf; continue; }
  pc = 0x1015ea7; continue;
 }
 0x1015ea7 => {
  { let v: u32 = cpu.r32(0x36u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 16u32); cpu.eax = v; }
  pc = 0x1015eb4; continue;
 }
 0x1015eaf => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x39u32.wrapping_add(cpu.edx)); Cpu::set_low8(&mut cpu.eax, v); }
  pc = 0x1015eb4; continue;
 }
 0x1015eb4 => {
  { let v: u32 = cpu.eax; cpu.w32(0x190u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x190u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x3bu32.wrapping_add(cpu.edx)); Cpu::set_low8(&mut cpu.eax, v); }
  { cpu.sub32(cpu.eax, 0x2u32); }
  if !cpu.zf { pc = 0x1015edb; continue; }
  pc = 0x1015ed3; continue;
 }
 0x1015ed3 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 16u32); cpu.eax = v; }
  pc = 0x1015ee0; continue;
 }
 0x1015edb => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x38u32.wrapping_add(cpu.edx)); Cpu::set_low8(&mut cpu.eax, v); }
  pc = 0x1015ee0; continue;
 }
 0x1015ee0 => {
  { let v: u32 = cpu.r32(0x14cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x164u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x13cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xc4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x68u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if !cpu.zf { pc = 0x1015f1c; continue; }
  pc = 0x1015f0c; continue;
 }
 0x1015f0c => {
  { let v: u32 = cpu.r32(0x14cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0x13cu32.wrapping_add(cpu.esp))); }
  if cpu.zf { pc = 0x1015f4a; continue; }
  pc = 0x1015f1c; continue;
 }
 0x1015f1c => {
  { let v: u32 = cpu.r32(0x164u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0x4cu32.wrapping_add(cpu.esp))); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x1015f35; continue; }
  pc = 0x1015f29; continue;
 }
 0x1015f29 => {
  { cpu.sub32(cpu.edx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x1015f31; continue; }
  pc = 0x1015f2d; continue;
 }
 0x1015f2d => {
  { let v: u8 = (cpu.eax as u8) ^ (cpu.eax as u8); Cpu::set_low8(&mut cpu.eax, v); }
  pc = 0x1015f4c; continue;
 }
 0x1015f31 => {
  { let v: u8 = 0x1u8; Cpu::set_low8(&mut cpu.eax, v); }
  pc = 0x1015f4c; continue;
 }
 0x1015f35 => {
  { let v: u32 = cpu.r32(0xc4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0x68u32.wrapping_add(cpu.esp))); }
  if (cpu.sf != cpu.of) { pc = 0x1015f4a; continue; }
  pc = 0x1015f42; continue;
 }
 0x1015f42 => {
  { cpu.sub32(cpu.edx, cpu.eax); }
  if (!cpu.zf && cpu.sf == cpu.of) { cpu.poll(); pc = 0x1015f31; continue; }
  pc = 0x1015f46; continue;
 }
 0x1015f46 => {
  { let v: u8 = (cpu.eax as u8) ^ (cpu.eax as u8); Cpu::set_low8(&mut cpu.eax, v); }
  pc = 0x1015f4c; continue;
 }
 0x1015f4a => {
  { let v: u8 = 0x2u8; Cpu::set_low8(&mut cpu.eax, v); }
  pc = 0x1015f4c; continue;
 }
 0x1015f4c => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u8 = (cpu.eax as u8); Cpu::set_low8(&mut cpu.edx, v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x22u32.wrapping_add(cpu.eax)); Cpu::set_high8(&mut cpu.edx, v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u8 = ((cpu.edx >> 8) as u8); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.imul2_32(cpu.eax, 0x30u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x1227e28u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x1cu32.wrapping_add(cpu.esp))); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x2eu32.wrapping_add(cpu.ecx)); Cpu::set_high8(&mut cpu.edx, v); }
  { cpu.and8(((cpu.edx >> 8) as u8), ((cpu.edx >> 8) as u8)); }
  if cpu.zf { pc = 0x1015f7b; continue; }
  pc = 0x1015f71; continue;
 }
 0x1015f71 => {
  { let v: u8 = 0x2u8; cpu.w8(0x1d8u32.wrapping_add(cpu.esp), v); }
  pc = 0x1015f83; continue;
 }
 0x1015f7b => {
  { let v: u8 = 0x1u8; cpu.w8(0x1d8u32.wrapping_add(cpu.esp), v); }
  pc = 0x1015f83; continue;
 }
 0x1015f83 => {
  { cpu.sub8(cpu.r8(0x1d4u32.wrapping_add(cpu.esp)), 0x0u8); }
  if !cpu.zf { pc = 0x1015fba; continue; }
  pc = 0x1015f8d; continue;
 }
 0x1015f8d => {
  { cpu.and8((cpu.edx as u8), (cpu.edx as u8)); }
  if cpu.zf { pc = 0x1015fba; continue; }
  pc = 0x1015f91; continue;
 }
 0x1015f91 => {
  { cpu.sub32(cpu.ebx, cpu.eax); }
  if (cpu.cf || cpu.zf) { pc = 0x1015fa9; continue; }
  pc = 0x1015f95; continue;
 }
 0x1015f95 => {
  { let v: u8 = cpu.r8(0x2cu32.wrapping_add(cpu.eax)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.eax & 0xffu32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u8 = 0x1u8; cpu.w8(0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  cpu.poll(); pc = 0x1015275; continue;
 }
 0x1015fa9 => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x2cu32.wrapping_add(cpu.ebx)); Cpu::set_low8(&mut cpu.edx, v); }
  { let v: u8 = 0xffu8; cpu.w8(0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  cpu.poll(); pc = 0x1015275; continue;
 }
 0x1015fba => {
  { cpu.sub8(cpu.r8(0x1d4u32.wrapping_add(cpu.esp)), 0x0u8); }
  if cpu.zf { pc = 0x1015ff1; continue; }
  pc = 0x1015fc4; continue;
 }
 0x1015fc4 => {
  { cpu.and8((cpu.edx as u8), (cpu.edx as u8)); }
  if !cpu.zf { pc = 0x1015ff1; continue; }
  pc = 0x1015fc8; continue;
 }
 0x1015fc8 => {
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if (cpu.cf || cpu.zf) { pc = 0x1015fdd; continue; }
  pc = 0x1015fcc; continue;
 }
 0x1015fcc => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x2cu32.wrapping_add(cpu.ebx)); Cpu::set_low8(&mut cpu.edx, v); }
  { let v: u8 = 0x1u8; cpu.w8(0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  cpu.poll(); pc = 0x1015275; continue;
 }
 0x1015fdd => {
  { let v: u8 = cpu.r8(0x2cu32.wrapping_add(cpu.eax)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.eax & 0xffu32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u8 = 0xffu8; cpu.w8(0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  cpu.poll(); pc = 0x1015275; continue;
 }
 0x1015ff1 => {
  { cpu.sub8(cpu.r8(0x1d4u32.wrapping_add(cpu.esp)), 0x2u8); }
  if cpu.zf { pc = 0x1016004; continue; }
  pc = 0x1015ffb; continue;
 }
 0x1015ffb => {
  { cpu.sub8((cpu.edx as u8), 0x2u8); }
  if !cpu.zf { cpu.poll(); pc = 0x1015275; continue; }
  pc = 0x1016004; continue;
 }
 0x1016004 => {
  { cpu.sub8(cpu.r8(0x1d8u32.wrapping_add(cpu.esp)), 0x1u8); }
  if !cpu.zf { pc = 0x1016026; continue; }
  pc = 0x101600e; continue;
 }
 0x101600e => {
  { cpu.sub32(cpu.ebx, cpu.eax); }
  if (cpu.cf || cpu.zf) { cpu.poll(); pc = 0x1015fa9; continue; }
  pc = 0x1016012; continue;
 }
 0x1016012 => {
  { let v: u8 = cpu.r8(0x2cu32.wrapping_add(cpu.eax)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.eax & 0xffu32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u8 = 0x1u8; cpu.w8(0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  cpu.poll(); pc = 0x1015275; continue;
 }
 0x1016026 => {
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if (cpu.cf || cpu.zf) { cpu.poll(); pc = 0x1015fdd; continue; }
  pc = 0x101602a; continue;
 }
 0x101602a => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x2cu32.wrapping_add(cpu.ebx)); Cpu::set_low8(&mut cpu.edx, v); }
  { let v: u8 = 0x1u8; cpu.w8(0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  cpu.poll(); pc = 0x1015275; continue;
 }
 0x101603b => {
  { let v: u32 = cpu.r32(0x1228668u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x25u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1016049); f_010ea810(cpu); if cpu.returned_to != 0x1016049 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x1dcu32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01016060(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1016060); }
 let mut pc: u32 = 0x1016060;
 loop { match pc {
 0x1016060 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { cpu.sub32(cpu.eax, cpu.edx); }
  if !cpu.cf { pc = 0x101606d; continue; }
  pc = 0x101606c; continue;
 }
 0x101606c => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x101606d => {
  { let v: u32 = cpu.edx; cpu.eax = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01016090(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1016090); }
 let mut pc: u32 = 0x1016090;
 loop { match pc {
 0x1016090 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x39u32.wrapping_add(cpu.eax)); Cpu::set_low8(&mut cpu.eax, v); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_010160a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x10160a0); }
 let mut pc: u32 = 0x10160a0;
 loop { match pc {
 0x10160a0 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x10160b4; continue; }
  pc = 0x10160ad; continue;
 }
 0x10160ad => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x7u32.wrapping_add(cpu.edx)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  pc = 0x10160b4; continue;
 }
 0x10160b4 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.edx)); Cpu::set_low16(&mut cpu.eax, v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01016100(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1016100); }
 let mut pc: u32 = 0x1016100;
 loop { match pc {
 0x1016100 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01016110(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1016110); }
 let mut pc: u32 = 0x1016110;
 loop { match pc {
 0x1016110 => {
  { let v: u32 = 0x270fu32; cpu.eax = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01016120(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1016120); }
 let mut pc: u32 = 0x1016120;
 loop { match pc {
 0x1016120 => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01016150(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1016150); }
 let mut pc: u32 = 0x1016150;
 loop { match pc {
 0x1016150 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u8 = cpu.r8(0xcu32.wrapping_add(cpu.esp)); Cpu::set_high8(&mut cpu.ecx, v); }
  { let v: u8 = cpu.r8(0x10u32.wrapping_add(cpu.esp)); Cpu::set_low8(&mut cpu.ecx, v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = (cpu.ecx as u8) as i8 as i32 as u32; cpu.edx = v; }
  pc = 0x1016160; continue;
 }
 0x1016160 => {
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); Cpu::set_low8(&mut cpu.ebx, v); }
  { cpu.sub32(cpu.ebx, cpu.edx); }
  if (cpu.sf == cpu.of) { pc = 0x101616d; continue; }
  pc = 0x1016168; continue;
 }
 0x1016168 => {
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  cpu.poll(); pc = 0x1016160; continue;
 }
 0x101616d => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); Cpu::set_low8(&mut cpu.edx, v); }
  { cpu.sub32(cpu.edx, 0xffu32); }
  if cpu.zf { pc = 0x10161af; continue; }
  pc = 0x1016179; continue;
 }
 0x1016179 => {
  { let v: u32 = (cpu.ecx as u8) as i8 as i32 as u32; cpu.ebx = v; }
  { cpu.sub32(cpu.edx, cpu.ebx); }
  if !cpu.zf { pc = 0x10161aa; continue; }
  pc = 0x1016180; continue;
 }
 0x1016180 => {
  { let v: u32 = cpu.edx ^ cpu.ebx; cpu.edx = v; }
  { let v: u32 = ((cpu.ecx >> 8) as u8) as i8 as i32 as u32; cpu.ebx = v; }
  { let v: u8 = cpu.r8(0x2u32.wrapping_add(cpu.eax)); Cpu::set_low8(&mut cpu.edx, v); }
  { cpu.sub32(cpu.ebx, cpu.edx); }
  if !cpu.zf { pc = 0x10161aa; continue; }
  pc = 0x101618c; continue;
 }
 0x101618c => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.eax)); Cpu::set_low8(&mut cpu.edx, v); }
  { cpu.sub32(cpu.edx, 0x6u32); }
  if cpu.zf { pc = 0x10161a1; continue; }
  pc = 0x1016196; continue;
 }
 0x1016196 => {
  { let v: u32 = cpu.r32(0x11u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.sar32(cpu.ebx, 24u32); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, cpu.edx); }
  if !cpu.zf { pc = 0x10161aa; continue; }
  pc = 0x10161a1; continue;
 }
 0x10161a1 => {
  { let v: u32 = cpu.xor32(cpu.ebx, cpu.ebx); cpu.ebx = v; }
  { let v: u8 = cpu.r8(0x3u32.wrapping_add(cpu.eax)); Cpu::set_low8(&mut cpu.ebx, v); }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x10161aa => {
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  cpu.poll(); pc = 0x101616d; continue;
 }
 0x10161af => {
  { let v: u32 = ((cpu.ecx >> 8) as u8) as i8 as i32 as u32; cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_010161c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x10161c0); }
 let mut pc: u32 = 0x10161c0;
 loop { match pc {
 0x10161c0 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x78u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x10161ce); f_01106998(cpu); if cpu.returned_to != 0x10161ce { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v = 0x117531cu32; cpu.push(v); }
  { let v = 0x15u32; cpu.push(v); }
  { let v: u32 = cpu.eax.wrapping_add(0x10u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x10161e1); f_011072ec(cpu); if cpu.returned_to != 0x10161e1 { return; }
  { let v: u32 = cpu.eax.wrapping_sub(0x10u32); cpu.eax = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x175u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x175u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x160u32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01016200(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1016200); }
 let mut pc: u32 = 0x1016200;
 loop { match pc {
 0x1016200 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u8 = cpu.r8(0x18u32.wrapping_add(cpu.esp)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.r32(0x11983a4u32); cpu.edx = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x8u32.wrapping_add(cpu.edi), v); }
  { let v: u8 = cpu.r8(0x117bb5cu32); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { cpu.sub8((cpu.eax as u8), 0x1u8); }
  if cpu.cf { pc = 0x1016236; continue; }
  pc = 0x1016220; continue;
 }
 0x1016220 => {
  if (cpu.cf || cpu.zf) { pc = 0x101622c; continue; }
  pc = 0x1016222; continue;
 }
 0x1016222 => {
  { cpu.sub8((cpu.eax as u8), 0x2u8); }
  if cpu.zf { pc = 0x1016231; continue; }
  pc = 0x1016226; continue;
 }
 0x1016226 => {
  pc = 0x101623a; continue;
 }
 0x1016228 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.ebx = v; }
  pc = 0x101623a; continue;
 }
 0x101622c => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.ebx = v; }
  pc = 0x101623a; continue;
 }
 0x1016231 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edx)); cpu.ebx = v; }
  pc = 0x101623a; continue;
 }
 0x1016236 => {
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if cpu.zf { cpu.poll(); pc = 0x1016228; continue; }
  pc = 0x101623a; continue;
 }
 0x101623a => {
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1016242); f_01106bbc(cpu); if cpu.returned_to != 0x1016242 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x101624e); f_01107348(cpu); if cpu.returned_to != 0x101624e { return; }
  { let v: u32 = cpu.r32(0x117bb58u32); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x11983a4u32); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x11983a8u32); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x10u32); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x117bb58u32, v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x11983a4u32, v); }
  { cpu.sub32(cpu.ebx, cpu.esi); }
  if !cpu.zf { pc = 0x1016290; continue; }
  pc = 0x101627e; continue;
 }
 0x101627e => {
  { let v: u32 = 0xffffffffu32; cpu.eax = v; }
  { let v: u32 = cpu.xor32(cpu.ebp, cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x117bb58u32, v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x11983a4u32, v); }
  pc = 0x1016290; continue;
 }
 0x1016290 => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01016298(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1016298); }
 let mut pc: u32 = 0x1016298;
 loop { match pc {
 0x1016298 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u8 = cpu.r8(0x18u32.wrapping_add(cpu.esp)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x8u32.wrapping_add(cpu.edi), v); }
  { let v: u8 = cpu.r8(0x117bb5cu32); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { cpu.sub8((cpu.eax as u8), 0x1u8); }
  if cpu.cf { pc = 0x10162cb; continue; }
  pc = 0x10162b5; continue;
 }
 0x10162b5 => {
  if (cpu.cf || cpu.zf) { pc = 0x10162c1; continue; }
  pc = 0x10162b7; continue;
 }
 0x10162b7 => {
  { cpu.sub8((cpu.eax as u8), 0x2u8); }
  if cpu.zf { pc = 0x10162c6; continue; }
  pc = 0x10162bb; continue;
 }
 0x10162bb => {
  pc = 0x10162cf; continue;
 }
 0x10162bd => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.ebx = v; }
  pc = 0x10162cf; continue;
 }
 0x10162c1 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.ebx = v; }
  pc = 0x10162cf; continue;
 }
 0x10162c6 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edx)); cpu.ebx = v; }
  pc = 0x10162cf; continue;
 }
 0x10162cb => {
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if cpu.zf { cpu.poll(); pc = 0x10162bd; continue; }
  pc = 0x10162cf; continue;
 }
 0x10162cf => {
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x10162d7); f_01106bbc(cpu); if cpu.returned_to != 0x10162d7 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x10162e3); f_01107348(cpu); if cpu.returned_to != 0x10162e3 { return; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_010162f4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x10162f4); }
 let mut pc: u32 = 0x10162f4;
 loop { match pc {
 0x10162f4 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x1016301); f_01106d94(cpu); if cpu.returned_to != 0x1016301 { return; }
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01016308(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1016308); }
 let mut pc: u32 = 0x1016308;
 loop { match pc {
 0x1016308 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u8 = cpu.r8(0x117bb5cu32); Cpu::set_low8(&mut cpu.eax, v); }
  { cpu.sub8((cpu.eax as u8), 0x1u8); }
  if cpu.cf { pc = 0x1016331; continue; }
  pc = 0x101631b; continue;
 }
 0x101631b => {
  if (cpu.cf || cpu.zf) { pc = 0x1016327; continue; }
  pc = 0x101631d; continue;
 }
 0x101631d => {
  { cpu.sub8((cpu.eax as u8), 0x2u8); }
  if cpu.zf { pc = 0x101632c; continue; }
  pc = 0x1016321; continue;
 }
 0x1016321 => {
  pc = 0x1016335; continue;
 }
 0x1016323 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.ebx = v; }
  pc = 0x1016335; continue;
 }
 0x1016327 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.ebx = v; }
  pc = 0x1016335; continue;
 }
 0x101632c => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edx)); cpu.ebx = v; }
  pc = 0x1016335; continue;
 }
 0x1016331 => {
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if cpu.zf { cpu.poll(); pc = 0x1016323; continue; }
  pc = 0x1016335; continue;
 }
 0x1016335 => {
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x101633d); f_01106bbc(cpu); if cpu.returned_to != 0x101633d { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x1016349); f_01107348(cpu); if cpu.returned_to != 0x1016349 { return; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01016358(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1016358); }
 let mut pc: u32 = 0x1016358;
 loop { match pc {
 0x1016358 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.xor32(cpu.edx, cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x11983a4u32, v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x117bb58u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x11983a8u32, v); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01016374(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1016374); }
 let mut pc: u32 = 0x1016374;
 loop { match pc {
 0x1016374 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  pc = 0x1016384; continue;
 }
 0x1016384 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x101638c); f_011075b4(cpu); if cpu.returned_to != 0x101638c { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if (cpu.sf == cpu.of) { pc = 0x10163f8; continue; }
  pc = 0x1016393; continue;
 }
 0x1016393 => {
  { let v = 0xffffu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x10163a0); f_011074d8(cpu); if cpu.returned_to != 0x10163a0 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x10163ad; continue; }
  pc = 0x10163a9; continue;
 }
 0x10163a9 => {
  { cpu.and32(cpu.ebp, cpu.ebp); }
  if !cpu.zf { pc = 0x10163fd; continue; }
  pc = 0x10163ad; continue;
 }
 0x10163ad => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x10163b3); f_010166a0(cpu); if cpu.returned_to != 0x10163b3 { return; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x10163c8); f_01107458(cpu); if cpu.returned_to != 0x10163c8 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x10163d3); f_01107594(cpu); if cpu.returned_to != 0x10163d3 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if (cpu.sf != cpu.of) { cpu.poll(); pc = 0x1016393; continue; }
  pc = 0x10163da; continue;
 }
 0x10163da => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x10163e2); f_011075b4(cpu); if cpu.returned_to != 0x10163e2 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if (cpu.sf == cpu.of) { cpu.poll(); pc = 0x1016384; continue; }
  pc = 0x10163e9; continue;
 }
 0x10163e9 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x10163f3); f_011075f4(cpu); if cpu.returned_to != 0x10163f3 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  cpu.poll(); pc = 0x1016384; continue;
 }
 0x10163f8 => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  pc = 0x10163fd; continue;
 }
 0x10163fd => {
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01016404(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x1016404); } r_01016404(cpu, 0x1016404); }
pub fn f_01016544(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x1016544); } r_01016404(cpu, 0x1016544); }
fn r_01016404(cpu: &mut Cpu, start: u32) {
 let mut pc: u32 = start;
 loop { match pc {
 0x1016404 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x1016414); f_01107574(cpu); if cpu.returned_to != 0x1016414 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x101642e; continue; }
  pc = 0x1016424; continue;
 }
 0x1016424 => {
  { let v: u32 = 0xffffffecu32.wrapping_add(cpu.ecx); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.ebx = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.ebx); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  pc = 0x101642e; continue;
 }
 0x101642e => {
  { cpu.sub32(cpu.ebx, cpu.r32(0x18u32.wrapping_add(cpu.esp))); }
  if !cpu.cf { pc = 0x101645c; continue; }
  pc = 0x1016434; continue;
 }
 0x1016434 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub8(cpu.r8(0x8u32.wrapping_add(cpu.eax)), 0x0u8); }
  if !cpu.zf { pc = 0x101653a; continue; }
  pc = 0x1016442; continue;
 }
 0x1016442 => {
  { let v = 0x1cu32; cpu.push(v); }
  { let v = 0x1196cdcu32; cpu.push(v); }
  cpu.push(0x101644e); f_010950a0(cpu); if cpu.returned_to != 0x101644e { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x1016459); f_011071c8(cpu); if cpu.returned_to != 0x1016459 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x101645c; continue;
 }
 0x101645c => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x5u32.wrapping_add(cpu.ebp)); cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.sar32(cpu.ebp, 24u32); cpu.ebp = v; }
  pc = 0x101646e; continue;
 }
 0x101646e => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1016476); f_011075b4(cpu); if cpu.returned_to != 0x1016476 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if (cpu.sf == cpu.of) { pc = 0x10164e2; continue; }
  pc = 0x101647d; continue;
 }
 0x101647d => {
  { let v = 0xffffu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x101648a); f_011074d8(cpu); if cpu.returned_to != 0x101648a { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1016497; continue; }
  pc = 0x1016493; continue;
 }
 0x1016493 => {
  { cpu.and32(cpu.ebp, cpu.ebp); }
  if !cpu.zf { pc = 0x10164e7; continue; }
  pc = 0x1016497; continue;
 }
 0x1016497 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x101649d); f_010166a0(cpu); if cpu.returned_to != 0x101649d { return; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x10164b2); f_01107458(cpu); if cpu.returned_to != 0x10164b2 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x10164bd); f_01107594(cpu); if cpu.returned_to != 0x10164bd { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if (cpu.sf != cpu.of) { cpu.poll(); pc = 0x101647d; continue; }
  pc = 0x10164c4; continue;
 }
 0x10164c4 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x10164cc); f_011075b4(cpu); if cpu.returned_to != 0x10164cc { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if (cpu.sf == cpu.of) { cpu.poll(); pc = 0x101646e; continue; }
  pc = 0x10164d3; continue;
 }
 0x10164d3 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x10164dd); f_011075f4(cpu); if cpu.returned_to != 0x10164dd { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  cpu.poll(); pc = 0x101646e; continue;
 }
 0x10164e2 => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  pc = 0x10164e7; continue;
 }
 0x10164e7 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x101653c; continue; }
  pc = 0x10164eb; continue;
 }
 0x10164eb => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.esi = v; }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1016501); f_011073ac(cpu); if cpu.returned_to != 0x1016501 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1016514; continue; }
  pc = 0x1016508; continue;
 }
 0x1016508 => {
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1016514 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub8(cpu.r8(0x8u32.wrapping_add(cpu.eax)), 0x0u8); }
  if !cpu.zf { pc = 0x101653a; continue; }
  pc = 0x101651e; continue;
 }
 0x101651e => {
  { cpu.sub32(cpu.r32(0x18u32.wrapping_add(cpu.esp)), 0x0u32); }
  if cpu.zf { pc = 0x101653a; continue; }
  pc = 0x1016525; continue;
 }
 0x1016525 => {
  { let v = 0x1170070u32; cpu.push(v); }
  { let v = 0x1170076u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ebp = v; }
  { let v = cpu.ebp; cpu.push(v); }
  cpu.push(0x1016537); f_01107990(cpu); if cpu.returned_to != 0x1016537 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x101653a; continue;
 }
 0x101653a => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x101653c; continue;
 }
 0x101653c => {
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  pc = 0x101653d; continue;
 }
 0x101653d => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1016544 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  pc = 0x101654d; continue;
 }
 0x101654d => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x1016559; continue; }
  pc = 0x1016556; continue;
 }
 0x1016556 => {
  { let v: u32 = cpu.edx.wrapping_add(0x14u32); cpu.edx = v; }
  pc = 0x1016559; continue;
 }
 0x1016559 => {
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x1016594; continue; }
  pc = 0x101655f; continue;
 }
 0x101655f => {
  { let v: u32 = 0xffffffecu32.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v: u16 = cpu.r16(0x12u32.wrapping_add(cpu.edx)); Cpu::set_low16(&mut cpu.ebx, v); }
  { let v: u8 = ((cpu.ebx >> 8) as u8) ^ ((cpu.ebx >> 8) as u8); Cpu::set_high8(&mut cpu.ebx, v); }
  { let v: u8 = (cpu.ebx as u8) & 0x2u8; Cpu::set_low8(&mut cpu.ebx, v); }
  { let v: u32 = cpu.and32(cpu.ebx, 0xffffu32); cpu.ebx = v; }
  if !cpu.zf { pc = 0x1016584; continue; }
  pc = 0x1016573; continue;
 }
 0x1016573 => {
  { let v: u16 = cpu.r16(0x12u32.wrapping_add(cpu.edx)); Cpu::set_low16(&mut cpu.edx, v); }
  { let v: u8 = ((cpu.edx >> 8) as u8) ^ ((cpu.edx >> 8) as u8); Cpu::set_high8(&mut cpu.edx, v); }
  { let v: u8 = (cpu.edx as u8) & 0x1u8; Cpu::set_low8(&mut cpu.edx, v); }
  { let v: u32 = cpu.and32(cpu.edx, 0xffffu32); cpu.edx = v; }
  if cpu.zf { pc = 0x1016594; continue; }
  pc = 0x1016584; continue;
 }
 0x1016584 => {
  { let v: u32 = cpu.eax.wrapping_sub(0x14u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1016590; continue; }
  pc = 0x101658d; continue;
 }
 0x101658d => {
  { let v: u32 = cpu.eax.wrapping_add(0x14u32); cpu.eax = v; }
  pc = 0x1016590; continue;
 }
 0x1016590 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { cpu.poll(); pc = 0x101655f; continue; }
  pc = 0x1016594; continue;
 }
 0x1016594 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { cpu.poll(); pc = 0x101653d; continue; }
  pc = 0x1016598; continue;
 }
 0x1016598 => {
  { let v: u32 = 0xffffffecu32.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x10165a9); f_01107458(cpu); if cpu.returned_to != 0x10165a9 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  cpu.poll(); pc = 0x101654d; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_010165b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x10165b0); }
 let mut pc: u32 = 0x10165b0;
 loop { match pc {
 0x10165b0 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  cpu.push(0x10165bd); f_010e9460(cpu); if cpu.returned_to != 0x10165bd { return; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x10165e1; continue; }
  pc = 0x10165c4; continue;
 }
 0x10165c4 => {
  { let v: u32 = 0xffffffecu32.wrapping_add(cpu.edx); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x12u32.wrapping_add(cpu.eax)) & 0xfeu8; cpu.w8(0x12u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.ebx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x10165d7); f_01107458(cpu); if cpu.returned_to != 0x10165d7 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  pc = 0x10165e1; continue;
 }
 0x10165e1 => {
  { cpu.sub32(cpu.r32(0x18u32.wrapping_add(cpu.esp)), 0x0u32); }
  if cpu.zf { pc = 0x101667c; continue; }
  pc = 0x10165ec; continue;
 }
 0x10165ec => {
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  pc = 0x10165f0; continue;
 }
 0x10165f0 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x10165fc; continue; }
  pc = 0x10165f9; continue;
 }
 0x10165f9 => {
  { let v: u32 = cpu.edx.wrapping_add(0x14u32); cpu.edx = v; }
  pc = 0x10165fc; continue;
 }
 0x10165fc => {
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x1016637; continue; }
  pc = 0x1016602; continue;
 }
 0x1016602 => {
  { let v: u32 = 0xffffffecu32.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v: u16 = cpu.r16(0x12u32.wrapping_add(cpu.edx)); Cpu::set_low16(&mut cpu.ebx, v); }
  { let v: u8 = ((cpu.ebx >> 8) as u8) ^ ((cpu.ebx >> 8) as u8); Cpu::set_high8(&mut cpu.ebx, v); }
  { let v: u8 = (cpu.ebx as u8) & 0x2u8; Cpu::set_low8(&mut cpu.ebx, v); }
  { let v: u32 = cpu.and32(cpu.ebx, 0xffffu32); cpu.ebx = v; }
  if !cpu.zf { pc = 0x1016627; continue; }
  pc = 0x1016616; continue;
 }
 0x1016616 => {
  { let v: u16 = cpu.r16(0x12u32.wrapping_add(cpu.edx)); Cpu::set_low16(&mut cpu.edx, v); }
  { let v: u8 = ((cpu.edx >> 8) as u8) ^ ((cpu.edx >> 8) as u8); Cpu::set_high8(&mut cpu.edx, v); }
  { let v: u8 = (cpu.edx as u8) & 0x1u8; Cpu::set_low8(&mut cpu.edx, v); }
  { let v: u32 = cpu.and32(cpu.edx, 0xffffu32); cpu.edx = v; }
  if cpu.zf { pc = 0x1016637; continue; }
  pc = 0x1016627; continue;
 }
 0x1016627 => {
  { let v: u32 = cpu.eax.wrapping_sub(0x14u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1016633; continue; }
  pc = 0x1016630; continue;
 }
 0x1016630 => {
  { let v: u32 = cpu.eax.wrapping_add(0x14u32); cpu.eax = v; }
  pc = 0x1016633; continue;
 }
 0x1016633 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { cpu.poll(); pc = 0x1016602; continue; }
  pc = 0x1016637; continue;
 }
 0x1016637 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1016651; continue; }
  pc = 0x101663b; continue;
 }
 0x101663b => {
  { let v: u32 = 0xffffffecu32.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x101664c); f_01107458(cpu); if cpu.returned_to != 0x101664c { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  cpu.poll(); pc = 0x10165f0; continue;
 }
 0x1016651 => {
  { let v: u32 = 0x4u32.wrapping_add(cpu.edi); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u8 = cpu.r8(0x8u32.wrapping_add(cpu.edi)); Cpu::set_low8(&mut cpu.ebx, v); }
  { let v: u8 = 0x0u8; cpu.w8(0x8u32.wrapping_add(cpu.edi), v); }
  cpu.push(0x1016667); f_01016404(cpu); if cpu.returned_to != 0x1016667 { return; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x8u32.wrapping_add(cpu.edi), v); }
  { let v: u8 = cpu.r8(0xfffffffeu32.wrapping_add(cpu.eax)); Cpu::set_high8(&mut cpu.edx, v); }
  { let v: u32 = cpu.eax.wrapping_sub(0x14u32); cpu.eax = v; }
  { let v: u8 = ((cpu.edx >> 8) as u8) | 0x1u8; Cpu::set_high8(&mut cpu.edx, v); }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u8 = ((cpu.edx >> 8) as u8); cpu.w8(0x12u32.wrapping_add(cpu.eax), v); }
  pc = 0x101667c; continue;
 }
 0x101667c => {
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01016690(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1016690); }
 let mut pc: u32 = 0x1016690;
 loop { match pc {
 0x1016690 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.sub32(cpu.eax, 0x14u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.eax = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_010166a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x10166a0); }
 let mut pc: u32 = 0x10166a0;
 loop { match pc {
 0x10166a0 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.sub32(cpu.eax, 0x14u32); cpu.eax = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_010166b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x10166b0); }
 let mut pc: u32 = 0x10166b0;
 loop { match pc {
 0x10166b0 => {
  { let v: u32 = 0xffffu32; cpu.eax = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_010166c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x10166c0); }
 let mut pc: u32 = 0x10166c0;
 loop { match pc {
 0x10166c0 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x10166db); f_01016700(cpu); if cpu.returned_to != 0x10166db { return; }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_010166e4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x10166e4); }
 let mut pc: u32 = 0x10166e4;
 loop { match pc {
 0x10166e4 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x10166f1); f_01106d94(cpu); if cpu.returned_to != 0x10166f1 { return; }
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01016700(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1016700); }
 let mut pc: u32 = 0x1016700;
 loop { match pc {
 0x1016700 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if !cpu.zf { pc = 0x101671c; continue; }
  pc = 0x1016717; continue;
 }
 0x1016717 => {
  { let v: u32 = 0x1u32; cpu.edi = v; }
  pc = 0x101671c; continue;
 }
 0x101671c => {
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if !cpu.zf { pc = 0x1016725; continue; }
  pc = 0x1016720; continue;
 }
 0x1016720 => {
  { let v: u32 = 0x1u32; cpu.ecx = v; }
  pc = 0x1016725; continue;
 }
 0x1016725 => {
  { cpu.sub32(cpu.esi, 0x1u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x101673d; continue; }
  pc = 0x101672a; continue;
 }
 0x101672a => {
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v = cpu.esi; cpu.div32(v); }
  { let v: u32 = cpu.imul2_32(cpu.eax, cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.ebx), v); }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.cf || cpu.zf) { pc = 0x1016740; continue; }
  pc = 0x101673a; continue;
 }
 0x101673a => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1)); cpu.ecx = v; }
  pc = 0x101673d; continue;
 }
 0x101673d => {
  { let v: u32 = cpu.ecx; cpu.w32(0xcu32.wrapping_add(cpu.ebx), v); }
  pc = 0x1016740; continue;
 }
 0x1016740 => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = cpu.shr32(cpu.eax, 3u32); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 3u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.ebx), v); }
  { cpu.sub32(cpu.edi, cpu.eax); }
  if (cpu.cf || cpu.zf) { pc = 0x1016755; continue; }
  pc = 0x101674f; continue;
 }
 0x101674f => {
  { let v: u32 = 0x8u32.wrapping_add(cpu.eax); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x8u32.wrapping_add(cpu.ebx), v); }
  pc = 0x1016755; continue;
 }
 0x1016755 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebx)); cpu.edi = v; }
  { let v: u32 = cpu.imul2_32(cpu.edi, cpu.r32(0x8u32.wrapping_add(cpu.ebx))); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { let v: u32 = cpu.shr32(cpu.esi, 3u32); cpu.esi = v; }
  { let v = 0x2u32; cpu.push(v); }
  { let v: u32 = cpu.esi.wrapping_add(cpu.edi); cpu.esi = v; }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x101676c); f_01106bbc(cpu); if cpu.returned_to != 0x101676c { return; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.eax.wrapping_add(cpu.edi); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0101677c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x101677c); }
 let mut pc: u32 = 0x101677c;
 loop { match pc {
 0x101677c => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x1016788); f_01106d94(cpu); if cpu.returned_to != 0x1016788 { return; }
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0101679c(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x101679c); } r_0101679c(cpu, 0x101679c); }
pub fn f_01016800(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x1016800); } r_0101679c(cpu, 0x1016800); }
pub fn f_01016804(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x1016804); } r_0101679c(cpu, 0x1016804); }
fn r_0101679c(cpu: &mut Cpu, start: u32) {
 let mut pc: u32 = start;
 loop { match pc {
 0x101679c => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  pc = 0x10167aa; continue;
 }
 0x10167aa => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); Cpu::set_low8(&mut cpu.ecx, v); }
  { cpu.sub32(cpu.ecx, 0xffu32); }
  if !cpu.zf { pc = 0x10167c0; continue; }
  pc = 0x10167b6; continue;
 }
 0x10167b6 => {
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x10167c0; continue; }
  pc = 0x10167ba; continue;
 }
 0x10167ba => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.edx.wrapping_sub(0x8u32); cpu.edx = v; }
  cpu.poll(); pc = 0x10167aa; continue;
 }
 0x10167c0 => {
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x10167f7; continue; }
  pc = 0x10167c4; continue;
 }
 0x10167c4 => {
  { let v: u8 = 0x1u8; Cpu::set_low8(&mut cpu.ebx, v); }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  pc = 0x10167c8; continue;
 }
 0x10167c8 => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = (cpu.ebx as u8) as i8 as i32 as u32; cpu.edi = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); Cpu::set_low8(&mut cpu.ecx, v); }
  { let v: u32 = cpu.edi | cpu.ecx; cpu.edi = v; }
  { cpu.sub32(cpu.edi, cpu.ecx); }
  if !cpu.zf { pc = 0x10167da; continue; }
  pc = 0x10167d5; continue;
 }
 0x10167d5 => {
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u8 = (cpu.ebx as u8).wrapping_add((cpu.ebx as u8)); Cpu::set_low8(&mut cpu.ebx, v); }
  cpu.poll(); pc = 0x10167c8; continue;
 }
 0x10167da => {
  { let v: u8 = (cpu.ecx as u8); Cpu::set_high8(&mut cpu.ebx, v); }
  { let v: u8 = ((cpu.ebx >> 8) as u8) | (cpu.ebx as u8); Cpu::set_high8(&mut cpu.ebx, v); }
  { let v: u8 = ((cpu.ebx >> 8) as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.eax); cpu.esi = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.imul2_32(cpu.eax, cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.add32(cpu.eax, cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x10167f7 => {
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x1016802); f_01106bbc(cpu); if cpu.returned_to != 0x1016802 { return; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1016800 => {
  cpu.unimplemented(0x1016800, "Sldt");
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1016804 => {
  { let v: u8 = cpu.or8(cpu.r8(0x5fu32.wrapping_add(cpu.ebp)), (cpu.ebx as u8)); cpu.w8(0x5fu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0101680c(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x101680c); } r_0101680c(cpu, 0x101680c); }
pub fn f_01016818(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x1016818); } r_0101680c(cpu, 0x1016818); }
fn r_0101680c(cpu: &mut Cpu, start: u32) {
 let mut pc: u32 = start;
 loop { match pc {
 0x101680c => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { cpu.sub32(cpu.eax, cpu.edx); }
  if cpu.cf { pc = 0x1016845; continue; }
  pc = 0x101681f; continue;
 }
 0x1016818 => {
  { let v: u32 = cpu.adc32(cpu.ecx, cpu.r32(0x72d039c1u32.wrapping_add(cpu.ecx))); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx).wrapping_add(cpu.bases[0])); cpu.esi = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if !cpu.cf { pc = 0x1016845; continue; }
  pc = 0x1016826; continue;
 }
 0x101681f => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if !cpu.cf { pc = 0x1016845; continue; }
  pc = 0x1016826; continue;
 }
 0x1016826 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebx)); cpu.ebp = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v = cpu.ebp; cpu.div32(v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u8 = 0x1u8; Cpu::set_low8(&mut cpu.ebx, v); }
  { let v: u32 = cpu.ecx & 0x7u32; cpu.ecx = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 3u32); cpu.eax = v; }
  { let v: u8 = cpu.shl8((cpu.ebx as u8), (cpu.ecx & 0xff)); Cpu::set_low8(&mut cpu.ebx, v); }
  { let v: u32 = cpu.eax.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v: u8 = !(cpu.ebx as u8); Cpu::set_low8(&mut cpu.ebx, v); }
  { let v: u8 = cpu.and8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), (cpu.ebx as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1016845 => {
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x101684b); f_01106d94(cpu); if cpu.returned_to != 0x101684b { return; }
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01016854(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1016854); }
 let mut pc: u32 = 0x1016854;
 loop { match pc {
 0x1016854 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0x8u32.wrapping_add(cpu.ecx))); }
  if !cpu.cf { pc = 0x101687e; continue; }
  pc = 0x1016861; continue;
 }
 0x1016861 => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u8 = 0x1u8; Cpu::set_low8(&mut cpu.edx, v); }
  { let v: u32 = cpu.ecx & 0x7u32; cpu.ecx = v; }
  { let v: u8 = cpu.shl8((cpu.edx as u8), (cpu.ecx & 0xff)); Cpu::set_low8(&mut cpu.edx, v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 3u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1))) as i8 as i32 as u32; cpu.ecx = v; }
  { let v: u32 = (cpu.edx as u8) as i8 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.and32(cpu.eax, cpu.ecx); cpu.eax = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x101687e => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01016af8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1016af8); }
 let mut pc: u32 = 0x1016af8;
 loop { match pc {
 0x1016af8 => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1016afe); f_01106d94(cpu); if cpu.returned_to != 0x1016afe { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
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
pub fn f_01016b10(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1016b10); }
 let mut pc: u32 = 0x1016b10;
 loop { match pc {
 0x1016b10 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = 0x460000u32; cpu.edx = v; }
  { let v: u32 = 0x500000u32; cpu.ebx = v; }
  { let v: u32 = 0x5a0000u32; cpu.ecx = v; }
  { let v: u32 = 0x6e0000u32; cpu.esi = v; }
  { let v: u32 = 0x780000u32; cpu.edi = v; }
  { let v: u32 = 0x820000u32; cpu.ebp = v; }
  { let v: u32 = 0x8c0000u32; cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x119b4c4u32, v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x119b4c8u32, v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x119b4ccu32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0x119b4d0u32, v); }
  { let v: u32 = cpu.edi; cpu.w32(0x119b4d4u32, v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x119b4d8u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x119b4dcu32, v); }
  { let v: u32 = 0x960000u32; cpu.edx = v; }
  { let v: u32 = 0xa00000u32; cpu.ebx = v; }
  { let v: u32 = 0xaa0000u32; cpu.ecx = v; }
  { let v: u32 = 0xb40000u32; cpu.esi = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x119b4e0u32, v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x119b4e4u32, v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x119b4e8u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0x119b4ecu32, v); }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01016b94(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1016b94); }
 let mut pc: u32 = 0x1016b94;
 loop { match pc {
 0x1016b94 => {
  { let v: u32 = 0x1000013u32; cpu.edx = v; }
  { let v: u8 = (cpu.edx as u8) & 0xf0u8; Cpu::set_low8(&mut cpu.edx, v); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.sub32(cpu.eax, cpu.edx); cpu.eax = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01016ba4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1016ba4); }
 let mut pc: u32 = 0x1016ba4;
 loop { match pc {
 0x1016ba4 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u8 = cpu.r8(0x10u32.wrapping_add(cpu.esp)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { cpu.sub8((cpu.eax as u8), 0x10u8); }
  if cpu.cf { pc = 0x1016d2c; continue; }
  pc = 0x1016bb7; continue;
 }
 0x1016bb7 => {
  if (cpu.cf || cpu.zf) { pc = 0x1016c6d; continue; }
  pc = 0x1016bbd; continue;
 }
 0x1016bbd => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.ebx.wrapping_mul(8)); cpu.esi = v; }
  { cpu.sub8((cpu.eax as u8), 0x90u8); }
  if cpu.cf { pc = 0x1016d18; continue; }
  pc = 0x1016bcc; continue;
 }
 0x1016bcc => {
  if (cpu.cf || cpu.zf) { pc = 0x1016cc2; continue; }
  pc = 0x1016bd2; continue;
 }
 0x1016bd2 => {
  { cpu.sub8((cpu.eax as u8), 0xb0u8); }
  if cpu.cf { pc = 0x1016d0e; continue; }
  pc = 0x1016bda; continue;
 }
 0x1016bda => {
  if (cpu.cf || cpu.zf) { pc = 0x1016cfa; continue; }
  pc = 0x1016be0; continue;
 }
 0x1016be0 => {
  { cpu.sub8((cpu.eax as u8), 0xc0u8); }
  if cpu.zf { pc = 0x1016d05; continue; }
  pc = 0x1016be8; continue;
 }
 0x1016be8 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1016bee => {
  { let v: u32 = 0x1192574u32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1016bf7 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x120696cu32); cpu.esi = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.edi = v; }
  cpu.push(0x1016c06); f_01016854(cpu); if cpu.returned_to != 0x1016c06 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1016d56; continue; }
  pc = 0x1016c11; continue;
 }
 0x1016c11 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.imul2_32(cpu.eax, cpu.ebx); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.eax, cpu.ebx); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1016c1f => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x124b590u32); cpu.esi = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.edi = v; }
  cpu.push(0x1016c2e); f_01016854(cpu); if cpu.returned_to != 0x1016c2e { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1016d56; continue; }
  pc = 0x1016c39; continue;
 }
 0x1016c39 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.imul2_32(cpu.eax, cpu.ebx); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.eax, cpu.ebx); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1016c47 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x12068f8u32); cpu.esi = v; }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1016c54); f_01016854(cpu); if cpu.returned_to != 0x1016c54 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1016d56; continue; }
  pc = 0x1016c5f; continue;
 }
 0x1016c5f => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.imul2_32(cpu.eax, cpu.ebx); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.eax, cpu.ebx); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1016c6d => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x11973e0u32); cpu.esi = v; }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1016c7a); f_01016854(cpu); if cpu.returned_to != 0x1016c7a { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1016d56; continue; }
  pc = 0x1016c85; continue;
 }
 0x1016c85 => {
  { let v: u32 = cpu.imul2_32(cpu.ebx, cpu.r32(0xcu32.wrapping_add(cpu.esi))); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.eax, cpu.ebx); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1016c91 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x119b500u32); cpu.esi = v; }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1016c9e); f_01016854(cpu); if cpu.returned_to != 0x1016c9e { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1016d56; continue; }
  pc = 0x1016ca9; continue;
 }
 0x1016ca9 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.imul2_32(cpu.eax, cpu.ebx); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.eax, cpu.ebx); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1016cb7 => {
  { let v: u32 = cpu.r32(0x1192d08u32); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.eax, cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1016cc2 => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.ebx.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.ebx); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 2u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.ebx); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x1192d0cu32); cpu.ebx = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 2u32); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.eax, cpu.ebx); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1016cdf => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.ebx.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.ebx); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 2u32); cpu.eax = v; }
  { let v: u32 = cpu.ebx.wrapping_add(cpu.eax); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x1192d10u32); cpu.eax = v; }
  { let v: u32 = cpu.ebx.wrapping_add(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.eax, cpu.ebx); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1016cfa => {
  { let v: u32 = cpu.r32(0x1192d04u32); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.eax, cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1016d05 => {
  { let v: u32 = cpu.r32(0x1227d80u32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1016d0e => {
  { cpu.sub8((cpu.eax as u8), 0xa0u8); }
  if cpu.zf { cpu.poll(); pc = 0x1016cdf; continue; }
  pc = 0x1016d12; continue;
 }
 0x1016d12 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1016d18 => {
  { cpu.sub8((cpu.eax as u8), 0x20u8); }
  if cpu.cf { pc = 0x1016d54; continue; }
  pc = 0x1016d1c; continue;
 }
 0x1016d1c => {
  if (cpu.cf || cpu.zf) { cpu.poll(); pc = 0x1016c91; continue; }
  pc = 0x1016d22; continue;
 }
 0x1016d22 => {
  { cpu.sub8((cpu.eax as u8), 0x80u8); }
  if cpu.zf { cpu.poll(); pc = 0x1016cb7; continue; }
  pc = 0x1016d26; continue;
 }
 0x1016d26 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1016d2c => {
  { cpu.sub8((cpu.eax as u8), 0x2u8); }
  if cpu.cf { pc = 0x1016d4c; continue; }
  pc = 0x1016d30; continue;
 }
 0x1016d30 => {
  if (cpu.cf || cpu.zf) { cpu.poll(); pc = 0x1016bf7; continue; }
  pc = 0x1016d36; continue;
 }
 0x1016d36 => {
  { cpu.sub8((cpu.eax as u8), 0x3u8); }
  if (cpu.cf || cpu.zf) { cpu.poll(); pc = 0x1016c1f; continue; }
  pc = 0x1016d3e; continue;
 }
 0x1016d3e => {
  { cpu.sub8((cpu.eax as u8), 0x4u8); }
  if cpu.zf { cpu.poll(); pc = 0x1016c47; continue; }
  pc = 0x1016d46; continue;
 }
 0x1016d46 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1016d4c => {
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if (!cpu.cf && !cpu.zf) { cpu.poll(); pc = 0x1016bee; continue; }
  pc = 0x1016d54; continue;
 }
 0x1016d54 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x1016d56; continue;
 }
 0x1016d56 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax); cpu.eax = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01016d60(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1016d60); }
 let mut pc: u32 = 0x1016d60;
 loop { match pc {
 0x1016d60 => {
  { let v = cpu.ebx; cpu.push(v); }
  { cpu.sub8(cpu.r8(0x117b86cu32), 0x0u8); }
  if cpu.zf { pc = 0x1016dfc; continue; }
  pc = 0x1016d6e; continue;
 }
 0x1016d6e => {
  { cpu.and8(cpu.r8(0x11921d5u32), 0x40u8); }
  if !cpu.zf { pc = 0x1016dfc; continue; }
  pc = 0x1016d7b; continue;
 }
 0x1016d7b => {
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x3e808u32; cpu.push(v); }
  cpu.push(0x1016d87); f_01106bbc(cpu); if cpu.returned_to != 0x1016d87 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = 0x8u32; cpu.ebx = v; }
  { let v: u32 = cpu.edx & 0x7u32; cpu.edx = v; }
  { let v = 0x1cu32; cpu.push(v); }
  { let v: u32 = cpu.ebx.wrapping_sub(cpu.edx); cpu.ebx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x119b4a8u32, v); }
  { let v: u32 = cpu.ebx.wrapping_add(cpu.eax); cpu.ebx = v; }
  cpu.push(0x1016da4); f_01106fd0(cpu); if cpu.returned_to != 0x1016da4 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1016dbe; continue; }
  pc = 0x1016dab; continue;
 }
 0x1016dab => {
  { let v = 0xc8u32; cpu.push(v); }
  { let v = 0x140u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1016dbb); f_01107ed4(cpu); if cpu.returned_to != 0x1016dbb { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x1016dbe; continue;
 }
 0x1016dbe => {
  { let v = 0x3cu32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x1192404u32, v); }
  cpu.push(0x1016dca); f_01106fd0(cpu); if cpu.returned_to != 0x1016dca { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1016dea; continue; }
  pc = 0x1016dd1; continue;
 }
 0x1016dd1 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0xc8u32; cpu.push(v); }
  { let v = 0x140u32; cpu.push(v); }
  { let v = 0x3e800u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1016de7); f_01108049(cpu); if cpu.returned_to != 0x1016de7 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  pc = 0x1016dea; continue;
 }
 0x1016dea => {
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x1192408u32, v); }
  cpu.push(0x1016df7); f_01108170(cpu); if cpu.returned_to != 0x1016df7 { return; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1016dfc => {
  { let v = 0x1cu32; cpu.push(v); }
  cpu.push(0x1016e03); f_01106fd0(cpu); if cpu.returned_to != 0x1016e03 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1016e1d; continue; }
  pc = 0x1016e0a; continue;
 }
 0x1016e0a => {
  { let v = 0x1e0u32; cpu.push(v); }
  { let v = 0x280u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1016e1a); f_01107ed4(cpu); if cpu.returned_to != 0x1016e1a { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x1016e1d; continue;
 }
 0x1016e1d => {
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x4b008u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x11923f4u32, v); }
  cpu.push(0x1016e2e); f_01106bbc(cpu); if cpu.returned_to != 0x1016e2e { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = 0x8u32; cpu.ebx = v; }
  { let v: u32 = cpu.edx & 0x7u32; cpu.edx = v; }
  { let v = 0x3cu32; cpu.push(v); }
  { let v: u32 = cpu.ebx.wrapping_sub(cpu.edx); cpu.ebx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x119b4a8u32, v); }
  { let v: u32 = cpu.ebx.wrapping_add(cpu.eax); cpu.ebx = v; }
  cpu.push(0x1016e4b); f_01106fd0(cpu); if cpu.returned_to != 0x1016e4b { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1016e66; continue; }
  pc = 0x1016e52; continue;
 }
 0x1016e52 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x1e0u32; cpu.push(v); }
  { let v = 0x280u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1016e63); f_011080c5(cpu); if cpu.returned_to != 0x1016e63 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  pc = 0x1016e66; continue;
 }
 0x1016e66 => {
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x11923f8u32, v); }
  cpu.push(0x1016e73); f_01108170(cpu); if cpu.returned_to != 0x1016e73 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = 0x1cu32; cpu.push(v); }
  cpu.push(0x1016e7d); f_01106fd0(cpu); if cpu.returned_to != 0x1016e7d { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1016e97; continue; }
  pc = 0x1016e84; continue;
 }
 0x1016e84 => {
  { let v = 0x190u32; cpu.push(v); }
  { let v = 0x280u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1016e94); f_01107ed4(cpu); if cpu.returned_to != 0x1016e94 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x1016e97; continue;
 }
 0x1016e97 => {
  { let v = 0x3cu32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x11923fcu32, v); }
  cpu.push(0x1016ea3); f_01106fd0(cpu); if cpu.returned_to != 0x1016ea3 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1016ed7; continue; }
  pc = 0x1016eaa; continue;
 }
 0x1016eaa => {
  { let v: u32 = cpu.r32(0x11923f8u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x28u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x6400u32); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x190u32; cpu.push(v); }
  { let v = 0x280u32; cpu.push(v); }
  { let v = 0x4b000u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1016ed4); f_01108049(cpu); if cpu.returned_to != 0x1016ed4 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  pc = 0x1016ed7; continue;
 }
 0x1016ed7 => {
  { let v = 0x1cu32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x1192400u32, v); }
  cpu.push(0x1016ee3); f_01106fd0(cpu); if cpu.returned_to != 0x1016ee3 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1016efd; continue; }
  pc = 0x1016eea; continue;
 }
 0x1016eea => {
  { let v = 0xc8u32; cpu.push(v); }
  { let v = 0x140u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1016efa); f_01107ed4(cpu); if cpu.returned_to != 0x1016efa { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x1016efd; continue;
 }
 0x1016efd => {
  { let v = 0x3cu32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x1192404u32, v); }
  cpu.push(0x1016f09); f_01106fd0(cpu); if cpu.returned_to != 0x1016f09 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1016f37; continue; }
  pc = 0x1016f10; continue;
 }
 0x1016f10 => {
  { let v: u32 = cpu.r32(0x11923f8u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x28u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0xc8u32; cpu.push(v); }
  { let v = 0x140u32; cpu.push(v); }
  { let v = 0x4b000u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1016f34); f_01108049(cpu); if cpu.returned_to != 0x1016f34 { return; }
  { let v: u32 = cpu.add32(cpu.esp, 0x14u32); cpu.esp = v; }
  pc = 0x1016f37; continue;
 }
 0x1016f37 => {
  { let v: u32 = cpu.eax; cpu.w32(0x1192408u32, v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01016f40(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1016f40); }
 let mut pc: u32 = 0x1016f40;
 loop { match pc {
 0x1016f40 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.r32(0x11923fcu32); cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x1016f5f; continue; }
  pc = 0x1016f4e; continue;
 }
 0x1016f4e => {
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x1016f54); f_01107038(cpu); if cpu.returned_to != 0x1016f54 { return; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x11923fcu32, v); }
  pc = 0x1016f5f; continue;
 }
 0x1016f5f => {
  { let v: u32 = cpu.r32(0x1192400u32); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x1016f8f; continue; }
  pc = 0x1016f69; continue;
 }
 0x1016f69 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  if cpu.zf { pc = 0x1016f87; continue; }
  pc = 0x1016f6d; continue;
 }
 0x1016f6d => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x28u32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1016f78); f_01106866(cpu); if cpu.returned_to != 0x1016f78 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.eax.wrapping_sub(0x28u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1016f84); f_01107038(cpu); if cpu.returned_to != 0x1016f84 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x1016f87; continue;
 }
 0x1016f87 => {
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x1192400u32, v); }
  pc = 0x1016f8f; continue;
 }
 0x1016f8f => {
  { let v: u32 = cpu.r32(0x1192404u32); cpu.ebp = v; }
  { cpu.and32(cpu.ebp, cpu.ebp); }
  if cpu.zf { pc = 0x1016faa; continue; }
  pc = 0x1016f99; continue;
 }
 0x1016f99 => {
  { let v = cpu.ebp; cpu.push(v); }
  cpu.push(0x1016f9f); f_01107038(cpu); if cpu.returned_to != 0x1016f9f { return; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x1192404u32, v); }
  pc = 0x1016faa; continue;
 }
 0x1016faa => {
  { let v: u32 = cpu.r32(0x1192408u32); cpu.ebx = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x1016fda; continue; }
  pc = 0x1016fb4; continue;
 }
 0x1016fb4 => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  if cpu.zf { pc = 0x1016fd2; continue; }
  pc = 0x1016fb8; continue;
 }
 0x1016fb8 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x28u32.wrapping_add(cpu.ebx); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1016fc3); f_01106866(cpu); if cpu.returned_to != 0x1016fc3 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.eax.wrapping_sub(0x28u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1016fcf); f_01107038(cpu); if cpu.returned_to != 0x1016fcf { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x1016fd2; continue;
 }
 0x1016fd2 => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x1192408u32, v); }
  pc = 0x1016fda; continue;
 }
 0x1016fda => {
  { let v: u32 = cpu.r32(0x11923f4u32); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x1016ff5; continue; }
  pc = 0x1016fe4; continue;
 }
 0x1016fe4 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1016fea); f_01107038(cpu); if cpu.returned_to != 0x1016fea { return; }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x11923f4u32, v); }
  pc = 0x1016ff5; continue;
 }
 0x1016ff5 => {
  { let v: u32 = cpu.r32(0x11923f8u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1017022; continue; }
  pc = 0x1016ffe; continue;
 }
 0x1016ffe => {
  if cpu.zf { pc = 0x101701a; continue; }
  pc = 0x1017000; continue;
 }
 0x1017000 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.eax.wrapping_add(0x28u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x101700b); f_01106866(cpu); if cpu.returned_to != 0x101700b { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.eax.wrapping_sub(0x28u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1017017); f_01107038(cpu); if cpu.returned_to != 0x1017017 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x101701a; continue;
 }
 0x101701a => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x11923f8u32, v); }
  pc = 0x1017022; continue;
 }
 0x1017022 => {
  { let v: u32 = cpu.r32(0x119b4a8u32); cpu.ebx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x101702e); f_01106d94(cpu); if cpu.returned_to != 0x101702e { return; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x119b4a8u32, v); }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01017040(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1017040); }
 let mut pc: u32 = 0x1017040;
 loop { match pc {
 0x1017040 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0xa0000u32; cpu.edx = v; }
  { let v = 0x13u32; cpu.push(v); }
  { let v: u32 = 0x140u32; cpu.esi = v; }
  { let v: u32 = 0xc8u32; cpu.edi = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x118554cu32, v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x11865b4u32, v); }
  cpu.push(0x1017067); f_0110a23b(cpu); if cpu.returned_to != 0x1017067 { return; }
  { let v: u8 = cpu.r8(0x11921d4u32); Cpu::set_low8(&mut cpu.edx, v); }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x11923e8u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0x1279af8u32, v); }
  { let v: u32 = cpu.edi; cpu.w32(0x1279afcu32, v); }
  { let v: u8 = ((cpu.eax >> 8) as u8) ^ ((cpu.eax >> 8) as u8); Cpu::set_high8(&mut cpu.eax, v); }
  { let v = 0x1192518u32; cpu.push(v); }
  { let v: u8 = ((cpu.eax >> 8) as u8); cpu.w8(0x11923e4u32, v); }
  { let v: u32 = cpu.r32(0x1192404u32); cpu.eax = v; }
  { let v: u8 = (cpu.edx as u8) | 0x10u8; Cpu::set_low8(&mut cpu.edx, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x11923ecu32, v); }
  { let v: u32 = cpu.r32(0x1192408u32); cpu.eax = v; }
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x11921d4u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x11923f0u32, v); }
  cpu.push(0x10170b1); f_01063688(cpu); if cpu.returned_to != 0x10170b1 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  cpu.push(0x10170b9); f_01108449(cpu); if cpu.returned_to != 0x10170b9 { return; }
  { cpu.sub8(cpu.r8(0x11923d6u32), 0x0u8); }
  if cpu.zf { pc = 0x10170c7; continue; }
  pc = 0x10170c2; continue;
 }
 0x10170c2 => {
  cpu.push(0x10170c7); f_011091ff(cpu); if cpu.returned_to != 0x10170c7 { return; }
  pc = 0x10170c7; continue;
 }
 0x10170c7 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_010170cc(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x10170cc); }
 let mut pc: u32 = 0x10170cc;
 loop { match pc {
 0x10170cc => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = 0xa0000u32; cpu.ebx = v; }
  { let v: u8 = cpu.r8(0x117b86cu32); Cpu::set_high8(&mut cpu.eax, v); }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x118554cu32, v); }
  { let v: u32 = cpu.edx; cpu.w32(0x11923e8u32, v); }
  { cpu.and8(((cpu.eax >> 8) as u8), ((cpu.eax >> 8) as u8)); }
  if !cpu.zf { pc = 0x1017102; continue; }
  pc = 0x10170ed; continue;
 }
 0x10170ed => {
  { let v = 0x101u32; cpu.push(v); }
  cpu.push(0x10170f7); f_0110a23b(cpu); if cpu.returned_to != 0x10170f7 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1017190; continue; }
  pc = 0x1017102; continue;
 }
 0x1017102 => {
  { let v: u32 = 0xa0000u32; cpu.eax = v; }
  { let v = 0x13u32; cpu.push(v); }
  { let v: u32 = 0xc8u32; cpu.esi = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x118554cu32, v); }
  { let v: u32 = cpu.edx; cpu.w32(0x11865b4u32, v); }
  cpu.push(0x1017122); f_0110a23b(cpu); if cpu.returned_to != 0x1017122 { return; }
  { let v: u32 = 0x140u32; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x1192404u32); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x11923e8u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0x1279afcu32, v); }
  { let v = 0x1192518u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x11923ecu32, v); }
  { let v: u32 = cpu.r32(0x1192408u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x1279af8u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x11923f0u32, v); }
  { let v: u8 = cpu.r8(0x11921d4u32); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u8 = ((cpu.ecx >> 8) as u8) ^ ((cpu.ecx >> 8) as u8); Cpu::set_high8(&mut cpu.ecx, v); }
  { let v: u8 = (cpu.eax as u8) | 0x10u8; Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u8 = ((cpu.ecx >> 8) as u8); cpu.w8(0x11923e4u32, v); }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x11921d4u32, v); }
  cpu.push(0x101716e); f_01063688(cpu); if cpu.returned_to != 0x101716e { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  cpu.push(0x1017176); f_01108449(cpu); if cpu.returned_to != 0x1017176 { return; }
  { cpu.sub8(cpu.r8(0x11923d6u32), 0x0u8); }
  if cpu.zf { pc = 0x1017184; continue; }
  pc = 0x101717f; continue;
 }
 0x101717f => {
  cpu.push(0x1017184); f_011091ff(cpu); if cpu.returned_to != 0x1017184 { return; }
  pc = 0x1017184; continue;
 }
 0x1017184 => {
  { let v: u8 = 0x1u8; cpu.w8(0x117b86cu32, v); }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1017190 => {
  { let v: u32 = 0x1dfu32; cpu.esi = v; }
  { let v: u8 = 0x1u8; Cpu::set_low8(&mut cpu.edx, v); }
  { let v: u32 = 0x27fu32; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x11923f4u32); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x119b4b8u32, v); }
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x11923e4u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x11923ecu32, v); }
  { let v: u8 = cpu.r8(0x11923d6u32); Cpu::set_high8(&mut cpu.edx, v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x119b4b4u32, v); }
  { cpu.and8(((cpu.edx >> 8) as u8), ((cpu.edx >> 8) as u8)); }
  if cpu.zf { pc = 0x10171ce; continue; }
  pc = 0x10171c2; continue;
 }
 0x10171c2 => {
  { let v: u32 = cpu.r32(0x11923f8u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x11923f0u32, v); }
  pc = 0x10171ee; continue;
 }
 0x10171ce => {
  { let v: u32 = 0x18fu32; cpu.edi = v; }
  { let v: u32 = cpu.r32(0x1192400u32); cpu.eax = v; }
  { let v: u32 = 0x28u32; cpu.ebp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x11923f0u32, v); }
  { let v: u32 = cpu.edi; cpu.w32(0x119b4b8u32, v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x11923e8u32, v); }
  pc = 0x10171ee; continue;
 }
 0x10171ee => {
  { let v: u8 = cpu.r8(0x11921d4u32); Cpu::set_low8(&mut cpu.ebx, v); }
  { let v: u8 = (cpu.ebx as u8) | 0x10u8; Cpu::set_low8(&mut cpu.ebx, v); }
  { let v = 0x1192518u32; cpu.push(v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x11921d4u32, v); }
  cpu.push(0x1017207); f_01063688(cpu); if cpu.returned_to != 0x1017207 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  cpu.push(0x101720f); f_01108449(cpu); if cpu.returned_to != 0x101720f { return; }
  { cpu.sub8(cpu.r8(0x11923d6u32), 0x0u8); }
  if !cpu.zf { pc = 0x101722e; continue; }
  pc = 0x1017218; continue;
 }
 0x1017218 => {
  { let v = 0x1b7u32; cpu.push(v); }
  { let v = 0x280u32; cpu.push(v); }
  { let v = 0x28u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  cpu.push(0x101722b); f_01108c24(cpu); if cpu.returned_to != 0x101722b { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  pc = 0x101722e; continue;
 }
 0x101722e => {
  { cpu.sub8(cpu.r8(0x11923d6u32), 0x0u8); }
  if cpu.zf { pc = 0x101723c; continue; }
  pc = 0x1017237; continue;
 }
 0x1017237 => {
  cpu.push(0x101723c); f_011091ff(cpu); if cpu.returned_to != 0x101723c { return; }
  pc = 0x101723c; continue;
 }
 0x101723c => {
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01017244(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1017244); }
 let mut pc: u32 = 0x1017244;
 loop { match pc {
 0x1017244 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = 0xa0000u32; cpu.w32(0x118554cu32, v); }
  cpu.push(0x1017257); f_010170cc(cpu); if cpu.returned_to != 0x1017257 { return; }
  { cpu.sub8(cpu.r8(0x117b86cu32), 0x0u8); }
  if !cpu.zf { pc = 0x1017271; continue; }
  pc = 0x1017260; continue;
 }
 0x1017260 => {
  { let v = 0x100u32; cpu.push(v); }
  cpu.push(0x101726a); f_0110a23b(cpu); if cpu.returned_to != 0x101726a { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x101727b; continue; }
  pc = 0x1017271; continue;
 }
 0x1017271 => {
  cpu.push(0x1017276); f_010170cc(cpu); if cpu.returned_to != 0x1017276 { return; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x101727b => {
  { let v: u32 = 0x280u32; cpu.ebx = v; }
  { let v: u32 = 0x190u32; cpu.ecx = v; }
  { let v: u8 = 0x2u8; Cpu::set_low8(&mut cpu.edx, v); }
  { let v = 0x100u32; cpu.push(v); }
  { let v: u32 = 0x27fu32; cpu.edi = v; }
  { let v: u32 = 0x18fu32; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x11923fcu32); cpu.eax = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x1279af8u32, v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x1279afcu32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x11923ecu32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0x11923e8u32, v); }
  { let v: u32 = cpu.r32(0x1192400u32); cpu.eax = v; }
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x11923e4u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x11923f0u32, v); }
  cpu.push(0x10172c9); f_0110a23b(cpu); if cpu.returned_to != 0x10172c9 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u8 = cpu.r8(0x11921d4u32); Cpu::set_high8(&mut cpu.edx, v); }
  { let v: u32 = cpu.edi; cpu.w32(0x119b4b4u32, v); }
  { let v = 0x1192518u32; cpu.push(v); }
  { let v: u8 = ((cpu.edx >> 8) as u8) | 0x10u8; Cpu::set_high8(&mut cpu.edx, v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x119b4b8u32, v); }
  { let v: u8 = ((cpu.edx >> 8) as u8); cpu.w8(0x11921d4u32, v); }
  cpu.push(0x10172f1); f_01063688(cpu); if cpu.returned_to != 0x10172f1 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  cpu.push(0x10172f9); f_01108449(cpu); if cpu.returned_to != 0x10172f9 { return; }
  { cpu.sub8(cpu.r8(0x11923d6u32), 0x0u8); }
  if cpu.zf { pc = 0x1017307; continue; }
  pc = 0x1017302; continue;
 }
 0x1017302 => {
  cpu.push(0x1017307); f_011091ff(cpu); if cpu.returned_to != 0x1017307 { return; }
  pc = 0x1017307; continue;
 }
 0x1017307 => {
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0101730c(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x101730c); } r_0101730c(cpu, 0x101730c); }
pub fn f_01017634(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x1017634); } r_0101730c(cpu, 0x1017634); }
fn r_0101730c(cpu: &mut Cpu, start: u32) {
 let mut pc: u32 = start;
 loop { match pc {
 0x101730c => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v: u32 = 0xffffffffu32; cpu.ebx = v; }
  { let v: u8 = cpu.r8(0x11923e4u32); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.r32(0x119b4b0u32); cpu.edx = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x1017336; continue; }
  pc = 0x101732a; continue;
 }
 0x101732a => {
  { cpu.sub8(cpu.r8(0x18u32.wrapping_add(cpu.esp)), 0x2u8); }
  if !cpu.zf { pc = 0x1017336; continue; }
  pc = 0x1017331; continue;
 }
 0x1017331 => {
  { let v: u8 = 0x1u8; cpu.w8(0x18u32.wrapping_add(cpu.esp), v); }
  pc = 0x1017336; continue;
 }
 0x1017336 => {
  { cpu.sub32(cpu.r32(0x117bb60u32), 0x0u32); }
  if cpu.zf { pc = 0x1017354; continue; }
  pc = 0x101733f; continue;
 }
 0x101733f => {
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x1185528u32); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x117bb60u32, v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1017377; continue; }
  pc = 0x1017350; continue;
 }
 0x1017350 => {
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  pc = 0x1017377; continue;
 }
 0x1017354 => {
  { cpu.sub32(cpu.r32(0x1185528u32), 0x0u32); }
  if cpu.zf { pc = 0x1017364; continue; }
  pc = 0x101735d; continue;
 }
 0x101735d => {
  cpu.push(0x1017362); f_01108e25(cpu); if cpu.returned_to != 0x1017362 { return; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  pc = 0x1017364; continue;
 }
 0x1017364 => {
  cpu.push(0x1017369); f_011091e1(cpu); if cpu.returned_to != 0x1017369 { return; }
  { let v: u32 = cpu.r32(0x117e890u32); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x50u32.wrapping_add(cpu.eax)), 0x0u32); }
  if cpu.zf { pc = 0x1017377; continue; }
  pc = 0x1017374; continue;
 }
 0x1017374 => {
  let t = cpu.r32(0x50u32.wrapping_add(cpu.eax)); cpu.push(0x1017377); cpu.call(t); if cpu.returned_to != 0x1017377 { return; }
  pc = 0x1017377; continue;
 }
 0x1017377 => {
  { let v: u32 = cpu.r32(0x117e890u32); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), 0x0u32); }
  if cpu.zf { pc = 0x1017383; continue; }
  pc = 0x1017381; continue;
 }
 0x1017381 => {
  let t = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.push(0x1017383); cpu.call(t); if cpu.returned_to != 0x1017383 { return; }
  pc = 0x1017383; continue;
 }
 0x1017383 => {
  { cpu.sub32(cpu.r32(0x1cu32.wrapping_add(cpu.esp)), 0x0u32); }
  if cpu.zf { pc = 0x1017550; continue; }
  pc = 0x101738e; continue;
 }
 0x101738e => {
  cpu.push(0x1017393); f_01096de8(cpu); if cpu.returned_to != 0x1017393 { return; }
  { let v: u8 = 0x2u8; Cpu::set_low8(&mut cpu.edx, v); }
  { let v = 0x1192518u32; cpu.push(v); }
  { let v: u32 = 0x280u32; cpu.esi = v; }
  { let v: u32 = 0x190u32; cpu.edi = v; }
  { let v: u32 = cpu.r32(0x1192400u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x11923f0u32, v); }
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x11923e4u32, v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x11923e8u32, v); }
  { let v: u8 = cpu.r8(0x11921d4u32); Cpu::set_high8(&mut cpu.edx, v); }
  { let v: u32 = cpu.r32(0x11923fcu32); cpu.eax = v; }
  { let v: u8 = ((cpu.edx >> 8) as u8) | 0x10u8; Cpu::set_high8(&mut cpu.edx, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x11923ecu32, v); }
  { let v: u8 = ((cpu.edx >> 8) as u8); cpu.w8(0x11921d4u32, v); }
  cpu.push(0x10173da); f_01063688(cpu); if cpu.returned_to != 0x10173da { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x1279af8u32, v); }
  { let v: u32 = cpu.edi; cpu.w32(0x1279afcu32, v); }
  cpu.push(0x10173ee); f_01108449(cpu); if cpu.returned_to != 0x10173ee { return; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x10fb8b0u32; cpu.push(v); }
  { let v = 0x10fb6ecu32; cpu.push(v); }
  cpu.push(0x10173ff); f_01108838(cpu); if cpu.returned_to != 0x10173ff { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x1017577; continue;
 }
 0x1017407 => {
  { let v: u32 = 0xa0000u32; cpu.esi = v; }
  { let v = 0x13u32; cpu.push(v); }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x118554cu32, v); }
  { let v: u32 = cpu.edi; cpu.w32(0x11865b4u32, v); }
  cpu.push(0x1017421); f_0110a23b(cpu); if cpu.returned_to != 0x1017421 { return; }
  { let v: u32 = 0x140u32; cpu.eax = v; }
  { let v: u32 = 0xc8u32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x11923e8u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x1279af8u32, v); }
  { let v: u32 = cpu.r32(0x1192404u32); cpu.eax = v; }
  { let v: u8 = ((cpu.ecx >> 8) as u8) ^ ((cpu.ecx >> 8) as u8); Cpu::set_high8(&mut cpu.ecx, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x11923ecu32, v); }
  { let v: u32 = cpu.r32(0x1192408u32); cpu.eax = v; }
  { let v = 0x1192518u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x11923f0u32, v); }
  { let v: u8 = cpu.r8(0x11921d4u32); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.edx; cpu.w32(0x1279afcu32, v); }
  { let v: u8 = (cpu.eax as u8) | 0x10u8; Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u8 = ((cpu.ecx >> 8) as u8); cpu.w8(0x11923e4u32, v); }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x11921d4u32, v); }
  cpu.push(0x1017471); f_01063688(cpu); if cpu.returned_to != 0x1017471 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  cpu.push(0x1017479); f_01108449(cpu); if cpu.returned_to != 0x1017479 { return; }
  { cpu.sub8(cpu.r8(0x11923d6u32), 0x0u8); }
  if cpu.zf { pc = 0x1017577; continue; }
  pc = 0x1017486; continue;
 }
 0x1017486 => {
  cpu.push(0x101748b); f_011091ff(cpu); if cpu.returned_to != 0x101748b { return; }
  pc = 0x1017577; continue;
 }
 0x1017490 => {
  { let v: u32 = 0xa0000u32; cpu.w32(0x118554cu32, v); }
  cpu.push(0x101749f); f_010170cc(cpu); if cpu.returned_to != 0x101749f { return; }
  { cpu.sub8(cpu.r8(0x117b86cu32), 0x0u8); }
  if !cpu.zf { pc = 0x10174b9; continue; }
  pc = 0x10174a8; continue;
 }
 0x10174a8 => {
  { let v = 0x100u32; cpu.push(v); }
  cpu.push(0x10174b2); f_0110a23b(cpu); if cpu.returned_to != 0x10174b2 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x10174c3; continue; }
  pc = 0x10174b9; continue;
 }
 0x10174b9 => {
  cpu.push(0x10174be); f_010170cc(cpu); if cpu.returned_to != 0x10174be { return; }
  pc = 0x1017577; continue;
 }
 0x10174c3 => {
  { let v: u32 = 0x280u32; cpu.edi = v; }
  { let v: u32 = cpu.r32(0x11923fcu32); cpu.eax = v; }
  { let v: u32 = 0x190u32; cpu.ebp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x11923ecu32, v); }
  { let v: u32 = cpu.r32(0x1192400u32); cpu.eax = v; }
  { let v = 0x100u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x11923f0u32, v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x1279af8u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x11923e8u32, v); }
  { let v: u8 = 0x2u8; Cpu::set_high8(&mut cpu.eax, v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x1279afcu32, v); }
  { let v: u8 = ((cpu.eax >> 8) as u8); cpu.w8(0x11923e4u32, v); }
  cpu.push(0x1017506); f_0110a23b(cpu); if cpu.returned_to != 0x1017506 { return; }
  { let v: u32 = 0x27fu32; cpu.edx = v; }
  { let v: u32 = 0x18fu32; cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x119b4b4u32, v); }
  { let v: u8 = cpu.r8(0x11921d4u32); Cpu::set_low8(&mut cpu.edx, v); }
  { let v = 0x1192518u32; cpu.push(v); }
  { let v: u8 = (cpu.edx as u8) | 0x10u8; Cpu::set_low8(&mut cpu.edx, v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x119b4b8u32, v); }
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x11921d4u32, v); }
  cpu.push(0x1017538); f_01063688(cpu); if cpu.returned_to != 0x1017538 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  cpu.push(0x1017540); f_01108449(cpu); if cpu.returned_to != 0x1017540 { return; }
  { cpu.sub8(cpu.r8(0x11923d6u32), 0x0u8); }
  if cpu.zf { pc = 0x1017577; continue; }
  pc = 0x1017549; continue;
 }
 0x1017549 => {
  cpu.push(0x101754e); f_011091ff(cpu); if cpu.returned_to != 0x101754e { return; }
  pc = 0x1017577; continue;
 }
 0x1017550 => {
  cpu.push(0x1017555); f_01096dd8(cpu); if cpu.returned_to != 0x1017555 { return; }
  { let v: u8 = cpu.r8(0x18u32.wrapping_add(cpu.esp)); Cpu::set_high8(&mut cpu.edx, v); }
  { cpu.sub8(((cpu.edx >> 8) as u8), 0x1u8); }
  if cpu.cf { pc = 0x101756f; continue; }
  pc = 0x101755e; continue;
 }
 0x101755e => {
  if (cpu.cf || cpu.zf) { cpu.poll(); pc = 0x10174b9; continue; }
  pc = 0x1017564; continue;
 }
 0x1017564 => {
  { cpu.sub8(((cpu.edx >> 8) as u8), 0x2u8); }
  if cpu.zf { cpu.poll(); pc = 0x1017490; continue; }
  pc = 0x101756d; continue;
 }
 0x101756d => {
  pc = 0x1017577; continue;
 }
 0x101756f => {
  { cpu.and8(((cpu.edx >> 8) as u8), ((cpu.edx >> 8) as u8)); }
  if cpu.zf { cpu.poll(); pc = 0x1017407; continue; }
  pc = 0x1017577; continue;
 }
 0x1017577 => {
  { cpu.sub32(cpu.r32(0x11923ecu32), 0x0u32); }
  if cpu.zf { pc = 0x10175a4; continue; }
  pc = 0x1017580; continue;
 }
 0x1017580 => {
  { let v: u32 = cpu.r32(0x117e890u32); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x50u32.wrapping_add(cpu.eax)), 0x0u32); }
  if cpu.zf { pc = 0x101758e; continue; }
  pc = 0x101758b; continue;
 }
 0x101758b => {
  let t = cpu.r32(0x50u32.wrapping_add(cpu.eax)); cpu.push(0x101758e); cpu.call(t); if cpu.returned_to != 0x101758e { return; }
  pc = 0x101758e; continue;
 }
 0x101758e => {
  { let v: u32 = cpu.r32(0x117e890u32); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.eax)), 0x0u32); }
  if cpu.zf { pc = 0x10175a4; continue; }
  pc = 0x1017599; continue;
 }
 0x1017599 => {
  { let v = 0x1191bd4u32; cpu.push(v); }
  let t = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.push(0x10175a1); cpu.call(t); if cpu.returned_to != 0x10175a1 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x10175a4; continue;
 }
 0x10175a4 => {
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if (cpu.sf != cpu.of) { pc = 0x10175bf; continue; }
  pc = 0x10175a8; continue;
 }
 0x10175a8 => {
  if !cpu.zf { pc = 0x10175b1; continue; }
  pc = 0x10175aa; continue;
 }
 0x10175aa => {
  cpu.push(0x10175af); f_011091ff(cpu); if cpu.returned_to != 0x10175af { return; }
  pc = 0x10175bf; continue;
 }
 0x10175b1 => {
  { let v: u32 = cpu.dec32(cpu.ebx); cpu.ebx = v; }
  pc = 0x10175b2; continue;
 }
 0x10175b2 => {
  { let v: u32 = cpu.dec32(cpu.ebx); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, 0xffffffffu32); }
  if cpu.zf { pc = 0x10175bf; continue; }
  pc = 0x10175b8; continue;
 }
 0x10175b8 => {
  cpu.push(0x10175bd); f_011091e1(cpu); if cpu.returned_to != 0x10175bd { return; }
  cpu.poll(); pc = 0x10175b2; continue;
 }
 0x10175bf => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esp)); Cpu::set_low8(&mut cpu.eax, v); }
  pc = 0x10175c2; continue;
 }
 0x10175c2 => {
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1017634 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v: u8 = cpu.r8(0x20u32.wrapping_add(cpu.esp)); Cpu::set_high8(&mut cpu.ebx, v); }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if (cpu.sf == cpu.of) { pc = 0x101765f; continue; }
  pc = 0x1017647; continue;
 }
 0x1017647 => {
  { let v: u8 = cpu.r8(0x28u32.wrapping_add(cpu.esp)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u8 = cpu.r8(0x24u32.wrapping_add(cpu.esp)); Cpu::set_low8(&mut cpu.ebx, v); }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x24u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.neg32(cpu.ecx); cpu.ecx = v; }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x28u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  pc = 0x101765f; continue;
 }
 0x101765f => {
  { cpu.and8(((cpu.ebx >> 8) as u8), ((cpu.ebx >> 8) as u8)); }
  if cpu.zf { pc = 0x1017679; continue; }
  pc = 0x1017663; continue;
 }
 0x1017663 => {
  { let v: u8 = ((cpu.ebx >> 8) as u8); Cpu::set_low8(&mut cpu.ebx, v); }
  { let v: u32 = cpu.ebx & 0xffu32; cpu.ebx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1017676); f_01108170(cpu); if cpu.returned_to != 0x1017676 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x1017679; continue;
 }
 0x1017679 => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.esi = v; }
  { let v: u32 = cpu.dec32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  pc = 0x101768d; continue;
 }
 0x101768d => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if cpu.zf { cpu.poll(); pc = 0x10175c2; continue; }
  pc = 0x101769f; continue;
 }
 0x101769f => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x24u32.wrapping_add(cpu.esp)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x10176b8); f_0110a934(cpu); if cpu.returned_to != 0x10176b8 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x18u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x10176cd); f_0110a934(cpu); if cpu.returned_to != 0x10176cd { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x18u32); cpu.esp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x28u32.wrapping_add(cpu.esp)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x10176e9); f_0110a934(cpu); if cpu.returned_to != 0x10176e9 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x18u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.dec32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  cpu.push(0x1017701); f_0110a934(cpu); if cpu.returned_to != 0x1017701 { return; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x18u32); cpu.esp = v; }
  cpu.poll(); pc = 0x101768d; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_010175cc(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x10175cc); }
 let mut pc: u32 = 0x10175cc;
 loop { match pc {
 0x10175cc => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if (cpu.sf == cpu.of) { pc = 0x10175dc; continue; }
  pc = 0x10175d5; continue;
 }
 0x10175d5 => {
  { let v: u32 = 0x168u32; cpu.ebx = v; }
  pc = 0x10175de; continue;
 }
 0x10175dc => {
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  pc = 0x10175de; continue;
 }
 0x10175de => {
  { let v: u32 = 0x168u32; cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.edx, 31u32); cpu.edx = v; }
  { let v = cpu.ecx; cpu.idiv32(v); }
  { let v: u32 = cpu.edx.wrapping_add(cpu.ebx); cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.edx, 16u32); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.edx, 31u32); cpu.edx = v; }
  { let v = cpu.ecx; cpu.idiv32(v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_010175f8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x10175f8); }
 let mut pc: u32 = 0x10175f8;
 loop { match pc {
 0x10175f8 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ebx.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.ebx); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 3u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 4u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.ebx); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = 0x10000u32; cpu.ecx = v; }
  { let v: u32 = cpu.sar32(cpu.edx, 31u32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v = cpu.ecx; cpu.idiv32(v); }
  { cpu.and32(cpu.edx, cpu.edx); }
  { let v: u8 = ((!cpu.zf && cpu.sf == cpu.of)) as u8; Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.edx & 0xffu32; cpu.edx = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 16u32); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.eax, cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01017708(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1017708); }
 let mut pc: u32 = 0x1017708;
 loop { match pc {
 0x1017708 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x34u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if (cpu.sf == cpu.of) { pc = 0x1017721; continue; }
  pc = 0x101771b; continue;
 }
 0x101771b => {
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.neg32(cpu.eax); cpu.eax = v; }
  pc = 0x1017723; continue;
 }
 0x1017721 => {
  { let v: u32 = cpu.edx; cpu.eax = v; }
  pc = 0x1017723; continue;
 }
 0x1017723 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ecx)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.esi = v; }
  { let v: u32 = cpu.ebx.wrapping_sub(cpu.eax); cpu.ebx = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.edi.wrapping_add(cpu.eax); cpu.edi = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.eax); cpu.esi = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if (cpu.sf != cpu.of) { pc = 0x1017741; continue; }
  pc = 0x101773d; continue;
 }
 0x101773d => {
  { cpu.and32(cpu.edx, cpu.edx); }
  if (cpu.sf == cpu.of) { pc = 0x1017745; continue; }
  pc = 0x1017741; continue;
 }
 0x1017741 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x10177b1; continue;
 }
 0x1017745 => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.ebx).wrapping_add(cpu.edi.wrapping_mul(1)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp))); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x1017770; continue; }
  pc = 0x101775c; continue;
 }
 0x101775c => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.esi.wrapping_mul(1)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1017779; continue; }
  pc = 0x1017770; continue;
 }
 0x1017770 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1017779 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xffffffccu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1017787); f_01107f20(cpu); if cpu.returned_to != 0x1017787 { return; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x18u32); cpu.esp = v; }
  { let v: u8 = cpu.r8(0x24u32.wrapping_add(cpu.ebp)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x20u32.wrapping_add(cpu.ebp)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x1cu32.wrapping_add(cpu.ebp)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = 0xffffffccu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x10177a9); f_01017634(cpu); if cpu.returned_to != 0x10177a9 { return; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x14u32); cpu.esp = v; }
  pc = 0x10177b1; continue;
 }
 0x10177b1 => {
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_010177b8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x10177b8); }
 let mut pc: u32 = 0x10177b8;
 loop { match pc {
 0x10177b8 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x3cu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x68u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x6cu32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x58u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x58u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebx)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.ebx); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x64u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x30u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x10177fa; continue; }
  pc = 0x10177e3; continue;
 }
 0x10177e3 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.neg32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = 0x8000u32; cpu.esi = v; }
  { let v: u32 = cpu.neg32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.ebp, 16u32); cpu.ebp = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 16u32); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.ebp, 1u32); cpu.ebp = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 1u32); cpu.eax = v; }
  pc = 0x101780b; continue;
 }
 0x10177fa => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.neg32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = 0x10000u32; cpu.esi = v; }
  { let v: u32 = cpu.neg32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.ebp, 16u32); cpu.ebp = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 16u32); cpu.eax = v; }
  pc = 0x101780b; continue;
 }
 0x101780b => {
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x38u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x54u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u16 = cpu.r16(0x2u32.wrapping_add(cpu.ebx)); Cpu::set_low16(&mut cpu.eax, v); }
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 16u32); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1017913; continue; }
  pc = 0x101782a; continue;
 }
 0x101782a => {
  { let v: u32 = cpu.r32(0x54u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u16 = cpu.r16(0x4u32.wrapping_add(cpu.ecx)); Cpu::set_low16(&mut cpu.ebx, v); }
  { let v: u32 = cpu.shl32(cpu.ebx, 16u32); cpu.ebx = v; }
  { cpu.sub32(cpu.ebp, cpu.ebx); }
  if (cpu.sf == cpu.of) { pc = 0x1017913; continue; }
  pc = 0x101783f; continue;
 }
 0x101783f => {
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.ebx = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.ecx); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 16u32); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.edx, 16u32); cpu.edx = v; }
  { let v = cpu.ebx; cpu.idiv32(v); }
  { let v: u32 = cpu.r32(0x54u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u16 = cpu.r16(0x4u32.wrapping_add(cpu.ebx)); Cpu::set_low16(&mut cpu.eax, v); }
  { let v: u32 = cpu.shl32(cpu.eax, 16u32); cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.ebx = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.ebp); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 16u32); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 16u32); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.edx, 16u32); cpu.edx = v; }
  { let v = cpu.ebx; cpu.idiv32(v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x58u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x34u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.ebx, 16u32); cpu.ebx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x101788b; continue; }
  pc = 0x1017885; continue;
 }
 0x1017885 => {
  { let v: u32 = cpu.eax; cpu.w32(0x34u32.wrapping_add(cpu.esp), v); }
  pc = 0x1017894; continue;
 }
 0x101788b => {
  { cpu.sub32(cpu.ecx, 0x1u32); }
  if (cpu.sf != cpu.of) { pc = 0x1017913; continue; }
  pc = 0x1017894; continue;
 }
 0x1017894 => {
  { let v: u32 = cpu.r32(0x58u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { cpu.sub32(cpu.ebx, cpu.eax); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x10178a3; continue; }
  pc = 0x101789f; continue;
 }
 0x101789f => {
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  pc = 0x10178a8; continue;
 }
 0x10178a3 => {
  { cpu.sub32(cpu.ebx, 0x1u32); }
  if (cpu.sf != cpu.of) { pc = 0x1017913; continue; }
  pc = 0x10178a8; continue;
 }
 0x10178a8 => {
  { let v: u32 = cpu.r32(0x5cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x10178b5; continue; }
  pc = 0x10178b0; continue;
 }
 0x10178b0 => {
  { let v: u32 = cpu.eax; cpu.w32(0x1192514u32, v); }
  pc = 0x10178b5; continue;
 }
 0x10178b5 => {
  { let v: u32 = cpu.r32(0x60u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x54u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u8 = (cpu.eax as u8) | 0x1u8; Cpu::set_low8(&mut cpu.eax, v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x10178c9); f_010dcfa0(cpu); if cpu.returned_to != 0x10178c9 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x58u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esp; cpu.eax = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x30u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x1017910); f_010e16a0(cpu); if cpu.returned_to != 0x1017910 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x1017913; continue;
 }
 0x1017913 => {
  { let v: u32 = cpu.add32(cpu.esp, 0x3cu32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0101791c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x101791c); }
 let mut pc: u32 = 0x101791c;
 loop { match pc {
 0x101791c => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x60u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xffffffd0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1017948); f_01107f20(cpu); if cpu.returned_to != 0x1017948 { return; }
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x11927f5u32); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x18u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.ebx = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 16u32); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.ebx, 16u32); cpu.ebx = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 16u32); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.edx, 16u32); cpu.edx = v; }
  { let v = cpu.ebx; cpu.idiv32(v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edi)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x11927f9u32); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.ebx, 16u32); cpu.ebx = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 16u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 16u32); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.edx, 16u32); cpu.edx = v; }
  { let v = cpu.ebx; cpu.idiv32(v); }
  { let v: u32 = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.shl32(cpu.edx, 16u32); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v = cpu.edx; cpu.imul32(v); }
  { let v: u32 = cpu.r32(0x1192801u32); cpu.eax = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.edx, 16u32); cpu.edx = v; }
  { let v = cpu.edx; cpu.imul32(v); }
  { let v: u32 = cpu.r32(0x1192805u32); cpu.eax = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xffffffd4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.shl32(cpu.eax, 16u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.edx = v; }
  { let v = cpu.edx; cpu.imul32(v); }
  { let v: u32 = cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 16u32); cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.edx = v; }
  { let v = cpu.edx; cpu.imul32(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = 0xffffffd0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x10179d5); f_01108002(cpu); if cpu.returned_to != 0x10179d5 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x18u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffa0u32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x10179e4); f_010dcfa0(cpu); if cpu.returned_to != 0x10179e4 { return; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffa4u32.wrapping_add(cpu.ebp), v); }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x10179f7; continue; }
  pc = 0x10179f1; continue;
 }
 0x10179f1 => {
  { let v: u32 = cpu.ecx; cpu.w32(0x1192514u32, v); }
  pc = 0x10179f7; continue;
 }
 0x10179f7 => {
  { let v: u32 = cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffa8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xffffffd4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffacu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u16 = cpu.r16(0x2u32.wrapping_add(cpu.esi)); Cpu::set_low16(&mut cpu.eax, v); }
  { let v: u32 = cpu.shl32(cpu.ebx, 16u32); cpu.ebx = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 16u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 16u32); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.edx, 16u32); cpu.edx = v; }
  { let v = cpu.ebx; cpu.idiv32(v); }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffb0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u16 = cpu.r16(0x4u32.wrapping_add(cpu.esi)); Cpu::set_low16(&mut cpu.eax, v); }
  { let v: u32 = cpu.shl32(cpu.ebx, 16u32); cpu.ebx = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 16u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 16u32); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.edx, 16u32); cpu.edx = v; }
  { let v = cpu.ebx; cpu.idiv32(v); }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffb4u32.wrapping_add(cpu.ebp), v); }
  { cpu.and8(cpu.r8(0x24u32.wrapping_add(cpu.ebp)), 0x40u8); }
  if cpu.zf { pc = 0x1017a62; continue; }
  pc = 0x1017a40; continue;
 }
 0x1017a40 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u16 = cpu.r16(0x2u32.wrapping_add(cpu.esi)); Cpu::set_low16(&mut cpu.eax, v); }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffb8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u16 = cpu.r16(0x4u32.wrapping_add(cpu.esi)); Cpu::set_low16(&mut cpu.eax, v); }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xffffffd4u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffbcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xffffffd0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffc0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1017a70; continue;
 }
 0x1017a62 => {
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u32 = cpu.r32(0xffffffd0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xffffffbcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffc0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esi; cpu.w32(0xffffffb8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1017a70; continue;
 }
 0x1017a70 => {
  { let v: u32 = cpu.r32(0xffffffd4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.ebx); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffc4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 8u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffc8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0xffffffa0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xffffffccu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x1017a92); f_010e16a0(cpu); if cpu.returned_to != 0x1017a92 { return; }
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01017a9c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1017a9c); }
 let mut pc: u32 = 0x1017a9c;
 loop { match pc {
 0x1017a9c => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.sub32(cpu.r32(0x11983acu32), 0x0u32); }
  if !cpu.zf { pc = 0x1017ba5; continue; }
  pc = 0x1017aac; continue;
 }
 0x1017aac => {
  { let v: u32 = 0x1191a9cu32; cpu.edi = v; }
  { let v: u32 = cpu.r32(0x117ee5cu32); cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  pc = 0x1017ab8; continue;
 }
 0x1017ab8 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { cpu.sub8((cpu.eax as u8), 0x0u8); }
  if cpu.zf { pc = 0x1017ad0; continue; }
  pc = 0x1017ac0; continue;
 }
 0x1017ac0 => {
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.esi)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.esi.wrapping_add(0x2u32); cpu.esi = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x1u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x2u32); cpu.edi = v; }
  { cpu.sub8((cpu.eax as u8), 0x0u8); }
  if !cpu.zf { cpu.poll(); pc = 0x1017ab8; continue; }
  pc = 0x1017ad0; continue;
 }
 0x1017ad0 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1017ad7); f_0110ab72(cpu); if cpu.returned_to != 0x1017ad7 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v = 0x11700adu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1017ae5); f_0110ab95(cpu); if cpu.returned_to != 0x1017ae5 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x117bb64u32); cpu.ebx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1017af5); f_0110ac38(cpu); if cpu.returned_to != 0x1017af5 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1017b1e; continue; }
  pc = 0x1017afc; continue;
 }
 0x1017afc => {
  { let v: u32 = cpu.r32(0x117bb64u32); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.ecx); cpu.edx = v; }
  { let v: u32 = 0x3u32; cpu.esi = v; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.edx, 31u32); cpu.edx = v; }
  { let v = cpu.esi; cpu.idiv32(v); }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.imul2_32(cpu.eax, 0x2710u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x11983acu32, v); }
  pc = 0x1017b1e; continue;
 }
 0x1017b1e => {
  { let v = 0x11700afu32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  cpu.push(0x1017b2a); f_0110ab95(cpu); if cpu.returned_to != 0x1017b2a { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1017b57; continue; }
  pc = 0x1017b31; continue;
 }
 0x1017b31 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1017b37); f_011070b0(cpu); if cpu.returned_to != 0x1017b37 { return; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 2u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 3u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x11983acu32); cpu.esi = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 2u32); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.eax); cpu.esi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x11983acu32, v); }
  pc = 0x1017b57; continue;
 }
 0x1017b57 => {
  { let v: u32 = 0x1191a9cu32; cpu.edi = v; }
  { let v: u32 = cpu.r32(0x117ee60u32); cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  pc = 0x1017b63; continue;
 }
 0x1017b63 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { cpu.sub8((cpu.eax as u8), 0x0u8); }
  if cpu.zf { pc = 0x1017b7b; continue; }
  pc = 0x1017b6b; continue;
 }
 0x1017b6b => {
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.esi)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.esi.wrapping_add(0x2u32); cpu.esi = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x1u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x2u32); cpu.edi = v; }
  { cpu.sub8((cpu.eax as u8), 0x0u8); }
  if !cpu.zf { cpu.poll(); pc = 0x1017b63; continue; }
  pc = 0x1017b7b; continue;
 }
 0x1017b7b => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v = 0x11700b1u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1017b87); f_0110ab95(cpu); if cpu.returned_to != 0x1017b87 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1017ba5; continue; }
  pc = 0x1017b8e; continue;
 }
 0x1017b8e => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1017b94); f_011070b0(cpu); if cpu.returned_to != 0x1017b94 { return; }
  { let v: u32 = cpu.r32(0x11983acu32); cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_add(cpu.eax); cpu.edi = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x11983acu32, v); }
  pc = 0x1017ba5; continue;
 }
 0x1017ba5 => {
  { let v: u32 = cpu.r32(0x11983acu32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01017bdc(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1017bdc); }
 let mut pc: u32 = 0x1017bdc;
 loop { match pc {
 0x1017bdc => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.ecx); cpu.eax = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.edi); cpu.edx = v; }
  { let v: u32 = cpu.imul2_32(cpu.edx, cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.ebx.wrapping_sub(cpu.ecx); cpu.ebx = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.edi); cpu.edx = v; }
  { let v: u32 = cpu.imul2_32(cpu.ebx, cpu.edx); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  { let v: u32 = cpu.sub32(cpu.ebp, cpu.ebx); cpu.ebp = v; }
  { let v: u32 = cpu.ebp; cpu.ebx = v; }
  if cpu.zf { pc = 0x1017c8f; continue; }
  pc = 0x1017c1d; continue;
 }
 0x1017c1d => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  { let v: u32 = cpu.ebp.wrapping_sub(cpu.edi); cpu.ebp = v; }
  { let v: u32 = cpu.imul2_32(cpu.ebp, cpu.eax); cpu.ebp = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.ecx); cpu.eax = v; }
  { let v: u32 = cpu.imul2_32(cpu.eax, cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.edx = v; }
  { let v: u32 = cpu.sub32(cpu.edx, cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  if cpu.zf { pc = 0x1017c8f; continue; }
  pc = 0x1017c35; continue;
 }
 0x1017c35 => {
  { let v: u32 = cpu.eax ^ cpu.ebx; cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x1017c3f; continue; }
  pc = 0x1017c3b; continue;
 }
 0x1017c3b => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x1017c94; continue;
 }
 0x1017c3f => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.ebx); cpu.edx = v; }
  { let v: u32 = cpu.imul2_32(cpu.edx, cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.ebx.wrapping_sub(cpu.ebp); cpu.ebx = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.esi); cpu.edx = v; }
  { let v: u32 = cpu.imul2_32(cpu.edx, cpu.ebx); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  { let v: u32 = cpu.sub32(cpu.ebp, cpu.edx); cpu.ebp = v; }
  { let v: u32 = cpu.ebp; cpu.edx = v; }
  if cpu.zf { pc = 0x1017c8f; continue; }
  pc = 0x1017c71; continue;
 }
 0x1017c71 => {
  { let v: u32 = cpu.edi.wrapping_sub(cpu.r32(0x20u32.wrapping_add(cpu.esp))); cpu.edi = v; }
  { let v: u32 = cpu.imul2_32(cpu.edi, cpu.eax); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.imul2_32(cpu.eax, cpu.ebx); cpu.eax = v; }
  { let v: u32 = cpu.sub32(cpu.edi, cpu.eax); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  if cpu.zf { pc = 0x1017c8f; continue; }
  pc = 0x1017c85; continue;
 }
 0x1017c85 => {
  { let v: u32 = cpu.eax ^ cpu.edx; cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x1017c8f; continue; }
  pc = 0x1017c8b; continue;
 }
 0x1017c8b => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x1017c94; continue;
 }
 0x1017c8f => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  pc = 0x1017c94; continue;
 }
 0x1017c94 => {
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
pub fn f_01017c9c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1017c9c); }
 let mut pc: u32 = 0x1017c9c;
 loop { match pc {
 0x1017c9c => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x30u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x4cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x50u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x54u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x58u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x5cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x60u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x44u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x48u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x44u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.ebp); cpu.edx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ebp); cpu.edi = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.ebp); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x48u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  { let v: u32 = cpu.ebx.wrapping_sub(cpu.ebp); cpu.ebx = v; }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.ebp); cpu.ecx = v; }
  { let v: u32 = cpu.esi.wrapping_sub(cpu.ebp); cpu.esi = v; }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x44u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x48u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x3u32; cpu.ebp = v; }
  { let v: u32 = cpu.sar32(cpu.edx, 3u32); cpu.edx = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.ebp = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x2cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.neg32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x2cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.imul2_32(cpu.edx, 0x0u32); cpu.ebp = v; }
  { let v: u32 = cpu.sar32(cpu.ebx, 3u32); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.imul2_32(cpu.ebx, 0x0u32); cpu.ebp = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  { let v: u32 = cpu.ebp.wrapping_sub(cpu.r32(0x0u32.wrapping_add(cpu.esp))); cpu.ebp = v; }
  { let v: u32 = cpu.sar32(cpu.edi, 3u32); cpu.edi = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.ebp = v; }
  { let v: u32 = cpu.imul2_32(cpu.ebp, cpu.edi); cpu.ebp = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 3u32); cpu.ecx = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  { let v: u32 = cpu.imul2_32(cpu.ebp, cpu.ecx); cpu.ebp = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  { let v: u32 = cpu.ebp.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.esp))); cpu.ebp = v; }
  { let v: u32 = cpu.ebp.wrapping_add(cpu.r32(0x24u32.wrapping_add(cpu.esp))); cpu.ebp = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 3u32); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.ebp = v; }
  { let v: u32 = cpu.imul2_32(cpu.ebp, cpu.eax); cpu.ebp = v; }
  { let v: u32 = cpu.sar32(cpu.esi, 3u32); cpu.esi = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  { let v: u32 = cpu.imul2_32(cpu.ebp, cpu.esi); cpu.ebp = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  { let v: u32 = cpu.ebp.wrapping_add(cpu.r32(0x4u32.wrapping_add(cpu.esp))); cpu.ebp = v; }
  { let v: u32 = cpu.ebp.wrapping_add(cpu.r32(0x24u32.wrapping_add(cpu.esp))); cpu.ebp = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.r32(0x14u32.wrapping_add(cpu.esp)), 0x0u32); }
  if cpu.zf { pc = 0x1017d91; continue; }
  pc = 0x1017d77; continue;
 }
 0x1017d77 => {
  { cpu.sub32(cpu.r32(0x10u32.wrapping_add(cpu.esp)), 0x0u32); }
  if cpu.zf { pc = 0x1017d91; continue; }
  pc = 0x1017d7e; continue;
 }
 0x1017d7e => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  { let v: u32 = cpu.ebp ^ cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  { cpu.and32(cpu.ebp, cpu.ebp); }
  if (cpu.sf != cpu.of) { pc = 0x1017d91; continue; }
  pc = 0x1017d8a; continue;
 }
 0x1017d8a => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x1017eae; continue;
 }
 0x1017d91 => {
  { let v: u32 = cpu.esi; cpu.ebp = v; }
  { let v: u32 = cpu.ebp.wrapping_sub(cpu.ecx); cpu.ebp = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.ebp = v; }
  { let v: u32 = cpu.ebp.wrapping_sub(cpu.eax); cpu.ebp = v; }
  { let v: u32 = cpu.imul2_32(cpu.eax, cpu.ecx); cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = cpu.imul2_32(cpu.ecx, cpu.esi); cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.ecx); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.imul2_32(cpu.esi, cpu.r32(0x44u32.wrapping_add(cpu.esp))); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x48u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ebp; cpu.eax = v; }
  { let v: u32 = cpu.imul2_32(cpu.eax, cpu.edi); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.imul2_32(cpu.edx, cpu.r32(0x28u32.wrapping_add(cpu.esp))); cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.imul2_32(cpu.ebx, cpu.r32(0x20u32.wrapping_add(cpu.esp))); cpu.ebx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.ebx); cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.ecx); cpu.eax = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.ecx); cpu.edx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1017de9; continue; }
  pc = 0x1017dd5; continue;
 }
 0x1017dd5 => {
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x1017de9; continue; }
  pc = 0x1017dd9; continue;
 }
 0x1017dd9 => {
  { let v: u32 = cpu.eax ^ cpu.edx; cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x1017de9; continue; }
  pc = 0x1017ddf; continue;
 }
 0x1017ddf => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x30u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1017de9 => {
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.imul2_32(cpu.eax, cpu.r32(0x2cu32.wrapping_add(cpu.esp))); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.imul2_32(cpu.ebx, cpu.r32(0x20u32.wrapping_add(cpu.esp))); cpu.ebx = v; }
  { let v: u32 = cpu.sub32(cpu.ebx, cpu.eax); cpu.ebx = v; }
  if !cpu.zf { pc = 0x1017e0c; continue; }
  pc = 0x1017dff; continue;
 }
 0x1017dff => {
  { let v: u32 = 0x2u32; cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x30u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1017e0c => {
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if (cpu.sf == cpu.of) { pc = 0x1017e18; continue; }
  pc = 0x1017e10; continue;
 }
 0x1017e10 => {
  { let v: u32 = cpu.ebx; cpu.edx = v; }
  { let v: u32 = cpu.neg32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  pc = 0x1017e1c; continue;
 }
 0x1017e18 => {
  { let v: u32 = cpu.ebx; cpu.edx = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  pc = 0x1017e1c; continue;
 }
 0x1017e1c => {
  { let v: u32 = cpu.sar32(cpu.edx, 31u32); cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 1u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.imul2_32(cpu.edi, cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.imul2_32(cpu.edx, cpu.r32(0x24u32.wrapping_add(cpu.esp))); cpu.edx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.edx); cpu.edi = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.edi; cpu.edx = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if (cpu.sf == cpu.of) { pc = 0x1017e41; continue; }
  pc = 0x1017e3d; continue;
 }
 0x1017e3d => {
  { let v: u32 = cpu.edx.wrapping_sub(cpu.eax); cpu.edx = v; }
  pc = 0x1017e44; continue;
 }
 0x1017e41 => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.edx = v; }
  pc = 0x1017e44; continue;
 }
 0x1017e44 => {
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.edx, 31u32); cpu.edx = v; }
  { let v = cpu.ebx; cpu.idiv32(v); }
  { let v: u32 = cpu.r32(0x64u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.imul2_32(cpu.eax, cpu.r32(0x24u32.wrapping_add(cpu.esp))); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.imul2_32(cpu.edx, cpu.ecx); cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x1017e6d; continue; }
  pc = 0x1017e69; continue;
 }
 0x1017e69 => {
  { let v: u32 = cpu.edx.wrapping_sub(cpu.esi); cpu.edx = v; }
  pc = 0x1017e70; continue;
 }
 0x1017e6d => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1)); cpu.edx = v; }
  pc = 0x1017e70; continue;
 }
 0x1017e70 => {
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.edx, 31u32); cpu.edx = v; }
  { let v = cpu.ebx; cpu.idiv32(v); }
  { let v: u8 = cpu.r8(0x1cu32.wrapping_add(cpu.esp)); Cpu::set_low8(&mut cpu.ecx, v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x68u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.ebx, (cpu.ecx & 0xff)); cpu.ebx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x64u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.esi = v; }
  { let v: u32 = cpu.shl32(cpu.esi, (cpu.ecx & 0xff)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x64u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x68u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.ebp = v; }
  { let v: u32 = cpu.ebp.wrapping_add(cpu.eax); cpu.ebp = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  pc = 0x1017eae; continue;
 }
 0x1017eae => {
  { let v: u32 = cpu.add32(cpu.esp, 0x30u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01017eb8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1017eb8); }
 let mut pc: u32 = 0x1017eb8;
 loop { match pc {
 0x1017eb8 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.edx); cpu.edi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.esi.wrapping_sub(cpu.eax); cpu.esi = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ebp.wrapping_sub(cpu.edx); cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.ebx.wrapping_sub(cpu.eax); cpu.ebx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x2cu32.wrapping_add(cpu.esp), v); }
  cpu.push(0x1017ee9); f_010ed570(cpu); if cpu.returned_to != 0x1017ee9 { return; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1017f17; continue; }
  pc = 0x1017ef2; continue;
 }
 0x1017ef2 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.ebp.wrapping_sub(cpu.edi); cpu.ebp = v; }
  { let v: u32 = cpu.neg32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.imul2_32(cpu.eax, cpu.ebp); cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.neg32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.esi); cpu.edi = v; }
  { let v: u32 = cpu.imul2_32(cpu.edx, cpu.edi); cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.sar32(cpu.edx, 31u32); cpu.edx = v; }
  { let v = cpu.ebx; cpu.idiv32(v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x1017f17; continue; }
  pc = 0x1017f15; continue;
 }
 0x1017f15 => {
  { let v: u32 = cpu.neg32(cpu.eax); cpu.eax = v; }
  pc = 0x1017f17; continue;
 }
 0x1017f17 => {
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  {  }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01017f20(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1017f20); }
 let mut pc: u32 = 0x1017f20;
 loop { match pc {
 0x1017f20 => {
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x11923f0u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1017f2d); f_01108170(cpu); if cpu.returned_to != 0x1017f2d { return; }
  { let v: u32 = cpu.r32(0x117e890u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x48u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x1017f3f; continue; }
  pc = 0x1017f3c; continue;
 }
 0x1017f3c => {
  let t = cpu.r32(0x48u32.wrapping_add(cpu.eax)); cpu.push(0x1017f3f); cpu.call(t); if cpu.returned_to != 0x1017f3f { return; }
  pc = 0x1017f3f; continue;
 }
 0x1017f3f => {
  { let v: u32 = cpu.r32(0x117e890u32); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x4u32.wrapping_add(cpu.eax)), 0x0u32); }
  if cpu.zf { pc = 0x1017f4d; continue; }
  pc = 0x1017f4a; continue;
 }
 0x1017f4a => {
  let t = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.push(0x1017f4d); cpu.call(t); if cpu.returned_to != 0x1017f4d { return; }
  pc = 0x1017f4d; continue;
 }
 0x1017f4d => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01017f50(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1017f50); }
 let mut pc: u32 = 0x1017f50;
 loop { match pc {
 0x1017f50 => {
  { let a = cpu.ebp; let b = cpu.eax; { let v: u32 = b; cpu.ebp = v; } { let v: u32 = a; cpu.eax = v; } }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x1017f54; continue; }
  pc = 0x1017f53; continue;
 }
 0x1017f53 => {
  { let v: u32 = cpu.add32(cpu.r32(0xb301017fu32.wrapping_add(cpu.ebx).wrapping_add(cpu.bases[3])), cpu.ebx); cpu.w32(0xb301017fu32.wrapping_add(cpu.ebx).wrapping_add(cpu.bases[3]), v); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x1017f5c; continue; }
  pc = 0x1017f5b; continue;
 }
 0x1017f54 => {
  {  }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x1017f58; continue; }
  pc = 0x1017f57; continue;
 }
 0x1017f57 => {
  { let v: u32 = cpu.add32(cpu.r32(0xbf01017fu32.wrapping_add(cpu.ebx).wrapping_add(cpu.bases[3])), cpu.esi); cpu.w32(0xbf01017fu32.wrapping_add(cpu.ebx).wrapping_add(cpu.bases[3]), v); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x1017f60; continue; }
  pc = 0x1017f5f; continue;
 }
 0x1017f58 => {
  { let v: u8 = 0x7fu8; Cpu::set_low8(&mut cpu.ebx, v); }
  { let v: u32 = cpu.add32(cpu.r32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.bases[3])), cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.bases[3]), v); }
  pc = 0x1017f5c; continue;
 }
 0x1017f5b => {
  { let v: u32 = cpu.add32(cpu.r32(0xb901017fu32.wrapping_add(cpu.edi).wrapping_add(cpu.bases[3])), cpu.edi); cpu.w32(0xb901017fu32.wrapping_add(cpu.edi).wrapping_add(cpu.bases[3]), v); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x1017f64; continue; }
  pc = 0x1017f63; continue;
 }
 0x1017f5c => {
  { let v: u32 = 0xb901017fu32; cpu.edi = v; }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x1017f64; continue; }
  pc = 0x1017f63; continue;
 }
 0x1017f5f => {
  { let v: u32 = cpu.add32(cpu.r32(0xc501017fu32.wrapping_add(cpu.ecx).wrapping_add(cpu.bases[3])), cpu.edi); cpu.w32(0xc501017fu32.wrapping_add(cpu.ecx).wrapping_add(cpu.bases[3]), v); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x1017f68; continue; }
  pc = 0x1017f67; continue;
 }
 0x1017f60 => {
  { let v: u32 = 0xc501017fu32; cpu.ecx = v; }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x1017f68; continue; }
  pc = 0x1017f67; continue;
 }
 0x1017f63 => {
  { let v: u32 = cpu.add32(cpu.ebp, cpu.eax); cpu.ebp = v; }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x1017f68; continue; }
  pc = 0x1017f67; continue;
 }
 0x1017f64 => {
  { let at = 0x1u32.wrapping_add(cpu.edi).wrapping_add(cpu.bases[3]); let selector = cpu.r16(at.wrapping_add(4)); let v: u32 = cpu.r32(at); cpu.edi = v; cpu.set_segment(3, selector); }
  pc = 0x1017f67; continue;
 }
 0x1017f67 => {
  { let v: u32 = cpu.add32(cpu.r32(0xcb01017fu32.wrapping_add(cpu.ebp)), cpu.ebp); cpu.w32(0xcb01017fu32.wrapping_add(cpu.ebp), v); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x1017f70; continue; }
  pc = 0x1017f6f; continue;
 }
 0x1017f68 => {
  { cpu.lods(4, false); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x1017f6c; continue; }
  pc = 0x1017f6b; continue;
 }
 0x1017f6b => {
  { let v: u32 = cpu.add32(cpu.ebx, cpu.ecx); cpu.ebx = v; }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x1017f70; continue; }
  pc = 0x1017f6f; continue;
 }
 0x1017f6c => {
  cpu.returned_to = cpu.pop(); cpu.pop(); cpu.esp = cpu.esp.wrapping_add(0); return;
 }
 0x1017f6f => {
  { let v: u32 = cpu.add32(cpu.r32(0xa101017fu32.wrapping_add(cpu.edi).wrapping_add(cpu.bases[3])), cpu.esp); cpu.w32(0xa101017fu32.wrapping_add(cpu.edi).wrapping_add(cpu.bases[3]), v); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x1017f78; continue; }
  pc = 0x1017f77; continue;
 }
 0x1017f70 => {
  { cpu.cmps(4, 0); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x1017f74; continue; }
  pc = 0x1017f73; continue;
 }
 0x1017f73 => {
  { let v: u32 = cpu.add32(cpu.r32(0xdd01017fu32.wrapping_add(cpu.ecx).wrapping_add(cpu.bases[3])), cpu.esp); cpu.w32(0xdd01017fu32.wrapping_add(cpu.ecx).wrapping_add(cpu.bases[3]), v); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x1017f7c; continue; }
  pc = 0x1017f7b; continue;
 }
 0x1017f74 => {
  { let v: u32 = cpu.r32(0xdd01017fu32.wrapping_add(cpu.bases[3])); cpu.eax = v; }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x1017f7c; continue; }
  pc = 0x1017f7b; continue;
 }
 0x1017f77 => {
  { let v: u32 = cpu.add32(cpu.ebp, cpu.ebx); cpu.ebp = v; }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x1017f7c; continue; }
  pc = 0x1017f7b; continue;
 }
 0x1017f78 => {
  { let v = cpu.fstatus(); cpu.w16(0x1u32.wrapping_add(cpu.edi).wrapping_add(cpu.bases[3]), v); }
  pc = 0x1017f7b; continue;
 }
 0x1017f7b => {
  { let v: u32 = cpu.add32(cpu.ecx, cpu.edx); cpu.ecx = v; }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x1017f80; continue; }
  pc = 0x1017f7f; continue;
 }
 0x1017f7c => {
  { let v: u32 = cpu.sar32(cpu.r32(0x1u32.wrapping_add(cpu.edi).wrapping_add(cpu.bases[3])), 1u32); cpu.w32(0x1u32.wrapping_add(cpu.edi).wrapping_add(cpu.bases[3]), v); }
  pc = 0x1017f7f; continue;
 }
 0x1017f7f => {
  { let v: u32 = cpu.add32(cpu.edi, cpu.edx); cpu.edi = v; }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x1017f84; continue; }
  pc = 0x1017f83; continue;
 }
 0x1017f80 => {
  { let at = cpu.ebx.wrapping_add(cpu.eax & 0xff); let v = cpu.r8(at); Cpu::set_low8(&mut cpu.eax, v); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x1017f84; continue; }
  pc = 0x1017f83; continue;
 }
 0x1017f83 => {
  { let v: u32 = cpu.r32(0x83042444u32.wrapping_add(cpu.ebx).wrapping_add(cpu.bases[3])).wrapping_add(cpu.ecx); cpu.w32(0x83042444u32.wrapping_add(cpu.ebx).wrapping_add(cpu.bases[3]), v); }
  { cpu.cf = false; }
  { let v: u8 = cpu.or8((cpu.eax as u8), 0x77u8); Cpu::set_low8(&mut cpu.eax, v); }
  { let v = cpu.eax; cpu.push(v); }
  pc = 0x1017f8d; continue;
 }
 0x1017f84 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0xcu32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x1017fdd; continue; }
  pc = 0x1017f8d; continue;
 }
 0x1017f8d => {
  cpu.poll(); pc = cpu.r32(0x1017f50u32.wrapping_add(cpu.eax.wrapping_mul(4))); continue;
 }
 0x1017f95 => {
  { let v: u32 = 0x11700e3u32; cpu.eax = v; }
  cpu.flat_ds(0x1017f9a); cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1017f9b => {
  { let v: u32 = 0x11700efu32; cpu.eax = v; }
  cpu.flat_ds(0x1017fa0); cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1017fa1 => {
  { let v: u32 = 0x11700fbu32; cpu.eax = v; }
  cpu.flat_ds(0x1017fa6); cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1017fa7 => {
  { let v: u32 = 0x1170107u32; cpu.eax = v; }
  cpu.flat_ds(0x1017fac); cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1017fad => {
  { let v: u32 = 0x1170113u32; cpu.eax = v; }
  cpu.flat_ds(0x1017fb2); cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1017fb3 => {
  { let v: u32 = 0x117011fu32; cpu.eax = v; }
  cpu.flat_ds(0x1017fb8); cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1017fb9 => {
  { let v: u32 = 0x117012bu32; cpu.eax = v; }
  cpu.flat_ds(0x1017fbe); cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1017fbf => {
  { let v: u32 = 0x1170137u32; cpu.eax = v; }
  cpu.flat_ds(0x1017fc4); cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1017fc5 => {
  { let v: u32 = 0x1170143u32; cpu.eax = v; }
  cpu.flat_ds(0x1017fca); cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1017fcb => {
  { let v: u32 = 0x117014fu32; cpu.eax = v; }
  cpu.flat_ds(0x1017fd0); cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1017fd1 => {
  { let v: u32 = 0x117015bu32; cpu.eax = v; }
  cpu.flat_ds(0x1017fd6); cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1017fd7 => {
  { let v: u32 = 0x1170167u32; cpu.eax = v; }
  cpu.flat_ds(0x1017fdc); cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1017fdd => {
  { let v: u32 = 0x1170173u32; cpu.eax = v; }
  cpu.flat_ds(0x1017fe2); cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01017fe4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1017fe4); }
 let mut pc: u32 = 0x1017fe4;
 loop { match pc {
 0x1017fe4 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { cpu.sub32(cpu.edx, cpu.eax); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1017ff7; continue; }
  pc = 0x1017ff1; continue;
 }
 0x1017ff1 => {
  { let v: u32 = cpu.eax.wrapping_add(cpu.eax); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.edx); }
  if (cpu.sf != cpu.of) { cpu.poll(); pc = 0x1017ff1; continue; }
  pc = 0x1017ff7; continue;
 }
 0x1017ff7 => {
  { cpu.sub32(cpu.eax, cpu.edx); }
  { let v: u8 = (cpu.zf) as u8; Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.and32(cpu.eax, 0xffu32); cpu.eax = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01018004(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1018004); }
 let mut pc: u32 = 0x1018004;
 loop { match pc {
 0x1018004 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.ebx)), 0x0u8); }
  if cpu.zf { pc = 0x1018024; continue; }
  pc = 0x101800e; continue;
 }
 0x101800e => {
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.ebx)) as i8 as i32 as u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  cpu.push(0x1018018); f_0110ad07(cpu); if cpu.returned_to != 0x1018018 { return; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0xffffffffu32.wrapping_add(cpu.ebx), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ebx)); Cpu::set_low8(&mut cpu.edx, v); }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and8((cpu.edx as u8), (cpu.edx as u8)); }
  if !cpu.zf { cpu.poll(); pc = 0x101800e; continue; }
  pc = 0x1018024; continue;
 }
 0x1018024 => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01018028(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1018028); }
 let mut pc: u32 = 0x1018028;
 loop { match pc {
 0x1018028 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.ebx)), 0x0u8); }
  if cpu.zf { pc = 0x1018048; continue; }
  pc = 0x1018032; continue;
 }
 0x1018032 => {
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.ebx)) as i8 as i32 as u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  cpu.push(0x101803c); f_0110ad27(cpu); if cpu.returned_to != 0x101803c { return; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0xffffffffu32.wrapping_add(cpu.ebx), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ebx)); Cpu::set_low8(&mut cpu.edx, v); }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and8((cpu.edx as u8), (cpu.edx as u8)); }
  if !cpu.zf { cpu.poll(); pc = 0x1018032; continue; }
  pc = 0x1018048; continue;
 }
 0x1018048 => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0101804c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x101804c); }
 let mut pc: u32 = 0x101804c;
 loop { match pc {
 0x101804c => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if !cpu.zf { pc = 0x1018068; continue; }
  pc = 0x1018063; continue;
 }
 0x1018063 => {
  { let v: u32 = 0x11983b0u32; cpu.edx = v; }
  pc = 0x1018068; continue;
 }
 0x1018068 => {
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x1018142; continue; }
  pc = 0x1018070; continue;
 }
 0x1018070 => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.ebx)), 0x0u8); }
  if cpu.zf { pc = 0x1018142; continue; }
  pc = 0x1018079; continue;
 }
 0x1018079 => {
  { let v: u32 = cpu.ebx; cpu.edi = v; }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.esi = v; }
  { let v: u32 = cpu.edx; cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.edi; cpu.push(v); }
  pc = 0x101808d; continue;
 }
 0x101808d => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { cpu.sub8((cpu.eax as u8), 0x0u8); }
  if cpu.zf { pc = 0x10180a5; continue; }
  pc = 0x1018095; continue;
 }
 0x1018095 => {
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.esi)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.esi.wrapping_add(0x2u32); cpu.esi = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x1u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x2u32); cpu.edi = v; }
  { cpu.sub8((cpu.eax as u8), 0x0u8); }
  if !cpu.zf { cpu.poll(); pc = 0x101808d; continue; }
  pc = 0x10180a5; continue;
 }
 0x10180a5 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { cpu.sub32(cpu.ecx, 0x2u32); }
  if !cpu.zf { pc = 0x10180dd; continue; }
  pc = 0x10180ab; continue;
 }
 0x10180ab => {
  { let v: u32 = cpu.r8(0x1u32.wrapping_add(cpu.ebx)) as i8 as i32 as u32; cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, 0x3au32); }
  if !cpu.zf { pc = 0x10180dd; continue; }
  pc = 0x10180b4; continue;
 }
 0x10180b4 => {
  { let v: u32 = cpu.ebp; cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u8 = 0x0u8; Cpu::set_low8(&mut cpu.eax, v); }
  { cpu.scas(1, 2); }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  pc = 0x10180bf; continue;
 }
 0x10180bf => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { cpu.sub8((cpu.eax as u8), 0x0u8); }
  if cpu.zf { pc = 0x10180d7; continue; }
  pc = 0x10180c7; continue;
 }
 0x10180c7 => {
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.esi)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.esi.wrapping_add(0x2u32); cpu.esi = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x1u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x2u32); cpu.edi = v; }
  { cpu.sub8((cpu.eax as u8), 0x0u8); }
  if !cpu.zf { cpu.poll(); pc = 0x10180bf; continue; }
  pc = 0x10180d7; continue;
 }
 0x10180d7 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  pc = 0x1018160; continue;
 }
 0x10180dd => {
  { let v: u32 = cpu.ebx.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.esp))); cpu.ebx = v; }
  { let v: u32 = cpu.r8(0xffffffffu32.wrapping_add(cpu.ebx)) as i8 as i32 as u32; cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, 0x5cu32); }
  if cpu.zf { pc = 0x1018112; continue; }
  pc = 0x10180e9; continue;
 }
 0x10180e9 => {
  { let v: u32 = 0x117017fu32; cpu.esi = v; }
  { let v: u32 = cpu.edx; cpu.edi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u8 = 0x0u8; Cpu::set_low8(&mut cpu.eax, v); }
  { cpu.scas(1, 2); }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  pc = 0x10180f9; continue;
 }
 0x10180f9 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { cpu.sub8((cpu.eax as u8), 0x0u8); }
  if cpu.zf { pc = 0x1018111; continue; }
  pc = 0x1018101; continue;
 }
 0x1018101 => {
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.esi)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.esi.wrapping_add(0x2u32); cpu.esi = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x1u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x2u32); cpu.edi = v; }
  { cpu.sub8((cpu.eax as u8), 0x0u8); }
  if !cpu.zf { cpu.poll(); pc = 0x10180f9; continue; }
  pc = 0x1018111; continue;
 }
 0x1018111 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  pc = 0x1018112; continue;
 }
 0x1018112 => {
  { let v: u32 = cpu.ebp; cpu.esi = v; }
  { let v: u32 = cpu.edx; cpu.edi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u8 = 0x0u8; Cpu::set_low8(&mut cpu.eax, v); }
  { cpu.scas(1, 2); }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  pc = 0x101811f; continue;
 }
 0x101811f => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { cpu.sub8((cpu.eax as u8), 0x0u8); }
  if cpu.zf { pc = 0x1018137; continue; }
  pc = 0x1018127; continue;
 }
 0x1018127 => {
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.esi)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.esi.wrapping_add(0x2u32); cpu.esi = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x1u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x2u32); cpu.edi = v; }
  { cpu.sub8((cpu.eax as u8), 0x0u8); }
  if !cpu.zf { cpu.poll(); pc = 0x101811f; continue; }
  pc = 0x1018137; continue;
 }
 0x1018137 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1018142 => {
  { let v: u32 = cpu.ebp; cpu.esi = v; }
  { let v: u32 = cpu.edx; cpu.edi = v; }
  { let v = cpu.edi; cpu.push(v); }
  pc = 0x1018147; continue;
 }
 0x1018147 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { cpu.sub8((cpu.eax as u8), 0x0u8); }
  if cpu.zf { pc = 0x101815f; continue; }
  pc = 0x101814f; continue;
 }
 0x101814f => {
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.esi)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.esi.wrapping_add(0x2u32); cpu.esi = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x1u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x2u32); cpu.edi = v; }
  { cpu.sub8((cpu.eax as u8), 0x0u8); }
  if !cpu.zf { cpu.poll(); pc = 0x1018147; continue; }
  pc = 0x101815f; continue;
 }
 0x101815f => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  pc = 0x1018160; continue;
 }
 0x1018160 => {
  { let v: u32 = cpu.edx; cpu.eax = v; }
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
pub fn f_0101816c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x101816c); }
 let mut pc: u32 = 0x101816c;
 loop { match pc {
 0x101816c => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x11923b0u32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.edx, cpu.edx); }
  if !cpu.zf { pc = 0x1018196; continue; }
  pc = 0x1018181; continue;
 }
 0x1018181 => {
  { let v: u32 = cpu.esp; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x1198478u32; cpu.push(v); }
  cpu.push(0x1018193); f_0110ad50(cpu); if cpu.returned_to != 0x1018193 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x1018196; continue;
 }
 0x1018196 => {
  { let v: u32 = 0x1198478u32; cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_010181a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x10181a0); }
 let mut pc: u32 = 0x10181a0;
 loop { match pc {
 0x10181a0 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x1196e5cu32); cpu.edx = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x10181c6; continue; }
  pc = 0x10181b4; continue;
 }
 0x10181b4 => {
  pc = 0x10181ec; continue;
 }
 0x10181b6 => {
  { let v: u32 = cpu.r32(0x1196e5cu32); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x29u32); cpu.esi = v; }
  { cpu.sub32(cpu.ebx, cpu.ecx); }
  if (cpu.sf != cpu.of) { pc = 0x10181c8; continue; }
  pc = 0x10181c4; continue;
 }
 0x10181c4 => {
  pc = 0x10181ec; continue;
 }
 0x10181c6 => {
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  pc = 0x10181c8; continue;
 }
 0x10181c8 => {
  { let v: u32 = cpu.r32(0x119b4bcu32); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.eax.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x10181d6); f_0110ad80(cpu); if cpu.returned_to != 0x10181d6 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { cpu.poll(); pc = 0x10181b6; continue; }
  pc = 0x10181dd; continue;
 }
 0x10181dd => {
  { let v: u32 = cpu.r32(0x1196e54u32); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ebx).wrapping_add(cpu.eax.wrapping_mul(1))); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.eax & 0xffu32; cpu.eax = v; }
  pc = 0x10181f1; continue;
 }
 0x10181ec => {
  { let v: u32 = 0xffffffffu32; cpu.eax = v; }
  pc = 0x10181f1; continue;
 }
 0x10181f1 => {
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if !cpu.zf { pc = 0x1018247; continue; }
  pc = 0x10181f8; continue;
 }
 0x10181f8 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x1196e60u32); cpu.esi = v; }
  { let v: u32 = cpu.ebx ^ cpu.eax; cpu.ebx = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x101821a; continue; }
  pc = 0x1018208; continue;
 }
 0x1018208 => {
  pc = 0x1018240; continue;
 }
 0x101820a => {
  { let v: u32 = cpu.r32(0x1196e60u32); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x29u32); cpu.esi = v; }
  { cpu.sub32(cpu.ebx, cpu.ebp); }
  if (cpu.sf != cpu.of) { pc = 0x101821c; continue; }
  pc = 0x1018218; continue;
 }
 0x1018218 => {
  pc = 0x1018240; continue;
 }
 0x101821a => {
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  pc = 0x101821c; continue;
 }
 0x101821c => {
  { let v: u32 = cpu.r32(0x119b4c0u32); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.eax.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x101822a); f_0110ad80(cpu); if cpu.returned_to != 0x101822a { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { cpu.poll(); pc = 0x101820a; continue; }
  pc = 0x1018231; continue;
 }
 0x1018231 => {
  { let v: u32 = cpu.r32(0x1196e58u32); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ebx).wrapping_add(cpu.eax.wrapping_mul(1))); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.and32(cpu.eax, 0xffu32); cpu.eax = v; }
  pc = 0x1018245; continue;
 }
 0x1018240 => {
  { let v: u32 = 0xffffffffu32; cpu.eax = v; }
  pc = 0x1018245; continue;
 }
 0x1018245 => {
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  pc = 0x1018247; continue;
 }
 0x1018247 => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01018250(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1018250); }
 let mut pc: u32 = 0x1018250;
 loop { match pc {
 0x1018250 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x1196e5cu32); cpu.edx = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x1018275; continue; }
  pc = 0x1018263; continue;
 }
 0x1018263 => {
  pc = 0x101829d; continue;
 }
 0x1018265 => {
  { let v: u32 = cpu.r32(0x1196e5cu32); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x29u32); cpu.esi = v; }
  { cpu.sub32(cpu.ebx, cpu.ecx); }
  if (cpu.sf != cpu.of) { pc = 0x1018277; continue; }
  pc = 0x1018273; continue;
 }
 0x1018273 => {
  pc = 0x101829d; continue;
 }
 0x1018275 => {
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  pc = 0x1018277; continue;
 }
 0x1018277 => {
  { let v: u32 = cpu.r32(0x119b4bcu32); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.eax.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1018285); f_0110ad80(cpu); if cpu.returned_to != 0x1018285 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { cpu.poll(); pc = 0x1018265; continue; }
  pc = 0x101828c; continue;
 }
 0x101828c => {
  { let v: u32 = cpu.r32(0x1196e54u32); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ebx).wrapping_add(cpu.eax.wrapping_mul(1))); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.and32(cpu.eax, 0xffu32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x101829d => {
  { let v: u32 = 0xffffffffu32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_010182a8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x10182a8); }
 let mut pc: u32 = 0x10182a8;
 loop { match pc {
 0x10182a8 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x1196e60u32); cpu.edx = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x10182cd; continue; }
  pc = 0x10182bb; continue;
 }
 0x10182bb => {
  pc = 0x10182f5; continue;
 }
 0x10182bd => {
  { let v: u32 = cpu.r32(0x1196e60u32); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x29u32); cpu.esi = v; }
  { cpu.sub32(cpu.ebx, cpu.ecx); }
  if (cpu.sf != cpu.of) { pc = 0x10182cf; continue; }
  pc = 0x10182cb; continue;
 }
 0x10182cb => {
  pc = 0x10182f5; continue;
 }
 0x10182cd => {
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  pc = 0x10182cf; continue;
 }
 0x10182cf => {
  { let v: u32 = cpu.r32(0x119b4c0u32); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.eax.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x10182dd); f_0110ad80(cpu); if cpu.returned_to != 0x10182dd { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { cpu.poll(); pc = 0x10182bd; continue; }
  pc = 0x10182e4; continue;
 }
 0x10182e4 => {
  { let v: u32 = cpu.r32(0x1196e58u32); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ebx).wrapping_add(cpu.eax.wrapping_mul(1))); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.and32(cpu.eax, 0xffu32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x10182f5 => {
  { let v: u32 = 0xffffffffu32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01018300(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1018300); }
 let mut pc: u32 = 0x1018300;
 loop { match pc {
 0x1018300 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.ebp, cpu.ebp); }
  if (cpu.sf == cpu.of) { pc = 0x101831d; continue; }
  pc = 0x1018316; continue;
 }
 0x1018316 => {
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  pc = 0x101832c; continue;
 }
 0x101831d => {
  { cpu.sub32(cpu.ebp, 0xffu32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x101832c; continue; }
  pc = 0x1018325; continue;
 }
 0x1018325 => {
  { let v: u32 = 0xffu32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  pc = 0x101832c; continue;
 }
 0x101832c => {
  { let v: u32 = cpu.r32(0x1196e5cu32); cpu.ecx = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x1018349; continue; }
  pc = 0x1018338; continue;
 }
 0x1018338 => {
  pc = 0x1018373; continue;
 }
 0x101833a => {
  { let v: u32 = cpu.r32(0x1196e5cu32); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x29u32); cpu.esi = v; }
  { cpu.sub32(cpu.ebx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x101834b; continue; }
  pc = 0x1018347; continue;
 }
 0x1018347 => {
  pc = 0x1018373; continue;
 }
 0x1018349 => {
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  pc = 0x101834b; continue;
 }
 0x101834b => {
  { let v: u32 = cpu.r32(0x119b4bcu32); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.eax.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1018359); f_0110ad80(cpu); if cpu.returned_to != 0x1018359 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { cpu.poll(); pc = 0x101833a; continue; }
  pc = 0x1018360; continue;
 }
 0x1018360 => {
  { let v: u32 = cpu.r32(0x1196e54u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.ebx); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esp)); Cpu::set_low8(&mut cpu.ebx, v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  pc = 0x1018375; continue;
 }
 0x1018373 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x1018375; continue;
 }
 0x1018375 => {
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x10183ee; continue; }
  pc = 0x101837f; continue;
 }
 0x101837f => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.ebp, cpu.ebp); }
  if (cpu.sf == cpu.of) { pc = 0x1018391; continue; }
  pc = 0x101838b; continue;
 }
 0x101838b => {
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  pc = 0x10183a1; continue;
 }
 0x1018391 => {
  { cpu.sub32(cpu.ebp, 0xffu32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x10183a1; continue; }
  pc = 0x1018399; continue;
 }
 0x1018399 => {
  { let v: u32 = 0xffu32; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  pc = 0x10183a1; continue;
 }
 0x10183a1 => {
  { let v: u32 = cpu.r32(0x1196e60u32); cpu.ecx = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x10183bf; continue; }
  pc = 0x10183ad; continue;
 }
 0x10183ad => {
  pc = 0x10183ea; continue;
 }
 0x10183af => {
  { let v: u32 = cpu.r32(0x1196e60u32); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x29u32); cpu.esi = v; }
  { cpu.sub32(cpu.ebx, cpu.ebp); }
  if (cpu.sf != cpu.of) { pc = 0x10183c1; continue; }
  pc = 0x10183bd; continue;
 }
 0x10183bd => {
  pc = 0x10183ea; continue;
 }
 0x10183bf => {
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  pc = 0x10183c1; continue;
 }
 0x10183c1 => {
  { let v: u32 = cpu.r32(0x119b4c0u32); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.eax.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x10183cf); f_0110ad80(cpu); if cpu.returned_to != 0x10183cf { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { cpu.poll(); pc = 0x10183af; continue; }
  pc = 0x10183d6; continue;
 }
 0x10183d6 => {
  { let v: u32 = cpu.r32(0x1196e58u32); cpu.eax = v; }
  { let v: u32 = cpu.ebx.wrapping_add(cpu.eax); cpu.ebx = v; }
  { let v: u8 = cpu.r8(0x4u32.wrapping_add(cpu.esp)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  pc = 0x10183ec; continue;
 }
 0x10183ea => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x10183ec; continue;
 }
 0x10183ec => {
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  pc = 0x10183ee; continue;
 }
 0x10183ee => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_010183f8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x10183f8); }
 let mut pc: u32 = 0x10183f8;
 loop { match pc {
 0x10183f8 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if (cpu.sf == cpu.of) { pc = 0x1018410; continue; }
  pc = 0x1018408; continue;
 }
 0x1018408 => {
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  pc = 0x1018420; continue;
 }
 0x1018410 => {
  { cpu.sub32(cpu.edx, 0xffu32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1018420; continue; }
  pc = 0x1018418; continue;
 }
 0x1018418 => {
  { let v: u32 = 0xffu32; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  pc = 0x1018420; continue;
 }
 0x1018420 => {
  { let v: u32 = cpu.r32(0x1196e5cu32); cpu.ebp = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { cpu.and32(cpu.ebp, cpu.ebp); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x101843d; continue; }
  pc = 0x101842c; continue;
 }
 0x101842c => {
  pc = 0x101846b; continue;
 }
 0x101842e => {
  { let v: u32 = cpu.r32(0x1196e5cu32); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x29u32); cpu.esi = v; }
  { cpu.sub32(cpu.ebx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x101843f; continue; }
  pc = 0x101843b; continue;
 }
 0x101843b => {
  pc = 0x101846b; continue;
 }
 0x101843d => {
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  pc = 0x101843f; continue;
 }
 0x101843f => {
  { let v: u32 = cpu.r32(0x119b4bcu32); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.eax.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x101844d); f_0110ad80(cpu); if cpu.returned_to != 0x101844d { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { cpu.poll(); pc = 0x101842e; continue; }
  pc = 0x1018454; continue;
 }
 0x1018454 => {
  { let v: u32 = cpu.r32(0x1196e54u32); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.ebx, cpu.eax); cpu.ebx = v; }
  { let v: u8 = cpu.r8(0x18u32.wrapping_add(cpu.esp)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x101846b => {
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
pub fn f_010184f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x10184f0); }
 let mut pc: u32 = 0x10184f0;
 loop { match pc {
 0x10184f0 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x1196e60u32); cpu.edx = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x1018515; continue; }
  pc = 0x1018503; continue;
 }
 0x1018503 => {
  pc = 0x1018532; continue;
 }
 0x1018505 => {
  { let v: u32 = cpu.r32(0x1196e60u32); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x29u32); cpu.esi = v; }
  { cpu.sub32(cpu.ebx, cpu.ecx); }
  if (cpu.sf != cpu.of) { pc = 0x1018517; continue; }
  pc = 0x1018513; continue;
 }
 0x1018513 => {
  pc = 0x1018532; continue;
 }
 0x1018515 => {
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  pc = 0x1018517; continue;
 }
 0x1018517 => {
  { let v: u32 = cpu.r32(0x119b4c0u32); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.eax.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1018525); f_0110ad80(cpu); if cpu.returned_to != 0x1018525 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { cpu.poll(); pc = 0x1018505; continue; }
  pc = 0x101852c; continue;
 }
 0x101852c => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1018532 => {
  { let v: u32 = 0xffffffffu32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0101853c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x101853c); }
 let mut pc: u32 = 0x101853c;
 loop { match pc {
 0x101853c => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x1196e5cu32); cpu.edx = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x1018561; continue; }
  pc = 0x101854f; continue;
 }
 0x101854f => {
  pc = 0x101857e; continue;
 }
 0x1018551 => {
  { let v: u32 = cpu.r32(0x1196e5cu32); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x29u32); cpu.esi = v; }
  { cpu.sub32(cpu.ebx, cpu.ecx); }
  if (cpu.sf != cpu.of) { pc = 0x1018563; continue; }
  pc = 0x101855f; continue;
 }
 0x101855f => {
  pc = 0x101857e; continue;
 }
 0x1018561 => {
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  pc = 0x1018563; continue;
 }
 0x1018563 => {
  { let v: u32 = cpu.r32(0x119b4bcu32); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.eax.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1018571); f_0110ad80(cpu); if cpu.returned_to != 0x1018571 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { cpu.poll(); pc = 0x1018551; continue; }
  pc = 0x1018578; continue;
 }
 0x1018578 => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x101857e => {
  { let v: u32 = 0xffffffffu32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01018588(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1018588); }
 let mut pc: u32 = 0x1018588;
 loop { match pc {
 0x1018588 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x119b4c0u32); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x1018596); f_01106d94(cpu); if cpu.returned_to != 0x1018596 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x119b4c0u32, v); }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if !cpu.zf { pc = 0x10185be; continue; }
  pc = 0x10185a9; continue;
 }
 0x10185a9 => {
  { let v: u32 = cpu.r32(0x119b4bcu32); cpu.esi = v; }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x10185b5); f_01106d94(cpu); if cpu.returned_to != 0x10185b5 { return; }
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x119b4bcu32, v); }
  pc = 0x10185be; continue;
 }
 0x10185be => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_010185c4(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x10185c4); } r_010185c4(cpu, 0x10185c4); }
pub fn f_0101870f(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x101870f); } r_010185c4(cpu, 0x101870f); }
fn r_010185c4(cpu: &mut Cpu, start: u32) {
 let mut pc: u32 = start;
 loop { match pc {
 0x10185c4 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x434u32); cpu.esp = v; }
  { cpu.sub32(cpu.r32(0x1196e60u32), 0x0u32); }
  if cpu.zf { pc = 0x101867c; continue; }
  pc = 0x10185db; continue;
 }
 0x10185db => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x1196fccu32); cpu.ebx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x10185e9); f_010cf70c(cpu); if cpu.returned_to != 0x10185e9 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = 0x1f0u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = 0x248u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1018601); f_010cf7fc(cpu); if cpu.returned_to != 0x1018601 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x2acu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1018614); f_010cfbc8(cpu); if cpu.returned_to != 0x1018614 { return; }
  { let v: u32 = cpu.r32(0x1196e60u32); cpu.edx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edx.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 3u32); cpu.eax = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = cpu.eax.wrapping_add(cpu.edx); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1018633); f_01106bbc(cpu); if cpu.returned_to != 0x1018633 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x2a8u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x119b4c0u32, v); }
  cpu.push(0x101864b); f_010cfbc8(cpu); if cpu.returned_to != 0x101864b { return; }
  { let v: u32 = cpu.r32(0x1196e60u32); cpu.edx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edx.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 3u32); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.edx); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x119b4c0u32); cpu.edi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1018670); f_010cf7fc(cpu); if cpu.returned_to != 0x1018670 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1018679); f_010cf7b0(cpu); if cpu.returned_to != 0x1018679 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x101867c; continue;
 }
 0x101867c => {
  { let v: u32 = cpu.r32(0x448u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  { cpu.and32(cpu.ebp, cpu.ebp); }
  if !cpu.zf { pc = 0x1018732; continue; }
  pc = 0x101868b; continue;
 }
 0x101868b => {
  { cpu.sub32(cpu.r32(0x1196e5cu32), 0x0u32); }
  if cpu.zf { pc = 0x1018732; continue; }
  pc = 0x1018698; continue;
 }
 0x1018698 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1196ebcu32; cpu.push(v); }
  cpu.push(0x10186a4); f_010cf70c(cpu); if cpu.returned_to != 0x10186a4 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = 0x244u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x10186b9); f_010cf7fc(cpu); if cpu.returned_to != 0x10186b9 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.r32(0xb8u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x10186cb); f_010cfbc8(cpu); if cpu.returned_to != 0x10186cb { return; }
  { let v: u32 = cpu.r32(0x1196e5cu32); cpu.edx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edx.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 3u32); cpu.eax = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.eax.wrapping_add(cpu.edx); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x10186e9); f_01106bbc(cpu); if cpu.returned_to != 0x10186e9 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0xb4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x119b4bcu32, v); }
  cpu.push(0x1018701); f_010cfbc8(cpu); if cpu.returned_to != 0x1018701 { return; }
  { let v: u32 = cpu.r32(0x1196e5cu32); cpu.edx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edx.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 3u32); cpu.eax = v; }
  pc = 0x1018713; continue;
 }
 0x101870f => {
  { let v: u8 = cpu.rol8((cpu.ecx as u8), 1u32); Cpu::set_low8(&mut cpu.ecx, v); }
  if { cpu.ecx = cpu.ecx.wrapping_sub(1); cpu.ecx != 0 && !cpu.zf } { pc = 0x1018716; continue; }
  pc = 0x1018713; continue;
 }
 0x1018713 => {
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x1018716; continue;
 }
 0x1018716 => {
  { let v: u32 = cpu.eax.wrapping_add(cpu.edx); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x119b4bcu32); cpu.esi = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1018726); f_010cf7fc(cpu); if cpu.returned_to != 0x1018726 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x101872f); f_010cf7b0(cpu); if cpu.returned_to != 0x101872f { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x1018732; continue;
 }
 0x1018732 => {
  { let v: u32 = cpu.add32(cpu.esp, 0x434u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01018740(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1018740); }
 let mut pc: u32 = 0x1018740;
 loop { match pc {
 0x1018740 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  pc = 0x101874d; continue;
 }
 0x101874d => {
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x101875f; continue; }
  pc = 0x1018755; continue;
 }
 0x1018755 => {
  pc = 0x1018768; continue;
 }
 0x1018757 => {
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { cpu.sub32(cpu.ebx, cpu.edi); }
  if (cpu.sf != cpu.of) { pc = 0x101876c; continue; }
  pc = 0x101875f; continue;
 }
 0x101875f => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { cpu.poll(); pc = 0x101874d; continue; }
  pc = 0x1018763; continue;
 }
 0x1018763 => {
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1018768 => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  pc = 0x101876c; continue;
 }
 0x101876c => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ebx.wrapping_mul(4)); cpu.ecx = v; }
  { cpu.sub32(cpu.edx, cpu.r32(0x4u32.wrapping_add(cpu.eax))); }
  if (cpu.zf || cpu.sf != cpu.of) { cpu.poll(); pc = 0x1018757; continue; }
  pc = 0x101877a; continue;
 }
 0x101877a => {
  { let v: u32 = cpu.edx; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.ebp.wrapping_mul(1)); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x1u32; cpu.esi = v; }
  cpu.poll(); pc = 0x1018757; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01018798(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1018798); }
 let mut pc: u32 = 0x1018798;
 loop { match pc {
 0x1018798 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  pc = 0x10187a5; continue;
 }
 0x10187a5 => {
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x10187b7; continue; }
  pc = 0x10187ad; continue;
 }
 0x10187ad => {
  pc = 0x10187c0; continue;
 }
 0x10187af => {
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { cpu.sub32(cpu.ebx, cpu.edi); }
  if (cpu.sf != cpu.of) { pc = 0x10187c4; continue; }
  pc = 0x10187b7; continue;
 }
 0x10187b7 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { cpu.poll(); pc = 0x10187a5; continue; }
  pc = 0x10187bb; continue;
 }
 0x10187bb => {
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x10187c0 => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  pc = 0x10187c4; continue;
 }
 0x10187c4 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ebx.wrapping_mul(4)); cpu.ecx = v; }
  { cpu.sub32(cpu.edx, cpu.r32(0x4u32.wrapping_add(cpu.eax))); }
  if (cpu.sf == cpu.of) { cpu.poll(); pc = 0x10187af; continue; }
  pc = 0x10187d2; continue;
 }
 0x10187d2 => {
  { let v: u32 = cpu.edx; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.ebp.wrapping_mul(1)); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x1u32; cpu.esi = v; }
  cpu.poll(); pc = 0x10187af; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_010187f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x10187f0); }
 let mut pc: u32 = 0x10187f0;
 loop { match pc {
 0x10187f0 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, 0x3e8u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1018807; continue; }
  pc = 0x1018802; continue;
 }
 0x1018802 => {
  { let v: u32 = 0x3e8u32; cpu.eax = v; }
  pc = 0x1018807; continue;
 }
 0x1018807 => {
  { let v: u32 = 0x640000u32; cpu.ebx = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 16u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 16u32); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.edx, 16u32); cpu.edx = v; }
  { let v = cpu.ebx; cpu.idiv32(v); }
  { let v: u32 = 0x1u32; cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x117bb68u32, v); }
  { let v: u32 = cpu.edx; cpu.w32(0x117bb6cu32, v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01018830(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1018830); }
 let mut pc: u32 = 0x1018830;
 loop { match pc {
 0x1018830 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x18u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  pc = 0x1018851; continue;
 }
 0x101883f => {
  { let v: u32 = cpu.ebx.wrapping_add(0x3u32); cpu.ebx = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x3u32); cpu.esi = v; }
  { cpu.sub32(cpu.ebx, 0x300u32); }
  if (cpu.sf == cpu.of) { pc = 0x1018920; continue; }
  pc = 0x1018851; continue;
 }
 0x1018851 => {
  { cpu.sub32(cpu.r32(0x117bb6cu32), 0x0u32); }
  if !cpu.zf { pc = 0x101887a; continue; }
  pc = 0x101885a; continue;
 }
 0x101885a => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); Cpu::set_low8(&mut cpu.eax, v); }
  { cpu.sub8((cpu.eax as u8), cpu.r8(0x1198878u32.wrapping_add(cpu.ebx))); }
  if !cpu.zf { pc = 0x101887a; continue; }
  pc = 0x1018864; continue;
 }
 0x1018864 => {
  { let v: u8 = cpu.r8(0x1198879u32.wrapping_add(cpu.ebx)); Cpu::set_low8(&mut cpu.edx, v); }
  { cpu.sub8((cpu.edx as u8), cpu.r8(0x1u32.wrapping_add(cpu.esi))); }
  if !cpu.zf { pc = 0x101887a; continue; }
  pc = 0x101886f; continue;
 }
 0x101886f => {
  { let v: u8 = cpu.r8(0x119887au32.wrapping_add(cpu.ebx)); Cpu::set_high8(&mut cpu.edx, v); }
  { cpu.sub8(((cpu.edx >> 8) as u8), cpu.r8(0x2u32.wrapping_add(cpu.esi))); }
  if cpu.zf { cpu.poll(); pc = 0x101883f; continue; }
  pc = 0x101887a; continue;
 }
 0x101887a => {
  { let v: u32 = 0x8u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x8u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x8u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x2u32.wrapping_add(cpu.esi)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.esi)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x101889f); f_0110ae5f(cpu); if cpu.returned_to != 0x101889f { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x18u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x117bb68u32); cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 16u32); cpu.eax = v; }
  { let v = cpu.edx; cpu.imul32(v); }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.edx, 0xffu32); }
  if (cpu.cf || cpu.zf) { pc = 0x10188c5; continue; }
  pc = 0x10188bd; continue;
 }
 0x10188bd => {
  { let v: u32 = 0xffu32; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  pc = 0x10188c5; continue;
 }
 0x10188c5 => {
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x14u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x10188e8); f_0110afeb(cpu); if cpu.returned_to != 0x10188e8 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x18u32); cpu.esp = v; }
  { let v: u8 = cpu.r8(0xcu32.wrapping_add(cpu.esp)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x1198878u32.wrapping_add(cpu.ebx), v); }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x1198578u32.wrapping_add(cpu.ebx), v); }
  { let v: u8 = cpu.r8(0x10u32.wrapping_add(cpu.esp)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x1198879u32.wrapping_add(cpu.ebx), v); }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x1198579u32.wrapping_add(cpu.ebx), v); }
  { let v: u8 = cpu.r8(0x14u32.wrapping_add(cpu.esp)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x119887au32.wrapping_add(cpu.ebx), v); }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x119857au32.wrapping_add(cpu.ebx), v); }
  cpu.poll(); pc = 0x101883f; continue;
 }
 0x1018920 => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = 0x1198578u32; cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x117bb6cu32, v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x18u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01018b2b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1018b2b); }
 let mut pc: u32 = 0x1018b2b;
 loop { match pc {
 0x1018b2a => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { cpu.sub8((cpu.eax as u8), 0x0u8); }
  if cpu.zf { pc = 0x1018b42; continue; }
  pc = 0x1018b32; continue;
 }
 0x1018b2b => {
  { cpu.push(cpu.segments[0] as u32); }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { cpu.sub8((cpu.eax as u8), 0x0u8); }
  if cpu.zf { pc = 0x1018b42; continue; }
  pc = 0x1018b32; continue;
 }
 0x1018b32 => {
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.esi)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.esi.wrapping_add(0x2u32); cpu.esi = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x1u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x2u32); cpu.edi = v; }
  { cpu.sub8((cpu.eax as u8), 0x0u8); }
  if !cpu.zf { cpu.poll(); pc = 0x1018b2a; continue; }
  pc = 0x1018b42; continue;
 }
 0x1018b42 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.esp; cpu.edi = v; }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.esp; cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.ecx); cpu.eax = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0x5cu8); }
  if !cpu.zf { pc = 0x1018b5c; continue; }
  pc = 0x1018b58; continue;
 }
 0x1018b58 => {
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x1018b5b; continue;
 }
 0x1018b5b => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  pc = 0x1018b5c; continue;
 }
 0x1018b5c => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0x5cu8); }
  if cpu.zf { pc = 0x1018b67; continue; }
  pc = 0x1018b61; continue;
 }
 0x1018b61 => {
  { let v: u32 = cpu.esp; cpu.edx = v; }
  { cpu.sub32(cpu.eax, cpu.edx); }
  if (!cpu.cf && !cpu.zf) { cpu.poll(); pc = 0x1018b5b; continue; }
  pc = 0x1018b67; continue;
 }
 0x1018b67 => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0x5cu8); }
  if !cpu.zf { pc = 0x1018b70; continue; }
  pc = 0x1018b6c; continue;
 }
 0x1018b6c => {
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  pc = 0x1018b70; continue;
 }
 0x1018b70 => {
  { let v: u32 = cpu.add32(cpu.esp, 0x12cu32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01018b7c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1018b7c); }
 let mut pc: u32 = 0x1018b7c;
 loop { match pc {
 0x1018b7c => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x7e4u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x7f8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0x0u8); }
  if cpu.zf { pc = 0x1018bb2; continue; }
  pc = 0x1018b92; continue;
 }
 0x1018b92 => {
  { let v: u32 = cpu.r32(0x7fcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0x0u8); }
  if cpu.zf { pc = 0x1018bb2; continue; }
  pc = 0x1018b9e; continue;
 }
 0x1018b9e => {
  { let v: u32 = cpu.r32(0x7f8u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x1018bab); f_010cf910(cpu); if cpu.returned_to != 0x1018bab { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1018bb9; continue; }
  pc = 0x1018bb2; continue;
 }
 0x1018bb2 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x1018e22; continue;
 }
 0x1018bb9 => {
  { let v: u32 = cpu.r32(0x7f8u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = 0x3e8u32.wrapping_add(cpu.esp); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x7f8u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v = cpu.edi; cpu.push(v); }
  pc = 0x1018bcf; continue;
 }
 0x1018bcf => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { cpu.sub8((cpu.eax as u8), 0x0u8); }
  if cpu.zf { pc = 0x1018be7; continue; }
  pc = 0x1018bd7; continue;
 }
 0x1018bd7 => {
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.esi)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.esi.wrapping_add(0x2u32); cpu.esi = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x1u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x2u32); cpu.edi = v; }
  { cpu.sub8((cpu.eax as u8), 0x0u8); }
  if !cpu.zf { cpu.poll(); pc = 0x1018bcf; continue; }
  pc = 0x1018be7; continue;
 }
 0x1018be7 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u8 = cpu.r8(0x3e8u32.wrapping_add(cpu.esp)); Cpu::set_low8(&mut cpu.ecx, v); }
  { let v: u32 = 0x3e8u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x1018c22; continue; }
  pc = 0x1018bfa; continue;
 }
 0x1018bfa => {
  { let v: u8 = ((cpu.edx >> 8) as u8) ^ ((cpu.edx >> 8) as u8); Cpu::set_high8(&mut cpu.edx, v); }
  pc = 0x1018bfc; continue;
 }
 0x1018bfc => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); Cpu::set_low8(&mut cpu.edx, v); }
  { let v: u8 = cpu.inc8((cpu.edx as u8)); Cpu::set_low8(&mut cpu.edx, v); }
  { let v: u32 = (cpu.edx as u8) as u32; cpu.esi = v; }
  { cpu.and8(cpu.r8(0x117b57cu32.wrapping_add(cpu.esi)), 0x2u8); }
  if cpu.zf { pc = 0x1018c0f; continue; }
  pc = 0x1018c0c; continue;
 }
 0x1018c0c => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  cpu.poll(); pc = 0x1018bfc; continue;
 }
 0x1018c0f => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); Cpu::set_low8(&mut cpu.edx, v); }
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u8 = ((cpu.edx >> 8) as u8); cpu.w8(0x1u32.wrapping_add(cpu.ebx), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); Cpu::set_low8(&mut cpu.edx, v); }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { cpu.sub8(((cpu.edx >> 8) as u8), (cpu.edx as u8)); }
  if cpu.zf { pc = 0x1018c1e; continue; }
  pc = 0x1018c1d; continue;
 }
 0x1018c1d => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  pc = 0x1018c1e; continue;
 }
 0x1018c1e => {
  { cpu.sub8(((cpu.edx >> 8) as u8), cpu.r8(0x0u32.wrapping_add(cpu.eax))); }
  if !cpu.zf { cpu.poll(); pc = 0x1018bfc; continue; }
  pc = 0x1018c22; continue;
 }
 0x1018c22 => {
  { let v: u32 = cpu.r32(0x7fcu32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.esp; cpu.edi = v; }
  { let v: u32 = cpu.r32(0x7fcu32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v = cpu.edi; cpu.push(v); }
  pc = 0x1018c33; continue;
 }
 0x1018c33 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { cpu.sub8((cpu.eax as u8), 0x0u8); }
  if cpu.zf { pc = 0x1018c4b; continue; }
  pc = 0x1018c3b; continue;
 }
 0x1018c3b => {
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.esi)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.esi.wrapping_add(0x2u32); cpu.esi = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x1u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x2u32); cpu.edi = v; }
  { cpu.sub8((cpu.eax as u8), 0x0u8); }
  if !cpu.zf { cpu.poll(); pc = 0x1018c33; continue; }
  pc = 0x1018c4b; continue;
 }
 0x1018c4b => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esp)); Cpu::set_high8(&mut cpu.ecx, v); }
  { let v: u32 = cpu.esp; cpu.eax = v; }
  { cpu.and8(((cpu.ecx >> 8) as u8), ((cpu.ecx >> 8) as u8)); }
  if cpu.zf { pc = 0x1018c7d; continue; }
  pc = 0x1018c55; continue;
 }
 0x1018c55 => {
  { let v: u8 = ((cpu.edx >> 8) as u8) ^ ((cpu.edx >> 8) as u8); Cpu::set_high8(&mut cpu.edx, v); }
  pc = 0x1018c57; continue;
 }
 0x1018c57 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); Cpu::set_low8(&mut cpu.edx, v); }
  { let v: u8 = cpu.inc8((cpu.edx as u8)); Cpu::set_low8(&mut cpu.edx, v); }
  { let v: u32 = (cpu.edx as u8) as u32; cpu.esi = v; }
  { cpu.and8(cpu.r8(0x117b57cu32.wrapping_add(cpu.esi)), 0x2u8); }
  if cpu.zf { pc = 0x1018c6a; continue; }
  pc = 0x1018c67; continue;
 }
 0x1018c67 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  cpu.poll(); pc = 0x1018c57; continue;
 }
 0x1018c6a => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); Cpu::set_low8(&mut cpu.edx, v); }
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u8 = ((cpu.edx >> 8) as u8); cpu.w8(0x1u32.wrapping_add(cpu.ebx), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); Cpu::set_low8(&mut cpu.ecx, v); }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { cpu.sub8(((cpu.edx >> 8) as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x1018c79; continue; }
  pc = 0x1018c78; continue;
 }
 0x1018c78 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  pc = 0x1018c79; continue;
 }
 0x1018c79 => {
  { cpu.sub8(((cpu.edx >> 8) as u8), cpu.r8(0x0u32.wrapping_add(cpu.eax))); }
  if !cpu.zf { cpu.poll(); pc = 0x1018c57; continue; }
  pc = 0x1018c7d; continue;
 }
 0x1018c7d => {
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0xffffu32; cpu.push(v); }
  cpu.push(0x1018c89); f_01106bbc(cpu); if cpu.returned_to != 0x1018c89 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x7fcu32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ebp = v; }
  cpu.push(0x1018c9d); f_010cf70c(cpu); if cpu.returned_to != 0x1018c9d { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = 0x2u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x800u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x7d8u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x1018cb6); f_010cf70c(cpu); if cpu.returned_to != 0x1018cb6 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x7d0u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x7d8u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x1018ccd); f_010cfb4c(cpu); if cpu.returned_to != 0x1018ccd { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1018d5a; continue; }
  pc = 0x1018cdc; continue;
 }
 0x1018cdc => {
  { let v: u32 = cpu.ebx; cpu.w32(0x7d8u32.wrapping_add(cpu.esp), v); }
  { let v: u16 = (cpu.esi as u16) ^ 0x1u16; Cpu::set_low16(&mut cpu.esi, v); }
  { cpu.sub32(cpu.ebx, 0xffffu32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1018cf6; continue; }
  pc = 0x1018cef; continue;
 }
 0x1018cef => {
  { let v: u32 = 0xffffu32; cpu.eax = v; }
  pc = 0x1018cf8; continue;
 }
 0x1018cf6 => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  pc = 0x1018cf8; continue;
 }
 0x1018cf8 => {
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.ebx.wrapping_sub(cpu.eax); cpu.ebx = v; }
  { cpu.sub8(cpu.r8(0x11923d6u32), 0x0u8); }
  if cpu.zf { pc = 0x1018d32; continue; }
  pc = 0x1018d05; continue;
 }
 0x1018d05 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x1018d18; continue; }
  pc = 0x1018d09; continue;
 }
 0x1018d09 => {
  { let v = 0x7fu32; cpu.push(v); }
  { let v = 0x8u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x1170194u32; cpu.push(v); }
  pc = 0x1018d23; continue;
 }
 0x1018d18 => {
  { let v = 0x7fu32; cpu.push(v); }
  { let v = 0x8u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x1170196u32; cpu.push(v); }
  pc = 0x1018d23; continue;
 }
 0x1018d23 => {
  { let v: u32 = cpu.r32(0x11923ecu32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x1279a94u32); cpu.push(0x1018d2f); cpu.call(t); if cpu.returned_to != 0x1018d2f { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x18u32); cpu.esp = v; }
  pc = 0x1018d32; continue;
 }
 0x1018d32 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.r32(0x7d8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1018d41); f_010cf7fc(cpu); if cpu.returned_to != 0x1018d41 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.r32(0x7dcu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x1018d53); f_010cf840(cpu); if cpu.returned_to != 0x1018d53 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if !cpu.zf { cpu.poll(); pc = 0x1018cdc; continue; }
  pc = 0x1018d5a; continue;
 }
 0x1018d5a => {
  { let v: u32 = cpu.r32(0x7d0u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1018d67); f_010cf7b0(cpu); if cpu.returned_to != 0x1018d67 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x7d4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x1018d77); f_010cf7b0(cpu); if cpu.returned_to != 0x1018d77 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v = cpu.ebp; cpu.push(v); }
  cpu.push(0x1018d80); f_01106d94(cpu); if cpu.returned_to != 0x1018d80 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = 0x7d0u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x800u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1018d9a); f_0110b20d(cpu); if cpu.returned_to != 0x1018d9a { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x7d4u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x804u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1018db4); f_0110b20d(cpu); if cpu.returned_to != 0x1018db4 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x7e0u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x7e0u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x7d8u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  { let v = cpu.ebp; cpu.push(v); }
  cpu.push(0x1018dd4); f_0110b22c(cpu); if cpu.returned_to != 0x1018dd4 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u16 = cpu.r16(0x7e0u32.wrapping_add(cpu.esp)); Cpu::set_low16(&mut cpu.eax, v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u16 = cpu.r16(0x7e0u32.wrapping_add(cpu.esp)); Cpu::set_low16(&mut cpu.eax, v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x7dcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1018dfa); f_0110b25c(cpu); if cpu.returned_to != 0x1018dfa { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x7d0u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x1018e0a); f_0110b1e6(cpu); if cpu.returned_to != 0x1018e0a { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x7d4u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1018e1a); f_0110b1e6(cpu); if cpu.returned_to != 0x1018e1a { return; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x1018e22; continue;
 }
 0x1018e22 => {
  { let v: u32 = cpu.add32(cpu.esp, 0x7e4u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01018e30(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1018e30); }
 let mut pc: u32 = 0x1018e30;
 loop { match pc {
 0x1018e30 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  cpu.push(0x1018e39); f_0110a881(cpu); if cpu.returned_to != 0x1018e39 { return; }
  { let v: u8 = cpu.r8(0x11923e4u32); Cpu::set_low8(&mut cpu.eax, v); }
  { cpu.sub8((cpu.eax as u8), 0x1u8); }
  if cpu.cf { pc = 0x1018fab; continue; }
  pc = 0x1018e46; continue;
 }
 0x1018e46 => {
  if (cpu.cf || cpu.zf) { pc = 0x1018f10; continue; }
  pc = 0x1018e4c; continue;
 }
 0x1018e4c => {
  { cpu.sub8((cpu.eax as u8), 0x2u8); }
  if cpu.zf { pc = 0x1018ee7; continue; }
  pc = 0x1018e54; continue;
 }
 0x1018e54 => {
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1018e59 => {
  { let v: u32 = 0xa0000u32; cpu.eax = v; }
  { let v = 0x13u32; cpu.push(v); }
  { let v: u32 = 0xc8u32; cpu.esi = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x118554cu32, v); }
  { let v: u32 = cpu.edx; cpu.w32(0x11865b4u32, v); }
  cpu.push(0x1018e79); f_0110a23b(cpu); if cpu.returned_to != 0x1018e79 { return; }
  { let v: u32 = 0x140u32; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x1192404u32); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x11923e8u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0x1279afcu32, v); }
  { let v = 0x1192518u32; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x1279af8u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x11923ecu32, v); }
  { let v: u8 = ((cpu.ebx >> 8) as u8) ^ ((cpu.ebx >> 8) as u8); Cpu::set_high8(&mut cpu.ebx, v); }
  { let v: u32 = cpu.r32(0x1192408u32); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x11921d4u32); Cpu::set_low8(&mut cpu.ecx, v); }
  { let v: u8 = ((cpu.ebx >> 8) as u8); cpu.w8(0x11923e4u32, v); }
  { let v: u8 = (cpu.ecx as u8) | 0x10u8; Cpu::set_low8(&mut cpu.ecx, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x11923f0u32, v); }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x11921d4u32, v); }
  cpu.push(0x1018ec8); f_01063688(cpu); if cpu.returned_to != 0x1018ec8 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  cpu.push(0x1018ed0); f_01108449(cpu); if cpu.returned_to != 0x1018ed0 { return; }
  { cpu.sub8(cpu.r8(0x11923d6u32), 0x0u8); }
  if cpu.zf { pc = 0x1018fb3; continue; }
  pc = 0x1018edd; continue;
 }
 0x1018edd => {
  cpu.push(0x1018ee2); f_011091ff(cpu); if cpu.returned_to != 0x1018ee2 { return; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1018ee7 => {
  { let v: u32 = 0xa0000u32; cpu.w32(0x118554cu32, v); }
  cpu.push(0x1018ef6); f_010170cc(cpu); if cpu.returned_to != 0x1018ef6 { return; }
  { cpu.sub8(cpu.r8(0x117b86cu32), 0x0u8); }
  if !cpu.zf { pc = 0x1018f10; continue; }
  pc = 0x1018eff; continue;
 }
 0x1018eff => {
  { let v = 0x100u32; cpu.push(v); }
  cpu.push(0x1018f09); f_0110a23b(cpu); if cpu.returned_to != 0x1018f09 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1018f1a; continue; }
  pc = 0x1018f10; continue;
 }
 0x1018f10 => {
  cpu.push(0x1018f15); f_010170cc(cpu); if cpu.returned_to != 0x1018f15 { return; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1018f1a => {
  { let v: u32 = 0x280u32; cpu.ebx = v; }
  { let v: u32 = 0x190u32; cpu.ecx = v; }
  { let v: u8 = 0x2u8; Cpu::set_low8(&mut cpu.edx, v); }
  { let v = 0x100u32; cpu.push(v); }
  { let v: u32 = 0x27fu32; cpu.edi = v; }
  { let v: u32 = 0x18fu32; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x11923fcu32); cpu.eax = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x1279af8u32, v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x1279afcu32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x11923ecu32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0x11923e8u32, v); }
  { let v: u32 = cpu.r32(0x1192400u32); cpu.eax = v; }
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x11923e4u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x11923f0u32, v); }
  cpu.push(0x1018f68); f_0110a23b(cpu); if cpu.returned_to != 0x1018f68 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u8 = cpu.r8(0x11921d4u32); Cpu::set_high8(&mut cpu.edx, v); }
  { let v: u32 = cpu.edi; cpu.w32(0x119b4b4u32, v); }
  { let v = 0x1192518u32; cpu.push(v); }
  { let v: u8 = ((cpu.edx >> 8) as u8) | 0x10u8; Cpu::set_high8(&mut cpu.edx, v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x119b4b8u32, v); }
  { let v: u8 = ((cpu.edx >> 8) as u8); cpu.w8(0x11921d4u32, v); }
  cpu.push(0x1018f90); f_01063688(cpu); if cpu.returned_to != 0x1018f90 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  cpu.push(0x1018f98); f_01108449(cpu); if cpu.returned_to != 0x1018f98 { return; }
  { cpu.sub8(cpu.r8(0x11923d6u32), 0x0u8); }
  if cpu.zf { pc = 0x1018fb3; continue; }
  pc = 0x1018fa1; continue;
 }
 0x1018fa1 => {
  cpu.push(0x1018fa6); f_011091ff(cpu); if cpu.returned_to != 0x1018fa6 { return; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1018fab => {
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if cpu.zf { cpu.poll(); pc = 0x1018e59; continue; }
  pc = 0x1018fb3; continue;
 }
 0x1018fb3 => {
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01018fb8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1018fb8); }
 let mut pc: u32 = 0x1018fb8;
 loop { match pc {
 0x1018fb8 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.esp.wrapping_sub(0xc8u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xd8u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0xdcu32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  pc = 0x1018fd1; continue;
 }
 0x1018fd1 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x1170198u32; cpu.push(v); }
  { let v: u32 = 0x10u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1018fe3); f_01107134(cpu); if cpu.returned_to != 0x1018fe3 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  { let v: u32 = cpu.esp; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  cpu.push(0x1018fef); f_010cf910(cpu); if cpu.returned_to != 0x1018fef { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1018ffe; continue; }
  pc = 0x1018ff6; continue;
 }
 0x1018ff6 => {
  { cpu.sub32(cpu.ebx, 0x100u32); }
  if (cpu.sf != cpu.of) { cpu.poll(); pc = 0x1018fd1; continue; }
  pc = 0x1018ffe; continue;
 }
 0x1018ffe => {
  { let v: u32 = cpu.esp; cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  pc = 0x1019001; continue;
 }
 0x1019001 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { cpu.sub8((cpu.eax as u8), 0x0u8); }
  if cpu.zf { pc = 0x1019019; continue; }
  pc = 0x1019009; continue;
 }
 0x1019009 => {
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.esi)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.esi.wrapping_add(0x2u32); cpu.esi = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x1u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.edi.wrapping_add(0x2u32); cpu.edi = v; }
  { cpu.sub8((cpu.eax as u8), 0x0u8); }
  if !cpu.zf { cpu.poll(); pc = 0x1019001; continue; }
  pc = 0x1019019; continue;
 }
 0x1019019 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0xc8u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  {  }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01019028(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1019028); }
 let mut pc: u32 = 0x1019028;
 loop { match pc {
 0x1019028 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x4010u32); cpu.esp = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x3cu32; cpu.push(v); }
  { let v: u32 = 0x4008u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1019042); f_01106998(cpu); if cpu.returned_to != 0x1019042 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x4024u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  cpu.push(0x1019056); f_010cf70c(cpu); if cpu.returned_to != 0x1019056 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  pc = 0x101905d; continue;
 }
 0x101905d => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1019065); f_010cfbc8(cpu); if cpu.returned_to != 0x1019065 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x4u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  cpu.push(0x1019076); f_010cf7fc(cpu); if cpu.returned_to != 0x1019076 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.sub32(cpu.esi, 0xau32); }
  if (cpu.sf != cpu.of) { cpu.poll(); pc = 0x101905d; continue; }
  pc = 0x101907e; continue;
 }
 0x101907e => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = 0x4008u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x780u32; cpu.edi = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  cpu.push(0x1019096); f_01106ab7(cpu); if cpu.returned_to != 0x1019096 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x1019099; continue;
 }
 0x1019099 => {
  { let v = 0x4000u32; cpu.push(v); }
  { let v: u32 = 0x4u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  cpu.push(0x10190aa); f_010cf7fc(cpu); if cpu.returned_to != 0x10190aa { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.sub32(cpu.esi, 0x78u32); }
  if (cpu.sf != cpu.of) { cpu.poll(); pc = 0x1019099; continue; }
  pc = 0x10190b2; continue;
 }
 0x10190b2 => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x10190b8); f_010cf7b0(cpu); if cpu.returned_to != 0x10190b8 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = 0x4000u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x10190c8); f_01106a55(cpu); if cpu.returned_to != 0x10190c8 { return; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 4u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.edi); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 2u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.sar32(cpu.edx, 31u32); cpu.edx = v; }
  { let v = cpu.ebx; cpu.idiv32(v); }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = 0x4004u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x10190ef); f_011069e7(cpu); if cpu.returned_to != 0x10190ef { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x4010u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01019138(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1019138); }
 let mut pc: u32 = 0x1019138;
 loop { match pc {
 0x1019138 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if !cpu.zf { pc = 0x1019153; continue; }
  pc = 0x101914c; continue;
 }
 0x101914c => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1019153 => {
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { cpu.sub32(cpu.ebx, 0x2800u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x10191c8; continue; }
  pc = 0x101915d; continue;
 }
 0x101915d => {
  { let v: u8 = cpu.r8(0x11923d6u32); Cpu::set_high8(&mut cpu.eax, v); }
  { let v: u16 = (cpu.esi as u16) ^ 0x1u16; Cpu::set_low16(&mut cpu.esi, v); }
  { cpu.and8(((cpu.eax >> 8) as u8), ((cpu.eax >> 8) as u8)); }
  if cpu.zf { pc = 0x1019198; continue; }
  pc = 0x101916b; continue;
 }
 0x101916b => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x101917e; continue; }
  pc = 0x101916f; continue;
 }
 0x101916f => {
  { let v = 0x7fu32; cpu.push(v); }
  { let v = 0x8u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x11701a4u32; cpu.push(v); }
  pc = 0x1019189; continue;
 }
 0x101917e => {
  { let v = 0x7fu32; cpu.push(v); }
  { let v = 0x8u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x11701a6u32; cpu.push(v); }
  pc = 0x1019189; continue;
 }
 0x1019189 => {
  { let v: u32 = cpu.r32(0x11923ecu32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x1279a94u32); cpu.push(0x1019195); cpu.call(t); if cpu.returned_to != 0x1019195 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x18u32); cpu.esp = v; }
  pc = 0x1019198; continue;
 }
 0x1019198 => {
  { let v = 0x2800u32; cpu.push(v); }
  { let v = 0x1198ca4u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x10191a8); f_010cf7fc(cpu); if cpu.returned_to != 0x10191a8 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1198ca4u32; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.ebx.wrapping_sub(0x2800u32); cpu.ebx = v; }
  cpu.push(0x10191bd); f_010cf840(cpu); if cpu.returned_to != 0x10191bd { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.sub32(cpu.ebx, 0x2800u32); }
  if (!cpu.zf && cpu.sf == cpu.of) { cpu.poll(); pc = 0x101915d; continue; }
  pc = 0x10191c8; continue;
 }
 0x10191c8 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x1198ca4u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x10191d4); f_010cf7fc(cpu); if cpu.returned_to != 0x10191d4 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1198ca4u32; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  cpu.push(0x10191e3); f_010cf840(cpu); if cpu.returned_to != 0x10191e3 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.sub32(cpu.ebx, cpu.eax); cpu.ebx = v; }
  { let v: u8 = (cpu.zf) as u8; Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.and32(cpu.eax, 0xffu32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_010192c8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x10192c8); }
 let mut pc: u32 = 0x10192c8;
 loop { match pc {
 0x10192c8 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x119b4a4u32); cpu.edx = v; }
  { let v: u8 = cpu.r8(0x14u32.wrapping_add(cpu.esp)); Cpu::set_low8(&mut cpu.ebx, v); }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.ebx, 9u32); cpu.ebx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x119b4a4u32, v); }
  { let v: u32 = 0x10000u32; cpu.edx = v; }
  { let v: u32 = cpu.ebx.wrapping_sub(0x10000u32); cpu.ebx = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.ebx); cpu.edx = v; }
  { let v: u32 = 0x10000u32.wrapping_add(cpu.ebx); cpu.ecx = v; }
  { let v: u32 = cpu.r8(0x10u32.wrapping_add(cpu.esp)) as u32; cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x119b4c4u32.wrapping_add(cpu.edi.wrapping_mul(4))); cpu.edi = v; }
  { let v = cpu.edx; cpu.imul32(v); }
  { let v: u32 = cpu.shrd32(cpu.eax, cpu.edx, 16u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.ebx; cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v = cpu.edx; cpu.imul32(v); }
  { let v: u32 = cpu.shrd32(cpu.eax, cpu.edx, 16u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.sar32(cpu.edx, 31u32); cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 1u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.edi; cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v = cpu.edx; cpu.imul32(v); }
  { let v: u32 = cpu.shrd32(cpu.eax, cpu.edx, 16u32); cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.edx, 8u32); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.ebx); cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 16u32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0101933c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x101933c); }
 let mut pc: u32 = 0x101933c;
 loop { match pc {
 0x101933c => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { cpu.sub32(cpu.edx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x101937f; continue; }
  pc = 0x101934d; continue;
 }
 0x101934d => {
  { let v: u32 = cpu.eax.wrapping_sub(cpu.ebx); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.edx); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x1019357; continue; }
  pc = 0x1019353; continue;
 }
 0x1019353 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1019357 => {
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.ebx.wrapping_sub(cpu.edx); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.edx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.shl32(cpu.edx, 8u32); cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.ebx); cpu.eax = v; }
  { let v: u32 = cpu.neg32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.edx, 31u32); cpu.edx = v; }
  { let v = cpu.ebx; cpu.idiv32(v); }
  { cpu.sub32(cpu.eax, 0xffffff00u32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x10193a7; continue; }
  pc = 0x1019378; continue;
 }
 0x1019378 => {
  { let v: u32 = 0xffffff01u32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x101937f => {
  { let v: u32 = cpu.eax.wrapping_add(cpu.ebx); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.edx); }
  if (cpu.sf != cpu.of) { pc = 0x1019389; continue; }
  pc = 0x1019385; continue;
 }
 0x1019385 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1019389 => {
  { let v: u32 = cpu.edx.wrapping_sub(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.shl32(cpu.edx, 8u32); cpu.edx = v; }
  { let v: u32 = cpu.ebx.wrapping_sub(cpu.eax); cpu.ebx = v; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.edx, 31u32); cpu.edx = v; }
  { let v = cpu.ebx; cpu.idiv32(v); }
  { cpu.sub32(cpu.eax, 0x100u32); }
  if (cpu.sf != cpu.of) { pc = 0x10193a7; continue; }
  pc = 0x10193a2; continue;
 }
 0x10193a2 => {
  { let v: u32 = 0xffu32; cpu.eax = v; }
  pc = 0x10193a7; continue;
 }
 0x10193a7 => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_010193b0(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x10193b0); } r_010193b0(cpu, 0x10193b0); }
pub fn f_010195e0(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x10195e0); } r_010193b0(cpu, 0x10195e0); }
fn r_010193b0(cpu: &mut Cpu, start: u32) {
 let mut pc: u32 = start;
 loop { match pc {
 0x10193b0 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x1191a90u32); cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x10194f3; continue; }
  pc = 0x10193eb; continue;
 }
 0x10193eb => {
  { let v: u32 = cpu.eax.wrapping_add(0x8u32); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  pc = 0x10193f6; continue;
 }
 0x10193f6 => {
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.edi = v; }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x1019413); f_0110b85c(cpu); if cpu.returned_to != 0x1019413 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x8u32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x38u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if (cpu.cf || cpu.zf) { pc = 0x101945f; continue; }
  pc = 0x1019432; continue;
 }
 0x1019432 => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esi.wrapping_add(cpu.ebx); cpu.esi = v; }
  pc = 0x1019440; continue;
 }
 0x1019440 => {
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x8u32); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.ebp, cpu.edi); }
  if (cpu.sf == cpu.of) { pc = 0x10194f3; continue; }
  pc = 0x101945d; continue;
 }
 0x101945d => {
  cpu.poll(); pc = 0x10193f6; continue;
 }
 0x101945f => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0x0u32.wrapping_add(cpu.edx))); }
  if !cpu.cf { pc = 0x1019480; continue; }
  pc = 0x1019467; continue;
 }
 0x1019467 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x1019477); f_0110b8b4(cpu); if cpu.returned_to != 0x1019477 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  cpu.poll(); pc = 0x1019440; continue;
 }
 0x1019480 => {
  { let v: u32 = cpu.ebp; cpu.edx = v; }
  { let v: u32 = cpu.ebp; cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.edx, 31u32); cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 1u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.sar32(cpu.ebx, 1u32); cpu.ebx = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x10194a4; continue; }
  pc = 0x1019493; continue;
 }
 0x1019493 => {
  { cpu.sub32(cpu.edi, cpu.r32(0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(8)))); }
  if (cpu.cf || cpu.zf) { pc = 0x101949c; continue; }
  pc = 0x1019498; continue;
 }
 0x1019498 => {
  { let v: u32 = cpu.eax.wrapping_add(cpu.ebx); cpu.eax = v; }
  pc = 0x101949e; continue;
 }
 0x101949c => {
  { let v: u32 = cpu.eax.wrapping_sub(cpu.ebx); cpu.eax = v; }
  pc = 0x101949e; continue;
 }
 0x101949e => {
  { let v: u32 = cpu.sar32(cpu.ebx, 1u32); cpu.ebx = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if !cpu.zf { cpu.poll(); pc = 0x1019493; continue; }
  pc = 0x10194a4; continue;
 }
 0x10194a4 => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax.wrapping_mul(8)); cpu.ebx = v; }
  { let v: u32 = cpu.ebx.wrapping_add(cpu.esi); cpu.ebx = v; }
  pc = 0x10194b1; continue;
 }
 0x10194b1 => {
  { cpu.sub32(cpu.edi, cpu.r32(0x0u32.wrapping_add(cpu.ebx))); }
  if !cpu.cf { pc = 0x10194bb; continue; }
  pc = 0x10194b5; continue;
 }
 0x10194b5 => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.ebx.wrapping_sub(0x8u32); cpu.ebx = v; }
  cpu.poll(); pc = 0x10194b1; continue;
 }
 0x10194bb => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax.wrapping_mul(8)); cpu.ebx = v; }
  { let v: u32 = cpu.ebx.wrapping_add(cpu.ecx); cpu.ebx = v; }
  pc = 0x10194c8; continue;
 }
 0x10194c8 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { let v: u32 = 0x8u32.wrapping_add(cpu.ebx); cpu.edx = v; }
  { cpu.sub32(cpu.edi, cpu.esi); }
  if (cpu.cf || cpu.zf) { pc = 0x10194d6; continue; }
  pc = 0x10194d1; continue;
 }
 0x10194d1 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.ebx = v; }
  cpu.poll(); pc = 0x10194c8; continue;
 }
 0x10194d6 => {
  { let v: u32 = cpu.ebp; cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.eax); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx.wrapping_mul(8)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ebx; cpu.esi = v; }
  cpu.push(0x10194eb); f_0110b8b4(cpu); if cpu.returned_to != 0x10194eb { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  cpu.poll(); pc = 0x1019440; continue;
 }
 0x10194f3 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x44u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.edx, cpu.edx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x10195d7; continue; }
  pc = 0x1019504; continue;
 }
 0x1019504 => {
  { let v: u32 = 0xffffffffu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebp; cpu.edx = v; }
  { let v: u32 = cpu.ebp; cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.edx, 31u32); cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 1u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  pc = 0x101951a; continue;
 }
 0x101951a => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.esp; cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x44u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v = cpu.ebp; cpu.push(v); }
  let t = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.push(0x1019538); cpu.call(t); if cpu.returned_to != 0x1019538 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.esi.wrapping_mul(8)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.edx = v; }
  { let v: u32 = cpu.ebx.wrapping_add(cpu.eax); cpu.ebx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.edx, 31u32); cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 1u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x101958f; continue; }
  pc = 0x101955f; continue;
 }
 0x101955f => {
  { let v: u32 = cpu.ecx; cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.edx, 31u32); cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 1u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ebp = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx.wrapping_mul(8)); cpu.edx = v; }
  { cpu.sub32(cpu.edi, cpu.ebp); }
  if (cpu.cf || cpu.zf) { pc = 0x101957f; continue; }
  pc = 0x1019577; continue;
 }
 0x1019577 => {
  { let v: u32 = cpu.esi.wrapping_add(cpu.ecx); cpu.esi = v; }
  { let v: u32 = cpu.ebx.wrapping_add(cpu.edx); cpu.ebx = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  pc = 0x101958b; continue;
 }
 0x101957f => {
  if !cpu.cf { pc = 0x1019589; continue; }
  pc = 0x1019581; continue;
 }
 0x1019581 => {
  { let v: u32 = cpu.esi.wrapping_sub(cpu.ecx); cpu.esi = v; }
  { let v: u32 = cpu.ebx.wrapping_sub(cpu.edx); cpu.ebx = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  pc = 0x101958b; continue;
 }
 0x1019589 => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  pc = 0x101958b; continue;
 }
 0x101958b => {
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if !cpu.zf { cpu.poll(); pc = 0x101955f; continue; }
  pc = 0x101958f; continue;
 }
 0x101958f => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  pc = 0x1019593; continue;
 }
 0x1019593 => {
  { cpu.sub32(cpu.edi, cpu.r32(0x0u32.wrapping_add(cpu.ebx))); }
  if (cpu.cf || cpu.zf) { pc = 0x10195a1; continue; }
  pc = 0x1019597; continue;
 }
 0x1019597 => {
  { cpu.sub32(cpu.esi, cpu.edx); }
  if (cpu.sf == cpu.of) { pc = 0x10195a1; continue; }
  pc = 0x101959b; continue;
 }
 0x101959b => {
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.ebx.wrapping_add(0x8u32); cpu.ebx = v; }
  cpu.poll(); pc = 0x1019593; continue;
 }
 0x10195a1 => {
  { cpu.sub32(cpu.edi, cpu.r32(0x0u32.wrapping_add(cpu.ebx))); }
  if !cpu.cf { pc = 0x10195af; continue; }
  pc = 0x10195a5; continue;
 }
 0x10195a5 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x10195af; continue; }
  pc = 0x10195a9; continue;
 }
 0x10195a9 => {
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.ebx.wrapping_sub(0x8u32); cpu.ebx = v; }
  cpu.poll(); pc = 0x10195a1; continue;
 }
 0x10195af => {
  { cpu.sub32(cpu.edi, cpu.r32(0x0u32.wrapping_add(cpu.ebx))); }
  if !cpu.zf { pc = 0x10195ca; continue; }
  pc = 0x10195b3; continue;
 }
 0x10195b3 => {
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x48u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.edi); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(8)), v); }
  pc = 0x10195ca; continue;
 }
 0x10195ca => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0x44u32.wrapping_add(cpu.esp))); }
  if (cpu.sf != cpu.of) { cpu.poll(); pc = 0x101951a; continue; }
  pc = 0x10195d7; continue;
 }
 0x10195d7 => {
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  pc = 0x10195dd; continue;
 }
 0x10195dd => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x10195e0 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0x1175598u32; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  pc = 0x10195ee; continue;
 }
 0x10195ee => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ebx = v; }
  { let v: u32 = 0xffffffffu32.wrapping_add(cpu.ebx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { cpu.poll(); pc = 0x10195dd; continue; }
  pc = 0x10195fb; continue;
 }
 0x10195fb => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ebx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ebx = v; }
  { let v: u32 = cpu.ebx.wrapping_add(0x8u32); cpu.ebx = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  cpu.poll(); pc = 0x10195ee; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0101960c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x101960c); }
 let mut pc: u32 = 0x101960c;
 loop { match pc {
 0x101960c => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ebx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x8u32.wrapping_add(cpu.ebx)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { cpu.sub32(cpu.eax, 0xffu32); }
  if !cpu.zf { pc = 0x1019627; continue; }
  pc = 0x1019622; continue;
 }
 0x1019622 => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  pc = 0x1019627; continue;
 }
 0x1019627 => {
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1019632; continue; }
  pc = 0x101962d; continue;
 }
 0x101962d => {
  { let v: u32 = 0x1u32; cpu.edx = v; }
  pc = 0x1019632; continue;
 }
 0x1019632 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)).wrapping_add(cpu.edx); cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edx.wrapping_mul(8)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 3u32); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.ebx, cpu.eax); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01019650(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1019650); }
 let mut pc: u32 = 0x1019650;
 loop { match pc {
 0x1019650 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.add32(cpu.eax, 0x57u32); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01019670(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1019670); }
 let mut pc: u32 = 0x1019670;
 loop { match pc {
 0x1019670 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.add32(cpu.eax, 0x5bu32); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01019690(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1019690); }
 let mut pc: u32 = 0x1019690;
 loop { match pc {
 0x1019690 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if (!cpu.cf && !cpu.zf) { pc = 0x10196b1; continue; }
  pc = 0x10196a4; continue;
 }
 0x10196a4 => {
  pc = 0x10196cf; continue;
 }
 0x10196a6 => {
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x8u32); cpu.esi = v; }
  { cpu.sub32(cpu.ebx, cpu.ecx); }
  if !cpu.cf { pc = 0x10196cf; continue; }
  pc = 0x10196b1; continue;
 }
 0x10196b1 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.edi = v; }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x10196c6); f_0110b85c(cpu); if cpu.returned_to != 0x10196c6 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0x18u32.wrapping_add(cpu.esp))); }
  if !cpu.zf { cpu.poll(); pc = 0x10196a6; continue; }
  pc = 0x10196cf; continue;
 }
 0x10196cf => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_010196e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x10196e0); }
 let mut pc: u32 = 0x10196e0;
 loop { match pc {
 0x10196e0 => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(416);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01019704(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x1019704); } r_01019704(cpu, 0x1019704); }
pub fn f_01019cc2(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x1019cc2); } r_01019704(cpu, 0x1019cc2); }
pub fn f_01019cd4(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x1019cd4); } r_01019704(cpu, 0x1019cd4); }
pub fn f_01019ce7(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x1019ce7); } r_01019704(cpu, 0x1019ce7); }
pub fn f_01019cfa(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x1019cfa); } r_01019704(cpu, 0x1019cfa); }
pub fn f_01019d28(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x1019d28); } r_01019704(cpu, 0x1019d28); }
pub fn f_01019d52(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x1019d52); } r_01019704(cpu, 0x1019d52); }
pub fn f_01019d83(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x1019d83); } r_01019704(cpu, 0x1019d83); }
pub fn f_01019db8(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x1019db8); } r_01019704(cpu, 0x1019db8); }
pub fn f_01019dfb(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x1019dfb); } r_01019704(cpu, 0x1019dfb); }
fn r_01019704(cpu: &mut Cpu, start: u32) {
 let mut pc: u32 = start;
 loop { match pc {
 0x1019704 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x50u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x68u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x64u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x16u32.wrapping_add(cpu.eax)), 0x0u32); }
  if (cpu.sf == cpu.of) { pc = 0x1019723; continue; }
  pc = 0x1019719; continue;
 }
 0x1019719 => {
  { let v: u32 = cpu.r32(0x64u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x22u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x16u32.wrapping_add(cpu.edx), v); }
  pc = 0x1019723; continue;
 }
 0x1019723 => {
  { let v: u32 = cpu.r32(0x64u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  let t = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.push(0x1019730); cpu.call(t); if cpu.returned_to != 0x1019730 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.sub8((cpu.eax as u8), 0x2u8); }
  if cpu.zf { pc = 0x101974f; continue; }
  pc = 0x1019737; continue;
 }
 0x1019737 => {
  { let v: u32 = cpu.r32(0x64u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  let t = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.push(0x1019744); cpu.call(t); if cpu.returned_to != 0x1019744 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.sub8((cpu.eax as u8), 0x1u8); }
  if !cpu.zf { pc = 0x1019860; continue; }
  pc = 0x101974f; continue;
 }
 0x101974f => {
  { let v: u32 = cpu.r32(0x64u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x10197d0; continue; }
  pc = 0x101975e; continue;
 }
 0x101975e => {
  { cpu.sub32(cpu.edi, cpu.r32(0x4u32.wrapping_add(cpu.eax))); }
  if cpu.zf { pc = 0x10197d0; continue; }
  pc = 0x1019763; continue;
 }
 0x1019763 => {
  { let v: u16 = cpu.r16(0x1eu32.wrapping_add(cpu.edi)); Cpu::set_low16(&mut cpu.eax, v); }
  { let v: u32 = cpu.r32(0x64u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u16 = cpu.r16(0x1eu32.wrapping_add(cpu.edx)); Cpu::set_low16(&mut cpu.ecx, v); }
  { let v: u32 = cpu.eax & 0xffffu32; cpu.eax = v; }
  { let v: u32 = 0x2000u32.wrapping_add(cpu.ecx); cpu.edi = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if (!cpu.cf && !cpu.zf) { pc = 0x10197d0; continue; }
  pc = 0x1019783; continue;
 }
 0x1019783 => {
  { let v: u32 = cpu.ecx.wrapping_sub(0x2000u32); cpu.ecx = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if cpu.cf { pc = 0x10197d0; continue; }
  pc = 0x101978d; continue;
 }
 0x101978d => {
  { cpu.sub32(cpu.edx, 0x1192574u32); }
  if !cpu.zf { pc = 0x10197a6; continue; }
  pc = 0x1019795; continue;
 }
 0x1019795 => {
  { cpu.sub32(cpu.r32(0x119276au32), 0x0u32); }
  { let v: u8 = (!cpu.zf) as u8; Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.and32(cpu.eax, 0xffu32); cpu.eax = v; }
  if !cpu.zf { pc = 0x10197d0; continue; }
  pc = 0x10197a6; continue;
 }
 0x10197a6 => {
  { let v: u32 = cpu.r32(0x64u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x64u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0xau32; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x16u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x16u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.edx, 31u32); cpu.edx = v; }
  { let v = cpu.ecx; cpu.idiv32(v); }
  { let v: u32 = cpu.r32(0x64u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x16u32.wrapping_add(cpu.edx)).wrapping_add(cpu.eax); cpu.w32(0x16u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x2u32.wrapping_add(cpu.edx)); Cpu::set_low8(&mut cpu.edx, v); }
  { let v: u8 = (cpu.edx as u8) | 0x8u8; Cpu::set_low8(&mut cpu.edx, v); }
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x2u32.wrapping_add(cpu.eax), v); }
  pc = 0x10197d0; continue;
 }
 0x10197d0 => {
  { let v: u32 = cpu.r32(0x64u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x1227d84u32); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x10197f0; continue; }
  pc = 0x10197e1; continue;
 }
 0x10197e1 => {
  { cpu.sub32(cpu.eax, cpu.r32(0x1227ca1u32)); }
  if !cpu.zf { pc = 0x10197f0; continue; }
  pc = 0x10197e9; continue;
 }
 0x10197e9 => {
  { let v: u32 = cpu.r32(0x1227cddu32); cpu.eax = v; }
  pc = 0x1019812; continue;
 }
 0x10197f0 => {
  { cpu.and8(cpu.r8(0x15u32.wrapping_add(cpu.eax)), 0x10u8); }
  { let v: u8 = (cpu.zf) as u8; Cpu::set_low8(&mut cpu.edx, v); }
  { let v: u32 = cpu.and32(cpu.edx, 0xffu32); cpu.edx = v; }
  if cpu.zf { pc = 0x101980f; continue; }
  pc = 0x10197ff; continue;
 }
 0x10197ff => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x101980b; continue; }
  pc = 0x1019806; continue;
 }
 0x1019806 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  pc = 0x1019812; continue;
 }
 0x101980b => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x1019812; continue;
 }
 0x101980f => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.eax = v; }
  pc = 0x1019812; continue;
 }
 0x1019812 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1019840; continue; }
  pc = 0x1019816; continue;
 }
 0x1019816 => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u8 = cpu.r8(0x20u32.wrapping_add(cpu.eax)); Cpu::set_low8(&mut cpu.edx, v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edx.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x1192d44u32); cpu.edx = v; }
  { let v: u8 = cpu.r8(0x16u32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(8))); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.eax & 0xffu32; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x117bbc0u32.wrapping_add(cpu.eax)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u8 = (cpu.eax as u8) & 0x2u8; Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.eax & 0xffu32; cpu.eax = v; }
  pc = 0x1019840; continue;
 }
 0x1019840 => {
  { let v: u32 = cpu.eax; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  pc = 0x1019844; continue;
 }
 0x1019844 => {
  { let v: u8 = cpu.r8(0x1227fb2u32); Cpu::set_low8(&mut cpu.eax, v); }
  { cpu.sub8((cpu.eax as u8), 0x1u8); }
  if cpu.cf { pc = 0x1019929; continue; }
  pc = 0x1019851; continue;
 }
 0x1019851 => {
  if (cpu.cf || cpu.zf) { pc = 0x10198fe; continue; }
  pc = 0x1019857; continue;
 }
 0x1019857 => {
  { cpu.sub8((cpu.eax as u8), 0x2u8); }
  if cpu.zf { pc = 0x10198b5; continue; }
  pc = 0x101985b; continue;
 }
 0x101985b => {
  pc = 0x10198fe; continue;
 }
 0x1019860 => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x20u32.wrapping_add(cpu.esp), v); }
  cpu.poll(); pc = 0x1019844; continue;
 }
 0x1019868 => {
  { let v: u32 = cpu.r32(0x64u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x4u32.wrapping_add(cpu.eax)), 0x1192574u32); }
  if !cpu.zf { pc = 0x1019897; continue; }
  pc = 0x1019875; continue;
 }
 0x1019875 => {
  { let v: u32 = cpu.r32(0x16u32.wrapping_add(cpu.eax)); cpu.ebp = v; }
  { cpu.sub32(cpu.ebp, 0x3u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1019897; continue; }
  pc = 0x101987d; continue;
 }
 0x101987d => {
  { let v: u32 = cpu.r32(0x64u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = 0x3u32; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x16u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u32 = cpu.ebp; cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.edx, 31u32); cpu.edx = v; }
  { let v = cpu.ecx; cpu.idiv32(v); }
  { let v: u32 = cpu.r32(0x64u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x16u32.wrapping_add(cpu.edx), v); }
  pc = 0x1019897; continue;
 }
 0x1019897 => {
  { let v: u32 = cpu.r32(0x64u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.eax)), 0x1192574u32); }
  if !cpu.zf { pc = 0x10198fe; continue; }
  pc = 0x10198a8; continue;
 }
 0x10198a8 => {
  { let v: u32 = cpu.r32(0x16u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x16u32.wrapping_add(cpu.eax), v); }
  pc = 0x10198fe; continue;
 }
 0x10198b5 => {
  { let v: u32 = cpu.r32(0x64u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x4u32.wrapping_add(cpu.eax)), 0x1192574u32); }
  if !cpu.zf { pc = 0x10198ca; continue; }
  pc = 0x10198c2; continue;
 }
 0x10198c2 => {
  { let v: u32 = cpu.r32(0x16u32.wrapping_add(cpu.eax)); cpu.ebp = v; }
  { let v: u32 = cpu.ebp.wrapping_add(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x16u32.wrapping_add(cpu.eax), v); }
  pc = 0x10198ca; continue;
 }
 0x10198ca => {
  { let v: u32 = cpu.r32(0x64u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.eax)), 0x1192574u32); }
  if !cpu.zf { pc = 0x10198fe; continue; }
  pc = 0x10198db; continue;
 }
 0x10198db => {
  { let v: u32 = cpu.r32(0x16u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, 0x2u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x10198fe; continue; }
  pc = 0x10198e7; continue;
 }
 0x10198e7 => {
  { let v: u32 = cpu.r32(0x64u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x16u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.edx, 31u32); cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 1u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x64u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x16u32.wrapping_add(cpu.edx), v); }
  pc = 0x10198fe; continue;
 }
 0x10198fe => {
  { let v: u32 = cpu.r32(0x64u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x14u32.wrapping_add(cpu.eax)); Cpu::set_low8(&mut cpu.eax, v); }
  { cpu.sub8((cpu.eax as u8), 0x2u8); }
  if cpu.cf { pc = 0x1019933; continue; }
  pc = 0x1019909; continue;
 }
 0x1019909 => {
  if (cpu.cf || cpu.zf) { pc = 0x10199ae; continue; }
  pc = 0x101990f; continue;
 }
 0x101990f => {
  { cpu.sub8((cpu.eax as u8), 0x5u8); }
  if (cpu.cf || cpu.zf) { pc = 0x1019933; continue; }
  pc = 0x1019913; continue;
 }
 0x1019913 => {
  { let v: u32 = cpu.r32(0x64u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x2cu32.wrapping_add(cpu.esp), v); }
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.eax)); Cpu::set_low16(&mut cpu.edx, v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x1019a26; continue;
 }
 0x1019929 => {
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if cpu.zf { cpu.poll(); pc = 0x1019868; continue; }
  pc = 0x1019931; continue;
 }
 0x1019931 => {
  cpu.poll(); pc = 0x10198fe; continue;
 }
 0x1019933 => {
  { let v: u32 = cpu.r32(0x64u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u16 = cpu.r16(0x2u32.wrapping_add(cpu.eax)); Cpu::set_low16(&mut cpu.eax, v); }
  { cpu.and8((cpu.eax as u8), 0x8u8); }
  if !cpu.zf { pc = 0x101999b; continue; }
  pc = 0x101993f; continue;
 }
 0x101993f => {
  { let v: u32 = cpu.r32(0x64u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub16(cpu.r16(0x0u32.wrapping_add(cpu.eax)), 0x0u16); }
  if cpu.zf { pc = 0x101999b; continue; }
  pc = 0x1019949; continue;
 }
 0x1019949 => {
  { let v: u32 = cpu.r32(0x16u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { cpu.sub32(cpu.ebx, cpu.edi); }
  if (cpu.sf != cpu.of) { pc = 0x101996a; continue; }
  pc = 0x1019950; continue;
 }
 0x1019950 => {
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if !cpu.zf { pc = 0x1019955; continue; }
  pc = 0x1019954; continue;
 }
 0x1019954 => {
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  pc = 0x1019955; continue;
 }
 0x1019955 => {
  { let v: u32 = cpu.r32(0x64u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x16u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.edx, 15u32); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.edx, 31u32); cpu.edx = v; }
  { let v = cpu.ebx; cpu.idiv32(v); }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  pc = 0x1019988; continue;
 }
 0x101996a => {
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x1019988; continue; }
  pc = 0x101996e; continue;
 }
 0x101996e => {
  { let v: u32 = cpu.ebx; cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.edx, 15u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x64u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x16u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.sar32(cpu.edx, 31u32); cpu.edx = v; }
  { let v = cpu.ecx; cpu.idiv32(v); }
  { let v: u32 = 0x10000u32; cpu.esi = v; }
  { let v: u32 = cpu.esi.wrapping_sub(cpu.eax); cpu.esi = v; }
  pc = 0x1019988; continue;
 }
 0x1019988 => {
  { let v: u32 = cpu.r32(0x64u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x16u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.imul2_32(cpu.eax, cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x34u32.wrapping_add(cpu.esp), v); }
  cpu.poll(); pc = 0x1019913; continue;
 }
 0x101999b => {
  { let v: u32 = cpu.r32(0x64u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x16u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 16u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x34u32.wrapping_add(cpu.esp), v); }
  cpu.poll(); pc = 0x1019913; continue;
 }
 0x10199ae => {
  { let v: u32 = cpu.r32(0x64u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { cpu.poll(); pc = 0x101999b; continue; }
  pc = 0x10199b9; continue;
 }
 0x10199b9 => {
  { let v: u32 = cpu.r32(0x64u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x16u32.wrapping_add(cpu.edi)); cpu.edi = v; }
  let t = cpu.r32(0xe8u32.wrapping_add(cpu.edx)); cpu.push(0x10199ca); cpu.call(t); if cpu.returned_to != 0x10199ca { return; }
  { let v: u32 = cpu.shl32(cpu.edi, 16u32); cpu.edi = v; }
  { let v: u32 = (cpu.eax as u8) as u32; cpu.esi = v; }
  { let v: u32 = cpu.imul2_32(cpu.esi, cpu.edi); cpu.esi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x64u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  let t = cpu.r32(0xe8u32.wrapping_add(cpu.edx)); cpu.push(0x10199e7); cpu.call(t); if cpu.returned_to != 0x10199e7 { return; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u8 = (cpu.eax as u8); Cpu::set_low8(&mut cpu.ecx, v); }
  { let v: u32 = cpu.esi; cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.edx, 31u32); cpu.edx = v; }
  { let v = cpu.ecx; cpu.idiv32(v); }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x34u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.edi); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.zf || cpu.sf != cpu.of) { cpu.poll(); pc = 0x1019913; continue; }
  pc = 0x1019a05; continue;
 }
 0x1019a05 => {
  { let v: u32 = cpu.imul2_32(cpu.eax, cpu.ebx); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.sar32(cpu.edx, 31u32); cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.edx, 8u32); cpu.edx = v; }
  { let v: u32 = cpu.sbb32(cpu.eax, cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 8u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.esp)).wrapping_sub(cpu.eax); cpu.w32(0x34u32.wrapping_add(cpu.esp), v); }
  cpu.poll(); pc = 0x1019913; continue;
 }
 0x1019a1e => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.shr32(cpu.edx, 1u32); cpu.edx = v; }
  { cpu.sub32(cpu.eax, 0x10u32); }
  if (cpu.sf == cpu.of) { pc = 0x1019a31; continue; }
  pc = 0x1019a26; continue;
 }
 0x1019a26 => {
  { cpu.and8((cpu.edx as u8), 0x1u8); }
  if cpu.zf { cpu.poll(); pc = 0x1019a1e; continue; }
  pc = 0x1019a2b; continue;
 }
 0x1019a2b => {
  { let v: u32 = cpu.inc32(cpu.r32(0x2cu32.wrapping_add(cpu.esp))); cpu.w32(0x2cu32.wrapping_add(cpu.esp), v); }
  cpu.poll(); pc = 0x1019a1e; continue;
 }
 0x1019a31 => {
  { let v: u32 = cpu.r32(0x64u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u16 = cpu.r16(0x2u32.wrapping_add(cpu.edx)); Cpu::set_low16(&mut cpu.eax, v); }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  { let v: u8 = (cpu.eax as u8) & 0xe7u8; Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.ebp; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u8 = (cpu.zf) as u8; Cpu::set_low8(&mut cpu.edx, v); }
  { let v: u32 = cpu.and32(cpu.edx, 0xffu32); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  if !cpu.zf { pc = 0x1019a68; continue; }
  pc = 0x1019a54; continue;
 }
 0x1019a54 => {
  pc = 0x1019a5e; continue;
 }
 0x1019a56 => {
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.shr32(cpu.eax, 1u32); cpu.eax = v; }
  { cpu.sub32(cpu.edx, 0x7u32); }
  if (cpu.sf == cpu.of) { pc = 0x1019a68; continue; }
  pc = 0x1019a5e; continue;
 }
 0x1019a5e => {
  { cpu.and8((cpu.eax as u8), 0x1u8); }
  if cpu.zf { cpu.poll(); pc = 0x1019a56; continue; }
  pc = 0x1019a62; continue;
 }
 0x1019a62 => {
  { let v: u32 = cpu.inc32(cpu.r32(0x18u32.wrapping_add(cpu.esp))); cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  cpu.poll(); pc = 0x1019a56; continue;
 }
 0x1019a68 => {
  { let v: u32 = 0x1u32; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.esi, cpu.ecx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1019a7d; continue; }
  pc = 0x1019a79; continue;
 }
 0x1019a79 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  pc = 0x1019a7f; continue;
 }
 0x1019a7d => {
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  pc = 0x1019a7f; continue;
 }
 0x1019a7f => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { cpu.sub32(cpu.edi, 0x1u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1019a8f; continue; }
  pc = 0x1019a8a; continue;
 }
 0x1019a8a => {
  { let v: u32 = cpu.edi; cpu.ebx = v; }
  { let v: u32 = cpu.imul2_32(cpu.ebx, cpu.eax); cpu.ebx = v; }
  pc = 0x1019a8f; continue;
 }
 0x1019a8f => {
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.sar32(cpu.edx, 31u32); cpu.edx = v; }
  { let v = cpu.ebx; cpu.idiv32(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1019ab2; continue; }
  pc = 0x1019aa2; continue;
 }
 0x1019aa2 => {
  { let v: u32 = 0x10000u32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.sar32(cpu.edx, 31u32); cpu.edx = v; }
  { let v = cpu.ebx; cpu.idiv32(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x28u32.wrapping_add(cpu.esp), v); }
  pc = 0x1019ab2; continue;
 }
 0x1019ab2 => {
  { let v: u32 = cpu.r32(0x64u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.eax)); Cpu::set_low16(&mut cpu.eax, v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x10u8); }
  if cpu.zf { pc = 0x1019ae9; continue; }
  pc = 0x1019abe; continue;
 }
 0x1019abe => {
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0xffffu32); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 16u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.edx, 0x1u32); }
  if !cpu.zf { pc = 0x1019adf; continue; }
  pc = 0x1019ad7; continue;
 }
 0x1019ad7 => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x34u32.wrapping_add(cpu.esp), v); }
  pc = 0x1019aef; continue;
 }
 0x1019adf => {
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.esp)).wrapping_sub(cpu.eax); cpu.w32(0x34u32.wrapping_add(cpu.esp), v); }
  pc = 0x1019aef; continue;
 }
 0x1019ae9 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  pc = 0x1019aef; continue;
 }
 0x1019aef => {
  { cpu.sub32(cpu.r32(0x6cu32.wrapping_add(cpu.esp)), 0x0u32); }
  if cpu.zf { pc = 0x1019e7b; continue; }
  pc = 0x1019afa; continue;
 }
 0x1019afa => {
  { let v: u32 = cpu.r32(0x64u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub16(cpu.r16(0x0u32.wrapping_add(cpu.eax)), 0x0u16); }
  if cpu.zf { pc = 0x1019e7b; continue; }
  pc = 0x1019b08; continue;
 }
 0x1019b08 => {
  { cpu.sub32(cpu.r32(0x2cu32.wrapping_add(cpu.esp)), 0x0u32); }
  if cpu.zf { pc = 0x1019e7b; continue; }
  pc = 0x1019b13; continue;
 }
 0x1019b13 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u16 = cpu.r16(0x2u32.wrapping_add(cpu.eax)); Cpu::set_low16(&mut cpu.edi, v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x34u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi & 0x10u32; cpu.edi = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x1019b32; continue; }
  pc = 0x1019b2a; continue;
 }
 0x1019b2a => {
  { let v: u32 = 0x1u32; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  pc = 0x1019b32; continue;
 }
 0x1019b32 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x30u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0x1u32; cpu.ebp = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x3cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  pc = 0x1019b4f; continue;
 }
 0x1019b4f => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.dec32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.ebx, 0xffffffffu32); }
  if cpu.zf { pc = 0x1019e57; continue; }
  pc = 0x1019b61; continue;
 }
 0x1019b61 => {
  { cpu.sub32(cpu.r32(0x14u32.wrapping_add(cpu.esp)), 0x0u32); }
  if cpu.zf { pc = 0x1019b71; continue; }
  pc = 0x1019b68; continue;
 }
 0x1019b68 => {
  { let v: u32 = 0xffffffefu32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  pc = 0x1019ba2; continue;
 }
 0x1019b71 => {
  { let v: u32 = cpu.r32(0x64u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u16 = cpu.r16(0x2u32.wrapping_add(cpu.edx)); Cpu::set_low16(&mut cpu.eax, v); }
  { let v: u8 = (cpu.eax as u8) & 0xe7u8; Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  pc = 0x1019b83; continue;
 }
 0x1019b83 => {
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.eax); cpu.eax = v; }
  { cpu.and32(cpu.edx, cpu.ebx); }
  if !cpu.zf { pc = 0x1019b97; continue; }
  pc = 0x1019b91; continue;
 }
 0x1019b91 => {
  { let v: u32 = cpu.eax; cpu.w32(0x3cu32.wrapping_add(cpu.esp), v); }
  cpu.poll(); pc = 0x1019b83; continue;
 }
 0x1019b97 => {
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x3cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  pc = 0x1019ba2; continue;
 }
 0x1019ba2 => {
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = 0x1u32; cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x38u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x40u32.wrapping_add(cpu.esp), v); }
  pc = 0x1019bb3; continue;
 }
 0x1019bb3 => {
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  { let v: u32 = cpu.dec32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.ebp; cpu.w32(0x38u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.ebp, 0xffffffffu32); }
  if cpu.zf { cpu.poll(); pc = 0x1019b4f; continue; }
  pc = 0x1019bc1; continue;
 }
 0x1019bc1 => {
  { let v: u32 = cpu.r32(0x64u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.edx)); Cpu::set_low16(&mut cpu.eax, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x48u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x48u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  pc = 0x1019bd2; continue;
 }
 0x1019bd2 => {
  { let v: u32 = cpu.r32(0x40u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x40u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.eax); cpu.eax = v; }
  { cpu.and32(cpu.edx, cpu.ebx); }
  if !cpu.zf { pc = 0x1019be6; continue; }
  pc = 0x1019be0; continue;
 }
 0x1019be0 => {
  { let v: u32 = cpu.eax; cpu.w32(0x40u32.wrapping_add(cpu.esp), v); }
  cpu.poll(); pc = 0x1019bd2; continue;
 }
 0x1019be6 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x40u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx & cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x48u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x1019c09; continue; }
  pc = 0x1019bfe; continue;
 }
 0x1019bfe => {
  { cpu.and8(cpu.r8(0x48u32.wrapping_add(cpu.esp)), 0x1u8); }
  if cpu.zf { pc = 0x1019c09; continue; }
  pc = 0x1019c05; continue;
 }
 0x1019c05 => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  pc = 0x1019c09; continue;
 }
 0x1019c09 => {
  { let v: u32 = cpu.r32(0x6cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ebp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x44u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.ebp, cpu.ebp); }
  pc = 0x1019c9c; continue;
 }
 0x1019c1a => {
  { let v: u32 = cpu.r32(0x44u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.esi = v; }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.esi); cpu.ebx = v; }
  pc = 0x1019c25; continue;
 }
 0x1019c25 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u16 = cpu.r16(0x2u32.wrapping_add(cpu.ebx)); Cpu::set_low16(&mut cpu.eax, v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); Cpu::set_low8(&mut cpu.ecx, v); }
  { let v: u32 = cpu.eax & 0x10u32; cpu.eax = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x1019e1d; continue; }
  pc = 0x1019c38; continue;
 }
 0x1019c38 => {
  { let v: u32 = (cpu.ecx as u8) as i8 as i32 as u32; cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, 0x1u32); }
  if cpu.zf { pc = 0x1019e1d; continue; }
  pc = 0x1019c44; continue;
 }
 0x1019c44 => {
  { cpu.sub16(cpu.r16(0x0u32.wrapping_add(cpu.ebx)), 0x0u16); }
  if cpu.zf { pc = 0x1019c61; continue; }
  pc = 0x1019c4a; continue;
 }
 0x1019c4a => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.ebx)); Cpu::set_low16(&mut cpu.ecx, v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x48u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { cpu.and32(cpu.r32(0xcu32.wrapping_add(cpu.esp)), cpu.ecx); }
  if cpu.zf { pc = 0x1019e1d; continue; }
  pc = 0x1019c61; continue;
 }
 0x1019c61 => {
  { cpu.sub16(cpu.r16(0x2u32.wrapping_add(cpu.ebx)), 0x0u16); }
  if cpu.zf { pc = 0x1019e30; continue; }
  pc = 0x1019c6c; continue;
 }
 0x1019c6c => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u16 = cpu.r16(0x2u32.wrapping_add(cpu.ebx)); Cpu::set_low16(&mut cpu.ecx, v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { cpu.and32(cpu.r32(0xcu32.wrapping_add(cpu.esp)), cpu.ecx); }
  if !cpu.zf { pc = 0x1019e30; continue; }
  pc = 0x1019c83; continue;
 }
 0x1019c83 => {
  { let v: u32 = cpu.ebx.wrapping_add(0x4u32); cpu.ebx = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { cpu.sub32(cpu.ebp, 0x4u32); }
  if (cpu.sf != cpu.of) { cpu.poll(); pc = 0x1019c25; continue; }
  pc = 0x1019c8d; continue;
 }
 0x1019c8d => {
  { let v: u32 = cpu.r32(0x44u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x4u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x44u32.wrapping_add(cpu.esp), v); }
  { cpu.and32(cpu.esi, cpu.esi); }
  pc = 0x1019c9c; continue;
 }
 0x1019c9c => {
  if !cpu.zf { cpu.poll(); pc = 0x1019c1a; continue; }
  pc = 0x1019ca2; continue;
 }
 0x1019ca2 => {
  { cpu.sub32(cpu.r32(0x48u32.wrapping_add(cpu.esp)), 0x1000u32); }
  if !cpu.zf { pc = 0x1019e4e; continue; }
  pc = 0x1019cb0; continue;
 }
 0x1019cb0 => {
  { let v: u32 = cpu.edx.wrapping_add(0xffffu32); cpu.edx = v; }
  { let v: u32 = cpu.sar32(cpu.edx, 16u32); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x24u32.wrapping_add(cpu.esp), v); }
  cpu.poll(); pc = 0x1019bb3; continue;
 }
 0x1019cc2 => {
  { let v: u32 = cpu.edx.wrapping_add(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.ebx.wrapping_add(0x4u32); cpu.ebx = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { cpu.sub32(cpu.ebp, 0x4u32); }
  if (cpu.sf != cpu.of) { cpu.poll(); pc = 0x1019c25; continue; }
  pc = 0x1019cd2; continue;
 }
 0x1019cd2 => {
  cpu.poll(); pc = 0x1019c8d; continue;
 }
 0x1019cd4 => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.edx.wrapping_mul(2)); cpu.edx = v; }
  { let v: u32 = cpu.ebx.wrapping_add(0x4u32); cpu.ebx = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { cpu.sub32(cpu.ebp, 0x4u32); }
  if (cpu.sf != cpu.of) { cpu.poll(); pc = 0x1019c25; continue; }
  pc = 0x1019ce5; continue;
 }
 0x1019ce5 => {
  cpu.poll(); pc = 0x1019c8d; continue;
 }
 0x1019ce7 => {
  { let v: u32 = cpu.shl32(cpu.edx, 2u32); cpu.edx = v; }
  { let v: u32 = cpu.ebx.wrapping_add(0x4u32); cpu.ebx = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { cpu.sub32(cpu.ebp, 0x4u32); }
  if (cpu.sf != cpu.of) { cpu.poll(); pc = 0x1019c25; continue; }
  pc = 0x1019cf8; continue;
 }
 0x1019cf8 => {
  cpu.poll(); pc = 0x1019c8d; continue;
 }
 0x1019cfa => {
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x1019d06; continue; }
  pc = 0x1019cfe; continue;
 }
 0x1019cfe => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1019e1d; continue; }
  pc = 0x1019d06; continue;
 }
 0x1019d06 => {
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.edx, 31u32); cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.edx, 2u32); cpu.edx = v; }
  { let v: u32 = cpu.sbb32(cpu.eax, cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 2u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.ebx.wrapping_add(0x4u32); cpu.ebx = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { cpu.sub32(cpu.ebp, 0x4u32); }
  if (cpu.sf != cpu.of) { cpu.poll(); pc = 0x1019c25; continue; }
  pc = 0x1019d23; continue;
 }
 0x1019d23 => {
  cpu.poll(); pc = 0x1019c8d; continue;
 }
 0x1019d28 => {
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x1019d34; continue; }
  pc = 0x1019d2c; continue;
 }
 0x1019d2c => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1019e1d; continue; }
  pc = 0x1019d34; continue;
 }
 0x1019d34 => {
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.edx, 31u32); cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 1u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.ebx.wrapping_add(0x4u32); cpu.ebx = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { cpu.sub32(cpu.ebp, 0x4u32); }
  if (cpu.sf != cpu.of) { cpu.poll(); pc = 0x1019c25; continue; }
  pc = 0x1019d4d; continue;
 }
 0x1019d4d => {
  cpu.poll(); pc = 0x1019c8d; continue;
 }
 0x1019d52 => {
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x1019d5e; continue; }
  pc = 0x1019d56; continue;
 }
 0x1019d56 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1019e1d; continue; }
  pc = 0x1019d5e; continue;
 }
 0x1019d5e => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.edx.wrapping_mul(2)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.edx, 31u32); cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.edx, 2u32); cpu.edx = v; }
  { let v: u32 = cpu.sbb32(cpu.eax, cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 2u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.ebx.wrapping_add(0x4u32); cpu.ebx = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { cpu.sub32(cpu.ebp, 0x4u32); }
  if (cpu.sf != cpu.of) { cpu.poll(); pc = 0x1019c25; continue; }
  pc = 0x1019d7e; continue;
 }
 0x1019d7e => {
  cpu.poll(); pc = 0x1019c8d; continue;
 }
 0x1019d83 => {
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x1019d8f; continue; }
  pc = 0x1019d87; continue;
 }
 0x1019d87 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1019e1d; continue; }
  pc = 0x1019d8f; continue;
 }
 0x1019d8f => {
  { let v: u32 = cpu.r32(0x48u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  { let v: u32 = cpu.esi | cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.ebp, 0x1u32); }
  if !cpu.zf { cpu.poll(); pc = 0x1019ca2; continue; }
  pc = 0x1019dac; continue;
 }
 0x1019dac => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esp)) | cpu.eax; cpu.w32(0x30u32.wrapping_add(cpu.esp), v); }
  cpu.poll(); pc = 0x1019ca2; continue;
 }
 0x1019db8 => {
  { let v: u32 = cpu.r32(0x64u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.edx, 31u32); cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 1u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0xffffu32); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 16u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x84u32.wrapping_add(cpu.eax)); cpu.push(0x1019de3); cpu.call(t); if cpu.returned_to != 0x1019de3 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.ebx.wrapping_add(0x4u32); cpu.ebx = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { cpu.sub32(cpu.ebp, 0x4u32); }
  if (cpu.sf != cpu.of) { cpu.poll(); pc = 0x1019c25; continue; }
  pc = 0x1019df6; continue;
 }
 0x1019df6 => {
  cpu.poll(); pc = 0x1019c8d; continue;
 }
 0x1019dfb => {
  { let v: u32 = cpu.edx.wrapping_add(0xffffu32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x64u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.edx, 16u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  let t = cpu.r32(0x84u32.wrapping_add(cpu.eax)); cpu.push(0x1019e18); cpu.call(t); if cpu.returned_to != 0x1019e18 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  pc = 0x1019e1d; continue;
 }
 0x1019e1d => {
  { let v: u32 = cpu.ebx.wrapping_add(0x4u32); cpu.ebx = v; }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { cpu.sub32(cpu.ebp, 0x4u32); }
  if (cpu.sf != cpu.of) { cpu.poll(); pc = 0x1019c25; continue; }
  pc = 0x1019e2b; continue;
 }
 0x1019e2b => {
  cpu.poll(); pc = 0x1019c8d; continue;
 }
 0x1019e30 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); Cpu::set_low8(&mut cpu.ecx, v); }
  { let v: u8 = (cpu.ecx as u8).wrapping_sub(0x2u8); Cpu::set_low8(&mut cpu.ecx, v); }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x4cu32.wrapping_add(cpu.esp), v); }
  { cpu.sub8((cpu.ecx as u8), 0x8u8); }
  if (!cpu.cf && !cpu.zf) { cpu.poll(); pc = 0x1019e1d; continue; }
  pc = 0x1019e3e; continue;
 }
 0x1019e3e => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x4cu32.wrapping_add(cpu.esp)); Cpu::set_low8(&mut cpu.ecx, v); }
  { let v: u32 = cpu.shl32(cpu.ecx, 2u32); cpu.ecx = v; }
  cpu.poll(); pc = cpu.r32(0x10196e0u32.wrapping_add(cpu.ecx)); continue;
 }
 0x1019e4e => {
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.esp)).wrapping_add(cpu.edx); cpu.w32(0x34u32.wrapping_add(cpu.esp), v); }
  cpu.poll(); pc = 0x1019bb3; continue;
 }
 0x1019e57 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x64u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = !cpu.eax; cpu.eax = v; }
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.edx)); Cpu::set_low16(&mut cpu.ecx, v); }
  { let v: u32 = cpu.ecx & cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u16 = cpu.r16(0x2u32.wrapping_add(cpu.edx)); Cpu::set_low16(&mut cpu.esi, v); }
  { let v: u32 = !cpu.eax; cpu.eax = v; }
  { let v: u16 = (cpu.ecx as u16); cpu.w16(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.esi & cpu.eax; cpu.esi = v; }
  { let v: u16 = (cpu.esi as u16); cpu.w16(0x2u32.wrapping_add(cpu.edx), v); }
  pc = 0x1019e95; continue;
 }
 0x1019e7b => {
  { cpu.sub32(cpu.r32(0x20u32.wrapping_add(cpu.esp)), 0x0u32); }
  if cpu.zf { pc = 0x1019e95; continue; }
  pc = 0x1019e82; continue;
 }
 0x1019e82 => {
  { let v: u32 = cpu.r32(0x64u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.eax)); Cpu::set_low16(&mut cpu.eax, v); }
  { cpu.and8((cpu.eax as u8), 0x1u8); }
  if cpu.zf { pc = 0x1019e95; continue; }
  pc = 0x1019e8d; continue;
 }
 0x1019e8d => {
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.esp)).wrapping_add(cpu.eax); cpu.w32(0x34u32.wrapping_add(cpu.esp), v); }
  pc = 0x1019e95; continue;
 }
 0x1019e95 => {
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0xffffu32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x64u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 16u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1eu32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x22u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { cpu.sub32(cpu.eax, cpu.edx); }
  if (cpu.sf != cpu.of) { pc = 0x1019eb9; continue; }
  pc = 0x1019eb7; continue;
 }
 0x1019eb7 => {
  { let v: u32 = cpu.edx; cpu.eax = v; }
  pc = 0x1019eb9; continue;
 }
 0x1019eb9 => {
  { let v: u32 = cpu.r32(0x64u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x22u32.wrapping_add(cpu.edx)); cpu.ebx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1eu32.wrapping_add(cpu.edx), v); }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x1019f22; continue; }
  pc = 0x1019ec7; continue;
 }
 0x1019ec7 => {
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 2u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 3u32); cpu.eax = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x64u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.shl32(cpu.edx, 2u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x22u32.wrapping_add(cpu.ebx)); cpu.ebx = v; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.edx, 31u32); cpu.edx = v; }
  { let v = cpu.ebx; cpu.idiv32(v); }
  { let v: u32 = cpu.r32(0x64u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x2au32.wrapping_add(cpu.edx), v); }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x1019f1d; continue; }
  pc = 0x1019ef3; continue;
 }
 0x1019ef3 => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.ecx); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 3u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 4u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x64u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x22u32.wrapping_add(cpu.ebx)); cpu.ebx = v; }
  { let v: u32 = cpu.sar32(cpu.edx, 31u32); cpu.edx = v; }
  { let v = cpu.ebx; cpu.idiv32(v); }
  { let v: u32 = cpu.r32(0x64u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x2eu32.wrapping_add(cpu.edx), v); }
  pc = 0x1019f2c; continue;
 }
 0x1019f1d => {
  { let v: u32 = cpu.ecx; cpu.w32(0x2eu32.wrapping_add(cpu.edx), v); }
  pc = 0x1019f2c; continue;
 }
 0x1019f22 => {
  { let v: u32 = 0x64u32; cpu.w32(0x2au32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x2eu32.wrapping_add(cpu.edx), v); }
  pc = 0x1019f2c; continue;
 }
 0x1019f2c => {
  { let v: u32 = cpu.r32(0x64u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x64u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x1eu32.wrapping_add(cpu.edx)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x22u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x26u32.wrapping_add(cpu.edx), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x1019f4a; continue; }
  pc = 0x1019f43; continue;
 }
 0x1019f43 => {
  { let v: u32 = 0x0u32; cpu.w32(0x26u32.wrapping_add(cpu.edx), v); }
  pc = 0x1019f4a; continue;
 }
 0x1019f4a => {
  { let v: u32 = cpu.r32(0x64u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.ebp = v; }
  { cpu.and32(cpu.ebp, cpu.ebp); }
  if cpu.zf { pc = 0x1019f60; continue; }
  pc = 0x1019f55; continue;
 }
 0x1019f55 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.ebp; cpu.push(v); }
  let t = cpu.r32(0x74u32.wrapping_add(cpu.edx)); cpu.push(0x1019f5d); cpu.call(t); if cpu.returned_to != 0x1019f5d { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x1019f60; continue;
 }
 0x1019f60 => {
  { let v: u32 = cpu.r32(0x64u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.sub8(cpu.r8(0x15u32.wrapping_add(cpu.eax)), 0xffu8); }
  if cpu.zf { pc = 0x1019f8d; continue; }
  pc = 0x1019f6a; continue;
 }
 0x1019f6a => {
  { let v: u32 = cpu.r32(0x64u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x15u32.wrapping_add(cpu.edx)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  let t = cpu.r32(0xb8u32.wrapping_add(cpu.edx)); cpu.push(0x1019f81); cpu.call(t); if cpu.returned_to != 0x1019f81 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1019f8a); f_01065010(cpu); if cpu.returned_to != 0x1019f8a { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x1019f8d; continue;
 }
 0x1019f8d => {
  { let v: u32 = cpu.add32(cpu.esp, 0x50u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01019fa0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1019fa0); }
 let mut pc: u32 = 0x1019fa0;
 loop { match pc {
 0x1019fa0 => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_01019fb0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1019fb0); }
 let mut pc: u32 = 0x1019fb0;
 loop { match pc {
 0x1019fb0 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1019fc3); f_01012610(cpu); if cpu.returned_to != 0x1019fc3 { return; }
  { let v: u32 = 0x40u32.wrapping_add(cpu.eax); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.ebx), v); }
  { let v: u8 = cpu.r8(0xffffffd5u32.wrapping_add(cpu.ebx)); Cpu::set_high8(&mut cpu.eax, v); }
  { let v: u32 = 0x11755b4u32; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebx), v); }
  { let v: u8 = ((cpu.eax >> 8) as u8) | 0x1u8; Cpu::set_high8(&mut cpu.eax, v); }
  { let v: u8 = ((cpu.eax >> 8) as u8); cpu.w8(0xffffffd5u32.wrapping_add(cpu.ebx), v); }
  { let v: u8 = cpu.r8(0x21u32.wrapping_add(cpu.esi)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x12u32.wrapping_add(cpu.ebx), v); }
  { let v: u8 = cpu.r8(0x22u32.wrapping_add(cpu.esi)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x13u32.wrapping_add(cpu.ebx), v); }
  { let v: u8 = cpu.r8(0x23u32.wrapping_add(cpu.esi)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x14u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x26u32.wrapping_add(cpu.esi)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.shl32(cpu.eax, 16u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.ebx), v); }
  { let v: u8 = cpu.r8(0x27u32.wrapping_add(cpu.esi)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x15u32.wrapping_add(cpu.ebx), v); }
  { let v: u16 = cpu.r8(0x28u32.wrapping_add(cpu.esi)) as i8 as i16 as u16; Cpu::set_low16(&mut cpu.eax, v); }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0x10u32.wrapping_add(cpu.ebx), v); }
  { let v: u8 = cpu.r8(0x25u32.wrapping_add(cpu.esi)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x16u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x11u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 24u32); cpu.eax = v; }
  { let v: u32 = cpu.ebx.wrapping_sub(0x40u32); cpu.ebx = v; }
  { cpu.and8((cpu.eax as u8), 0x4u8); }
  if cpu.zf { pc = 0x101a026; continue; }
  pc = 0x101a022; continue;
 }
 0x101a022 => {
  { let v: u8 = cpu.r8(0x17u32.wrapping_add(cpu.ebx)) | 0x80u8; cpu.w8(0x17u32.wrapping_add(cpu.ebx), v); }
  pc = 0x101a026; continue;
 }
 0x101a026 => {
  { let v: u32 = cpu.r32(0x50u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 24u32); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x6u32); }
  if !cpu.zf { pc = 0x101a04b; continue; }
  pc = 0x101a031; continue;
 }
 0x101a031 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x24u32.wrapping_add(cpu.esi)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.eax.wrapping_add(cpu.eax); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x101a03e); f_010175cc(cpu); if cpu.returned_to != 0x101a03e { return; }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0x4eu32.wrapping_add(cpu.ebx), v); }
  { let v: u16 = cpu.r16(0x1eu32.wrapping_add(cpu.ebx)); Cpu::set_low16(&mut cpu.eax, v); }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x101a05a; continue;
 }
 0x101a04b => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x24u32.wrapping_add(cpu.esi)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0x4eu32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 16u32); cpu.eax = v; }
  pc = 0x101a05a; continue;
 }
 0x101a05a => {
  { let v: u16 = (cpu.eax as u16); cpu.w16(0x4cu32.wrapping_add(cpu.ebx), v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u8 = 0x0u8; cpu.w8(0x57u32.wrapping_add(cpu.ebx), v); }
  let t = cpu.r32(0x18u32.wrapping_add(cpu.eax)); cpu.push(0x101a06b); cpu.call(t); if cpu.returned_to != 0x101a06b { return; }
  { let v: u8 = cpu.r8(0x15u32.wrapping_add(cpu.ebx)); Cpu::set_high8(&mut cpu.edx, v); }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u8 = cpu.or8(((cpu.edx >> 8) as u8), 0x1u8); Cpu::set_high8(&mut cpu.edx, v); }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u8 = ((cpu.edx >> 8) as u8); cpu.w8(0x15u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0101a07c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x101a07c); }
 let mut pc: u32 = 0x101a07c;
 loop { match pc {
 0x101a07c => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x30u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x44u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  pc = 0x101a08a; continue;
 }
 0x101a08a => {
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { cpu.sub32(cpu.edi, 0xffffffffu32); }
  if cpu.zf { pc = 0x101a0fd; continue; }
  pc = 0x101a090; continue;
 }
 0x101a090 => {
  { let v = 0x29u32; cpu.push(v); }
  { let v: u32 = 0x4u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x48u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x101a0a1); f_010cf7fc(cpu); if cpu.returned_to != 0x101a0a1 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v = 0x58u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x119b500u32); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x101a0b2); f_0101679c(cpu); if cpu.returned_to != 0x101a0b2 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x101a0c5; continue; }
  pc = 0x101a0b9; continue;
 }
 0x101a0b9 => {
  { let v: u32 = cpu.esp; cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x101a0c2); f_01019fb0(cpu); if cpu.returned_to != 0x101a0c2 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x101a0c5; continue;
 }
 0x101a0c5 => {
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u8 = cpu.r8(0x33u32.wrapping_add(cpu.ecx)); Cpu::set_low8(&mut cpu.ecx, v); }
  { let v: u32 = cpu.and32(cpu.ecx, 0xffu32); cpu.ecx = v; }
  if cpu.zf { pc = 0x101a0e4; continue; }
  pc = 0x101a0d5; continue;
 }
 0x101a0d5 => {
  { let v: u32 = cpu.shl32(cpu.ecx, 2u32); cpu.ecx = v; }
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x36u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ebx.wrapping_add(cpu.ecx); cpu.ebx = v; }
  { let v: u8 = cpu.r8(0x17u32.wrapping_add(cpu.eax)) | 0x80u8; cpu.w8(0x17u32.wrapping_add(cpu.eax), v); }
  pc = 0x101a0ea; continue;
 }
 0x101a0e4 => {
  { let v: u16 = 0xffffu16; cpu.w16(0x36u32.wrapping_add(cpu.eax), v); }
  pc = 0x101a0ea; continue;
 }
 0x101a0ea => {
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u16 = (cpu.esi as u16); cpu.w16(0x34u32.wrapping_add(cpu.edx), v); }
  { let v: u8 = cpu.r8(0x32u32.wrapping_add(cpu.eax)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.eax & 0xffu32; cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.eax); cpu.esi = v; }
  cpu.poll(); pc = 0x101a08a; continue;
 }
 0x101a0fd => {
  { let v = 0x4u32; cpu.push(v); }
  { let v: u32 = 0x30u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x48u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x101a10e); f_010cf7fc(cpu); if cpu.returned_to != 0x101a10e { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = 0x2u32; cpu.push(v); }
  { let v: u32 = cpu.shl32(cpu.eax, 2u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x101a120); f_01106bbc(cpu); if cpu.returned_to != 0x101a120 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.edx, 2u32); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x119b504u32, v); }
  cpu.push(0x101a137); f_010cf7fc(cpu); if cpu.returned_to != 0x101a137 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v = 0x4u32; cpu.push(v); }
  { let v = 0x119b510u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x119b508u32, v); }
  cpu.push(0x101a150); f_010cf7fc(cpu); if cpu.returned_to != 0x101a150 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x119b510u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x101a160); f_01106bbc(cpu); if cpu.returned_to != 0x101a160 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x119b510u32); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x119b50cu32, v); }
  cpu.push(0x101a176); f_010cf7fc(cpu); if cpu.returned_to != 0x101a176 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x30u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0101a184(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x101a184); }
 let mut pc: u32 = 0x101a184;
 loop { match pc {
 0x101a184 => {
  { let v: u8 = 0x20u8; Cpu::set_low8(&mut cpu.eax, v); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0101a188(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x101a188); }
 let mut pc: u32 = 0x101a188;
 loop { match pc {
 0x101a188 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x1227d84u32); cpu.ebx = v; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x101a1a9; continue; }
  pc = 0x101a19a; continue;
 }
 0x101a19a => {
  { cpu.sub32(cpu.edx, cpu.r32(0x1227ca1u32)); }
  if !cpu.zf { pc = 0x101a1a9; continue; }
  pc = 0x101a1a2; continue;
 }
 0x101a1a2 => {
  { let v: u32 = cpu.r32(0x1227cddu32); cpu.eax = v; }
  pc = 0x101a1cb; continue;
 }
 0x101a1a9 => {
  { cpu.and8(cpu.r8(0x15u32.wrapping_add(cpu.eax)), 0x10u8); }
  { let v: u8 = (cpu.zf) as u8; Cpu::set_low8(&mut cpu.edx, v); }
  { let v: u32 = cpu.and32(cpu.edx, 0xffu32); cpu.edx = v; }
  if cpu.zf { pc = 0x101a1c8; continue; }
  pc = 0x101a1b8; continue;
 }
 0x101a1b8 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x101a1c4; continue; }
  pc = 0x101a1bf; continue;
 }
 0x101a1bf => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  pc = 0x101a1cb; continue;
 }
 0x101a1c4 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x101a1cb; continue;
 }
 0x101a1c8 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.eax = v; }
  pc = 0x101a1cb; continue;
 }
 0x101a1cb => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x101a1ee; continue; }
  pc = 0x101a1cf; continue;
 }
 0x101a1cf => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u16 = cpu.r16(0x18u32.wrapping_add(cpu.eax)); Cpu::set_low16(&mut cpu.edx, v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edx.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 2u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x1192d10u32); cpu.edx = v; }
  { let v: u8 = cpu.and8(cpu.r8(0x19u32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(2))), 0xfbu8); cpu.w8(0x19u32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(2)), v); }
  pc = 0x101a1ee; continue;
 }
 0x101a1ee => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0101a1f4(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x101a1f4); } r_0101a1f4(cpu, 0x101a1f4); }
pub fn f_0101a20c(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x101a20c); } r_0101a1f4(cpu, 0x101a20c); }
pub fn f_0101a22c(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x101a22c); } r_0101a1f4(cpu, 0x101a22c); }
fn r_0101a1f4(cpu: &mut Cpu, start: u32) {
 let mut pc: u32 = start;
 loop { match pc {
 0x101a1f4 => {
  { let v = cpu.rf80(0xa8c80101u32.wrapping_add(cpu.eax).wrapping_add(cpu.bases[3])); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.bases[3])).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.bases[3]), v); }
  { let v: u32 = cpu.dec32(cpu.ebx); cpu.ebx = v; }
  { cpu.cmps(1, 0); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.bases[3])).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.bases[3]), v); }
  { cpu.cmps(4, 0); }
  { cpu.cmps(4, 0); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.bases[3])).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.bases[3]), v); }
  { cpu.port_out((cpu.edx as u16), 1, (cpu.eax as u8) as u32); }
  { cpu.and8((cpu.eax as u8), 0x1u8); }
  { let v: u32 = cpu.r32(0xffffffa9u32.wrapping_add(cpu.edx).wrapping_add(cpu.bases[3])).wrapping_add(cpu.ebx); cpu.w32(0xffffffa9u32.wrapping_add(cpu.edx).wrapping_add(cpu.bases[3]), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.bases[3])).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.bases[3]), v); }
  pc = 0x101a20c; continue;
 }
 0x101a20c => {
  { cpu.port_out((cpu.edx as u16), 1, (cpu.eax as u8) as u32); }
  { cpu.and32(cpu.eax, 0xa9ee0101u32); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.bases[3])).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.bases[3]), v); }
  { let v: u32 = cpu.r32(0xaa090101u32.wrapping_add(cpu.edx).wrapping_add(cpu.bases[3])) | cpu.ebp; cpu.w32(0xaa090101u32.wrapping_add(cpu.edx).wrapping_add(cpu.bases[3]), v); }
  { let v: u32 = cpu.add32(cpu.r32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.bases[3])), cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.bases[3]), v); }
  cpu.unimplemented(0x101a21c, "Aaa");
  { cpu.stos(1, false); }
  { let v: u32 = cpu.add32(cpu.r32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.bases[3])), cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.bases[3]), v); }
  cpu.unimplemented(0x101a220, "Aaa");
  { cpu.stos(1, false); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.bases[3])).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.bases[3]), v); }
  { let v = cpu.pop(); cpu.set_segment(3, v as u16); }
  { cpu.stos(1, false); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.bases[3])).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.bases[3]), v); }
  { let v = cpu.pop(); cpu.set_segment(3, v as u16); }
  { cpu.stos(1, false); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.bases[3])).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.bases[3]), v); }
  pc = 0x101a22c; continue;
 }
 0x101a22c => {
  { cpu.port_out(0xabu16, 1, (cpu.eax as u8) as u32); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.bases[3])).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.bases[3]), v); }
  { cpu.stos(4, true); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.bases[3])).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.bases[3]), v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.stos(4, false); }
  { let v: u32 = cpu.add32(cpu.r32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.bases[3])), cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.bases[3]), v); }
  cpu.call(0x101a238); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
