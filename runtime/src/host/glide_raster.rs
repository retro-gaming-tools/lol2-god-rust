//! The drawing half of Glide: textures, state and triangles. Colours are worked
//! on as 0.0 to 255.0, as the card's combine units define them.

use crate::cpu::Cpu;
use std::collections::HashMap;
use std::ops::{Deref, DerefMut};
use std::sync::{Arc, Mutex};

const VERTEX_SIZE: u32 = 60;
const LODS: usize = 9;

pub struct Level {
    pub width: usize,
    pub height: usize,
    /// 0xAARRGGBB texels.
    pub texels: Vec<u32>,
}

pub struct Texture {
    pub levels: Vec<Level>,
    /// How texture coordinates, which run to 256, map to the largest level.
    pub s_scale: f32,
    pub t_scale: f32,
    /// Glide's texture format, and whether any texel of the largest level has
    /// an alpha other than opaque (for the draw tally, which finds how a
    /// game makes its sprites transparent).
    pub format: u32,
    pub translucent: bool,
    /// The texels as the game sent them, for a palette format (P_8, AP_88): the
    /// card looks a texel's colour up when it draws, so the texture is decoded
    /// again when the palette it was decoded with has changed (`refresh_palette`).
    pub raw: Option<Vec<Vec<u16>>>,
    /// `State::palette_generation` when `levels` were decoded.
    pub generation: u64,
}

#[derive(Clone, Copy, PartialEq)]
pub struct Combine {
    pub function: u32,
    pub factor: u32,
    pub local: u32,
    pub other: u32,
    pub invert: bool,
}

/// What the card holds between draws.
#[derive(Default)]
pub struct State {
    pub managed: Vec<Managed>,
    pub textures: HashMap<u32, Arc<Texture>>,
    pub source: Option<u32>,
    pub palette: Palette,
    /// The palette's number: the same colours get the same number again while
    /// `decodings` remembers them.
    pub palette_generation: u64,
    pub decodings: Decodings,
    pub pipeline: Pipeline,
}

/// Palette textures already decoded, by the palette they were decoded with. A
/// game with a palette for each texture switches many times a frame, and without
/// these every switch back decoded and uploaded the texture again.
#[derive(Default)]
pub struct Decodings {
    /// Palettes seen lately: their colours, number and the frame last used.
    palettes: HashMap<Box<[u32; 256]>, (u64, u64)>,
    last_palette: u64,
    /// By texture (its start) and palette, with the frame last used.
    textures: HashMap<(u32, u64), (Arc<Texture>, u64)>,
    frame: u64,
    /// Textures decoded again after a palette change, for the log's timings.
    pub count: u64,
}

impl Decodings {
    /// Frames an unused palette or decoding is kept, a second or two: a fade makes
    /// a new palette for every frame.
    const KEPT: u64 = 90;

    /// The number of these colours, a new one when they aren't remembered.
    fn number(&mut self, colours: &[u32; 256]) -> u64 {
        if let Some((number, used)) = self.palettes.get_mut(colours) {
            *used = self.frame;
            return *number;
        }
        self.last_palette += 1;
        self.palettes.insert(Box::new(*colours), (self.last_palette, self.frame));
        self.last_palette
    }

    fn find(&mut self, start: u32, palette: u64) -> Option<Arc<Texture>> {
        let (texture, used) = self.textures.get_mut(&(start, palette))?;
        *used = self.frame;
        Some(Arc::clone(texture))
    }

    /// The game sent another texture to this place.
    fn replaced(&mut self, start: u32) {
        self.textures.retain(|(at, _), _| *at != start);
    }

    /// Call once a frame: forgets what wasn't used for a while.
    pub fn next_frame(&mut self) {
        self.frame += 1;
        let oldest = self.frame.saturating_sub(Self::KEPT);
        self.textures.retain(|_, (_, used)| *used >= oldest);
        self.palettes.retain(|_, (_, used)| *used >= oldest);
    }
}

pub struct Palette(pub [u32; 256]);

impl Default for Palette {
    fn default() -> Palette {
        Palette([0; 256])
    }
}

impl Deref for State {
    type Target = Pipeline;
    fn deref(&self) -> &Pipeline {
        &self.pipeline
    }
}

impl DerefMut for State {
    fn deref_mut(&mut self) -> &mut Pipeline {
        &mut self.pipeline
    }
}

/// The settings a triangle is drawn with.
#[derive(Clone, PartialEq)]
pub struct Pipeline {
    pub color: Combine,
    pub alpha: Combine,
    pub blend: [u32; 2],
    /// grAlphaBlendFunction's last two arguments: how the alpha buffer is
    /// blended (zero or one each). Lands of Lore II's second sprite draw
    /// uses zero and zero to clear the alpha its first draw wrote.
    pub alpha_blend: [u32; 2],
    pub constant: u32,
    pub cull: u32,
    pub depth_mode: u32,
    pub depth_function: u32,
    pub depth_write: bool,
    pub color_write: bool,
    /// grColorMask's second argument: whether the alpha plane takes the
    /// drawn alpha, which a later draw's blend can read as destination alpha.
    pub alpha_write: bool,
    pub alpha_test: u32,
    pub alpha_reference: f32,
    pub chroma: bool,
    pub chroma_value: u32,
    pub fog_mode: u32,
    pub fog_color: u32,
    pub fog_table: [u8; 64],
    pub filter: Filter,
    pub clamp: [bool; 2],
    pub clip: [i32; 4],
}

