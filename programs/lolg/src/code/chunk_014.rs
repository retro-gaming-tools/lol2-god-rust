#![allow(warnings)]
use recomp_runtime::Cpu;
use super::*;

pub fn f_0112d1c4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d1c4); }
 let mut pc: u32 = 0x112d1c4;
 loop { match pc {
 0x112d1c4 => {
  { cpu.interrupt(0x10); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d1c7(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d1c7); }
 let mut pc: u32 = 0x112d1c7;
 loop { match pc {
 0x112d1c7 => {
  { cpu.interrupt(0x11); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d1ca(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d1ca); }
 let mut pc: u32 = 0x112d1ca;
 loop { match pc {
 0x112d1ca => {
  { cpu.interrupt(0x12); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d1cd(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d1cd); }
 let mut pc: u32 = 0x112d1cd;
 loop { match pc {
 0x112d1cd => {
  { cpu.interrupt(0x13); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d1d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d1d0); }
 let mut pc: u32 = 0x112d1d0;
 loop { match pc {
 0x112d1d0 => {
  { cpu.interrupt(0x14); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d1d3(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d1d3); }
 let mut pc: u32 = 0x112d1d3;
 loop { match pc {
 0x112d1d3 => {
  { cpu.interrupt(0x15); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d1d6(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d1d6); }
 let mut pc: u32 = 0x112d1d6;
 loop { match pc {
 0x112d1d6 => {
  { cpu.interrupt(0x16); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d1d9(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d1d9); }
 let mut pc: u32 = 0x112d1d9;
 loop { match pc {
 0x112d1d9 => {
  { cpu.interrupt(0x17); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d1dc(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d1dc); }
 let mut pc: u32 = 0x112d1dc;
 loop { match pc {
 0x112d1dc => {
  { cpu.interrupt(0x18); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d1df(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d1df); }
 let mut pc: u32 = 0x112d1df;
 loop { match pc {
 0x112d1df => {
  { cpu.interrupt(0x19); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d1e2(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d1e2); }
 let mut pc: u32 = 0x112d1e2;
 loop { match pc {
 0x112d1e2 => {
  { cpu.interrupt(0x1a); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d1e5(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d1e5); }
 let mut pc: u32 = 0x112d1e5;
 loop { match pc {
 0x112d1e5 => {
  { cpu.interrupt(0x1b); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d1e8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d1e8); }
 let mut pc: u32 = 0x112d1e8;
 loop { match pc {
 0x112d1e8 => {
  { cpu.interrupt(0x1c); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d1eb(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d1eb); }
 let mut pc: u32 = 0x112d1eb;
 loop { match pc {
 0x112d1eb => {
  { cpu.interrupt(0x1d); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d1ee(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d1ee); }
 let mut pc: u32 = 0x112d1ee;
 loop { match pc {
 0x112d1ee => {
  { cpu.interrupt(0x1e); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d1f1(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d1f1); }
 let mut pc: u32 = 0x112d1f1;
 loop { match pc {
 0x112d1f1 => {
  { cpu.interrupt(0x1f); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d1f4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d1f4); }
 let mut pc: u32 = 0x112d1f4;
 loop { match pc {
 0x112d1f4 => {
  { cpu.interrupt(0x20); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d1f7(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d1f7); }
 let mut pc: u32 = 0x112d1f7;
 loop { match pc {
 0x112d1f7 => {
  { cpu.interrupt(0x21); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d1fa(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d1fa); }
 let mut pc: u32 = 0x112d1fa;
 loop { match pc {
 0x112d1fa => {
  { cpu.interrupt(0x22); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d1fd(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d1fd); }
 let mut pc: u32 = 0x112d1fd;
 loop { match pc {
 0x112d1fd => {
  { cpu.interrupt(0x23); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d200(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d200); }
 let mut pc: u32 = 0x112d200;
 loop { match pc {
 0x112d200 => {
  { cpu.interrupt(0x24); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d203(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d203); }
 let mut pc: u32 = 0x112d203;
 loop { match pc {
 0x112d203 => {
  { cpu.interrupt(0x25); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d206(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d206); }
 let mut pc: u32 = 0x112d206;
 loop { match pc {
 0x112d206 => {
  { cpu.interrupt(0x26); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d209(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d209); }
 let mut pc: u32 = 0x112d209;
 loop { match pc {
 0x112d209 => {
  { cpu.interrupt(0x27); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d20c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d20c); }
 let mut pc: u32 = 0x112d20c;
 loop { match pc {
 0x112d20c => {
  { cpu.interrupt(0x28); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d20f(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d20f); }
 let mut pc: u32 = 0x112d20f;
 loop { match pc {
 0x112d20f => {
  { cpu.interrupt(0x29); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d212(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d212); }
 let mut pc: u32 = 0x112d212;
 loop { match pc {
 0x112d212 => {
  { cpu.interrupt(0x2a); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d215(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d215); }
 let mut pc: u32 = 0x112d215;
 loop { match pc {
 0x112d215 => {
  { cpu.interrupt(0x2b); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d218(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d218); }
 let mut pc: u32 = 0x112d218;
 loop { match pc {
 0x112d218 => {
  { cpu.interrupt(0x2c); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d21b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d21b); }
 let mut pc: u32 = 0x112d21b;
 loop { match pc {
 0x112d21b => {
  { cpu.interrupt(0x2d); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d21e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d21e); }
 let mut pc: u32 = 0x112d21e;
 loop { match pc {
 0x112d21e => {
  { cpu.interrupt(0x2e); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d221(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d221); }
 let mut pc: u32 = 0x112d221;
 loop { match pc {
 0x112d221 => {
  { cpu.interrupt(0x2f); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d224(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d224); }
 let mut pc: u32 = 0x112d224;
 loop { match pc {
 0x112d224 => {
  { cpu.interrupt(0x30); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d227(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d227); }
 let mut pc: u32 = 0x112d227;
 loop { match pc {
 0x112d227 => {
  { cpu.interrupt(0x31); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d22a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d22a); }
 let mut pc: u32 = 0x112d22a;
 loop { match pc {
 0x112d22a => {
  { cpu.interrupt(0x32); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d22d(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d22d); }
 let mut pc: u32 = 0x112d22d;
 loop { match pc {
 0x112d22d => {
  { cpu.interrupt(0x33); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d230(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d230); }
 let mut pc: u32 = 0x112d230;
 loop { match pc {
 0x112d230 => {
  { cpu.interrupt(0x34); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d233(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d233); }
 let mut pc: u32 = 0x112d233;
 loop { match pc {
 0x112d233 => {
  { cpu.interrupt(0x35); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d236(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d236); }
 let mut pc: u32 = 0x112d236;
 loop { match pc {
 0x112d236 => {
  { cpu.interrupt(0x36); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d239(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d239); }
 let mut pc: u32 = 0x112d239;
 loop { match pc {
 0x112d239 => {
  { cpu.interrupt(0x37); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d23c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d23c); }
 let mut pc: u32 = 0x112d23c;
 loop { match pc {
 0x112d23c => {
  { cpu.interrupt(0x38); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d23f(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d23f); }
 let mut pc: u32 = 0x112d23f;
 loop { match pc {
 0x112d23f => {
  { cpu.interrupt(0x39); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d242(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d242); }
 let mut pc: u32 = 0x112d242;
 loop { match pc {
 0x112d242 => {
  { cpu.interrupt(0x3a); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d245(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d245); }
 let mut pc: u32 = 0x112d245;
 loop { match pc {
 0x112d245 => {
  { cpu.interrupt(0x3b); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d248(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d248); }
 let mut pc: u32 = 0x112d248;
 loop { match pc {
 0x112d248 => {
  { cpu.interrupt(0x3c); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d24b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d24b); }
 let mut pc: u32 = 0x112d24b;
 loop { match pc {
 0x112d24b => {
  { cpu.interrupt(0x3d); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d24e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d24e); }
 let mut pc: u32 = 0x112d24e;
 loop { match pc {
 0x112d24e => {
  { cpu.interrupt(0x3e); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d251(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d251); }
 let mut pc: u32 = 0x112d251;
 loop { match pc {
 0x112d251 => {
  { cpu.interrupt(0x3f); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d254(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d254); }
 let mut pc: u32 = 0x112d254;
 loop { match pc {
 0x112d254 => {
  { cpu.interrupt(0x40); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d257(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d257); }
 let mut pc: u32 = 0x112d257;
 loop { match pc {
 0x112d257 => {
  { cpu.interrupt(0x41); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d25a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d25a); }
 let mut pc: u32 = 0x112d25a;
 loop { match pc {
 0x112d25a => {
  { cpu.interrupt(0x42); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d25d(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d25d); }
 let mut pc: u32 = 0x112d25d;
 loop { match pc {
 0x112d25d => {
  { cpu.interrupt(0x43); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d260(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d260); }
 let mut pc: u32 = 0x112d260;
 loop { match pc {
 0x112d260 => {
  { cpu.interrupt(0x44); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d263(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d263); }
 let mut pc: u32 = 0x112d263;
 loop { match pc {
 0x112d263 => {
  { cpu.interrupt(0x45); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d266(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d266); }
 let mut pc: u32 = 0x112d266;
 loop { match pc {
 0x112d266 => {
  { cpu.interrupt(0x46); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d269(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d269); }
 let mut pc: u32 = 0x112d269;
 loop { match pc {
 0x112d269 => {
  { cpu.interrupt(0x47); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d26c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d26c); }
 let mut pc: u32 = 0x112d26c;
 loop { match pc {
 0x112d26c => {
  { cpu.interrupt(0x48); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d26f(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d26f); }
 let mut pc: u32 = 0x112d26f;
 loop { match pc {
 0x112d26f => {
  { cpu.interrupt(0x49); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d272(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d272); }
 let mut pc: u32 = 0x112d272;
 loop { match pc {
 0x112d272 => {
  { cpu.interrupt(0x4a); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d275(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d275); }
 let mut pc: u32 = 0x112d275;
 loop { match pc {
 0x112d275 => {
  { cpu.interrupt(0x4b); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d278(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d278); }
 let mut pc: u32 = 0x112d278;
 loop { match pc {
 0x112d278 => {
  { cpu.interrupt(0x4c); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d27b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d27b); }
 let mut pc: u32 = 0x112d27b;
 loop { match pc {
 0x112d27b => {
  { cpu.interrupt(0x4d); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d27e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d27e); }
 let mut pc: u32 = 0x112d27e;
 loop { match pc {
 0x112d27e => {
  { cpu.interrupt(0x4e); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d281(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d281); }
 let mut pc: u32 = 0x112d281;
 loop { match pc {
 0x112d281 => {
  { cpu.interrupt(0x4f); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d284(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d284); }
 let mut pc: u32 = 0x112d284;
 loop { match pc {
 0x112d284 => {
  { cpu.interrupt(0x50); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d287(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d287); }
 let mut pc: u32 = 0x112d287;
 loop { match pc {
 0x112d287 => {
  { cpu.interrupt(0x51); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d28a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d28a); }
 let mut pc: u32 = 0x112d28a;
 loop { match pc {
 0x112d28a => {
  { cpu.interrupt(0x52); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d28d(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d28d); }
 let mut pc: u32 = 0x112d28d;
 loop { match pc {
 0x112d28d => {
  { cpu.interrupt(0x53); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d290(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d290); }
 let mut pc: u32 = 0x112d290;
 loop { match pc {
 0x112d290 => {
  { cpu.interrupt(0x54); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d293(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d293); }
 let mut pc: u32 = 0x112d293;
 loop { match pc {
 0x112d293 => {
  { cpu.interrupt(0x55); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d296(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d296); }
 let mut pc: u32 = 0x112d296;
 loop { match pc {
 0x112d296 => {
  { cpu.interrupt(0x56); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d299(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d299); }
 let mut pc: u32 = 0x112d299;
 loop { match pc {
 0x112d299 => {
  { cpu.interrupt(0x57); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d29c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d29c); }
 let mut pc: u32 = 0x112d29c;
 loop { match pc {
 0x112d29c => {
  { cpu.interrupt(0x58); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d29f(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d29f); }
 let mut pc: u32 = 0x112d29f;
 loop { match pc {
 0x112d29f => {
  { cpu.interrupt(0x59); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d2a2(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d2a2); }
 let mut pc: u32 = 0x112d2a2;
 loop { match pc {
 0x112d2a2 => {
  { cpu.interrupt(0x5a); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d2a5(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d2a5); }
 let mut pc: u32 = 0x112d2a5;
 loop { match pc {
 0x112d2a5 => {
  { cpu.interrupt(0x5b); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d2a8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d2a8); }
 let mut pc: u32 = 0x112d2a8;
 loop { match pc {
 0x112d2a8 => {
  { cpu.interrupt(0x5c); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d2ab(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d2ab); }
 let mut pc: u32 = 0x112d2ab;
 loop { match pc {
 0x112d2ab => {
  { cpu.interrupt(0x5d); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d2ae(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d2ae); }
 let mut pc: u32 = 0x112d2ae;
 loop { match pc {
 0x112d2ae => {
  { cpu.interrupt(0x5e); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d2b1(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d2b1); }
 let mut pc: u32 = 0x112d2b1;
 loop { match pc {
 0x112d2b1 => {
  { cpu.interrupt(0x5f); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d2b4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d2b4); }
 let mut pc: u32 = 0x112d2b4;
 loop { match pc {
 0x112d2b4 => {
  { cpu.interrupt(0x60); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d2b7(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d2b7); }
 let mut pc: u32 = 0x112d2b7;
 loop { match pc {
 0x112d2b7 => {
  { cpu.interrupt(0x61); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d2ba(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d2ba); }
 let mut pc: u32 = 0x112d2ba;
 loop { match pc {
 0x112d2ba => {
  { cpu.interrupt(0x62); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d2bd(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d2bd); }
 let mut pc: u32 = 0x112d2bd;
 loop { match pc {
 0x112d2bd => {
  { cpu.interrupt(0x63); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d2c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d2c0); }
 let mut pc: u32 = 0x112d2c0;
 loop { match pc {
 0x112d2c0 => {
  { cpu.interrupt(0x64); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d2c3(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d2c3); }
 let mut pc: u32 = 0x112d2c3;
 loop { match pc {
 0x112d2c3 => {
  { cpu.interrupt(0x65); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d2c6(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d2c6); }
 let mut pc: u32 = 0x112d2c6;
 loop { match pc {
 0x112d2c6 => {
  { cpu.interrupt(0x66); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d2c9(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d2c9); }
 let mut pc: u32 = 0x112d2c9;
 loop { match pc {
 0x112d2c9 => {
  { cpu.interrupt(0x67); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d2cc(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d2cc); }
 let mut pc: u32 = 0x112d2cc;
 loop { match pc {
 0x112d2cc => {
  { cpu.interrupt(0x68); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d2cf(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d2cf); }
 let mut pc: u32 = 0x112d2cf;
 loop { match pc {
 0x112d2cf => {
  { cpu.interrupt(0x69); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d2d2(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d2d2); }
 let mut pc: u32 = 0x112d2d2;
 loop { match pc {
 0x112d2d2 => {
  { cpu.interrupt(0x6a); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d2d5(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d2d5); }
 let mut pc: u32 = 0x112d2d5;
 loop { match pc {
 0x112d2d5 => {
  { cpu.interrupt(0x6b); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d2d8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d2d8); }
 let mut pc: u32 = 0x112d2d8;
 loop { match pc {
 0x112d2d8 => {
  { cpu.interrupt(0x6c); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d2db(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d2db); }
 let mut pc: u32 = 0x112d2db;
 loop { match pc {
 0x112d2db => {
  { cpu.interrupt(0x6d); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d2de(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d2de); }
 let mut pc: u32 = 0x112d2de;
 loop { match pc {
 0x112d2de => {
  { cpu.interrupt(0x6e); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d2e1(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d2e1); }
 let mut pc: u32 = 0x112d2e1;
 loop { match pc {
 0x112d2e1 => {
  { cpu.interrupt(0x6f); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d2e4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d2e4); }
 let mut pc: u32 = 0x112d2e4;
 loop { match pc {
 0x112d2e4 => {
  { cpu.interrupt(0x70); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d2e7(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d2e7); }
 let mut pc: u32 = 0x112d2e7;
 loop { match pc {
 0x112d2e7 => {
  { cpu.interrupt(0x71); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d2ea(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d2ea); }
 let mut pc: u32 = 0x112d2ea;
 loop { match pc {
 0x112d2ea => {
  { cpu.interrupt(0x72); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d2ed(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d2ed); }
 let mut pc: u32 = 0x112d2ed;
 loop { match pc {
 0x112d2ed => {
  { cpu.interrupt(0x73); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d2f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d2f0); }
 let mut pc: u32 = 0x112d2f0;
 loop { match pc {
 0x112d2f0 => {
  { cpu.interrupt(0x74); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d2f3(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d2f3); }
 let mut pc: u32 = 0x112d2f3;
 loop { match pc {
 0x112d2f3 => {
  { cpu.interrupt(0x75); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d2f6(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d2f6); }
 let mut pc: u32 = 0x112d2f6;
 loop { match pc {
 0x112d2f6 => {
  { cpu.interrupt(0x76); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d2f9(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d2f9); }
 let mut pc: u32 = 0x112d2f9;
 loop { match pc {
 0x112d2f9 => {
  { cpu.interrupt(0x77); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d2fc(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d2fc); }
 let mut pc: u32 = 0x112d2fc;
 loop { match pc {
 0x112d2fc => {
  { cpu.interrupt(0x78); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d2ff(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d2ff); }
 let mut pc: u32 = 0x112d2ff;
 loop { match pc {
 0x112d2ff => {
  { cpu.interrupt(0x79); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d302(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d302); }
 let mut pc: u32 = 0x112d302;
 loop { match pc {
 0x112d302 => {
  { cpu.interrupt(0x7a); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d305(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d305); }
 let mut pc: u32 = 0x112d305;
 loop { match pc {
 0x112d305 => {
  { cpu.interrupt(0x7b); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d308(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d308); }
 let mut pc: u32 = 0x112d308;
 loop { match pc {
 0x112d308 => {
  { cpu.interrupt(0x7c); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d30b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d30b); }
 let mut pc: u32 = 0x112d30b;
 loop { match pc {
 0x112d30b => {
  { cpu.interrupt(0x7d); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d30e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d30e); }
 let mut pc: u32 = 0x112d30e;
 loop { match pc {
 0x112d30e => {
  { cpu.interrupt(0x7e); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d311(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d311); }
 let mut pc: u32 = 0x112d311;
 loop { match pc {
 0x112d311 => {
  { cpu.interrupt(0x7f); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d314(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d314); }
 let mut pc: u32 = 0x112d314;
 loop { match pc {
 0x112d314 => {
  { cpu.interrupt(0x80); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d317(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d317); }
 let mut pc: u32 = 0x112d317;
 loop { match pc {
 0x112d317 => {
  { cpu.interrupt(0x81); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d31a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d31a); }
 let mut pc: u32 = 0x112d31a;
 loop { match pc {
 0x112d31a => {
  { cpu.interrupt(0x82); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d31d(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d31d); }
 let mut pc: u32 = 0x112d31d;
 loop { match pc {
 0x112d31d => {
  { cpu.interrupt(0x83); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d320(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d320); }
 let mut pc: u32 = 0x112d320;
 loop { match pc {
 0x112d320 => {
  { cpu.interrupt(0x84); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d323(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d323); }
 let mut pc: u32 = 0x112d323;
 loop { match pc {
 0x112d323 => {
  { cpu.interrupt(0x85); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d326(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d326); }
 let mut pc: u32 = 0x112d326;
 loop { match pc {
 0x112d326 => {
  { cpu.interrupt(0x86); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d329(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d329); }
 let mut pc: u32 = 0x112d329;
 loop { match pc {
 0x112d329 => {
  { cpu.interrupt(0x87); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d32c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d32c); }
 let mut pc: u32 = 0x112d32c;
 loop { match pc {
 0x112d32c => {
  { cpu.interrupt(0x88); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d32f(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d32f); }
 let mut pc: u32 = 0x112d32f;
 loop { match pc {
 0x112d32f => {
  { cpu.interrupt(0x89); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d332(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d332); }
 let mut pc: u32 = 0x112d332;
 loop { match pc {
 0x112d332 => {
  { cpu.interrupt(0x8a); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d335(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d335); }
 let mut pc: u32 = 0x112d335;
 loop { match pc {
 0x112d335 => {
  { cpu.interrupt(0x8b); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d338(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d338); }
 let mut pc: u32 = 0x112d338;
 loop { match pc {
 0x112d338 => {
  { cpu.interrupt(0x8c); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d33b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d33b); }
 let mut pc: u32 = 0x112d33b;
 loop { match pc {
 0x112d33b => {
  { cpu.interrupt(0x8d); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d33e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d33e); }
 let mut pc: u32 = 0x112d33e;
 loop { match pc {
 0x112d33e => {
  { cpu.interrupt(0x8e); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d341(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d341); }
 let mut pc: u32 = 0x112d341;
 loop { match pc {
 0x112d341 => {
  { cpu.interrupt(0x8f); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d344(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d344); }
 let mut pc: u32 = 0x112d344;
 loop { match pc {
 0x112d344 => {
  { cpu.interrupt(0x90); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d347(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d347); }
 let mut pc: u32 = 0x112d347;
 loop { match pc {
 0x112d347 => {
  { cpu.interrupt(0x91); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d34a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d34a); }
 let mut pc: u32 = 0x112d34a;
 loop { match pc {
 0x112d34a => {
  { cpu.interrupt(0x92); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d34d(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d34d); }
 let mut pc: u32 = 0x112d34d;
 loop { match pc {
 0x112d34d => {
  { cpu.interrupt(0x93); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d350(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d350); }
 let mut pc: u32 = 0x112d350;
 loop { match pc {
 0x112d350 => {
  { cpu.interrupt(0x94); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d353(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d353); }
 let mut pc: u32 = 0x112d353;
 loop { match pc {
 0x112d353 => {
  { cpu.interrupt(0x95); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d356(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d356); }
 let mut pc: u32 = 0x112d356;
 loop { match pc {
 0x112d356 => {
  { cpu.interrupt(0x96); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d359(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d359); }
 let mut pc: u32 = 0x112d359;
 loop { match pc {
 0x112d359 => {
  { cpu.interrupt(0x97); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d35c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d35c); }
 let mut pc: u32 = 0x112d35c;
 loop { match pc {
 0x112d35c => {
  { cpu.interrupt(0x98); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d35f(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d35f); }
 let mut pc: u32 = 0x112d35f;
 loop { match pc {
 0x112d35f => {
  { cpu.interrupt(0x99); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d362(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d362); }
 let mut pc: u32 = 0x112d362;
 loop { match pc {
 0x112d362 => {
  { cpu.interrupt(0x9a); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d365(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d365); }
 let mut pc: u32 = 0x112d365;
 loop { match pc {
 0x112d365 => {
  { cpu.interrupt(0x9b); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d368(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d368); }
 let mut pc: u32 = 0x112d368;
 loop { match pc {
 0x112d368 => {
  { cpu.interrupt(0x9c); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d36b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d36b); }
 let mut pc: u32 = 0x112d36b;
 loop { match pc {
 0x112d36b => {
  { cpu.interrupt(0x9d); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d36e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d36e); }
 let mut pc: u32 = 0x112d36e;
 loop { match pc {
 0x112d36e => {
  { cpu.interrupt(0x9e); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d371(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d371); }
 let mut pc: u32 = 0x112d371;
 loop { match pc {
 0x112d371 => {
  { cpu.interrupt(0x9f); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d374(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d374); }
 let mut pc: u32 = 0x112d374;
 loop { match pc {
 0x112d374 => {
  { cpu.interrupt(0xa0); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d377(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d377); }
 let mut pc: u32 = 0x112d377;
 loop { match pc {
 0x112d377 => {
  { cpu.interrupt(0xa1); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d37a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d37a); }
 let mut pc: u32 = 0x112d37a;
 loop { match pc {
 0x112d37a => {
  { cpu.interrupt(0xa2); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d37d(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d37d); }
 let mut pc: u32 = 0x112d37d;
 loop { match pc {
 0x112d37d => {
  { cpu.interrupt(0xa3); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d380(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d380); }
 let mut pc: u32 = 0x112d380;
 loop { match pc {
 0x112d380 => {
  { cpu.interrupt(0xa4); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d383(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d383); }
 let mut pc: u32 = 0x112d383;
 loop { match pc {
 0x112d383 => {
  { cpu.interrupt(0xa5); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d386(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d386); }
 let mut pc: u32 = 0x112d386;
 loop { match pc {
 0x112d386 => {
  { cpu.interrupt(0xa6); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d389(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d389); }
 let mut pc: u32 = 0x112d389;
 loop { match pc {
 0x112d389 => {
  { cpu.interrupt(0xa7); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d38c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d38c); }
 let mut pc: u32 = 0x112d38c;
 loop { match pc {
 0x112d38c => {
  { cpu.interrupt(0xa8); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d38f(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d38f); }
 let mut pc: u32 = 0x112d38f;
 loop { match pc {
 0x112d38f => {
  { cpu.interrupt(0xa9); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d392(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d392); }
 let mut pc: u32 = 0x112d392;
 loop { match pc {
 0x112d392 => {
  { cpu.interrupt(0xaa); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d395(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d395); }
 let mut pc: u32 = 0x112d395;
 loop { match pc {
 0x112d395 => {
  { cpu.interrupt(0xab); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d398(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d398); }
 let mut pc: u32 = 0x112d398;
 loop { match pc {
 0x112d398 => {
  { cpu.interrupt(0xac); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d39b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d39b); }
 let mut pc: u32 = 0x112d39b;
 loop { match pc {
 0x112d39b => {
  { cpu.interrupt(0xad); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d39e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d39e); }
 let mut pc: u32 = 0x112d39e;
 loop { match pc {
 0x112d39e => {
  { cpu.interrupt(0xae); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d3a1(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d3a1); }
 let mut pc: u32 = 0x112d3a1;
 loop { match pc {
 0x112d3a1 => {
  { cpu.interrupt(0xaf); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d3a4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d3a4); }
 let mut pc: u32 = 0x112d3a4;
 loop { match pc {
 0x112d3a4 => {
  { cpu.interrupt(0xb0); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d3a7(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d3a7); }
 let mut pc: u32 = 0x112d3a7;
 loop { match pc {
 0x112d3a7 => {
  { cpu.interrupt(0xb1); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d3aa(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d3aa); }
 let mut pc: u32 = 0x112d3aa;
 loop { match pc {
 0x112d3aa => {
  { cpu.interrupt(0xb2); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d3ad(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d3ad); }
 let mut pc: u32 = 0x112d3ad;
 loop { match pc {
 0x112d3ad => {
  { cpu.interrupt(0xb3); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d3b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d3b0); }
 let mut pc: u32 = 0x112d3b0;
 loop { match pc {
 0x112d3b0 => {
  { cpu.interrupt(0xb4); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d3b3(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d3b3); }
 let mut pc: u32 = 0x112d3b3;
 loop { match pc {
 0x112d3b3 => {
  { cpu.interrupt(0xb5); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d3b6(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d3b6); }
 let mut pc: u32 = 0x112d3b6;
 loop { match pc {
 0x112d3b6 => {
  { cpu.interrupt(0xb6); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d3b9(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d3b9); }
 let mut pc: u32 = 0x112d3b9;
 loop { match pc {
 0x112d3b9 => {
  { cpu.interrupt(0xb7); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d3bc(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d3bc); }
 let mut pc: u32 = 0x112d3bc;
 loop { match pc {
 0x112d3bc => {
  { cpu.interrupt(0xb8); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d3bf(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d3bf); }
 let mut pc: u32 = 0x112d3bf;
 loop { match pc {
 0x112d3bf => {
  { cpu.interrupt(0xb9); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d3c2(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d3c2); }
 let mut pc: u32 = 0x112d3c2;
 loop { match pc {
 0x112d3c2 => {
  { cpu.interrupt(0xba); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d3c5(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d3c5); }
 let mut pc: u32 = 0x112d3c5;
 loop { match pc {
 0x112d3c5 => {
  { cpu.interrupt(0xbb); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d3c8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d3c8); }
 let mut pc: u32 = 0x112d3c8;
 loop { match pc {
 0x112d3c8 => {
  { cpu.interrupt(0xbc); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d3cb(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d3cb); }
 let mut pc: u32 = 0x112d3cb;
 loop { match pc {
 0x112d3cb => {
  { cpu.interrupt(0xbd); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d3ce(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d3ce); }
 let mut pc: u32 = 0x112d3ce;
 loop { match pc {
 0x112d3ce => {
  { cpu.interrupt(0xbe); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d3d1(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d3d1); }
 let mut pc: u32 = 0x112d3d1;
 loop { match pc {
 0x112d3d1 => {
  { cpu.interrupt(0xbf); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d3d4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d3d4); }
 let mut pc: u32 = 0x112d3d4;
 loop { match pc {
 0x112d3d4 => {
  { cpu.interrupt(0xc0); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d3d7(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d3d7); }
 let mut pc: u32 = 0x112d3d7;
 loop { match pc {
 0x112d3d7 => {
  { cpu.interrupt(0xc1); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d3da(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d3da); }
 let mut pc: u32 = 0x112d3da;
 loop { match pc {
 0x112d3da => {
  { cpu.interrupt(0xc2); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d3dd(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d3dd); }
 let mut pc: u32 = 0x112d3dd;
 loop { match pc {
 0x112d3dd => {
  { cpu.interrupt(0xc3); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d3e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d3e0); }
 let mut pc: u32 = 0x112d3e0;
 loop { match pc {
 0x112d3e0 => {
  { cpu.interrupt(0xc4); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d3e3(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d3e3); }
 let mut pc: u32 = 0x112d3e3;
 loop { match pc {
 0x112d3e3 => {
  { cpu.interrupt(0xc5); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d3e6(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d3e6); }
 let mut pc: u32 = 0x112d3e6;
 loop { match pc {
 0x112d3e6 => {
  { cpu.interrupt(0xc6); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d3e9(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d3e9); }
 let mut pc: u32 = 0x112d3e9;
 loop { match pc {
 0x112d3e9 => {
  { cpu.interrupt(0xc7); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d3ec(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d3ec); }
 let mut pc: u32 = 0x112d3ec;
 loop { match pc {
 0x112d3ec => {
  { cpu.interrupt(0xc8); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d3ef(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d3ef); }
 let mut pc: u32 = 0x112d3ef;
 loop { match pc {
 0x112d3ef => {
  { cpu.interrupt(0xc9); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d3f2(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d3f2); }
 let mut pc: u32 = 0x112d3f2;
 loop { match pc {
 0x112d3f2 => {
  { cpu.interrupt(0xca); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d3f5(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d3f5); }
 let mut pc: u32 = 0x112d3f5;
 loop { match pc {
 0x112d3f5 => {
  { cpu.interrupt(0xcb); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d3f8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d3f8); }
 let mut pc: u32 = 0x112d3f8;
 loop { match pc {
 0x112d3f8 => {
  { cpu.interrupt(0xcc); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d3fb(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d3fb); }
 let mut pc: u32 = 0x112d3fb;
 loop { match pc {
 0x112d3fb => {
  { cpu.interrupt(0xcd); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d3fe(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d3fe); }
 let mut pc: u32 = 0x112d3fe;
 loop { match pc {
 0x112d3fe => {
  { cpu.interrupt(0xce); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d401(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d401); }
 let mut pc: u32 = 0x112d401;
 loop { match pc {
 0x112d401 => {
  { cpu.interrupt(0xcf); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d404(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d404); }
 let mut pc: u32 = 0x112d404;
 loop { match pc {
 0x112d404 => {
  { cpu.interrupt(0xd0); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d407(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d407); }
 let mut pc: u32 = 0x112d407;
 loop { match pc {
 0x112d407 => {
  { cpu.interrupt(0xd1); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d40a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d40a); }
 let mut pc: u32 = 0x112d40a;
 loop { match pc {
 0x112d40a => {
  { cpu.interrupt(0xd2); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d40d(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d40d); }
 let mut pc: u32 = 0x112d40d;
 loop { match pc {
 0x112d40d => {
  { cpu.interrupt(0xd3); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d410(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d410); }
 let mut pc: u32 = 0x112d410;
 loop { match pc {
 0x112d410 => {
  { cpu.interrupt(0xd4); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d413(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d413); }
 let mut pc: u32 = 0x112d413;
 loop { match pc {
 0x112d413 => {
  { cpu.interrupt(0xd5); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d416(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d416); }
 let mut pc: u32 = 0x112d416;
 loop { match pc {
 0x112d416 => {
  { cpu.interrupt(0xd6); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d419(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d419); }
 let mut pc: u32 = 0x112d419;
 loop { match pc {
 0x112d419 => {
  { cpu.interrupt(0xd7); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d41c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d41c); }
 let mut pc: u32 = 0x112d41c;
 loop { match pc {
 0x112d41c => {
  { cpu.interrupt(0xd8); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d41f(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d41f); }
 let mut pc: u32 = 0x112d41f;
 loop { match pc {
 0x112d41f => {
  { cpu.interrupt(0xd9); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d422(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d422); }
 let mut pc: u32 = 0x112d422;
 loop { match pc {
 0x112d422 => {
  { cpu.interrupt(0xda); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d425(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d425); }
 let mut pc: u32 = 0x112d425;
 loop { match pc {
 0x112d425 => {
  { cpu.interrupt(0xdb); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d428(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d428); }
 let mut pc: u32 = 0x112d428;
 loop { match pc {
 0x112d428 => {
  { cpu.interrupt(0xdc); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d42b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d42b); }
 let mut pc: u32 = 0x112d42b;
 loop { match pc {
 0x112d42b => {
  { cpu.interrupt(0xdd); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d42e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d42e); }
 let mut pc: u32 = 0x112d42e;
 loop { match pc {
 0x112d42e => {
  { cpu.interrupt(0xde); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d431(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d431); }
 let mut pc: u32 = 0x112d431;
 loop { match pc {
 0x112d431 => {
  { cpu.interrupt(0xdf); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d434(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d434); }
 let mut pc: u32 = 0x112d434;
 loop { match pc {
 0x112d434 => {
  { cpu.interrupt(0xe0); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d437(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d437); }
 let mut pc: u32 = 0x112d437;
 loop { match pc {
 0x112d437 => {
  { cpu.interrupt(0xe1); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d43a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d43a); }
 let mut pc: u32 = 0x112d43a;
 loop { match pc {
 0x112d43a => {
  { cpu.interrupt(0xe2); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d43d(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d43d); }
 let mut pc: u32 = 0x112d43d;
 loop { match pc {
 0x112d43d => {
  { cpu.interrupt(0xe3); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d440(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d440); }
 let mut pc: u32 = 0x112d440;
 loop { match pc {
 0x112d440 => {
  { cpu.interrupt(0xe4); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d443(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d443); }
 let mut pc: u32 = 0x112d443;
 loop { match pc {
 0x112d443 => {
  { cpu.interrupt(0xe5); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d446(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d446); }
 let mut pc: u32 = 0x112d446;
 loop { match pc {
 0x112d446 => {
  { cpu.interrupt(0xe6); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d449(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d449); }
 let mut pc: u32 = 0x112d449;
 loop { match pc {
 0x112d449 => {
  { cpu.interrupt(0xe7); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d44c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d44c); }
 let mut pc: u32 = 0x112d44c;
 loop { match pc {
 0x112d44c => {
  { cpu.interrupt(0xe8); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d44f(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d44f); }
 let mut pc: u32 = 0x112d44f;
 loop { match pc {
 0x112d44f => {
  { cpu.interrupt(0xe9); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d452(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d452); }
 let mut pc: u32 = 0x112d452;
 loop { match pc {
 0x112d452 => {
  { cpu.interrupt(0xea); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d455(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d455); }
 let mut pc: u32 = 0x112d455;
 loop { match pc {
 0x112d455 => {
  { cpu.interrupt(0xeb); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d458(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d458); }
 let mut pc: u32 = 0x112d458;
 loop { match pc {
 0x112d458 => {
  { cpu.interrupt(0xec); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d45b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d45b); }
 let mut pc: u32 = 0x112d45b;
 loop { match pc {
 0x112d45b => {
  { cpu.interrupt(0xed); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d45e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d45e); }
 let mut pc: u32 = 0x112d45e;
 loop { match pc {
 0x112d45e => {
  { cpu.interrupt(0xee); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d461(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d461); }
 let mut pc: u32 = 0x112d461;
 loop { match pc {
 0x112d461 => {
  { cpu.interrupt(0xef); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d464(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d464); }
 let mut pc: u32 = 0x112d464;
 loop { match pc {
 0x112d464 => {
  { cpu.interrupt(0xf0); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d467(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d467); }
 let mut pc: u32 = 0x112d467;
 loop { match pc {
 0x112d467 => {
  { cpu.interrupt(0xf1); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d46a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d46a); }
 let mut pc: u32 = 0x112d46a;
 loop { match pc {
 0x112d46a => {
  { cpu.interrupt(0xf2); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d46d(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d46d); }
 let mut pc: u32 = 0x112d46d;
 loop { match pc {
 0x112d46d => {
  { cpu.interrupt(0xf3); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d470(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d470); }
 let mut pc: u32 = 0x112d470;
 loop { match pc {
 0x112d470 => {
  { cpu.interrupt(0xf4); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d473(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d473); }
 let mut pc: u32 = 0x112d473;
 loop { match pc {
 0x112d473 => {
  { cpu.interrupt(0xf5); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d476(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d476); }
 let mut pc: u32 = 0x112d476;
 loop { match pc {
 0x112d476 => {
  { cpu.interrupt(0xf6); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d479(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d479); }
 let mut pc: u32 = 0x112d479;
 loop { match pc {
 0x112d479 => {
  { cpu.interrupt(0xf7); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d47c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d47c); }
 let mut pc: u32 = 0x112d47c;
 loop { match pc {
 0x112d47c => {
  { cpu.interrupt(0xf8); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d47f(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d47f); }
 let mut pc: u32 = 0x112d47f;
 loop { match pc {
 0x112d47f => {
  { cpu.interrupt(0xf9); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d482(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d482); }
 let mut pc: u32 = 0x112d482;
 loop { match pc {
 0x112d482 => {
  { cpu.interrupt(0xfa); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d485(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d485); }
 let mut pc: u32 = 0x112d485;
 loop { match pc {
 0x112d485 => {
  { cpu.interrupt(0xfb); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d488(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d488); }
 let mut pc: u32 = 0x112d488;
 loop { match pc {
 0x112d488 => {
  { cpu.interrupt(0xfc); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d48b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d48b); }
 let mut pc: u32 = 0x112d48b;
 loop { match pc {
 0x112d48b => {
  { cpu.interrupt(0xfd); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d48e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d48e); }
 let mut pc: u32 = 0x112d48e;
 loop { match pc {
 0x112d48e => {
  { cpu.interrupt(0xfe); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d491(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d491); }
 let mut pc: u32 = 0x112d491;
 loop { match pc {
 0x112d491 => {
  { cpu.interrupt(0xff); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d494(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d494); }
 let mut pc: u32 = 0x112d494;
 loop { match pc {
 0x112d494 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u8 = (cpu.eax as u8) & 0xfeu8; Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.sub32(cpu.eax, 0x4u32); cpu.eax = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d4b6(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d4b6); }
 let mut pc: u32 = 0x112d4b6;
 loop { match pc {
 0x112d4b6 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x7u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u8 = (cpu.eax as u8) & 0xfcu8; Cpu::set_low8(&mut cpu.eax, v); }
  { cpu.sub32(cpu.eax, cpu.edx); }
  if !cpu.cf { pc = 0x112d4db; continue; }
  pc = 0x112d4d6; continue;
 }
 0x112d4d6 => {
  { let v: u32 = 0xffffffffu32; cpu.eax = v; }
  pc = 0x112d4db; continue;
 }
 0x112d4db => {
  { cpu.sub32(cpu.eax, 0xcu32); }
  if !cpu.cf { pc = 0x112d4e5; continue; }
  pc = 0x112d4e0; continue;
 }
 0x112d4e0 => {
  { let v: u32 = 0xcu32; cpu.eax = v; }
  pc = 0x112d4e5; continue;
 }
 0x112d4e5 => {
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.esi); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u8 = (cpu.edx as u8) & 0xfeu8; Cpu::set_low8(&mut cpu.edx, v); }
  { cpu.sub32(cpu.eax, cpu.edx); }
  if (cpu.cf || cpu.zf) { pc = 0x112d5ff; continue; }
  pc = 0x112d4f8; continue;
 }
 0x112d4f8 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.edi.wrapping_add(cpu.edx); cpu.edi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x112d502; continue;
 }
 0x112d502 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if !cpu.zf { pc = 0x112d517; continue; }
  pc = 0x112d50d; continue;
 }
 0x112d50d => {
  { let v: u32 = 0x2u32; cpu.eax = v; }
  pc = 0x112d659; continue;
 }
 0x112d517 => {
  { cpu.and8(cpu.r8(0xcu32.wrapping_add(cpu.esp)), 0x1u8); }
  if !cpu.zf { pc = 0x112d5f8; continue; }
  pc = 0x112d522; continue;
 }
 0x112d522 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = (cpu.segments[3] as u32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x118976cu32; cpu.eax = v; }
  { cpu.sub16((cpu.edx as u16), cpu.r16(0x24u32.wrapping_add(cpu.esp))); }
  if !cpu.zf { pc = 0x112d558; continue; }
  pc = 0x112d53e; continue;
 }
 0x112d53e => {
  { let v: u32 = cpu.r32(0x118976cu32); cpu.ebx = v; }
  pc = 0x112d551; continue;
 }
 0x112d546 => {
  { cpu.sub32(cpu.ebx, cpu.esi); }
  if (!cpu.cf && !cpu.zf) { pc = 0x112d54e; continue; }
  pc = 0x112d54a; continue;
 }
 0x112d54a => {
  { cpu.sub32(cpu.esi, cpu.ecx); }
  if cpu.cf { pc = 0x112d558; continue; }
  pc = 0x112d54e; continue;
 }
 0x112d54e => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.ebx = v; }
  pc = 0x112d551; continue;
 }
 0x112d551 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if !cpu.zf { cpu.poll(); pc = 0x112d546; continue; }
  pc = 0x112d558; continue;
 }
 0x112d558 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { cpu.sub32(cpu.edi, cpu.edx); }
  if !cpu.zf { pc = 0x112d565; continue; }
  pc = 0x112d55f; continue;
 }
 0x112d55f => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.ebx), v); }
  pc = 0x112d565; continue;
 }
 0x112d565 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if cpu.cf { pc = 0x112d577; continue; }
  pc = 0x112d570; continue;
 }
 0x112d570 => {
  { let v: u32 = cpu.eax.wrapping_sub(cpu.ecx); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0xcu32); }
  if !cpu.cf { pc = 0x112d5b3; continue; }
  pc = 0x112d577; continue;
 }
 0x112d577 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u8 = ((cpu.edx >> 8) as u8) ^ ((cpu.edx >> 8) as u8); Cpu::set_high8(&mut cpu.edx, v); }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u8 = ((cpu.edx >> 8) as u8); cpu.w8(0x127a769u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x1cu32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.sub32(cpu.eax, cpu.edx); }
  if cpu.cf { pc = 0x112d5ea; continue; }
  pc = 0x112d5ae; continue;
 }
 0x112d5ae => {
  pc = 0x112d657; continue;
 }
 0x112d5b3 => {
  { let v: u32 = cpu.edi.wrapping_add(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u8 = (cpu.edx as u8) ^ (cpu.edx as u8); Cpu::set_low8(&mut cpu.edx, v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x127a769u32, v); }
  pc = 0x112d659; continue;
 }
 0x112d5ea => {
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.eax); cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_add(cpu.eax); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.ebp), v); }
  cpu.poll(); pc = 0x112d502; continue;
 }
 0x112d5f8 => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  pc = 0x112d659; continue;
 }
 0x112d5ff => {
  { let v: u32 = cpu.edx.wrapping_sub(cpu.eax); cpu.edx = v; }
  { cpu.sub32(cpu.edx, 0xcu32); }
  if cpu.cf { pc = 0x112d657; continue; }
  pc = 0x112d606; continue;
 }
 0x112d606 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esp)); cpu.ebp = v; }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u8 = (cpu.edx as u8) | 0x1u8; Cpu::set_low8(&mut cpu.edx, v); }
  { let v: u16 = (cpu.edi as u16) | 0x1u16; Cpu::set_low16(&mut cpu.edi, v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ebp.wrapping_mul(1)); cpu.ecx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x118976cu32; cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = (cpu.segments[3] as u32); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { cpu.sub16((cpu.edx as u16), cpu.r16(0x24u32.wrapping_add(cpu.esp))); }
  if !cpu.zf { pc = 0x112d645; continue; }
  pc = 0x112d62b; continue;
 }
 0x112d62b => {
  { let v: u32 = cpu.r32(0x118976cu32); cpu.ebx = v; }
  pc = 0x112d63e; continue;
 }
 0x112d633 => {
  { cpu.sub32(cpu.ebx, cpu.esi); }
  if (!cpu.cf && !cpu.zf) { pc = 0x112d63b; continue; }
  pc = 0x112d637; continue;
 }
 0x112d637 => {
  { cpu.sub32(cpu.esi, cpu.edi); }
  if cpu.cf { pc = 0x112d645; continue; }
  pc = 0x112d63b; continue;
 }
 0x112d63b => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.ebx = v; }
  pc = 0x112d63e; continue;
 }
 0x112d63e => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.edi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if !cpu.zf { cpu.poll(); pc = 0x112d633; continue; }
  pc = 0x112d645; continue;
 }
 0x112d645 => {
  { let v: u32 = cpu.inc32(cpu.r32(0x18u32.wrapping_add(cpu.ebx))); cpu.w32(0x18u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x112d654); f_011167ef(cpu); if cpu.returned_to != 0x112d654 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x112d657; continue;
 }
 0x112d657 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x112d659; continue;
 }
 0x112d659 => {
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
pub fn f_0112d661(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d661); }
 let mut pc: u32 = 0x112d661;
 loop { match pc {
 0x112d661 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u8 = (cpu.ebx as u8) & 0xfeu8; Cpu::set_low8(&mut cpu.ebx, v); }
  pc = 0x112d672; continue;
 }
 0x112d672 => {
  { let v: u32 = cpu.esp; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = (cpu.segments[3] as u32); cpu.edx = v; }
  { let v: u32 = 0x118976cu32; cpu.eax = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u16 = (cpu.edx as u16); Cpu::set_low16(&mut cpu.eax, v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x112d689); f_0112d4b6(cpu); if cpu.returned_to != 0x112d689 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x112d696; continue; }
  pc = 0x112d692; continue;
 }
 0x112d692 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  pc = 0x112d6ea; continue;
 }
 0x112d696 => {
  { cpu.sub32(cpu.eax, 0x1u32); }
  if cpu.zf { pc = 0x112d6e8; continue; }
  pc = 0x112d69b; continue;
 }
 0x112d69b => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x1189a0au32); Cpu::set_low8(&mut cpu.eax, v); }
  { cpu.sub32(cpu.eax, 0x1u32); }
  if !cpu.zf { pc = 0x112d6b0; continue; }
  pc = 0x112d6a7; continue;
 }
 0x112d6a7 => {
  { cpu.sub8(cpu.r8(0x1189a0bu32), 0x0u8); }
  if cpu.zf { pc = 0x112d6bc; continue; }
  pc = 0x112d6b0; continue;
 }
 0x112d6b0 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x1189a0au32); Cpu::set_low8(&mut cpu.eax, v); }
  { cpu.sub32(cpu.eax, 0x9u32); }
  if !cpu.zf { pc = 0x112d6c0; continue; }
  pc = 0x112d6bc; continue;
 }
 0x112d6bc => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x112d6c5; continue;
 }
 0x112d6c0 => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  pc = 0x112d6c5; continue;
 }
 0x112d6c5 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x112d6e8; continue; }
  pc = 0x112d6c9; continue;
 }
 0x112d6c9 => {
  { cpu.sub32(cpu.edx, 0x2u32); }
  if !cpu.zf { cpu.poll(); pc = 0x112d672; continue; }
  pc = 0x112d6ce; continue;
 }
 0x112d6ce => {
  { cpu.and8((cpu.ebx as u8), 0x1u8); }
  if !cpu.zf { pc = 0x112d6e8; continue; }
  pc = 0x112d6d3; continue;
 }
 0x112d6d3 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x112d6dc); f_0112b89d(cpu); if cpu.returned_to != 0x112d6dc { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x112d6e8; continue; }
  pc = 0x112d6e3; continue;
 }
 0x112d6e3 => {
  { let v: u8 = (cpu.ebx as u8) | 0x1u8; Cpu::set_low8(&mut cpu.ebx, v); }
  cpu.poll(); pc = 0x112d672; continue;
 }
 0x112d6e8 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x112d6ea; continue;
 }
 0x112d6ea => {
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d6f1(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d6f1); }
 let mut pc: u32 = 0x112d6f1;
 loop { match pc {
 0x112d6f1 => {
  { cpu.sub8(cpu.r8(0x118cce4u32), 0x0u8); }
  if cpu.zf { pc = 0x112d719; continue; }
  pc = 0x112d6fa; continue;
 }
 0x112d6fa => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u16 = cpu.r16(0x8u32.wrapping_add(cpu.esp)); Cpu::set_low16(&mut cpu.eax, v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.unimplemented(0x112d707, "Int3");
  pc = 0x112d710; continue;
 }
 0x112d710 => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x112d719 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d729(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d729); }
 let mut pc: u32 = 0x112d729;
 loop { match pc {
 0x112d729 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = (cpu.segments[3] as u32); cpu.eax = v; }
  { let v: u32 = cpu.eax & 0xffffu32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x112d73c); f_0112d6f1(cpu); if cpu.returned_to != 0x112d73c { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x112d755; continue; }
  pc = 0x112d743; continue;
 }
 0x112d743 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x112d752); f_0112d71c(cpu); if cpu.returned_to != 0x112d752 { return; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  pc = 0x112d755; continue;
 }
 0x112d755 => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d757(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d757); }
 let mut pc: u32 = 0x112d757;
 loop { match pc {
 0x112d757 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1174fa0u32; cpu.push(v); }
  cpu.push(0x112d763); f_0112d729(cpu); if cpu.returned_to != 0x112d763 { return; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d767(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d767); }
 let mut pc: u32 = 0x112d767;
 loop { match pc {
 0x112d767 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u8 = 0x2au8; Cpu::set_high8(&mut cpu.eax, v); }
  { cpu.interrupt(0x21); }
  { let v: u16 = (cpu.ecx as u16).wrapping_sub(0x76cu16); Cpu::set_low16(&mut cpu.ecx, v); }
  { let v: u8 = (cpu.eax as u8); Cpu::set_high8(&mut cpu.ecx, v); }
  { let v: u32 = cpu.shl32(cpu.ecx, 16u32); cpu.ecx = v; }
  { let v: u16 = (cpu.edx as u16); Cpu::set_low16(&mut cpu.ecx, v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u8 = cpu.r8(0xau32.wrapping_add(cpu.esp)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x9u32.wrapping_add(cpu.esp)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x8u32.wrapping_add(cpu.esp)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.ebx), v); }
  { let v: u8 = 0x2cu8; Cpu::set_high8(&mut cpu.eax, v); }
  { cpu.interrupt(0x21); }
  { let v: u32 = cpu.shl32(cpu.ecx, 16u32); cpu.ecx = v; }
  { let v: u16 = (cpu.edx as u16); Cpu::set_low16(&mut cpu.ecx, v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x3u32.wrapping_add(cpu.esp)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esp)); Cpu::set_low8(&mut cpu.ecx, v); }
  { let v: u8 = cpu.r8(0x2u32.wrapping_add(cpu.esp)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.esi, 2u32); cpu.esi = v; }
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.esp)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.esi.wrapping_add(cpu.ecx); cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u8 = 0x2au8; Cpu::set_high8(&mut cpu.eax, v); }
  { cpu.interrupt(0x21); }
  { let v: u16 = (cpu.ecx as u16).wrapping_sub(0x76cu16); Cpu::set_low16(&mut cpu.ecx, v); }
  { let v: u8 = (cpu.eax as u8); Cpu::set_high8(&mut cpu.ecx, v); }
  { let v: u32 = cpu.shl32(cpu.ecx, 16u32); cpu.ecx = v; }
  { let v: u16 = (cpu.edx as u16); Cpu::set_low16(&mut cpu.ecx, v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u8 = cpu.r8(0x4u32.wrapping_add(cpu.esp)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u8 = cpu.r8(0x8u32.wrapping_add(cpu.esp)); Cpu::set_high8(&mut cpu.eax, v); }
  { let v: u32 = cpu.esi.wrapping_add(cpu.esi); cpu.esi = v; }
  { cpu.sub8((cpu.eax as u8), ((cpu.eax >> 8) as u8)); }
  if cpu.zf { pc = 0x112d819; continue; }
  pc = 0x112d7f7; continue;
 }
 0x112d7f7 => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebx)), 0x17u32); }
  if cpu.zf { pc = 0x112d819; continue; }
  pc = 0x112d7fd; continue;
 }
 0x112d7fd => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x6u32.wrapping_add(cpu.esp)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x5u32.wrapping_add(cpu.esp)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x4u32.wrapping_add(cpu.esp)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.ebx), v); }
  pc = 0x112d819; continue;
 }
 0x112d819 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x20u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112d828(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d828); }
 let mut pc: u32 = 0x112d828;
 loop { match pc {
 0x112d828 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = 0xcu32; cpu.ebx = v; }
  { let v: u32 = cpu.sar32(cpu.edx, 31u32); cpu.edx = v; }
  { let v = cpu.ebx; cpu.idiv32(v); }
  { let v: u32 = 0x117b738u32; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.edi)); cpu.ebx = v; }
  { let v: u32 = cpu.edx; cpu.esi = v; }
  { cpu.sub32(cpu.ebx, 0xf4fb7ea1u32); }
  if (cpu.sf == cpu.of) { pc = 0x112d85b; continue; }
  pc = 0x112d851; continue;
 }
 0x112d851 => {
  { let v: u32 = 0xffffffffu32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x112d85b => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = 0xcu32; cpu.ecx = v; }
  { let v: u32 = cpu.sar32(cpu.edx, 31u32); cpu.edx = v; }
  { let v = cpu.ecx; cpu.idiv32(v); }
  { let v: u32 = cpu.ebx.wrapping_add(cpu.eax); cpu.ebx = v; }
  pc = 0x112d86c; continue;
 }
 0x112d86c => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if (cpu.sf == cpu.of) { pc = 0x112d876; continue; }
  pc = 0x112d870; continue;
 }
 0x112d870 => {
  { let v: u32 = cpu.dec32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.esi.wrapping_add(0xcu32); cpu.esi = v; }
  cpu.poll(); pc = 0x112d86c; continue;
 }
 0x112d876 => {
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if (cpu.sf != cpu.of) { cpu.poll(); pc = 0x112d851; continue; }
  pc = 0x112d87a; continue;
 }
 0x112d87a => {
  { let v: u32 = 0x76cu32.wrapping_add(cpu.ebx); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x112d886); f_0113a66e(cpu); if cpu.returned_to != 0x112d886 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x112d892; continue; }
  pc = 0x112d88d; continue;
 }
 0x112d88d => {
  { let v: u32 = 0x117b752u32; cpu.ebp = v; }
  pc = 0x112d892; continue;
 }
 0x112d892 => {
  { let v: u32 = 0x3u32.wrapping_add(cpu.ebx); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 3u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.ebx); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 3u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.ebx); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 2u32); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 2u32); cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.edx); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(1)); cpu.edx = v; }
  { let v: u32 = cpu.r16(0x0u32.wrapping_add(cpu.ebp).wrapping_add(cpu.esi.wrapping_mul(2))) as i16 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.eax); cpu.esi = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x112d8c0; continue; }
  pc = 0x112d8bf; continue;
 }
 0x112d8bf => {
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  pc = 0x112d8c0; continue;
 }
 0x112d8c0 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 4u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 2u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 4u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ebx = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 2u32); cpu.eax = v; }
  { let v: u32 = cpu.ebx.wrapping_add(cpu.eax); cpu.ebx = v; }
  pc = 0x112d8e0; continue;
 }
 0x112d8e0 => {
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if (cpu.sf == cpu.of) { pc = 0x112d8ed; continue; }
  pc = 0x112d8e4; continue;
 }
 0x112d8e4 => {
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.ebx.wrapping_add(0x15180u32); cpu.ebx = v; }
  cpu.poll(); pc = 0x112d8e0; continue;
 }
 0x112d8ed => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x112d8f7); f_0113aaee(cpu); if cpu.returned_to != 0x112d8f7 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  cpu.push(0x112d8ff); f_0113acce(cpu); if cpu.returned_to != 0x112d8ff { return; }
  { let v: u32 = cpu.r32(0x11903acu32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = cpu.ebx.wrapping_add(cpu.edx); cpu.ebx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if (cpu.sf == cpu.of) { pc = 0x112d917; continue; }
  pc = 0x112d90e; continue;
 }
 0x112d90e => {
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x112d914); f_0113a7e0(cpu); if cpu.returned_to != 0x112d914 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x112d917; continue;
 }
 0x112d917 => {
  { cpu.sub32(cpu.r32(0x20u32.wrapping_add(cpu.edi)), 0x0u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x112d923; continue; }
  pc = 0x112d91d; continue;
 }
 0x112d91d => {
  { let v: u32 = cpu.ebx.wrapping_sub(cpu.r32(0x11903b0u32)); cpu.ebx = v; }
  pc = 0x112d923; continue;
 }
 0x112d923 => {
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if (cpu.sf == cpu.of) { pc = 0x112d930; continue; }
  pc = 0x112d927; continue;
 }
 0x112d927 => {
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.ebx.wrapping_add(0x15180u32); cpu.ebx = v; }
  cpu.poll(); pc = 0x112d923; continue;
 }
 0x112d930 => {
  { cpu.sub32(cpu.esi, 0x63deu32); }
  if (cpu.sf != cpu.of) { cpu.poll(); pc = 0x112d851; continue; }
  pc = 0x112d93c; continue;
 }
 0x112d93c => {
  if !cpu.zf { pc = 0x112d95b; continue; }
  pc = 0x112d93e; continue;
 }
 0x112d93e => {
  { let v: u32 = cpu.r32(0x11903acu32); cpu.edx = v; }
  { let v: u32 = cpu.ebx.wrapping_sub(0x15180u32); cpu.ebx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if (cpu.zf || cpu.sf != cpu.of) { cpu.poll(); pc = 0x112d851; continue; }
  pc = 0x112d952; continue;
 }
 0x112d952 => {
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if (cpu.sf == cpu.of) { pc = 0x112d979; continue; }
  pc = 0x112d956; continue;
 }
 0x112d956 => {
  cpu.poll(); pc = 0x112d851; continue;
 }
 0x112d95b => {
  { let v: u32 = 0xffff9c21u32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.shl32(cpu.esi, 3u32); cpu.esi = v; }
  { let v: u32 = cpu.esi.wrapping_sub(cpu.eax); cpu.esi = v; }
  { let v: u32 = cpu.shl32(cpu.esi, 5u32); cpu.esi = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.eax); cpu.esi = v; }
  { let v: u32 = cpu.shl32(cpu.esi, 7u32); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.esi, 2u32); cpu.esi = v; }
  { let v: u32 = cpu.esi.wrapping_sub(cpu.eax); cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.ebx, cpu.esi); cpu.ebx = v; }
  pc = 0x112d979; continue;
 }
 0x112d979 => {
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
pub fn f_0112d980(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112d980); }
 let mut pc: u32 = 0x112d980;
 loop { match pc {
 0x112d980 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x127a6c0u32); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x112d9a6; continue; }
  pc = 0x112d98d; continue;
 }
 0x112d98d => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebx)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.edi & 0x4003u32; cpu.edi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x127a6c0u32, v); }
  { let v: u16 = (cpu.edi as u16) | 0x3u16; Cpu::set_low16(&mut cpu.edi, v); }
  pc = 0x112d9ed; continue;
 }
 0x112d9a6 => {
  { let v: u32 = 0x11897c4u32; cpu.ebx = v; }
  pc = 0x112d9cd; continue;
 }
 0x112d9ad => {
  { cpu.and8(cpu.r8(0xcu32.wrapping_add(cpu.ebx)), 0x3u8); }
  if !cpu.zf { pc = 0x112d9ca; continue; }
  pc = 0x112d9b3; continue;
 }
 0x112d9b3 => {
  { let v = 0x8u32; cpu.push(v); }
  cpu.push(0x112d9ba); f_01117241(cpu); if cpu.returned_to != 0x112d9ba { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x112da13; continue; }
  pc = 0x112d9c3; continue;
 }
 0x112d9c3 => {
  { let v: u32 = 0x3u32; cpu.edi = v; }
  pc = 0x112d9ed; continue;
 }
 0x112d9ca => {
  { let v: u32 = cpu.ebx.wrapping_add(0x1au32); cpu.ebx = v; }
  pc = 0x112d9cd; continue;
 }
 0x112d9cd => {
  { cpu.sub32(cpu.ebx, 0x11899ccu32); }
  if cpu.cf { cpu.poll(); pc = 0x112d9ad; continue; }
  pc = 0x112d9d5; continue;
 }
 0x112d9d5 => {
  { let v = 0x22u32; cpu.push(v); }
  { let v: u32 = 0x4003u32; cpu.edi = v; }
  cpu.push(0x112d9e1); f_01117241(cpu); if cpu.returned_to != 0x112d9e1 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x112da13; continue; }
  pc = 0x112d9ea; continue;
 }
 0x112d9ea => {
  { let v: u32 = 0x8u32.wrapping_add(cpu.eax); cpu.ebx = v; }
  pc = 0x112d9ed; continue;
 }
 0x112d9ed => {
  { let v = 0x1au32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x112d9f7); f_01106880(cpu); if cpu.returned_to != 0x112d9f7 { return; }
  { let v: u32 = cpu.r32(0x127a770u32); cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xcu32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x127a770u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x112da13 => {
  { let v = 0x5u32; cpu.push(v); }
  cpu.push(0x112da1a); f_0111c507(cpu); if cpu.returned_to != 0x112da1a { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112da23(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x112da23); } r_0112da23(cpu, 0x112da23); }
pub fn f_0113b0f0(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x113b0f0); } r_0112da23(cpu, 0x113b0f0); }
fn r_0112da23(cpu: &mut Cpu, start: u32) {
 let mut pc: u32 = start;
 loop { match pc {
 0x112da23 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = 0x127a770u32; cpu.edx = v; }
  pc = 0x112da2d; continue;
 }
 0x112da2d => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x112da58; continue; }
  pc = 0x112da33; continue;
 }
 0x112da33 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.sub32(cpu.ebx, cpu.ecx); }
  if cpu.zf { pc = 0x112da3e; continue; }
  pc = 0x112da3a; continue;
 }
 0x112da3a => {
  { let v: u32 = cpu.eax; cpu.edx = v; }
  cpu.poll(); pc = 0x112da2d; continue;
 }
 0x112da3e => {
  { let v: u8 = cpu.r8(0xcu32.wrapping_add(cpu.ecx)); Cpu::set_low8(&mut cpu.ecx, v); }
  { let v: u8 = cpu.or8((cpu.ecx as u8), 0x3u8); Cpu::set_low8(&mut cpu.ecx, v); }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0xcu32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x127a6c0u32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x127a6c0u32, v); }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x112da58; continue;
 }
 0x112da58 => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x112da5a => {
  { let v = cpu.ebx; cpu.push(v); }
  pc = 0x112da5b; continue;
 }
 0x112da5b => {
  { let v: u32 = cpu.r32(0x127a6c0u32); cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { cpu.poll(); pc = 0x112da58; continue; }
  pc = 0x112da65; continue;
 }
 0x112da65 => {
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.ebx = v; }
  cpu.push(0x112da6d); f_011167e1(cpu); if cpu.returned_to != 0x112da6d { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x127a6c0u32, v); }
  cpu.poll(); pc = 0x112da5b; continue;
 }
 0x113b0f0 => {
  { let v = 0x0u32; cpu.push(v); }
  cpu.push(0x113b0f7); f_0113b10a(cpu); if cpu.returned_to != 0x113b0f7 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  cpu.poll(); pc = 0x112da5a; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112da78(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112da78); }
 let mut pc: u32 = 0x112da78;
 loop { match pc {
 0x112da78 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u8 = cpu.r8(0xcu32.wrapping_add(cpu.eax)) & 0xefu8; cpu.w8(0xcu32.wrapping_add(cpu.eax), v); }
  { cpu.sub32(cpu.ebx, cpu.r32(0x4u32.wrapping_add(cpu.eax))); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x112daaa; continue; }
  pc = 0x112da8c; continue;
 }
 0x112da8c => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.ecx); cpu.edx = v; }
  { cpu.sub32(cpu.ebx, cpu.edx); }
  if (cpu.sf != cpu.of) { pc = 0x112daaa; continue; }
  pc = 0x112da97; continue;
 }
 0x112da97 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.ebx.wrapping_mul(1)); cpu.esi = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ebx); cpu.edi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x112daaa => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112dabf(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112dabf); }
 let mut pc: u32 = 0x112dabf;
 loop { match pc {
 0x112dabf => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esp)); cpu.edi = v; }
  { let v: u8 = cpu.r8(0xcu32.wrapping_add(cpu.ebx)); Cpu::set_high8(&mut cpu.eax, v); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x6u8); }
  if cpu.zf { pc = 0x112db3f; continue; }
  pc = 0x112dad7; continue;
 }
 0x112dad7 => {
  { cpu.and8(cpu.r8(0xdu32.wrapping_add(cpu.ebx)), 0x10u8); }
  if cpu.zf { pc = 0x112db06; continue; }
  pc = 0x112dadd; continue;
 }
 0x112dadd => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x112dae3); f_0112dc4c(cpu); if cpu.returned_to != 0x112dae3 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x112db1a; continue; }
  pc = 0x112daea; continue;
 }
 0x112daea => {
  { cpu.and32(cpu.edi, cpu.edi); }
  if !cpu.zf { pc = 0x112dafc; continue; }
  pc = 0x112daee; continue;
 }
 0x112daee => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if (cpu.sf == cpu.of) { pc = 0x112dafc; continue; }
  pc = 0x112daf2; continue;
 }
 0x112daf2 => {
  { let v = 0x9u32; cpu.push(v); }
  cpu.push(0x112daf9); f_0111c507(cpu); if cpu.returned_to != 0x112daf9 { return; }
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  pc = 0x112dafc; continue;
 }
 0x112dafc => {
  { let v: u32 = 0xffffffffu32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x112db06 => {
  { cpu.sub32(cpu.edi, 0x1u32); }
  if !cpu.zf { pc = 0x112db0e; continue; }
  pc = 0x112db0b; continue;
 }
 0x112db0b => {
  { let v: u32 = cpu.esi.wrapping_sub(cpu.r32(0x4u32.wrapping_add(cpu.ebx))); cpu.esi = v; }
  pc = 0x112db0e; continue;
 }
 0x112db0e => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x4u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  pc = 0x112db1a; continue;
 }
 0x112db1a => {
  { let v = cpu.edi; cpu.push(v); }
  { let v: u8 = cpu.r8(0xcu32.wrapping_add(cpu.ebx)); Cpu::set_low8(&mut cpu.ecx, v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u8 = (cpu.ecx as u8) & 0xebu8; Cpu::set_low8(&mut cpu.ecx, v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0xcu32.wrapping_add(cpu.ebx), v); }
  cpu.push(0x112db2e); f_011171f4(cpu); if cpu.returned_to != 0x112db2e { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if !cpu.zf { pc = 0x112dc0b; continue; }
  pc = 0x112db3a; continue;
 }
 0x112db3a => {
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x112db3f => {
  { cpu.sub32(cpu.edi, 0x1u32); }
  if cpu.cf { pc = 0x112db54; continue; }
  pc = 0x112db44; continue;
 }
 0x112db44 => {
  if (cpu.cf || cpu.zf) { pc = 0x112db5d; continue; }
  pc = 0x112db46; continue;
 }
 0x112db46 => {
  { cpu.sub32(cpu.edi, 0x2u32); }
  if cpu.zf { pc = 0x112dbcb; continue; }
  pc = 0x112db4f; continue;
 }
 0x112db4f => {
  pc = 0x112dbf7; continue;
 }
 0x112db54 => {
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x112db90; continue; }
  pc = 0x112db58; continue;
 }
 0x112db58 => {
  pc = 0x112dbf7; continue;
 }
 0x112db5d => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.ebp = v; }
  cpu.push(0x112db67); f_0112da78(cpu); if cpu.returned_to != 0x112db67 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x112dc0b; continue; }
  pc = 0x112db72; continue;
 }
 0x112db72 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.esi.wrapping_sub(cpu.ebp); cpu.esi = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x112db7f); f_011171f4(cpu); if cpu.returned_to != 0x112db7f { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if !cpu.zf { pc = 0x112dc0b; continue; }
  pc = 0x112db8b; continue;
 }
 0x112db8b => {
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x112db90 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebx)); cpu.ebp = v; }
  { let v = cpu.ebp; cpu.push(v); }
  cpu.push(0x112db99); f_0113b069(cpu); if cpu.returned_to != 0x112db99 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.ebp = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.edx); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ebp.wrapping_sub(cpu.eax); cpu.ebp = v; }
  { let v = cpu.ebp; cpu.push(v); }
  cpu.push(0x112dbac); f_0112da78(cpu); if cpu.returned_to != 0x112dbac { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x112dc0b; continue; }
  pc = 0x112dbb3; continue;
 }
 0x112dbb3 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x112dbbe); f_011171f4(cpu); if cpu.returned_to != 0x112dbbe { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if !cpu.zf { pc = 0x112dc0b; continue; }
  pc = 0x112dbc6; continue;
 }
 0x112dbc6 => {
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x112dbcb => {
  { let v: u8 = ((cpu.eax >> 8) as u8); Cpu::set_low8(&mut cpu.edx, v); }
  { let v: u32 = 0x0u32; cpu.w32(0x4u32.wrapping_add(cpu.ebx), v); }
  { let v: u8 = (cpu.edx as u8) & 0xefu8; Cpu::set_low8(&mut cpu.edx, v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u8 = (cpu.edx as u8); cpu.w8(0xcu32.wrapping_add(cpu.ebx), v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  cpu.push(0x112dbea); f_011171f4(cpu); if cpu.returned_to != 0x112dbea { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if !cpu.zf { pc = 0x112dc0b; continue; }
  pc = 0x112dbf2; continue;
 }
 0x112dbf2 => {
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x112dbf7 => {
  { let v = 0x9u32; cpu.push(v); }
  cpu.push(0x112dbfe); f_0111c507(cpu); if cpu.returned_to != 0x112dbfe { return; }
  { let v: u32 = 0xffffffffu32; cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x112dc0b => {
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
pub fn f_0112dc12(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112dc12); }
 let mut pc: u32 = 0x112dc12;
 loop { match pc {
 0x112dc12 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { cpu.and8(cpu.r8(0xdu32.wrapping_add(cpu.ebx)), 0x20u8); }
  if !cpu.zf { pc = 0x112dc43; continue; }
  pc = 0x112dc1d; continue;
 }
 0x112dc1d => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x112dc26); f_0112b3ca(cpu); if cpu.returned_to != 0x112dc26 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x112dc43; continue; }
  pc = 0x112dc2d; continue;
 }
 0x112dc2d => {
  { let v: u8 = cpu.r8(0xdu32.wrapping_add(cpu.ebx)); Cpu::set_low8(&mut cpu.edx, v); }
  { let v: u8 = (cpu.edx as u8) | 0x20u8; Cpu::set_low8(&mut cpu.edx, v); }
  { let v: u8 = (cpu.edx as u8); cpu.w8(0xdu32.wrapping_add(cpu.ebx), v); }
  { cpu.and8((cpu.edx as u8), 0x7u8); }
  if !cpu.zf { pc = 0x112dc43; continue; }
  pc = 0x112dc3b; continue;
 }
 0x112dc3b => {
  { let v: u8 = (cpu.edx as u8); Cpu::set_low8(&mut cpu.ecx, v); }
  { let v: u8 = cpu.or8((cpu.ecx as u8), 0x2u8); Cpu::set_low8(&mut cpu.ecx, v); }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0xdu32.wrapping_add(cpu.ebx), v); }
  pc = 0x112dc43; continue;
 }
 0x112dc43 => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112dc46(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112dc46); }
 let mut pc: u32 = 0x112dc46;
 loop { match pc {
 0x112dc46 => {
  { let v: u32 = cpu.r32(0x11899e8u32); cpu.eax = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112dc4c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112dc4c); }
 let mut pc: u32 = 0x112dc4c;
 loop { match pc {
 0x112dc4c => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u8 = cpu.r8(0xdu32.wrapping_add(cpu.ebx)); Cpu::set_high8(&mut cpu.eax, v); }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x10u8); }
  if cpu.zf { pc = 0x112dce0; continue; }
  pc = 0x112dc65; continue;
 }
 0x112dc65 => {
  { let v: u8 = ((cpu.eax >> 8) as u8); Cpu::set_high8(&mut cpu.ecx, v); }
  { let v: u8 = ((cpu.ecx >> 8) as u8) & 0xefu8; Cpu::set_high8(&mut cpu.ecx, v); }
  { let v: u8 = cpu.r8(0xcu32.wrapping_add(cpu.ebx)); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u8 = ((cpu.ecx >> 8) as u8); cpu.w8(0xdu32.wrapping_add(cpu.ebx), v); }
  { cpu.and8((cpu.eax as u8), 0x2u8); }
  if cpu.zf { pc = 0x112dd18; continue; }
  pc = 0x112dc78; continue;
 }
 0x112dc78 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x112dd18; continue; }
  pc = 0x112dc83; continue;
 }
 0x112dc83 => {
  { let v: u32 = cpu.esi; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  pc = 0x112dc88; continue;
 }
 0x112dc88 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x112dd18; continue; }
  pc = 0x112dc90; continue;
 }
 0x112dc90 => {
  { cpu.and32(cpu.edi, cpu.edi); }
  if !cpu.zf { pc = 0x112dd18; continue; }
  pc = 0x112dc98; continue;
 }
 0x112dc98 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x112dca3); f_0113b16a(cpu); if cpu.returned_to != 0x112dca3 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if !cpu.zf { pc = 0x112dcbb; continue; }
  pc = 0x112dcae; continue;
 }
 0x112dcae => {
  { let v: u8 = cpu.r8(0xcu32.wrapping_add(cpu.ebx)); Cpu::set_low8(&mut cpu.edx, v); }
  { let v: u8 = (cpu.edx as u8) | 0x20u8; Cpu::set_low8(&mut cpu.edx, v); }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u8 = (cpu.edx as u8); cpu.w8(0xcu32.wrapping_add(cpu.ebx), v); }
  pc = 0x112dcd7; continue;
 }
 0x112dcbb => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x112dcd7; continue; }
  pc = 0x112dcbf; continue;
 }
 0x112dcbf => {
  { let v = 0xcu32; cpu.push(v); }
  cpu.push(0x112dcc6); f_0111c507(cpu); if cpu.returned_to != 0x112dcc6 { return; }
  { let v: u8 = cpu.r8(0xcu32.wrapping_add(cpu.ebx)); Cpu::set_high8(&mut cpu.eax, v); }
  { let v: u32 = 0xffffffffu32; cpu.edi = v; }
  { let v: u8 = ((cpu.eax >> 8) as u8) | 0x20u8; Cpu::set_high8(&mut cpu.eax, v); }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u8 = ((cpu.eax >> 8) as u8); cpu.w8(0xcu32.wrapping_add(cpu.ebx), v); }
  pc = 0x112dcd7; continue;
 }
 0x112dcd7 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.ebp.wrapping_add(cpu.edx); cpu.ebp = v; }
  { let v: u32 = cpu.esi.wrapping_sub(cpu.edx); cpu.esi = v; }
  cpu.poll(); pc = 0x112dc88; continue;
 }
 0x112dce0 => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebx)), 0x0u32); }
  if cpu.zf { pc = 0x112dd18; continue; }
  pc = 0x112dce6; continue;
 }
 0x112dce6 => {
  { let v: u8 = cpu.r8(0xcu32.wrapping_add(cpu.ebx)) & 0xefu8; cpu.w8(0xcu32.wrapping_add(cpu.ebx), v); }
  { cpu.and8(cpu.r8(0xdu32.wrapping_add(cpu.ebx)), 0x20u8); }
  if !cpu.zf { pc = 0x112dd18; continue; }
  pc = 0x112dcf0; continue;
 }
 0x112dcf0 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x112dd08; continue; }
  pc = 0x112dcf7; continue;
 }
 0x112dcf7 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.neg32(cpu.eax); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x112dd05); f_011171f4(cpu); if cpu.returned_to != 0x112dd05 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x112dd08; continue;
 }
 0x112dd08 => {
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if !cpu.zf { pc = 0x112dd18; continue; }
  pc = 0x112dd0d; continue;
 }
 0x112dd0d => {
  { let v: u8 = cpu.r8(0xcu32.wrapping_add(cpu.ebx)); Cpu::set_low8(&mut cpu.ecx, v); }
  { let v: u8 = (cpu.ecx as u8) | 0x20u8; Cpu::set_low8(&mut cpu.ecx, v); }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0xcu32.wrapping_add(cpu.ebx), v); }
  pc = 0x112dd18; continue;
 }
 0x112dd18 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x4u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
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
pub fn f_0112dd2e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112dd2e); }
 let mut pc: u32 = 0x112dd2e;
 loop { match pc {
 0x112dd2e => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x112dd3d); f_0113b069(cpu); if cpu.returned_to != 0x112dd3d { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if cpu.zf { pc = 0x112dd74; continue; }
  pc = 0x112dd47; continue;
 }
 0x112dd47 => {
  { cpu.and8(cpu.r8(0xcu32.wrapping_add(cpu.ebx)), 0x80u8); }
  if cpu.zf { pc = 0x112dd5c; continue; }
  pc = 0x112dd4d; continue;
 }
 0x112dd4d => {
  { cpu.and8(cpu.r8(0xdu32.wrapping_add(cpu.ebx)), 0x10u8); }
  if cpu.zf { pc = 0x112dd5c; continue; }
  pc = 0x112dd53; continue;
 }
 0x112dd53 => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x112dd59); f_0113b1e8(cpu); if cpu.returned_to != 0x112dd59 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x112dd5c; continue;
 }
 0x112dd5c => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x112dd72; continue; }
  pc = 0x112dd63; continue;
 }
 0x112dd63 => {
  { cpu.and8(cpu.r8(0xdu32.wrapping_add(cpu.ebx)), 0x10u8); }
  if cpu.zf { pc = 0x112dd70; continue; }
  pc = 0x112dd69; continue;
 }
 0x112dd69 => {
  { let v: u32 = cpu.add32(cpu.esi, cpu.ecx); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x112dd70 => {
  { let v: u32 = cpu.sub32(cpu.esi, cpu.ecx); cpu.esi = v; }
  pc = 0x112dd72; continue;
 }
 0x112dd72 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  pc = 0x112dd74; continue;
 }
 0x112dd74 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112dd77(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112dd77); }
 let mut pc: u32 = 0x112dd77;
 loop { match pc {
 0x112dd77 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = 0x8000u32; cpu.edx = v; }
  { let v: u8 = cpu.r8(0x1189a0au32); Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.edx; cpu.w32(0x11902c0u32, v); }
  { cpu.sub32(cpu.eax, 0x2u32); }
  if (cpu.sf != cpu.of) { pc = 0x112dd96; continue; }
  pc = 0x112dd91; continue;
 }
 0x112dd91 => {
  { cpu.sub32(cpu.eax, 0x8u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x112dd9d; continue; }
  pc = 0x112dd96; continue;
 }
 0x112dd96 => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  pc = 0x112dd9f; continue;
 }
 0x112dd9d => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x112dd9f; continue;
 }
 0x112dd9f => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x112ddd8; continue; }
  pc = 0x112dda3; continue;
 }
 0x112dda3 => {
  cpu.push(0x112dda8); f_0113b319(cpu); if cpu.returned_to != 0x112dda8 { return; }
  { cpu.sub32(cpu.eax, 0x1u32); }
  if !cpu.zf { pc = 0x112ddd8; continue; }
  pc = 0x112ddad; continue;
 }
 0x112ddad => {
  { let v: u32 = 0x1107de3u32; cpu.edx = v; }
  { let v: u32 = 0x1107dd8u32; cpu.eax = v; }
  { let v: u32 = cpu.edx.wrapping_sub(0x1107dd8u32); cpu.edx = v; }
  { let v: u16 = (cpu.edx as u16); Cpu::set_low16(&mut cpu.edi, v); }
  { let v: u32 = cpu.shr32(cpu.edx, 16u32); cpu.edx = v; }
  { let v: u16 = (cpu.edx as u16); Cpu::set_low16(&mut cpu.esi, v); }
  { let v: u16 = (cpu.eax as u16); Cpu::set_low16(&mut cpu.ebx, v); }
  { let v: u32 = cpu.shr32(cpu.eax, 16u32); cpu.eax = v; }
  { let v: u16 = (cpu.eax as u16); Cpu::set_low16(&mut cpu.ecx, v); }
  { let v: u16 = 0x600u16; Cpu::set_low16(&mut cpu.eax, v); }
  { cpu.interrupt(0x31); }
  { let v: u16 = cpu.sbb16((cpu.eax as u16), (cpu.eax as u16)); Cpu::set_low16(&mut cpu.eax, v); }
  pc = 0x112ddd8; continue;
 }
 0x112ddd8 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112dddc(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112dddc); }
 let mut pc: u32 = 0x112dddc;
 loop { match pc {
 0x112dddc => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { cpu.and8(cpu.r8(0xcu32.wrapping_add(cpu.esp)), 0x4u8); }
  if cpu.zf { pc = 0x112ddfe; continue; }
  pc = 0x112dde8; continue;
 }
 0x112dde8 => {
  { let v = 0x117b6d8u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x112ddf3); f_01106fa4(cpu); if cpu.returned_to != 0x112ddf3 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x112ddfc); f_0110704c(cpu); if cpu.returned_to != 0x112ddfc { return; }
  pc = 0x112de37; continue;
 }
 0x112ddfe => {
  { let v: u32 = 0x117b6fcu32; cpu.w32(0x28u32.wrapping_add(cpu.ebx), v); }
  { cpu.sub32(cpu.r32(0x2cu32.wrapping_add(cpu.ebx)), 0x0u32); }
  if cpu.zf { pc = 0x112de1d; continue; }
  pc = 0x112de0b; continue;
 }
 0x112de0b => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.sub32(cpu.eax, cpu.r32(0x18u32.wrapping_add(cpu.ebx))); cpu.eax = v; }
  if cpu.zf { pc = 0x112de1d; continue; }
  pc = 0x112de13; continue;
 }
 0x112de13 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  let t = cpu.r32(0x20u32.wrapping_add(cpu.eax)); cpu.push(0x112de1a); cpu.call(t); if cpu.returned_to != 0x112de1a { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x112de1d; continue;
 }
 0x112de1d => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x112de25); f_0113bc34(cpu); if cpu.returned_to != 0x112de25 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { cpu.and8(cpu.r8(0xcu32.wrapping_add(cpu.esp)), 0x2u8); }
  if cpu.zf { pc = 0x112de3a; continue; }
  pc = 0x112de31; continue;
 }
 0x112de31 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x112de37); f_01107038(cpu); if cpu.returned_to != 0x112de37 { return; }
  pc = 0x112de37; continue;
 }
 0x112de37 => {
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  pc = 0x112de3a; continue;
 }
 0x112de3a => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112de40(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112de40); }
 let mut pc: u32 = 0x112de40;
 loop { match pc {
 0x112de40 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { cpu.and8(cpu.r8(0xcu32.wrapping_add(cpu.esp)), 0x4u8); }
  if cpu.zf { pc = 0x112de62; continue; }
  pc = 0x112de4c; continue;
 }
 0x112de4c => {
  { let v = 0x117b6c4u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x112de57); f_01106fa4(cpu); if cpu.returned_to != 0x112de57 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x112de60); f_0110704c(cpu); if cpu.returned_to != 0x112de60 { return; }
  pc = 0x112dea6; continue;
 }
 0x112de62 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.edx).wrapping_add(cpu.ebx.wrapping_mul(1)), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = 0x117b72cu32; cpu.w32(0x4u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x28u32); cpu.eax = v; }
  { let v: u32 = 0x117b728u32; cpu.w32(0x0u32.wrapping_add(cpu.ebx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { cpu.and8(cpu.r8(0xcu32.wrapping_add(cpu.esp)), 0x1u8); }
  if !cpu.zf { pc = 0x112de99; continue; }
  pc = 0x112de88; continue;
 }
 0x112de88 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.ebx.wrapping_add(0xcu32); cpu.ebx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x112de93); f_0113bc58(cpu); if cpu.returned_to != 0x112de93 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.eax); cpu.ebx = v; }
  pc = 0x112de99; continue;
 }
 0x112de99 => {
  { cpu.and8(cpu.r8(0xcu32.wrapping_add(cpu.esp)), 0x2u8); }
  if cpu.zf { pc = 0x112dea9; continue; }
  pc = 0x112dea0; continue;
 }
 0x112dea0 => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x112dea6); f_01107038(cpu); if cpu.returned_to != 0x112dea6 { return; }
  pc = 0x112dea6; continue;
 }
 0x112dea6 => {
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  pc = 0x112dea9; continue;
 }
 0x112dea9 => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112deb0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112deb0); }
 let mut pc: u32 = 0x112deb0;
 loop { match pc {
 0x112deb0 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.push(v); }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.r32(0xfffffffcu32.wrapping_add(cpu.eax))); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x112dec1); f_0112de40(cpu); if cpu.returned_to != 0x112dec1 { return; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112dec8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112dec8); }
 let mut pc: u32 = 0x112dec8;
 loop { match pc {
 0x112dec8 => {
  { let v = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.push(v); }
  cpu.push(0x112ded1); f_0113bca0(cpu); if cpu.returned_to != 0x112ded1 { return; }
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  { let v: u32 = 0x117b6fcu32; cpu.w32(0x28u32.wrapping_add(cpu.eax), v); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112dedc(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112dedc); }
 let mut pc: u32 = 0x112dedc;
 loop { match pc {
 0x112dedc => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and8(cpu.r8(0xcu32.wrapping_add(cpu.esp)), 0x1u8); }
  if !cpu.zf { pc = 0x112defd; continue; }
  pc = 0x112dee8; continue;
 }
 0x112dee8 => {
  { let v: u32 = 0x117b730u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.eax.wrapping_add(0xcu32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x112def7); f_0113bcf0(cpu); if cpu.returned_to != 0x112def7 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax.wrapping_sub(0xcu32); cpu.eax = v; }
  pc = 0x112defd; continue;
 }
 0x112defd => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = 0x117b72cu32; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u32 = cpu.add32(cpu.edx, 0x28u32); cpu.edx = v; }
  { let v: u32 = 0x117b728u32; cpu.w32(0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112df20(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112df20); }
 let mut pc: u32 = 0x112df20;
 loop { match pc {
 0x112df20 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { cpu.and8(cpu.r8(0xcu32.wrapping_add(cpu.esp)), 0x1u8); }
  if !cpu.zf { pc = 0x112df41; continue; }
  pc = 0x112df2c; continue;
 }
 0x112df2c => {
  { let v: u32 = 0x117b730u32; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.ebx.wrapping_add(0xcu32); cpu.ebx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x112df3b); f_0113bcf0(cpu); if cpu.returned_to != 0x112df3b { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.eax); cpu.ebx = v; }
  pc = 0x112df41; continue;
 }
 0x112df41 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.edx).wrapping_add(cpu.ebx.wrapping_mul(1)), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = 0x117b72cu32; cpu.w32(0x4u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x28u32); cpu.eax = v; }
  { let v: u32 = 0x117b728u32; cpu.w32(0x0u32.wrapping_add(cpu.ebx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.r32(0x4u32.wrapping_add(cpu.eax))); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.ebx); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x112df7e); f_0113bcfc(cpu); if cpu.returned_to != 0x112df7e { return; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112df85(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112df85); }
 let mut pc: u32 = 0x112df85;
 loop { match pc {
 0x112df85 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { cpu.sub32(cpu.edx, 0x5u32); }
  if (cpu.cf || cpu.zf) { pc = 0x112df91; continue; }
  pc = 0x112df8e; continue;
 }
 0x112df8e => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x112df91 => {
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 2u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 2u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.eax, 0x11897c4u32); cpu.eax = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112dfa8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112dfa8); }
 let mut pc: u32 = 0x112dfa8;
 loop { match pc {
 0x112dfa8 => {
  { let v = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.push(v); }
  cpu.push(0x112dfb1); f_0113bca0(cpu); if cpu.returned_to != 0x112dfb1 { return; }
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  { let v: u32 = 0x117b6fcu32; cpu.w32(0x28u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x2cu32.wrapping_add(cpu.eax), v); }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112dfc4(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x112dfc4); } r_0112dfc4(cpu, 0x112dfc4); }
pub fn f_0112dfe8(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x112dfe8); } r_0112dfc4(cpu, 0x112dfe8); }
fn r_0112dfc4(cpu: &mut Cpu, start: u32) {
 let mut pc: u32 = start;
 loop { match pc {
 0x112dfc4 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { cpu.and8(cpu.r8(0xcu32.wrapping_add(cpu.esp)), 0x1u8); }
  if !cpu.zf { pc = 0x112dfe5; continue; }
  pc = 0x112dfd0; continue;
 }
 0x112dfd0 => {
  { let v: u32 = 0x117b730u32; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.ebx.wrapping_add(0xcu32); cpu.ebx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x112dfdf); f_0113bcf0(cpu); if cpu.returned_to != 0x112dfdf { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.eax); cpu.ebx = v; }
  pc = 0x112dfe5; continue;
 }
 0x112dfe5 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.edx).wrapping_add(cpu.ebx.wrapping_mul(1)), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = 0x117b72cu32; cpu.w32(0x4u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x28u32); cpu.eax = v; }
  { let v: u32 = 0x117b728u32; cpu.w32(0x0u32.wrapping_add(cpu.ebx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.push(v); }
  { let v: u32 = cpu.eax.wrapping_add(cpu.ebx); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x112e015); f_0113bcfc(cpu); if cpu.returned_to != 0x112e015 { return; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x112dfe8 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v: u8 = cpu.add8((cpu.eax as u8), 0x89u8); Cpu::set_low8(&mut cpu.eax, v); }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u8 = cpu.sbb8(((cpu.ebx >> 8) as u8), ((cpu.eax >> 8) as u8)); Cpu::set_high8(&mut cpu.ebx, v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = 0x117b72cu32; cpu.w32(0x4u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x28u32); cpu.eax = v; }
  { let v: u32 = 0x117b728u32; cpu.w32(0x0u32.wrapping_add(cpu.ebx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.push(v); }
  { let v: u32 = cpu.eax.wrapping_add(cpu.ebx); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x112e015); f_0113bcfc(cpu); if cpu.returned_to != 0x112e015 { return; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112e01c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112e01c); }
 let mut pc: u32 = 0x112e01c;
 loop { match pc {
 0x112e01c => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x10u32.wrapping_add(cpu.ebx).wrapping_add(cpu.eax.wrapping_mul(1))), 0x0u32); }
  { let v: u8 = (cpu.zf) as u8; Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = (cpu.eax as u8) as u32; cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x112e05f; continue; }
  pc = 0x112e035; continue;
 }
 0x112e035 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx).wrapping_add(cpu.eax.wrapping_mul(1))); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  let t = cpu.r32(0x20u32.wrapping_add(cpu.edx)); cpu.push(0x112e045); cpu.call(t); if cpu.returned_to != 0x112e045 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if !cpu.zf { pc = 0x112e05f; continue; }
  pc = 0x112e04d; continue;
 }
 0x112e04d => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v = 0x2u32; cpu.push(v); }
  { let v: u32 = cpu.eax.wrapping_add(cpu.ebx); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x112e05c); f_0112e3a0(cpu); if cpu.returned_to != 0x112e05c { return; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  pc = 0x112e05f; continue;
 }
 0x112e05f => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112e064(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112e064); }
 let mut pc: u32 = 0x112e064;
 loop { match pc {
 0x112e064 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx).wrapping_add(cpu.eax.wrapping_mul(1))); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x112e07f; continue; }
  pc = 0x112e076; continue;
 }
 0x112e076 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x112e07c); f_0112e01c(cpu); if cpu.returned_to != 0x112e07c { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x112e07f; continue;
 }
 0x112e07f => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebx).wrapping_add(cpu.eax.wrapping_mul(1))); cpu.eax = v; }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x40u8); }
  if cpu.zf { pc = 0x112e0b3; continue; }
  pc = 0x112e08d; continue;
 }
 0x112e08d => {
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x112e094); f_0112df85(cpu); if cpu.returned_to != 0x112e094 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x112e09d); f_0112dc4c(cpu); if cpu.returned_to != 0x112e09d { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v = 0x2u32; cpu.push(v); }
  cpu.push(0x112e0a7); f_0112df85(cpu); if cpu.returned_to != 0x112e0a7 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x112e0b0); f_0112dc4c(cpu); if cpu.returned_to != 0x112e0b0 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x112e0b3; continue;
 }
 0x112e0b3 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.ebx.wrapping_add(cpu.r32(0x4u32.wrapping_add(cpu.eax))); cpu.ebx = v; }
  { cpu.sub32(cpu.r32(0x10u32.wrapping_add(cpu.ebx)), 0x0u32); }
  { let v: u8 = (cpu.zf) as u8; Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = (cpu.eax as u8) as u32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112e0c4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112e0c4); }
 let mut pc: u32 = 0x112e0c4;
 loop { match pc {
 0x112e0c4 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.r32(0x4u32.wrapping_add(cpu.eax))); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = 0x0u32; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.r32(0x1cu32.wrapping_add(cpu.ebp))); cpu.eax = v; }
  { let v: u32 = 0x0u32; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x112e126; continue; }
  pc = 0x112e0f3; continue;
 }
 0x112e0f3 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x112e0f9); f_01106fe8(cpu); if cpu.returned_to != 0x112e0f9 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x112e108; continue; }
  pc = 0x112e103; continue;
 }
 0x112e103 => {
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x112e126; continue;
 }
 0x112e108 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.ebx.wrapping_add(cpu.r32(0x4u32.wrapping_add(cpu.edx))); cpu.ebx = v; }
  { let v: u8 = cpu.r8(0x24u32.wrapping_add(cpu.ebx)); Cpu::set_low8(&mut cpu.edx, v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = (cpu.edx as u8) as u32; cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x112e123); f_01106880(cpu); if cpu.returned_to != 0x112e123 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x112e126; continue;
 }
 0x112e126 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.r32(0x4u32.wrapping_add(cpu.eax))); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.ebx = v; }
  { cpu.and8((cpu.eax as u8), 0x2u8); }
  if cpu.zf { pc = 0x112e1e6; continue; }
  pc = 0x112e141; continue;
 }
 0x112e141 => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.r32(0x20u32.wrapping_add(cpu.edx))); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0x1cu32.wrapping_add(cpu.ebp))); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x112e175; continue; }
  pc = 0x112e152; continue;
 }
 0x112e152 => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edx)); cpu.edi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u8 = (cpu.eax as u8); Cpu::set_low8(&mut cpu.ecx, v); }
  { let v: u8 = (cpu.ecx as u8) & 0x3u8; Cpu::set_low8(&mut cpu.ecx, v); }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edx)).wrapping_add(cpu.eax); cpu.w32(0x20u32.wrapping_add(cpu.edx), v); }
  pc = 0x112e187; continue;
 }
 0x112e175 => {
  { let v = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.push(0x112e182); cpu.call(t); if cpu.returned_to != 0x112e182 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  pc = 0x112e187; continue;
 }
 0x112e187 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { cpu.sub32(cpu.esi, cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp))); }
  if !cpu.zf { pc = 0x112e36c; continue; }
  pc = 0x112e192; continue;
 }
 0x112e192 => {
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x112e36c; continue; }
  pc = 0x112e19c; continue;
 }
 0x112e19c => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.r32(0x20u32.wrapping_add(cpu.ebx))); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x112e1d1; continue; }
  pc = 0x112e1ad; continue;
 }
 0x112e1ad => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.edi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u8 = (cpu.eax as u8); Cpu::set_low8(&mut cpu.ecx, v); }
  { let v: u8 = (cpu.ecx as u8) & 0x3u8; Cpu::set_low8(&mut cpu.ecx, v); }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  pc = 0x112e1c9; continue;
 }
 0x112e1c9 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)).wrapping_add(cpu.eax); cpu.w32(0x20u32.wrapping_add(cpu.ebx), v); }
  pc = 0x112e36c; continue;
 }
 0x112e1d1 => {
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.push(0x112e1de); cpu.call(t); if cpu.returned_to != 0x112e1de { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x112e36c; continue;
 }
 0x112e1e6 => {
  { cpu.and8((cpu.eax as u8), 0x8u8); }
  if cpu.zf { pc = 0x112e2da; continue; }
  pc = 0x112e1ee; continue;
 }
 0x112e1ee => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x20u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x112e239; continue; }
  pc = 0x112e1f7; continue;
 }
 0x112e1f7 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.r32(0x20u32.wrapping_add(cpu.edx))); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0x20u32.wrapping_add(cpu.ebp))); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x112e229; continue; }
  pc = 0x112e208; continue;
 }
 0x112e208 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edx)); cpu.edi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u8 = (cpu.eax as u8); Cpu::set_low8(&mut cpu.ecx, v); }
  { let v: u8 = (cpu.ecx as u8) & 0x3u8; Cpu::set_low8(&mut cpu.ecx, v); }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edx)).wrapping_add(cpu.eax); cpu.w32(0x20u32.wrapping_add(cpu.edx), v); }
  pc = 0x112e239; continue;
 }
 0x112e229 => {
  { let v = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.push(0x112e236); cpu.call(t); if cpu.returned_to != 0x112e236 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x112e239; continue;
 }
 0x112e239 => {
  { cpu.sub32(cpu.eax, cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp))); }
  if !cpu.zf { pc = 0x112e286; continue; }
  pc = 0x112e23e; continue;
 }
 0x112e23e => {
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x112e286; continue; }
  pc = 0x112e244; continue;
 }
 0x112e244 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.r32(0x20u32.wrapping_add(cpu.ebx))); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x112e276; continue; }
  pc = 0x112e255; continue;
 }
 0x112e255 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.edi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u8 = (cpu.eax as u8); Cpu::set_low8(&mut cpu.ecx, v); }
  { let v: u8 = (cpu.ecx as u8) & 0x3u8; Cpu::set_low8(&mut cpu.ecx, v); }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)).wrapping_add(cpu.eax); cpu.w32(0x20u32.wrapping_add(cpu.ebx), v); }
  pc = 0x112e286; continue;
 }
 0x112e276 => {
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.push(0x112e283); cpu.call(t); if cpu.returned_to != 0x112e283 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x112e286; continue;
 }
 0x112e286 => {
  { cpu.sub32(cpu.eax, cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp))); }
  if !cpu.zf { pc = 0x112e36c; continue; }
  pc = 0x112e28f; continue;
 }
 0x112e28f => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.r32(0x20u32.wrapping_add(cpu.ebp))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.r32(0x20u32.wrapping_add(cpu.ebx))); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.r32(0x20u32.wrapping_add(cpu.ebp))); cpu.esi = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp))); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x112e2c7; continue; }
  pc = 0x112e2a9; continue;
 }
 0x112e2a9 => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.edi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u8 = (cpu.eax as u8); Cpu::set_low8(&mut cpu.ecx, v); }
  { let v: u8 = (cpu.ecx as u8) & 0x3u8; Cpu::set_low8(&mut cpu.ecx, v); }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  cpu.poll(); pc = 0x112e1c9; continue;
 }
 0x112e2c7 => {
  { let v = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.push(0x112e2d2); cpu.call(t); if cpu.returned_to != 0x112e2d2 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x112e36c; continue;
 }
 0x112e2da => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x112e325; continue; }
  pc = 0x112e2e3; continue;
 }
 0x112e2e3 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.r32(0x20u32.wrapping_add(cpu.edx))); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x112e315; continue; }
  pc = 0x112e2f4; continue;
 }
 0x112e2f4 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edx)); cpu.edi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u8 = (cpu.eax as u8); Cpu::set_low8(&mut cpu.ecx, v); }
  { let v: u8 = (cpu.ecx as u8) & 0x3u8; Cpu::set_low8(&mut cpu.ecx, v); }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edx)).wrapping_add(cpu.eax); cpu.w32(0x20u32.wrapping_add(cpu.edx), v); }
  pc = 0x112e325; continue;
 }
 0x112e315 => {
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.push(0x112e322); cpu.call(t); if cpu.returned_to != 0x112e322 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x112e325; continue;
 }
 0x112e325 => {
  { cpu.sub32(cpu.eax, cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp))); }
  if !cpu.zf { pc = 0x112e36c; continue; }
  pc = 0x112e32a; continue;
 }
 0x112e32a => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.r32(0x20u32.wrapping_add(cpu.ebx))); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0x1cu32.wrapping_add(cpu.ebp))); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x112e35c; continue; }
  pc = 0x112e33b; continue;
 }
 0x112e33b => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.edi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u8 = (cpu.eax as u8); Cpu::set_low8(&mut cpu.ecx, v); }
  { let v: u8 = (cpu.ecx as u8) & 0x3u8; Cpu::set_low8(&mut cpu.ecx, v); }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  cpu.poll(); pc = 0x112e1c9; continue;
 }
 0x112e35c => {
  { let v = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.push(0x112e369); cpu.call(t); if cpu.returned_to != 0x112e369 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x112e36c; continue;
 }
 0x112e36c => {
  { cpu.sub32(cpu.eax, cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp))); }
  if cpu.zf { pc = 0x112e375; continue; }
  pc = 0x112e371; continue;
 }
 0x112e371 => {
  { let v: u8 = cpu.r8(0xfffffff0u32.wrapping_add(cpu.ebp)) | 0x2u8; cpu.w8(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x112e375; continue;
 }
 0x112e375 => {
  { cpu.sub32(cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x112e386; continue; }
  pc = 0x112e37b; continue;
 }
 0x112e37b => {
  { let v = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x112e383); f_0110704c(cpu); if cpu.returned_to != 0x112e383 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  pc = 0x112e386; continue;
 }
 0x112e386 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.add32(cpu.edx, cpu.r32(0x4u32.wrapping_add(cpu.eax))); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x1cu32.wrapping_add(cpu.edx), v); }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112e3a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112e3a0); }
 let mut pc: u32 = 0x112e3a0;
 loop { match pc {
 0x112e3a0 => {
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.eax)) | cpu.edx; cpu.w32(0x10u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.and32(cpu.edx, cpu.r32(0x14u32.wrapping_add(cpu.eax))); cpu.edx = v; }
  if cpu.zf { pc = 0x112e3c4; continue; }
  pc = 0x112e3b6; continue;
 }
 0x112e3b6 => {
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x4u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x112e3c1); f_0113bd54(cpu); if cpu.returned_to != 0x112e3c1 { return; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x112e3c4; continue;
 }
 0x112e3c4 => {
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112e3c8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112e3c8); }
 let mut pc: u32 = 0x112e3c8;
 loop { match pc {
 0x112e3c8 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax & 0x70u32; cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x10u32); }
  if cpu.zf { pc = 0x112e3ea; continue; }
  pc = 0x112e3d4; continue;
 }
 0x112e3d4 => {
  { cpu.sub32(cpu.eax, 0x20u32); }
  if !cpu.zf { pc = 0x112e3df; continue; }
  pc = 0x112e3d9; continue;
 }
 0x112e3d9 => {
  { let v: u32 = 0x8u32; cpu.eax = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x112e3df => {
  { cpu.sub32(cpu.eax, 0x40u32); }
  if !cpu.zf { pc = 0x112e3ea; continue; }
  pc = 0x112e3e4; continue;
 }
 0x112e3e4 => {
  { let v: u32 = 0x10u32; cpu.eax = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x112e3ea => {
  { let v: u32 = 0xau32; cpu.eax = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112e3f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112e3f0); }
 let mut pc: u32 = 0x112e3f0;
 loop { match pc {
 0x112e3f0 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { cpu.and8(cpu.r8(0x18u32.wrapping_add(cpu.esp)), 0x80u8); }
  if cpu.zf { pc = 0x112e44b; continue; }
  pc = 0x112e3fc; continue;
 }
 0x112e3fc => {
  { cpu.sub32(cpu.r32(0x14u32.wrapping_add(cpu.esp)), 0x8u32); }
  if !cpu.zf { pc = 0x112e41b; continue; }
  pc = 0x112e403; continue;
 }
 0x112e403 => {
  { cpu.sub8(cpu.r8(0x8u32.wrapping_add(cpu.esp)), 0x0u8); }
  if !cpu.zf { pc = 0x112e44b; continue; }
  pc = 0x112e40a; continue;
 }
 0x112e40a => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.edx); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u8 = 0x30u8; cpu.w8(0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x112e41b => {
  { cpu.sub32(cpu.r32(0x14u32.wrapping_add(cpu.esp)), 0x10u32); }
  if !cpu.zf { pc = 0x112e44b; continue; }
  pc = 0x112e422; continue;
 }
 0x112e422 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.edx); cpu.ebx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.r32(0xcu32.wrapping_add(cpu.esp))); cpu.edx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = 0x30u8; cpu.w8(0x0u32.wrapping_add(cpu.edx), v); }
  { cpu.and8(cpu.r8(0x19u32.wrapping_add(cpu.esp)), 0x2u8); }
  if cpu.zf { pc = 0x112e43b; continue; }
  pc = 0x112e437; continue;
 }
 0x112e437 => {
  { let v: u8 = 0x58u8; Cpu::set_low8(&mut cpu.ebx, v); }
  pc = 0x112e43d; continue;
 }
 0x112e43b => {
  { let v: u8 = 0x78u8; Cpu::set_low8(&mut cpu.ebx, v); }
  pc = 0x112e43d; continue;
 }
 0x112e43d => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.edx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  pc = 0x112e44b; continue;
 }
 0x112e44b => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112e450(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112e450); }
 let mut pc: u32 = 0x112e450;
 loop { match pc {
 0x112e450 => {
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112e451(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112e451); }
 let mut pc: u32 = 0x112e451;
 loop { match pc {
 0x112e451 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { cpu.push(cpu.segments[4] as u32); }
  { cpu.push(cpu.segments[5] as u32); }
  { cpu.push(cpu.segments[0] as u32); }
  { let v: u16 = cpu.r16(0x8u32.wrapping_add(cpu.ebp)); Cpu::set_low16(&mut cpu.ecx, v); }
  { let v: u16 = cpu.r16(0xau32.wrapping_add(cpu.ebp)); Cpu::set_low16(&mut cpu.ebx, v); }
  { let v: u16 = cpu.r16(0xcu32.wrapping_add(cpu.ebp)); Cpu::set_low16(&mut cpu.edi, v); }
  { let v: u16 = cpu.r16(0xeu32.wrapping_add(cpu.ebp)); Cpu::set_low16(&mut cpu.esi, v); }
  { let v: u16 = 0x600u16; Cpu::set_low16(&mut cpu.eax, v); }
  { cpu.interrupt(0x31); }
  { let v: u32 = 0x0u32; cpu.eax = v; }
  if !cpu.cf { pc = 0x112e483; continue; }
  pc = 0x112e47a; continue;
 }
 0x112e47a => {
  {  }
  {  }
  {  }
  {  }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  pc = 0x112e483; continue;
 }
 0x112e483 => {
  { let v = cpu.pop(); cpu.set_segment(0, v as u16); }
  { let v = cpu.pop(); cpu.set_segment(5, v as u16); }
  { let v = cpu.pop(); cpu.set_segment(4, v as u16); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112e48e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112e48e); }
 let mut pc: u32 = 0x112e48e;
 loop { match pc {
 0x112e48e => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { cpu.push(cpu.segments[4] as u32); }
  { cpu.push(cpu.segments[5] as u32); }
  { cpu.push(cpu.segments[0] as u32); }
  { let v: u16 = cpu.r16(0x8u32.wrapping_add(cpu.ebp)); Cpu::set_low16(&mut cpu.ecx, v); }
  { let v: u16 = cpu.r16(0xau32.wrapping_add(cpu.ebp)); Cpu::set_low16(&mut cpu.ebx, v); }
  { let v: u16 = cpu.r16(0xcu32.wrapping_add(cpu.ebp)); Cpu::set_low16(&mut cpu.edi, v); }
  { let v: u16 = cpu.r16(0xeu32.wrapping_add(cpu.ebp)); Cpu::set_low16(&mut cpu.esi, v); }
  { let v: u16 = 0x601u16; Cpu::set_low16(&mut cpu.eax, v); }
  { cpu.interrupt(0x31); }
  { let v: u32 = 0x0u32; cpu.eax = v; }
  if !cpu.cf { pc = 0x112e4c0; continue; }
  pc = 0x112e4b7; continue;
 }
 0x112e4b7 => {
  {  }
  {  }
  {  }
  {  }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  pc = 0x112e4c0; continue;
 }
 0x112e4c0 => {
  { let v = cpu.pop(); cpu.set_segment(0, v as u16); }
  { let v = cpu.pop(); cpu.set_segment(5, v as u16); }
  { let v = cpu.pop(); cpu.set_segment(4, v as u16); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112e4cb(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112e4cb); }
 let mut pc: u32 = 0x112e4cb;
 loop { match pc {
 0x112e4cb => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { cpu.push(cpu.segments[4] as u32); }
  { cpu.push(cpu.segments[5] as u32); }
  { cpu.push(cpu.segments[0] as u32); }
  { let v: u16 = 0x0u16; Cpu::set_low16(&mut cpu.eax, v); }
  { let v: u16 = 0x1u16; Cpu::set_low16(&mut cpu.ecx, v); }
  { cpu.interrupt(0x31); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0x118cde4u32, v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u16 = (cpu.eax as u16); Cpu::set_low16(&mut cpu.ebx, v); }
  { let v: u16 = 0x8u16; Cpu::set_low16(&mut cpu.eax, v); }
  { let v: u16 = (cpu.ecx as u16) ^ (cpu.ecx as u16); Cpu::set_low16(&mut cpu.ecx, v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.interrupt(0x31); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u16 = 0x501u16; Cpu::set_low16(&mut cpu.eax, v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u16 = cpu.add16((cpu.ecx as u16), 0x50u16); Cpu::set_low16(&mut cpu.ecx, v); }
  { cpu.interrupt(0x31); }
  if !cpu.cf { pc = 0x112e51e; continue; }
  pc = 0x112e50a; continue;
 }
 0x112e50a => {
  {  }
  {  }
  {  }
  {  }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = 0x0u32; cpu.eax = v; }
  { let v: u32 = 0x0u32; cpu.edx = v; }
  pc = 0x112e56c; continue;
 }
 0x112e51e => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u16 = (cpu.esi as u16); cpu.w16(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u16 = (cpu.edi as u16); cpu.w16(0x2u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u16 = (cpu.ecx as u16); cpu.w16(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x2u32.wrapping_add(cpu.esi), v); }
  { let v: u16 = (cpu.ecx as u16); Cpu::set_low16(&mut cpu.edx, v); }
  { let v: u16 = (cpu.ebx as u16); Cpu::set_low16(&mut cpu.ecx, v); }
  { let v: u16 = (cpu.eax as u16); Cpu::set_low16(&mut cpu.ebx, v); }
  { let v: u16 = 0x7u16; Cpu::set_low16(&mut cpu.eax, v); }
  { cpu.interrupt(0x31); }
  { let v: u32 = cpu.r16(0x118cde4u32) as u32; cpu.ecx = v; }
  { let v = cpu.lar(cpu.ecx as u16); let v: u32 = v; cpu.ecx = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 8u32); cpu.ecx = v; }
  { let v: u16 = (cpu.ecx as u16) | 0x4000u16; Cpu::set_low16(&mut cpu.ecx, v); }
  { let v: u16 = cpu.r16(0x118cde4u32); Cpu::set_low16(&mut cpu.ebx, v); }
  { let v: u16 = 0x9u16; Cpu::set_low16(&mut cpu.eax, v); }
  { cpu.interrupt(0x31); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u16 = (cpu.eax as u16); Cpu::set_low16(&mut cpu.edx, v); }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x112e56c; continue;
 }
 0x112e56c => {
  { let v = cpu.pop(); cpu.set_segment(0, v as u16); }
  { let v = cpu.pop(); cpu.set_segment(5, v as u16); }
  { let v = cpu.pop(); cpu.set_segment(4, v as u16); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112e577(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112e577); }
 let mut pc: u32 = 0x112e577;
 loop { match pc {
 0x112e577 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v: u16 = (cpu.segments[3] as u16); Cpu::set_low16(&mut cpu.eax, v); }
  { let v = cpu.eax; cpu.set_segment(5, v as u16); }
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { cpu.push(cpu.segments[4] as u32); }
  { cpu.push(cpu.segments[5] as u32); }
  { cpu.push(cpu.segments[0] as u32); }
  { let v: u16 = cpu.r16(0x10u32.wrapping_add(cpu.ebp)); Cpu::set_low16(&mut cpu.esi, v); }
  { let v: u16 = cpu.r16(0x12u32.wrapping_add(cpu.ebp)); Cpu::set_low16(&mut cpu.edi, v); }
  { let v: u16 = 0x502u16; Cpu::set_low16(&mut cpu.eax, v); }
  { cpu.interrupt(0x31); }
  { let v: u16 = 0x1u16; Cpu::set_low16(&mut cpu.eax, v); }
  { let v: u16 = cpu.r16(0xcu32.wrapping_add(cpu.ebp)); Cpu::set_low16(&mut cpu.ebx, v); }
  { cpu.interrupt(0x31); }
  { let v = cpu.pop(); cpu.set_segment(0, v as u16); }
  { let v = cpu.pop(); cpu.set_segment(5, v as u16); }
  { let v = cpu.pop(); cpu.set_segment(4, v as u16); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112e5ad(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112e5ad); }
 let mut pc: u32 = 0x112e5ad;
 loop { match pc {
 0x112e5ad => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { cpu.push(cpu.segments[4] as u32); }
  { cpu.push(cpu.segments[5] as u32); }
  { cpu.push(cpu.segments[0] as u32); }
  { let v: u16 = 0x0u16; Cpu::set_low16(&mut cpu.eax, v); }
  { let v: u16 = 0x1u16; Cpu::set_low16(&mut cpu.ecx, v); }
  { cpu.interrupt(0x31); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u16 = cpu.r16(0xcu32.wrapping_add(cpu.ebp)); Cpu::set_low16(&mut cpu.ebx, v); }
  { let v: u16 = 0x6u16; Cpu::set_low16(&mut cpu.eax, v); }
  { cpu.interrupt(0x31); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u16 = 0x7u16; Cpu::set_low16(&mut cpu.eax, v); }
  { cpu.interrupt(0x31); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u16 = cpu.r16(0xcu32.wrapping_add(cpu.ebp)); Cpu::set_low16(&mut cpu.ebx, v); }
  { let v = cpu.lsl(cpu.ebx as u16); let v: u32 = v; cpu.edx = v; }
  { let v: u16 = 0x8u16; Cpu::set_low16(&mut cpu.eax, v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { cpu.interrupt(0x31); }
  { let v: u16 = 0x9u16; Cpu::set_low16(&mut cpu.eax, v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v = cpu.lar(cpu.ebx as u16); let v: u32 = v; cpu.ecx = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 8u32); cpu.ecx = v; }
  { let v: u16 = (cpu.ecx as u16) | 0x4008u16; Cpu::set_low16(&mut cpu.ecx, v); }
  { cpu.interrupt(0x31); }
  { let v: u32 = cpu.pop(); cpu.edx = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v = cpu.pop(); cpu.set_segment(0, v as u16); }
  { let v = cpu.pop(); cpu.set_segment(5, v as u16); }
  { let v = cpu.pop(); cpu.set_segment(4, v as u16); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112e60a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112e60a); }
 let mut pc: u32 = 0x112e60a;
 loop { match pc {
 0x112e60a => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { cpu.push(cpu.segments[4] as u32); }
  { cpu.push(cpu.segments[5] as u32); }
  { cpu.push(cpu.segments[0] as u32); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u16 = 0x100u16; Cpu::set_low16(&mut cpu.eax, v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.ebx.wrapping_add(0x100u32); cpu.ebx = v; }
  { cpu.interrupt(0x31); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 4u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u16 = (cpu.edx as u16); cpu.w16(0x0u32.wrapping_add(cpu.esi), v); }
  { let v = cpu.pop(); cpu.set_segment(0, v as u16); }
  { let v = cpu.pop(); cpu.set_segment(5, v as u16); }
  { let v = cpu.pop(); cpu.set_segment(4, v as u16); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112e640(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112e640); }
 let mut pc: u32 = 0x112e640;
 loop { match pc {
 0x112e640 => {
  { let v: u16 = (cpu.segments[3] as u16); Cpu::set_low16(&mut cpu.eax, v); }
  { let v = cpu.eax; cpu.set_segment(5, v as u16); }
  { let v = cpu.eax; cpu.set_segment(0, v as u16); }
  { let v = cpu.eax; cpu.set_segment(4, v as u16); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { cpu.push(cpu.segments[4] as u32); }
  { cpu.push(cpu.segments[5] as u32); }
  { cpu.push(cpu.segments[0] as u32); }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u16 = 0x101u16; Cpu::set_low16(&mut cpu.eax, v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.interrupt(0x31); }
  { let v = cpu.pop(); cpu.set_segment(0, v as u16); }
  { let v = cpu.pop(); cpu.set_segment(5, v as u16); }
  { let v = cpu.pop(); cpu.set_segment(4, v as u16); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112e6a5(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112e6a5); }
 let mut pc: u32 = 0x112e6a5;
 loop { match pc {
 0x112e6a5 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { cpu.push(cpu.segments[4] as u32); }
  { cpu.push(cpu.segments[5] as u32); }
  { cpu.push(cpu.segments[0] as u32); }
  { let v: u32 = 0x8u32; cpu.eax = v; }
  { let at = 0x10u32.wrapping_add(cpu.ebp); let selector = cpu.r16(at.wrapping_add(4)); let v: u32 = cpu.r32(at); cpu.edi = v; cpu.set_segment(4, selector); }
  { let v: u16 = (cpu.segments[3] as u16); Cpu::set_low16(&mut cpu.edx, v); }
  let t = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.flat_ds(0x112e6bd); cpu.push(cpu.segments[1] as u32); cpu.push(0x112e6c0); cpu.call(t); if cpu.returned_to != 0x112e6c0 { return; }
  { cpu.push(cpu.segments[3] as u32); }
  { cpu.push(cpu.segments[0] as u32); }
  { cpu.push(cpu.segments[3] as u32); }
  { let v = cpu.pop(); cpu.set_segment(0, v as u16); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let at = 0x10u32.wrapping_add(cpu.ebp); let selector = cpu.r16(at.wrapping_add(4)); let v: u32 = cpu.r32(at); cpu.esi = v; cpu.set_segment(3, selector); }
  { let v: u32 = cpu.edx; cpu.esi = v; }
  { let v: u32 = 0x6au32; cpu.ecx = v; }
  { cpu.df = false; }
  { cpu.movs(1, true); }
  { let v = cpu.pop(); cpu.set_segment(0, v as u16); }
  { let v = cpu.pop(); cpu.set_segment(3, v as u16); }
  { cpu.push(cpu.segments[3] as u32); }
  { cpu.push(cpu.segments[0] as u32); }
  { cpu.push(cpu.segments[3] as u32); }
  { let v = cpu.pop(); cpu.set_segment(0, v as u16); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v = cpu.r16(0x14u32.wrapping_add(cpu.ebp)); cpu.set_segment(3, v as u16); }
  { let v: u16 = (cpu.segments[3] as u16); cpu.w16(0x44u32.wrapping_add(cpu.edi).wrapping_add(cpu.bases[0]), v); }
  { let v: u16 = (cpu.segments[3] as u16); cpu.w16(0x4cu32.wrapping_add(cpu.edi).wrapping_add(cpu.bases[0]), v); }
  { let v: u16 = (cpu.segments[3] as u16); cpu.w16(0x54u32.wrapping_add(cpu.edi).wrapping_add(cpu.bases[0]), v); }
  { let v: u16 = (cpu.segments[3] as u16); cpu.w16(0x5cu32.wrapping_add(cpu.edi).wrapping_add(cpu.bases[0]), v); }
  { let v = cpu.pop(); cpu.set_segment(0, v as u16); }
  { let v = cpu.pop(); cpu.set_segment(3, v as u16); }
  { let v = cpu.pop(); cpu.set_segment(0, v as u16); }
  { let v = cpu.pop(); cpu.set_segment(5, v as u16); }
  { let v = cpu.pop(); cpu.set_segment(4, v as u16); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.flat_ds(0x112e6fc); cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112e6fd(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112e6fd); }
 let mut pc: u32 = 0x112e6fd;
 loop { match pc {
 0x112e6fd => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { cpu.push(cpu.segments[4] as u32); }
  { cpu.push(cpu.segments[5] as u32); }
  { cpu.push(cpu.segments[0] as u32); }
  { let v: u32 = 0x5u32; cpu.eax = v; }
  { let at = 0x10u32.wrapping_add(cpu.ebp); let selector = cpu.r16(at.wrapping_add(4)); let v: u32 = cpu.r32(at); cpu.edi = v; cpu.set_segment(4, selector); }
  let t = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(cpu.segments[1] as u32); cpu.push(0x112e715); cpu.call(t); if cpu.returned_to != 0x112e715 { return; }
  { let v = cpu.pop(); cpu.set_segment(0, v as u16); }
  { let v = cpu.pop(); cpu.set_segment(5, v as u16); }
  { let v = cpu.pop(); cpu.set_segment(4, v as u16); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112e720(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112e720); }
 let mut pc: u32 = 0x112e720;
 loop { match pc {
 0x112e720 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { cpu.push(cpu.segments[4] as u32); }
  { cpu.push(cpu.segments[5] as u32); }
  { cpu.push(cpu.segments[0] as u32); }
  { let v: u32 = 0x0u32; cpu.eax = v; }
  { let at = 0x10u32.wrapping_add(cpu.ebp); let selector = cpu.r16(at.wrapping_add(4)); let v: u32 = cpu.r32(at); cpu.edi = v; cpu.set_segment(4, selector); }
  let t = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(cpu.segments[1] as u32); cpu.push(0x112e738); cpu.call(t); if cpu.returned_to != 0x112e738 { return; }
  { let v = cpu.pop(); cpu.set_segment(0, v as u16); }
  { let v = cpu.pop(); cpu.set_segment(5, v as u16); }
  { let v = cpu.pop(); cpu.set_segment(4, v as u16); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112e743(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112e743); }
 let mut pc: u32 = 0x112e743;
 loop { match pc {
 0x112e743 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { cpu.push(cpu.segments[4] as u32); }
  { cpu.push(cpu.segments[5] as u32); }
  { cpu.push(cpu.segments[0] as u32); }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let at = 0x10u32.wrapping_add(cpu.ebp); let selector = cpu.r16(at.wrapping_add(4)); let v: u32 = cpu.r32(at); cpu.edi = v; cpu.set_segment(4, selector); }
  let t = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(cpu.segments[1] as u32); cpu.push(0x112e75b); cpu.call(t); if cpu.returned_to != 0x112e75b { return; }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0x118cdd4u32, v); }
  { let v: u8 = ((cpu.ecx >> 8) as u8); Cpu::set_low8(&mut cpu.eax, v); }
  { let v = cpu.eax as u8 as i8 as i16 as u16; cpu.set_ax(v); }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0x118cddcu32, v); }
  { let v: u8 = (cpu.ecx as u8); Cpu::set_low8(&mut cpu.eax, v); }
  { let v = cpu.eax as u8 as i8 as i16 as u16; cpu.set_ax(v); }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0x118cdd8u32, v); }
  { let v: u16 = (cpu.edx as u16); cpu.w16(0x118cde0u32, v); }
  { let v = cpu.pop(); cpu.set_segment(0, v as u16); }
  { let v = cpu.pop(); cpu.set_segment(5, v as u16); }
  { let v = cpu.pop(); cpu.set_segment(4, v as u16); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112e787(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112e787); }
 let mut pc: u32 = 0x112e787;
 loop { match pc {
 0x112e787 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { cpu.push(cpu.segments[4] as u32); }
  { cpu.push(cpu.segments[5] as u32); }
  { cpu.push(cpu.segments[0] as u32); }
  { cpu.push(cpu.segments[0] as u32); }
  { let v: u32 = 0x2u32; cpu.eax = v; }
  { let at = 0x10u32.wrapping_add(cpu.ebp); let selector = cpu.r16(at.wrapping_add(4)); let v: u32 = cpu.r32(at); cpu.edi = v; cpu.set_segment(4, selector); }
  let t = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.flat_ds(0x112e79d); cpu.push(cpu.segments[1] as u32); cpu.push(0x112e7a0); cpu.call(t); if cpu.returned_to != 0x112e7a0 { return; }
  { cpu.push(cpu.segments[3] as u32); }
  { cpu.push(cpu.segments[3] as u32); }
  { let v = cpu.pop(); cpu.set_segment(0, v as u16); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let at = 0x10u32.wrapping_add(cpu.ebp); let selector = cpu.r16(at.wrapping_add(4)); let v: u32 = cpu.r32(at); cpu.esi = v; cpu.set_segment(3, selector); }
  { let v: u32 = cpu.edx; cpu.esi = v; }
  { let v: u32 = 0x6au32; cpu.ecx = v; }
  { cpu.df = false; }
  { cpu.movs(1, true); }
  { let v = cpu.pop(); cpu.set_segment(3, v as u16); }
  { let v = cpu.pop(); cpu.set_segment(0, v as u16); }
  { cpu.push(cpu.segments[3] as u32); }
  { cpu.push(cpu.segments[0] as u32); }
  { cpu.push(cpu.segments[3] as u32); }
  { let v = cpu.pop(); cpu.set_segment(0, v as u16); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v = cpu.r16(0x14u32.wrapping_add(cpu.ebp)); cpu.set_segment(3, v as u16); }
  { let v: u16 = (cpu.segments[3] as u16); cpu.w16(0x44u32.wrapping_add(cpu.edi).wrapping_add(cpu.bases[0]), v); }
  { let v: u16 = (cpu.segments[3] as u16); cpu.w16(0x4cu32.wrapping_add(cpu.edi).wrapping_add(cpu.bases[0]), v); }
  { let v: u16 = (cpu.segments[3] as u16); cpu.w16(0x54u32.wrapping_add(cpu.edi).wrapping_add(cpu.bases[0]), v); }
  { let v: u16 = (cpu.segments[3] as u16); cpu.w16(0x5cu32.wrapping_add(cpu.edi).wrapping_add(cpu.bases[0]), v); }
  { let v = cpu.pop(); cpu.set_segment(0, v as u16); }
  { let v = cpu.pop(); cpu.set_segment(3, v as u16); }
  { let v = cpu.pop(); cpu.set_segment(0, v as u16); }
  { let v = cpu.pop(); cpu.set_segment(5, v as u16); }
  { let v = cpu.pop(); cpu.set_segment(4, v as u16); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.flat_ds(0x112e7db); cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112e7dc(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112e7dc); }
 let mut pc: u32 = 0x112e7dc;
 loop { match pc {
 0x112e7dc => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { cpu.push(cpu.segments[4] as u32); }
  { cpu.push(cpu.segments[5] as u32); }
  { cpu.push(cpu.segments[0] as u32); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u8 = (cpu.eax as u8); Cpu::set_high8(&mut cpu.ecx, v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u8 = (cpu.eax as u8); Cpu::set_low8(&mut cpu.ecx, v); }
  { let v: u32 = 0x3u32; cpu.eax = v; }
  { let at = 0x1cu32.wrapping_add(cpu.ebp); let selector = cpu.r16(at.wrapping_add(4)); let v: u32 = cpu.r32(at); cpu.edi = v; cpu.set_segment(4, selector); }
  let t = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(cpu.segments[1] as u32); cpu.push(0x112e801); cpu.call(t); if cpu.returned_to != 0x112e801 { return; }
  { let v = cpu.pop(); cpu.set_segment(0, v as u16); }
  { let v = cpu.pop(); cpu.set_segment(5, v as u16); }
  { let v = cpu.pop(); cpu.set_segment(4, v as u16); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112e80c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112e80c); }
 let mut pc: u32 = 0x112e80c;
 loop { match pc {
 0x112e80c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { cpu.push(cpu.segments[4] as u32); }
  { cpu.push(cpu.segments[5] as u32); }
  { cpu.push(cpu.segments[0] as u32); }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let at = 0x10u32.wrapping_add(cpu.ebp); let selector = cpu.r16(at.wrapping_add(4)); let v: u32 = cpu.r32(at); cpu.edi = v; cpu.set_segment(4, selector); }
  let t = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(cpu.segments[1] as u32); cpu.push(0x112e824); cpu.call(t); if cpu.returned_to != 0x112e824 { return; }
  { let v = cpu.pop(); cpu.set_segment(0, v as u16); }
  { let v = cpu.pop(); cpu.set_segment(5, v as u16); }
  { let v = cpu.pop(); cpu.set_segment(4, v as u16); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112e82f(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x112e82f); } r_0112e82f(cpu, 0x112e82f); }
pub fn f_0112e857(cpu: &mut Cpu) { if cpu.profiling { cpu.hit(0x112e857); } r_0112e82f(cpu, 0x112e857); }
fn r_0112e82f(cpu: &mut Cpu, start: u32) {
 let mut pc: u32 = start;
 loop { match pc {
 0x112e82f => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { cpu.push(cpu.segments[4] as u32); }
  { cpu.push(cpu.segments[5] as u32); }
  { cpu.push(cpu.segments[0] as u32); }
  { let at = 0x10u32.wrapping_add(cpu.ebp); let selector = cpu.r16(at.wrapping_add(4)); let v: u32 = cpu.r32(at); cpu.edi = v; cpu.set_segment(4, selector); }
  { let v: u32 = 0x0u32; cpu.eax = v; }
  { let v: u16 = cpu.r16(0x18u32.wrapping_add(cpu.ebp)); Cpu::set_low16(&mut cpu.ebx, v); }
  { let v: u16 = cpu.r16(0x1cu32.wrapping_add(cpu.ebp)); Cpu::set_low16(&mut cpu.ecx, v); }
  { let v: u16 = cpu.r16(0x20u32.wrapping_add(cpu.ebp)); Cpu::set_low16(&mut cpu.edx, v); }
  { let v: u8 = (cpu.edx as u8); Cpu::set_high8(&mut cpu.ecx, v); }
  { let v: u16 = cpu.r16(0x2cu32.wrapping_add(cpu.ebp)); Cpu::set_low16(&mut cpu.esi, v); }
  let t = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(cpu.segments[1] as u32); cpu.push(0x112e859); cpu.call(t); if cpu.returned_to != 0x112e859 { return; }
  { let v = cpu.pop(); cpu.set_segment(0, v as u16); }
  { let v = cpu.pop(); cpu.set_segment(5, v as u16); }
  { let v = cpu.pop(); cpu.set_segment(4, v as u16); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x112e857 => {
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u8 = cpu.or8(cpu.r8(0x0u32.wrapping_add(cpu.edi)), (cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v = cpu.pop(); cpu.set_segment(5, v as u16); }
  { let v = cpu.pop(); cpu.set_segment(4, v as u16); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112e864(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112e864); }
 let mut pc: u32 = 0x112e864;
 loop { match pc {
 0x112e864 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { cpu.push(cpu.segments[4] as u32); }
  { cpu.push(cpu.segments[5] as u32); }
  { cpu.push(cpu.segments[0] as u32); }
  { let at = 0x10u32.wrapping_add(cpu.ebp); let selector = cpu.r16(at.wrapping_add(4)); let v: u32 = cpu.r32(at); cpu.edi = v; cpu.set_segment(4, selector); }
  { let v: u32 = 0x4u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  let t = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(cpu.segments[1] as u32); cpu.push(0x112e882); cpu.call(t); if cpu.returned_to != 0x112e882 { return; }
  { let v = cpu.pop(); cpu.set_segment(0, v as u16); }
  { let v = cpu.pop(); cpu.set_segment(5, v as u16); }
  { let v = cpu.pop(); cpu.set_segment(4, v as u16); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112e88d(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112e88d); }
 let mut pc: u32 = 0x112e88d;
 loop { match pc {
 0x112e88d => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { cpu.push(cpu.segments[4] as u32); }
  { cpu.push(cpu.segments[5] as u32); }
  { cpu.push(cpu.segments[0] as u32); }
  { let at = 0x10u32.wrapping_add(cpu.ebp); let selector = cpu.r16(at.wrapping_add(4)); let v: u32 = cpu.r32(at); cpu.edi = v; cpu.set_segment(4, selector); }
  { let v: u32 = 0x2u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  let t = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(cpu.segments[1] as u32); cpu.push(0x112e8a8); cpu.call(t); if cpu.returned_to != 0x112e8a8 { return; }
  { let v = cpu.pop(); cpu.set_segment(0, v as u16); }
  { let v = cpu.pop(); cpu.set_segment(5, v as u16); }
  { let v = cpu.pop(); cpu.set_segment(4, v as u16); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112e8b3(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112e8b3); }
 let mut pc: u32 = 0x112e8b3;
 loop { match pc {
 0x112e8b3 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { cpu.push(cpu.segments[4] as u32); }
  { cpu.push(cpu.segments[5] as u32); }
  { cpu.push(cpu.segments[0] as u32); }
  { let at = 0x10u32.wrapping_add(cpu.ebp); let selector = cpu.r16(at.wrapping_add(4)); let v: u32 = cpu.r32(at); cpu.edi = v; cpu.set_segment(4, selector); }
  { let v: u32 = 0x3u32; cpu.eax = v; }
  { let v: u16 = 0x8u16; Cpu::set_low16(&mut cpu.ebx, v); }
  let t = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(cpu.segments[1] as u32); cpu.push(0x112e8cf); cpu.call(t); if cpu.returned_to != 0x112e8cf { return; }
  { let v = cpu.pop(); cpu.set_segment(0, v as u16); }
  { let v = cpu.pop(); cpu.set_segment(5, v as u16); }
  { let v = cpu.pop(); cpu.set_segment(4, v as u16); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112e8da(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112e8da); }
 let mut pc: u32 = 0x112e8da;
 loop { match pc {
 0x112e8da => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { cpu.push(cpu.segments[4] as u32); }
  { cpu.push(cpu.segments[5] as u32); }
  { cpu.push(cpu.segments[0] as u32); }
  { let v: u16 = 0x1600u16; Cpu::set_low16(&mut cpu.eax, v); }
  { cpu.interrupt(0x2f); }
  { cpu.sub16((cpu.eax as u16), 0xa03u16); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  if !cpu.zf { pc = 0x112e8f9; continue; }
  pc = 0x112e8f5; continue;
 }
 0x112e8f5 => {
  {  }
  {  }
  {  }
  {  }
  pc = 0x112e8f9; continue;
 }
 0x112e8f9 => {
  { let v = cpu.pop(); cpu.set_segment(0, v as u16); }
  { let v = cpu.pop(); cpu.set_segment(5, v as u16); }
  { let v = cpu.pop(); cpu.set_segment(4, v as u16); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112e904(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112e904); }
 let mut pc: u32 = 0x112e904;
 loop { match pc {
 0x112e904 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { cpu.push(cpu.segments[4] as u32); }
  { cpu.push(cpu.segments[5] as u32); }
  { cpu.push(cpu.segments[0] as u32); }
  { let v: u16 = 0x1600u16; Cpu::set_low16(&mut cpu.eax, v); }
  { cpu.interrupt(0x2f); }
  { cpu.sub8((cpu.eax as u8), 0x3u8); }
  if !cpu.zf { pc = 0x112e92e; continue; }
  pc = 0x112e91a; continue;
 }
 0x112e91a => {
  {  }
  {  }
  {  }
  {  }
  { let v: u8 = 0x81u8; Cpu::set_high8(&mut cpu.eax, v); }
  { let v: u8 = 0xbu8; Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u16 = cpu.xor16((cpu.edx as u16), (cpu.edx as u16)); Cpu::set_low16(&mut cpu.edx, v); }
  { cpu.interrupt(0x4b); }
  { let v: u16 = 0x0u16; Cpu::set_low16(&mut cpu.eax, v); }
  pc = 0x112e92e; continue;
 }
 0x112e92e => {
  { let v = cpu.pop(); cpu.set_segment(0, v as u16); }
  { let v = cpu.pop(); cpu.set_segment(5, v as u16); }
  { let v = cpu.pop(); cpu.set_segment(4, v as u16); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112e939(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112e939); }
 let mut pc: u32 = 0x112e939;
 loop { match pc {
 0x112e939 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { cpu.push(cpu.segments[4] as u32); }
  { cpu.push(cpu.segments[5] as u32); }
  { cpu.push(cpu.segments[0] as u32); }
  { let v: u16 = 0x1600u16; Cpu::set_low16(&mut cpu.eax, v); }
  { cpu.interrupt(0x2f); }
  { cpu.sub8((cpu.eax as u8), 0x3u8); }
  if !cpu.zf { pc = 0x112e963; continue; }
  pc = 0x112e94f; continue;
 }
 0x112e94f => {
  {  }
  {  }
  {  }
  {  }
  { let v: u8 = 0x81u8; Cpu::set_high8(&mut cpu.eax, v); }
  { let v: u8 = 0xcu8; Cpu::set_low8(&mut cpu.eax, v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u16 = cpu.xor16((cpu.edx as u16), (cpu.edx as u16)); Cpu::set_low16(&mut cpu.edx, v); }
  { cpu.interrupt(0x4b); }
  { let v: u16 = 0x0u16; Cpu::set_low16(&mut cpu.eax, v); }
  pc = 0x112e963; continue;
 }
 0x112e963 => {
  { let v = cpu.pop(); cpu.set_segment(0, v as u16); }
  { let v = cpu.pop(); cpu.set_segment(5, v as u16); }
  { let v = cpu.pop(); cpu.set_segment(4, v as u16); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112e96e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112e96e); }
 let mut pc: u32 = 0x112e96e;
 loop { match pc {
 0x112e96e => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { cpu.push(cpu.segments[4] as u32); }
  { cpu.push(cpu.segments[5] as u32); }
  { cpu.push(cpu.segments[0] as u32); }
  { let at = 0x10u32.wrapping_add(cpu.ebp); let selector = cpu.r16(at.wrapping_add(4)); let v: u32 = cpu.r32(at); cpu.edi = v; cpu.set_segment(4, selector); }
  { let v: u32 = 0x4u32; cpu.eax = v; }
  let t = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(cpu.segments[1] as u32); cpu.push(0x112e986); cpu.call(t); if cpu.returned_to != 0x112e986 { return; }
  { let v: u32 = cpu.esi; cpu.w32(0x118cd44u32, v); }
  { let v: u32 = cpu.edi; cpu.w32(0x118cd4cu32, v); }
  { let v: u16 = cpu.r16(0x14u32.wrapping_add(cpu.ebp)); Cpu::set_low16(&mut cpu.eax, v); }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0x118cd48u32, v); }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0x118cd50u32, v); }
  { let v = cpu.pop(); cpu.set_segment(0, v as u16); }
  { let v = cpu.pop(); cpu.set_segment(5, v as u16); }
  { let v = cpu.pop(); cpu.set_segment(4, v as u16); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112e9ad(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112e9ad); }
 let mut pc: u32 = 0x112e9ad;
 loop { match pc {
 0x112e9ad => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { cpu.push(cpu.segments[4] as u32); }
  { cpu.push(cpu.segments[5] as u32); }
  { cpu.push(cpu.segments[0] as u32); }
  { cpu.push(cpu.segments[3] as u32); }
  { cpu.push(cpu.segments[3] as u32); }
  { let v = cpu.pop(); cpu.set_segment(0, v as u16); }
  { let v: u32 = 0x118ccf4u32; cpu.edi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let at = 0x118cd44u32.wrapping_add(cpu.bases[3]); let selector = cpu.r16(at.wrapping_add(4)); let v: u32 = cpu.r32(at); cpu.esi = v; cpu.set_segment(3, selector); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.ebx.wrapping_mul(4)).wrapping_add(cpu.bases[3])); cpu.esi = v; }
  { cpu.sub32(cpu.esi, 0xffffffffu32); }
  if !cpu.zf { pc = 0x112e9de; continue; }
  pc = 0x112e9d2; continue;
 }
 0x112e9d2 => {
  {  }
  {  }
  {  }
  {  }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v = cpu.pop(); cpu.set_segment(3, v as u16); }
  pc = 0x112e9ec; continue;
 }
 0x112e9de => {
  { let v: u32 = 0x50u32; cpu.ecx = v; }
  { cpu.df = false; }
  { cpu.movs(1, true); }
  { let v = cpu.pop(); cpu.set_segment(3, v as u16); }
  { let v: u32 = 0x118ccf4u32; cpu.eax = v; }
  pc = 0x112e9ec; continue;
 }
 0x112e9ec => {
  { let v = cpu.pop(); cpu.set_segment(0, v as u16); }
  { let v = cpu.pop(); cpu.set_segment(5, v as u16); }
  { let v = cpu.pop(); cpu.set_segment(4, v as u16); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.flat_ds(0x112e9f6); cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0112e9f7(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x112e9f7); }
 let mut pc: u32 = 0x112e9f7;
 loop { match pc {
 0x112e9f7 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { cpu.push(cpu.segments[4] as u32); }
  { cpu.push(cpu.segments[5] as u32); }
  { cpu.push(cpu.segments[0] as u32); }
  { let at = 0x118cd4cu32; let selector = cpu.r16(at.wrapping_add(4)); let v: u32 = cpu.r32(at); cpu.esi = v; cpu.set_segment(0, selector); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 1u32); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.ebx, 2u32); cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.ebx, cpu.eax); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.ebx.wrapping_mul(1)).wrapping_add(cpu.bases[0]), v); }
  { let v: u16 = (cpu.segments[3] as u16); cpu.w16(0x4u32.wrapping_add(cpu.esi).wrapping_add(cpu.ebx.wrapping_mul(1)).wrapping_add(cpu.bases[0]), v); }
  { let v = cpu.pop(); cpu.set_segment(0, v as u16); }
  { let v = cpu.pop(); cpu.set_segment(5, v as u16); }
  { let v = cpu.pop(); cpu.set_segment(4, v as u16); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.returned_to = cpu.r32(cpu.esp); cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