impl Default for Pipeline {
    fn default() -> Pipeline {
        Pipeline {
            color: Combine { function: 1, factor: 0, local: 0, other: 0, invert: false },
            alpha: Combine { function: 1, factor: 0, local: 0, other: 0, invert: false },
            blend: [4, 0],
            alpha_blend: [4, 0],
            constant: 0xffff_ffff,
            cull: 0,
            depth_mode: 0,
            depth_function: 1,
            depth_write: false,
            color_write: true,
            alpha_write: false,
            alpha_test: 7,
            alpha_reference: 0.0,
            chroma: false,
            chroma_value: 0,
            fog_mode: 0,
            fog_color: 0,
            fog_table: [0; 64],
            filter: Filter { minify: true, magnify: true },
            clamp: [false, false],
            clip: [0, 0, 640, 480],
        }
    }
}

/// A texture's sizes: a large-LOD dimension is 256 >> lod, and the aspect ratio
/// shortens one side.
fn level_size(lod: u32, aspect: u32) -> (usize, usize) {
    const SQUARE: u32 = 3;
    let side = (256usize >> lod).max(1);
    if aspect <= SQUARE {
        (side, (side >> (SQUARE - aspect)).max(1))
    } else {
        ((side >> (aspect - SQUARE)).max(1), side)
    }
}

fn bytes_per_texel(format: u32) -> usize {
    const FIRST_16_BIT: u32 = 8;
    if format >= FIRST_16_BIT { 2 } else { 1 }
}

/// The card memory a texture takes, for the engine's own allocator.
pub fn memory_required(small: u32, large: u32, aspect: u32, format: u32) -> u32 {
    let total: usize = (large..=small).map(|lod| {
        let (width, height) = level_size(lod, aspect);
        width * height * bytes_per_texel(format)
    }).sum();
    ((total + 7) & !7) as u32
}

/// A texel as 0xAARRGGBB. A palette is 24-bit, so a P_8 texel is opaque.
fn decode(value: u32, format: u32, palette: &[u32; 256]) -> u32 {
    let scale = |v: u32, bits: u32| v * 255 / ((1 << bits) - 1);
    match format {
        0 => 0xff00_0000 | (scale(value >> 5, 3) << 16) | (scale((value >> 2) & 7, 3) << 8) | scale(value & 3, 2),
        2 => value << 24,
        3 => 0xff00_0000 | (value * 0x0001_0101),
        4 => (scale(value >> 4, 4) << 24) | (scale(value & 15, 4) * 0x0001_0101),
        5 => 0xff00_0000 | palette[value as usize],
        8 => ((value >> 8) << 24) | (scale((value >> 5) & 7, 3) << 16) | (scale((value >> 2) & 7, 3) << 8) | scale(value & 3, 2),
        10 => 0xff00_0000 | (scale(value >> 11, 5) << 16) | (scale((value >> 5) & 63, 6) << 8) | scale(value & 31, 5),
        11 => (if value & 0x8000 != 0 { 0xff00_0000 } else { 0 }) | (scale((value >> 10) & 31, 5) << 16) | (scale((value >> 5) & 31, 5) << 8) | scale(value & 31, 5),
        12 => (scale(value >> 12, 4) << 24) | (scale((value >> 8) & 15, 4) << 16) | (scale((value >> 4) & 15, 4) << 8) | scale(value & 15, 4),
        13 => ((value >> 8) << 24) | ((value & 255) * 0x0001_0101),
        14 => ((value >> 8) << 24) | palette[(value & 255) as usize],
        _ => 0xffff_00ff,
    }
}

/// grTexFilterMode's two filters, true for bilinear: one for a texture drawn
/// smaller than it is, one for a texture drawn larger. Lands of Lore II's
/// "Bilinear Filtering" option changes only the second.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Filter {
    pub minify: bool,
    pub magnify: bool,
}

impl Filter {
    /// From the call's two arguments: 0 is point sampled, 1 bilinear.
    pub fn new(minify: u32, magnify: u32) -> Filter {
        Filter { minify: minify != 0, magnify: magnify != 0 }
    }

    /// The one that counts where a game pixel steps this many texels.
    fn at(self, texels_a_pixel: f32) -> bool {
        if texels_a_pixel > 1.0 { self.minify } else { self.magnify }
    }
}

/// A texture the `gu` calls manage: allocated first, and filled later.
#[derive(Clone, Copy)]
pub struct Managed {
    pub small: u32,
    pub large: u32,
    pub aspect: u32,
    pub format: u32,
    pub clamp: [bool; 2],
    pub filter: Filter,
}

/// Reads a GrTexInfo: small LOD, large LOD, aspect ratio, format and data.
pub fn download(cpu: &Cpu, state: &mut State, start: u32, info: u32) {
    let (small, large, aspect, format, at) = (cpu.r32(info), cpu.r32(info + 4), cpu.r32(info + 8), cpu.r32(info + 12), cpu.r32(info + 16));
    download_levels(cpu, state, start, (small, large, aspect, format), at);
}

/// Decodes a whole mipmap chain into a texture.
pub fn download_levels(cpu: &Cpu, state: &mut State, start: u32, (small, large, aspect, format): (u32, u32, u32, u32), mut at: u32) {
    let (top_width, top_height) = level_size(large, aspect);
    let longest = top_width.max(top_height) as f32;
    let mut levels = Vec::with_capacity(LODS);
    let width_16 = bytes_per_texel(format) == 2;
    let paletted = is_paletted(format);
    let mut raw = Vec::new();
    for lod in large..=small {
        let (width, height) = level_size(lod, aspect);
        let mut texels = Vec::with_capacity(width * height);
        let mut values = Vec::new();
        for _ in 0..width * height {
            let value = if width_16 { cpu.r16(at) as u32 } else { cpu.r8(at) as u32 };
            at += if width_16 { 2 } else { 1 };
            if paletted {
                values.push(value as u16);
            }
            texels.push(decode(value, format, &state.palette.0));
        }
        if paletted {
            raw.push(values);
        }
        levels.push(Level { width, height, texels });
    }
    let translucent = levels.first().is_some_and(|level| level.texels.iter().any(|texel| texel >> 24 != 0xff));
    let texture = Texture {
        levels,
        s_scale: top_width as f32 / longest,
        t_scale: top_height as f32 / longest,
        format,
        translucent,
        raw: paletted.then_some(raw),
        generation: state.palette_generation,
    };
    state.decodings.replaced(start);
    state.textures.insert(start, Arc::new(texture));
}

/// P_8 and AP_88: the formats whose colours come from the palette table.
fn is_paletted(format: u32) -> bool {
    matches!(format, 5 | 14)
}

pub fn download_palette(cpu: &Cpu, state: &mut State, table: u32) {
    let mut changed = false;
    for index in 0..256 {
        let color = cpu.r32(table + index * 4) & 0xff_ffff;
        changed |= state.palette.0[index as usize] != color;
        state.palette.0[index as usize] = color;
    }
    if changed {
        state.palette_generation = state.decodings.number(&state.palette.0);
        // The texture the next triangles use, if the game doesn't choose it again.
        if let Some(source) = state.source {
            refresh_palette(state, source);
        }
    }
}

/// Decodes a palette texture again when the palette has changed since it was
/// decoded: on a Voodoo the colour is looked up at each draw, so a texture sent
/// before its palette (Lands of Lore II's mouse hand, sent at the first menu
/// before the palette that goes with it) must show the palette in force when it
/// is drawn, not the one at the download. Triangles already queued keep the old
/// decoding, as the draws before the change should.
pub fn refresh_palette(state: &mut State, start: u32) {
    let Some(texture) = state.textures.get(&start) else { return };
    let Some(raw) = texture.raw.as_ref().filter(|_| texture.generation != state.palette_generation) else { return };
    let palette = state.palette_generation;
    if let Some(known) = state.decodings.find(start, palette) {
        state.textures.insert(start, known);
        return;
    }
    let levels: Vec<Level> = texture
        .levels
        .iter()
        .zip(raw)
        .map(|(level, values)| Level { width: level.width, height: level.height, texels: values.iter().map(|&value| decode(value as u32, texture.format, &state.palette.0)).collect() })
        .collect();
    let translucent = levels.first().is_some_and(|level| level.texels.iter().any(|texel| texel >> 24 != 0xff));
    let renewed = Texture {
        levels,
        s_scale: texture.s_scale,
        t_scale: texture.t_scale,
        format: texture.format,
        translucent,
        raw: texture.raw.clone(),
        generation: palette,
    };
    let renewed = Arc::new(renewed);
    let decodings = &mut state.decodings;
    decodings.count += 1;
    // The one it takes the place of may be wanted again as soon.
    decodings.textures.insert((start, texture.generation), (Arc::clone(texture), decodings.frame));
    decodings.textures.insert((start, palette), (Arc::clone(&renewed), decodings.frame));
    state.textures.insert(start, renewed);
}

#[derive(Clone, Copy, Default)]
pub struct Vertex {
    pub x: f32,
    pub y: f32,
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
    pub oow: f32,
    pub sow: f32,
    pub tow: f32,
}

fn float(cpu: &Cpu, at: u32) -> f32 {
    f32::from_bits(cpu.r32(at))
}

/// Games add this to positions to snap them to the card's fixed-point grid, and
/// the card only reads the low bits.
const SNAP: f32 = (3 << 18) as f32;

///
/// A position the game didn't snap is put on that grid here, 1/16 of a game
/// pixel, as the card did. Neighbouring objects work out a shared corner
/// each on its own, a hair apart; the card's grid made them one point, but
/// unsnapped, drawn at several times the card's resolution, the hairline gap
/// between them let the sky through as white specks and lines (Extreme
/// Assault's mountains, 2026-11-19).
fn unsnap(value: f32) -> f32 {
    let value = if value >= SNAP / 2.0 { value - SNAP } else { value };
    (value * 16.0).round() / 16.0
}

pub fn read_vertex(cpu: &Cpu, at: u32) -> Vertex {
    Vertex {
        x: unsnap(float(cpu, at)),
        y: unsnap(float(cpu, at + 4)),
        r: float(cpu, at + 12),
        g: float(cpu, at + 16),
        b: float(cpu, at + 20),
        a: float(cpu, at + 28),
        oow: float(cpu, at + 32),
        sow: float(cpu, at + 36),
        tow: float(cpu, at + 40),
    }
}

pub fn read_list(cpu: &Cpu, count: u32, at: u32) -> Vec<Vertex> {
    (0..count).map(|index| read_vertex(cpu, at + index * VERTEX_SIZE)).collect()
}

fn channels(color: u32) -> [f32; 4] {
    [((color >> 16) & 255) as f32, ((color >> 8) & 255) as f32, (color & 255) as f32, (color >> 24) as f32]
}

/// Mixes two 0xAARRGGBB colours, with `amount` from 0 to 256 of the second.
#[inline(always)]
fn mix(a: u32, b: u32, amount: u32) -> u32 {
    let keep = 256 - amount;
    let red_blue = (((a & 0xff00ff) * keep + (b & 0xff00ff) * amount) >> 8) & 0xff00ff;
    let alpha_green = ((a >> 8) & 0xff00ff) * keep + ((b >> 8) & 0xff00ff) * amount;
    red_blue | (alpha_green & 0xff00ff00)
}

/// The texture's colour at a point, as 0xAARRGGBB.
///
/// Coordinates become fixed point with 8 bits of fraction: one conversion
/// gives both the texel and how far into it the point is, which floor and a
/// subtraction did before, and was a third of the time spent drawing.
/// Truncation rounds negative coordinates up by under 1/256 of a texel.
#[inline(always)]
fn sample(level: &Level, s: f32, t: f32, filter: bool, clamp: [bool; 2]) -> u32 {
    const ONE: f32 = 256.0;
    let (width, height) = (level.width as i32, level.height as i32);
    // Texture sides are powers of two.
    let place = |value: i32, size: i32, clamped: bool| if clamped { value.clamp(0, size - 1) } else { value & (size - 1) };
    let texels = &level.texels;
    if !filter {
        let (u, v) = ((s * ONE) as i32 >> 8, (t * ONE) as i32 >> 8);
        return texels[(place(v, height, clamp[1]) * width + place(u, width, clamp[0])) as usize];
    }
    let (s, t) = (((s - 0.5) * ONE) as i32, ((t - 0.5) * ONE) as i32);
    let (u, v) = (s >> 8, t >> 8);
    let (fu, fv) = ((s & 255) as u32, (t & 255) as u32);
    let (left, right) = (place(u, width, clamp[0]), place(u + 1, width, clamp[0]));
    let (top, bottom) = (place(v, height, clamp[1]) * width, place(v + 1, height, clamp[1]) * width);
    let texel = |row: i32, column: i32| texels[(row + column) as usize];
    mix(mix(texel(top, left), texel(top, right), fu), mix(texel(bottom, left), texel(bottom, right), fu), fv)
}

/// One channel of a combine unit, as the card's documentation defines it.
#[inline(always)]
fn combine(unit: &Combine, local: f32, other: f32, local_alpha: f32, other_alpha: f32, texture_alpha: f32) -> f32 {
    let factor = match unit.factor {
        0 => 0.0,
        1 => local,
        2 => other_alpha,
        3 => local_alpha,
        4 => texture_alpha,
        8 => 255.0,
        9 => 255.0 - local,
        10 => 255.0 - other_alpha,
        11 => 255.0 - local_alpha,
        12 => 255.0 - texture_alpha,
        _ => 255.0,
    } / 255.0;
    let value = match unit.function {
        0 => 0.0,
        1 => local,
        2 => local_alpha,
        3 => other * factor,
        4 => other * factor + local,
        5 => other * factor + local_alpha,
        6 => (other - local) * factor,
        7 => (other - local) * factor + local,
        8 => (other - local) * factor + local_alpha,
        9 => -local * factor,
        16 => -local * factor + local,
        17 => -local * factor + local_alpha,
        _ => local,
    };
    let value = value.clamp(0.0, 255.0);
    if unit.invert { 255.0 - value } else { value }
}

/// A blend factor. 2, 6 and 15 mean different things on each side: the source
/// side reads the destination's colour, and the other side the source's.
fn blend_factor(factor: u32, source: [f32; 4], destination: [f32; 4], channel: usize, for_destination: bool) -> f32 {
    let opposite = if for_destination { source[channel] } else { destination[channel] } / 255.0;
    match factor {
        0 => 0.0,
        1 => source[3] / 255.0,
        2 => opposite,
        3 => destination[3] / 255.0,
        4 => 1.0,
        5 => 1.0 - source[3] / 255.0,
        6 => 1.0 - opposite,
        7 => 1.0 - destination[3] / 255.0,
        15 if for_destination => source[channel] / 255.0,
        _ => 1.0,
    }
}

/// What the alpha buffer holds after a draw: the drawn alpha and the old
/// one, each times zero or one as `grAlphaBlendFunction` says (4 is one).
fn blended_alpha(factors: [u32; 2], source: f32, destination: u8) -> u8 {
    let (source_factor, destination_factor) = (factors[0] != 0, factors[1] != 0);
    let value = if source_factor { source } else { 0.0 } + if destination_factor { destination as f32 } else { 0.0 };
    value.clamp(0.0, 255.0) as u8
}

/// Glide's fog table holds an entry for each of these depths.
fn fog_table_depth(index: usize) -> f32 {
    2f32.powi(3 + (index >> 2) as i32) / (8 - (index & 3)) as f32
}

/// What guFogGenerateLinear writes: no fog at `near`, full fog at `far`.
pub fn linear_fog(table: &mut [u8; 64], near: f32, far: f32) {
    for (index, entry) in table.iter_mut().enumerate() {
        let amount = (fog_table_depth(index) - near) / (far - near);
        *entry = (amount.clamp(0.0, 1.0) * 255.0) as u8;
    }
}

#[inline(always)]
fn compare(function: u32, value: f32, reference: f32) -> bool {
    const LESS: u32 = 1;
    // Nearly every depth test; a branch the processor predicts, not a table.
    if function == LESS {
        return value < reference;
    }
    match function {
        0 => false,
        1 => value < reference,
        2 => value == reference,
        3 => value <= reference,
        4 => value > reference,
        5 => value != reference,
        6 => value >= reference,
        _ => true,
    }
}

/// The fog table's blend for a depth, between its entries.
fn fog_amount(table: &[u8; 64], w: f32) -> f32 {
    // Each power of two holds four entries, at 8/8, 8/7, 8/6 and 8/5 of it.
    let bits = w.max(1.0).to_bits();
    let power = (bits >> 23) as usize - 127;
    let fraction = f32::from_bits((bits & 0x7f_ffff) | (127 << 23));
    let step = [8.0 / 7.0, 8.0 / 6.0, 8.0 / 5.0].iter().filter(|entry| fraction >= **entry).count();
    let index = (power * 4 + step).min(62);
    let (near, far) = (fog_table_depth(index), fog_table_depth(index + 1));
    let fraction = ((w - near) / (far - near)).clamp(0.0, 1.0);
    table[index] as f32 + (table[index + 1] as f32 - table[index] as f32) * fraction
}

/// What a queued triangle needs from the card.
pub struct Snapshot {
    pub pipeline: Pipeline,
    pub texture: Option<Arc<Texture>>,
}

/// Triangles waiting to be drawn, in order. Drawing them together lets every
/// core work on its own rows of the screen.
#[derive(Default)]
pub struct Batch {
    snapshots: Vec<Snapshot>,
    triangles: Vec<(u32, [Vertex; 3])>,
}

impl Batch {
    pub fn push(&mut self, state: &State, vertices: [Vertex; 3]) {
        let texture = state.source.and_then(|start| state.textures.get(&start));
        let unchanged = self.snapshots.last().is_some_and(|last| {
            let same_texture = match (&last.texture, texture) {
                (Some(old), Some(new)) => Arc::ptr_eq(old, new),
                (None, None) => true,
                _ => false,
            };
            same_texture && last.pipeline == state.pipeline
        });
        if !unchanged {
            self.snapshots.push(Snapshot { pipeline: state.pipeline.clone(), texture: texture.cloned() });
        }
        self.triangles.push((self.snapshots.len() as u32 - 1, vertices));
    }

    pub fn is_empty(&self) -> bool {
        self.triangles.is_empty()
    }

    /// Hands the queued triangles to another renderer, each with the number
    /// of its snapshot, and empties the queue.
    pub fn take(&mut self) -> (Vec<Snapshot>, Vec<(u32, [Vertex; 3])>) {
        (std::mem::take(&mut self.snapshots), std::mem::take(&mut self.triangles))
    }

    fn draw_band(&self, target: &mut Target) {
        for (snapshot, vertices) in &self.triangles {
            triangle(&self.snapshots[*snapshot as usize], target, vertices);
        }
    }

    /// Draws everything queued. The bands are smaller than a thread's share,
    /// because most of a frame's work falls in a few of them.
    pub fn draw(&mut self, screen: Screen) {
        const BANDS_PER_THREAD: usize = 4;
        const WORTH_THREADS: usize = 64;
        let Screen { color, alpha, depth, width, height, scale, pool } = screen;
        let threads = if self.triangles.len() < WORTH_THREADS { 1 } else { pool.threads() };
        let rows = (height / (threads * BANDS_PER_THREAD)).max(1);
        let bands = color.chunks_mut(width * rows).zip(alpha.chunks_mut(width * rows)).zip(depth.chunks_mut(width * rows)).enumerate();
        let bands: Vec<Target> = bands.map(|(band, ((color, alpha), depth))| Target { color, alpha, depth, width, first_row: band * rows, rows: rows.min(height - band * rows), scale: scale as f32 }).collect();
        let bands = Mutex::new(bands);
        let work = || loop {
            // On its own line, or the lock would be held while the band draws.
            let band = bands.lock().unwrap().pop();
            let Some(mut band) = band else { break };
            self.draw_band(&mut band);
        };
        if threads == 1 {
            work();
        } else {
            pool.run(&work);
        }
        drop(bands);
        self.snapshots.clear();
        self.triangles.clear();
    }
}

/// The buffers to draw into.
pub struct Screen<'a> {
    pub color: &'a mut [u32],
    /// The alpha plane, one byte a pixel (the card's alpha buffer).
    pub alpha: &'a mut [u8],
    pub depth: &'a mut [f32],
    pub width: usize,
    pub height: usize,
    pub scale: usize,
    pub pool: &'a super::pool::Pool,
}

/// Some rows of the screen.
struct Target<'a> {
    color: &'a mut [u32],
    alpha: &'a mut [u8],
    depth: &'a mut [f32],
    width: usize,
    first_row: usize,
    rows: usize,
    scale: f32,
}

/// Narrows pixels `first..last` to those where `weight + n * step` isn't negative.
fn narrow(weight: f64, step: f64, first: &mut i32, last: &mut i32) {
    if step > 0.0 {
        *first = (*first).max((-weight / step).ceil() as i32);
    } else if step < 0.0 {
        *last = (*last).min((weight / -step).floor() as i32 + 1);
    } else if weight < 0.0 {
        *last = *first;
    }
}

/// The mip level for a triangle at these game positions with these texel
/// coordinates (of the largest level): log2 of the texels a game pixel steps
/// across in the steeper screen direction, rounded.
pub fn voodoo_lod(at: [(f32, f32); 3], texels: [(f32, f32); 3]) -> usize {
    let steepest = texels_a_pixel(at, texels);
    if steepest <= 1.0 { 0 } else { (steepest.log2() + 0.5) as usize }
}

/// How many texels a game pixel steps across, in the steeper screen direction;
/// 0 for a triangle with no area.
fn texels_a_pixel(at: [(f32, f32); 3], texels: [(f32, f32); 3]) -> f32 {
    let [(ax, ay), (bx, by), (cx, cy)] = at;
    let area = (bx - ax) * (cy - ay) - (cx - ax) * (by - ay);
    if area == 0.0 || !area.is_finite() {
        return 0.0;
    }
    let along = |pick: fn((f32, f32)) -> f32| {
        let [a, b, c] = texels.map(pick);
        ((a * (by - cy) + b * (cy - ay) + c * (ay - by)) / area, (a * (cx - bx) + b * (ax - cx) + c * (bx - ax)) / area)
    };
    let ((du_dx, du_dy), (dv_dx, dv_dy)) = (along(|t| t.0), along(|t| t.1));
    let steepest = (du_dx * du_dx + dv_dx * dv_dx).max(du_dy * du_dy + dv_dy * dv_dy).sqrt();
    if steepest.is_finite() { steepest } else { 0.0 }
}

/// Every interpolated value, mixed from the corners by these weights.
fn weighted(a: &Vertex, b: &Vertex, c: &Vertex, weights: [f32; 3]) -> [f32; 7] {
    let mix = |pick: fn(&Vertex) -> f32| weights[0] * pick(a) + weights[1] * pick(b) + weights[2] * pick(c);
    [mix(|v| v.oow), mix(|v| v.r), mix(|v| v.g), mix(|v| v.b), mix(|v| v.a), mix(|v| v.sow), mix(|v| v.tow)]
}

/// Draws the part of a triangle in these rows. Everything but texture
/// coordinates is linear on the screen; those are divided by `oow` per pixel.
fn triangle(snapshot: &Snapshot, target: &mut Target, vertices: &[Vertex; 3]) {
    let [a, b, c] = vertices;
    let state = &snapshot.pipeline;
    let scale = target.scale;
    let (band_top, band_bottom) = (target.first_row as f32, (target.first_row + target.rows) as f32);
    if (a.y.min(b.y).min(c.y) * scale) >= band_bottom || (a.y.max(b.y).max(c.y) * scale) < band_top {
        return;
    }
    let wide = scale as f64;
    let (ax, ay, bx, by, cx, cy) = (a.x as f64 * wide, a.y as f64 * wide, b.x as f64 * wide, b.y as f64 * wide, c.x as f64 * wide, c.y as f64 * wide);
    let area = (bx - ax) * (cy - ay) - (cx - ax) * (by - ay);
    if area == 0.0 || !area.is_finite() {
        return;
    }
    const CULL_NEGATIVE: u32 = 1;
    const CULL_POSITIVE: u32 = 2;
    if (state.cull == CULL_NEGATIVE && area < 0.0) || (state.cull == CULL_POSITIVE && area > 0.0) {
        return;
    }
    let clip = state.clip.map(|value| value as f64 * wide);
    let left = ax.min(bx).min(cx).floor().max(clip[0]).max(0.0) as i32;
    let right = ax.max(bx).max(cx).ceil().min(clip[2]).min(target.width as f64) as i32;
    let top = ay.min(by).min(cy).floor().max(clip[1]).max(band_top as f64) as i32;
    let bottom = ay.max(by).max(cy).ceil().min(clip[3]).min(band_bottom as f64) as i32;
    if left >= right || top >= bottom {
        return;
    }

    let inverse = 1.0 / area;
    // How each corner's weight changes per pixel.
    let (ab_x, ab_y) = ((by - cy) * inverse, (cx - bx) * inverse);
    let (bb_x, bb_y) = ((cy - ay) * inverse, (ax - cx) * inverse);
    let (cb_x, cb_y) = ((ay - by) * inverse, (bx - ax) * inverse);
    let start_x = left as f64 + 0.5;
    let start_y = top as f64 + 0.5;
    let row_a = ((bx - start_x) * (cy - start_y) - (cx - start_x) * (by - start_y)) * inverse;
    let row_b = ((cx - start_x) * (ay - start_y) - (ax - start_x) * (cy - start_y)) * inverse;
    let row_c = ((ax - start_x) * (by - start_y) - (bx - start_x) * (ay - start_y)) * inverse;
    let across = weighted(a, b, c, [ab_x as f32, bb_x as f32, cb_x as f32]);

    let texture = snapshot.texture.as_deref();
    let mut filter = state.filter.magnify;
    let level = texture.map(|texture| {
        // A mip level as a Voodoo picked it at the game's 640x480: from how
        // many texels a game pixel steps across, in the steeper of the two
        // screen directions. Slanted ground then blurs along its slope, as in
        // the original (the briefings' fly-overs); a level from the area at
        // the drawn size made it sharp and blotchy.
        let top = &texture.levels[0];
        let size = top.width.max(top.height) as f32 / 256.0;
        let (ua, va, ub, vb) = (a.sow / a.oow * size, a.tow / a.oow * size, b.sow / b.oow * size, b.tow / b.oow * size);
        let (uc, vc) = (c.sow / c.oow * size, c.tow / c.oow * size);
        let (at, texels) = ([(a.x, a.y), (b.x, b.y), (c.x, c.y)], [(ua, va), (ub, vb), (uc, vc)]);
        // The card decides this per pixel; here it is per triangle, as the level.
        filter = state.filter.at(texels_a_pixel(at, texels));
        let level = voodoo_lod(at, texels);
        &texture.levels[level.min(texture.levels.len() - 1)]
    });
    let sizes = texture.zip(level).map(|(texture, level)| {
        let top = &texture.levels[0];
        let size = top.width.max(top.height) as f32 / 256.0;
        (size * level.width as f32 / top.width as f32, size * level.height as f32 / top.height as f32)
    });
    let constant = channels(state.constant);
    let fog_color = channels(state.fog_color);
    let plain_write = state.blend == [4, 0];
    // Most of a frame is plain texture, which needs none of the steps below.
    const ALWAYS: u32 = 7;
    let color = state.color;
    let shows_texture = color.function == 3 && color.factor == 8 && color.other == 1 && !color.invert;
    let plain_texture = sizes.is_some() && shows_texture && plain_write && !state.alpha_write && !state.chroma && state.alpha_test == ALWAYS && state.fog_mode & 3 == 0;

    for y in top..bottom {
        let rows_down = (y - top) as f64;
        let (wa, wb, wc) = (row_a + rows_down * ab_y, row_b + rows_down * bb_y, row_c + rows_down * cb_y);
        let (mut first, mut last) = (0, right - left);
        narrow(wa, ab_x, &mut first, &mut last);
        narrow(wb, bb_x, &mut first, &mut last);
        narrow(wc, cb_x, &mut first, &mut last);
        if first >= last {
            continue;
        }
        let along = first as f64;
        let start = [wa + along * ab_x, wb + along * bb_x, wc + along * cb_x].map(|weight| weight.max(0.0) as f32);
        let base = weighted(a, b, c, start);
        let row = (y as usize - target.first_row) * target.width + left as usize;
        for pixel in 0..last - first {
            let n = pixel as f32;
            let index = row + (first + pixel) as usize;
            let oow = base[0] + across[0] * n;
            let w = 1.0 / oow;
            const DEPTH_DISABLED: u32 = 0;
            if state.depth_mode != DEPTH_DISABLED && !compare(state.depth_function, w, target.depth[index]) {
                continue;
            }
            let mut texel_bits = 0xffff_ffff;
            if let (Some(level), Some((s_size, t_size))) = (level, sizes) {
                let s = (base[5] + across[5] * n) * w * s_size;
                let t = (base[6] + across[6] * n) * w * t_size;
                texel_bits = sample(level, s, t, filter, state.clamp);
            }
            if plain_texture {
                if state.color_write {
                    target.color[index] = texel_bits & 0xff_ffff;
                }
                if state.depth_write {
                    target.depth[index] = w;
                }
                continue;
            }
            let iterated = [base[1] + across[1] * n, base[2] + across[2] * n, base[3] + across[3] * n, base[4] + across[4] * n];
            let texel = channels(texel_bits);
            if state.chroma {
                let value = ((texel[0] as u32) << 16) | ((texel[1] as u32) << 8) | texel[2] as u32;
                if value == state.chroma_value & 0xff_ffff {
                    continue;
                }
            }
            let select = |source: u32, channel: usize, local: bool| -> f32 {
                if local {
                    if source == 1 { constant[channel] } else { iterated[channel] }
                } else {
                    match source {
                        1 => texel[channel],
                        2 => constant[channel],
                        _ => iterated[channel],
                    }
                }
            };
            let local_alpha = select(state.alpha.local, 3, true);
            let other_alpha = select(state.alpha.other, 3, false);
            let alpha = combine(&state.alpha, local_alpha, other_alpha, local_alpha, other_alpha, texel[3]);
            if !compare(state.alpha_test, alpha, state.alpha_reference) {
                continue;
            }
            let mut color = [0.0, 0.0, 0.0, alpha];
            let (color_local_alpha, color_other_alpha) = (select(state.color.local, 3, true), select(state.color.other, 3, false));
            for channel in 0..3 {
                let local = select(state.color.local, channel, true);
                let other = select(state.color.other, channel, false);
                color[channel] = combine(&state.color, local, other, color_local_alpha, color_other_alpha, texel[3]);
            }
            const FOG_TABLE: u32 = 2;
            const FOG_ITERATED: u32 = 1;
            let fog = match state.fog_mode & 3 {
                FOG_TABLE => fog_amount(&state.fog_table, w) / 255.0,
                FOG_ITERATED => iterated[3] / 255.0,
                _ => 0.0,
            };
            if fog > 0.0 {
                for channel in 0..3 {
                    color[channel] += (fog_color[channel] - color[channel]) * fog;
                }
            }
            if state.color_write {
                let mut result = 0u32;
                if plain_write {
                    for value in &color[..3] {
                        result = (result << 8) | value.clamp(0.0, 255.0) as u32;
                    }
                } else {
                    let current = target.color[index];
                    let destination = [((current >> 16) & 255) as f32, ((current >> 8) & 255) as f32, (current & 255) as f32, target.alpha[index] as f32];
                    for channel in 0..3 {
                        let value = color[channel] * blend_factor(state.blend[0], color, destination, channel, false)
                            + destination[channel] * blend_factor(state.blend[1], color, destination, channel, true);
                        result = (result << 8) | value.clamp(0.0, 255.0) as u32;
                    }
                }
                target.color[index] = result;
            }
            // The alpha buffer has its own mask and blend factors.
            if state.alpha_write {
                target.alpha[index] = blended_alpha(state.alpha_blend, alpha, target.alpha[index]);
            }
            if state.depth_write {
                target.depth[index] = w;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{blend_factor, blended_alpha, decode, refresh_palette, texels_a_pixel, Filter, Level, State, Texture};
    use std::sync::Arc;

    /// The mouse hand of Lands of Lore II is sent at the first menu, before the palette
    /// that goes with it, and showed black until a level had loaded (user, 2026-12-21).
    /// The card looks a P_8 texel up when it draws, so a texture shows the palette of the draw.
    #[test]
    fn a_palette_texture_shows_the_palette_in_force_when_it_is_used() {
        let mut state = State::default();
        state.palette.0[1] = 0x00_00ff00;
        let level = Level { width: 1, height: 1, texels: vec![decode(1, 5, &state.palette.0)] };
        let texture = Texture { levels: vec![level], s_scale: 1.0, t_scale: 1.0, format: 5, translucent: false, raw: Some(vec![vec![1]]), generation: 0 };
        state.textures.insert(7, Arc::new(texture));
        assert_eq!(state.textures[&7].levels[0].texels[0], 0xff00_ff00);
        // The game sends another palette: the next draw with the texture is red.
        state.palette.0[1] = 0x00_ff0000;
        state.palette_generation += 1;
        refresh_palette(&mut state, 7);
        assert_eq!(state.textures[&7].levels[0].texels[0], 0xffff_0000);
        // A texture decoded with the palette in force is left as it is.
        let kept = Arc::clone(&state.textures[&7]);
        refresh_palette(&mut state, 7);
        assert!(Arc::ptr_eq(&kept, &state.textures[&7]));
    }

    /// A game with a palette for each texture switches back and forth many times a frame.
    /// Decoded and uploaded again each time, that cost Lands of Lore II its 60 frames a second.
    #[test]
    fn a_palette_that_comes_back_decodes_nothing_again() {
        use super::Decodings;
        let mut state = State::default();
        let texture = Texture { levels: vec![Level { width: 1, height: 1, texels: vec![0] }], s_scale: 1.0, t_scale: 1.0, format: 5, translucent: false, raw: Some(vec![vec![1]]), generation: 0 };
        state.textures.insert(7, Arc::new(texture));
        let switch = |state: &mut State, colour: u32| {
            state.palette.0[1] = colour;
            state.palette_generation = state.decodings.number(&state.palette.0);
            refresh_palette(state, 7);
            Arc::clone(&state.textures[&7])
        };
        let red = switch(&mut state, 0xff0000);
        let green = switch(&mut state, 0x00ff00);
        assert_eq!((red.levels[0].texels[0], green.levels[0].texels[0]), (0xffff_0000, 0xff00_ff00));
        for _ in 0..10 {
            state.decodings.next_frame();
            assert!(Arc::ptr_eq(&red, &switch(&mut state, 0xff0000)));
            assert!(Arc::ptr_eq(&green, &switch(&mut state, 0x00ff00)));
        }
        assert_eq!(state.decodings.count, 2);
        // Another texture sent to the same place isn't mistaken for the old one.
        state.decodings.replaced(7);
        assert!(!Arc::ptr_eq(&red, &switch(&mut state, 0xff0000)));
        // What isn't used for a while is forgotten: a fade has a new palette every frame.
        for _ in 0..=Decodings::KEPT {
            state.decodings.next_frame();
        }
        assert!(state.decodings.textures.is_empty() && state.decodings.palettes.is_empty());
    }

    #[test]
    fn the_alpha_buffer_is_blended_by_its_own_two_factors() {
        // One and zero: the drawn alpha replaces the old one (the default).
        assert_eq!(blended_alpha([4, 0], 255.0, 7), 255);
        assert_eq!(blended_alpha([4, 0], 0.0, 200), 0);
        // Zero and zero: the draw clears the alpha it blended by (Lands of Lore II's second sprite draw).
        assert_eq!(blended_alpha([0, 0], 255.0, 255), 0);
        // Zero and one: the old alpha stays.
        assert_eq!(blended_alpha([0, 4], 255.0, 90), 90);
    }

    const DST_ALPHA: u32 = 3;
    const ONE_MINUS_DST_ALPHA: u32 = 7;

    #[test]
    fn a_blend_by_destination_alpha_reads_the_alpha_plane() {
        // Lands of Lore II's sprite pass: source by destination alpha, destination by the rest.
        let source = [200.0, 100.0, 50.0, 255.0];
        let none = [10.0, 20.0, 30.0, 0.0];
        let full = [10.0, 20.0, 30.0, 255.0];
        assert_eq!(blend_factor(DST_ALPHA, source, none, 0, false), 0.0);
        assert_eq!(blend_factor(ONE_MINUS_DST_ALPHA, source, none, 0, true), 1.0);
        assert_eq!(blend_factor(DST_ALPHA, source, full, 0, false), 1.0);
        assert_eq!(blend_factor(ONE_MINUS_DST_ALPHA, source, full, 0, true), 0.0);
    }

    /// Lands of Lore II's "Bilinear Filtering: Off" is `grTexFilterMode(0, 1, 0)`:
    /// both arguments were taken as one, so the option changed nothing.
    #[test]
    fn each_filter_counts_only_for_its_own_direction() {
        let off = Filter::new(1, 0);
        assert!(!off.at(0.25), "a texture drawn larger is point sampled");
        assert!(off.at(4.0), "one drawn smaller stays bilinear");
        let on = Filter::new(1, 1);
        assert!(on.at(0.25) && on.at(4.0));
        // Four pixels a texel, and four texels a pixel.
        let at = [(0.0, 0.0), (100.0, 0.0), (0.0, 100.0)];
        assert_eq!(texels_a_pixel(at, [(0.0, 0.0), (25.0, 0.0), (0.0, 25.0)]), 0.25);
        assert_eq!(texels_a_pixel(at, [(0.0, 0.0), (400.0, 0.0), (0.0, 400.0)]), 4.0);
    }

    #[test]
    fn a_palette_texel_is_opaque_and_an_alpha_palette_texel_has_its_own_alpha() {
        let mut palette = [0u32; 256];
        palette[1] = 0x00_00ff00;
        assert_eq!(decode(1, 5, &palette), 0xff00_ff00);
        assert_eq!(decode(0xc001, 14, &palette), 0xc000_ff00);
    }
}
