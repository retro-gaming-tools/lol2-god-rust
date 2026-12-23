//! Glide drawn by the graphics card, through OpenGL 3.3.
//!
//! It does what `glide_raster` does on the processor, with the same rules, so
//! either can stand in for the other: positions are already on the screen, so
//! nothing is projected, and everything is interpolated straight across the
//! screen. The fragment shader divides texture coordinates by `oow`, runs the
//! card's combine units, alpha test, chroma key and fog table, and writes
//! `oow` as the depth, where nearer is larger.
//!
//! Buffers keep the game's top row first (see `gl`). 2D that the game writes
//! to the frame buffer is uploaded as a 640x480 texture and drawn over the
//! buffer, leaving out the pixels the game didn't write.
//!
//! With anti-aliasing (`recomp_msaa`), each of the two buffers has a
//! multisampled copy that the 3D (triangles and clears) is drawn into. Only
//! the back buffer is drawn into, and it's resolved into its texture before
//! anything else reads or writes it, and at the swap, so the front buffer's
//! texture is always the picture. The same as the shared runtime's.

use super::gl::{self, Cover, Gl};
use super::glide_raster::{Pipeline, Snapshot, Texture, Vertex};
use super::wide_hud::Side;
use super::{GAME_HEIGHT, GAME_WIDTH};
use std::collections::HashMap;
use std::ffi::c_void;
use std::sync::Arc;

/// x, y, oow, then red, green, blue, alpha, then sow, tow.
const FLOATS: usize = 9;
/// The largest area kept from under the port's own pointer, in game pixels.
pub const POINTER_AREA: (i32, i32) = (48, 64);
/// How many textures the game's 2D is sent in, in turn.
const FLAT_TEXTURES: usize = 8;
/// The marker colour of a 2D pixel the game didn't write (see `glide.rs`).
const FLAT_UNWRITTEN: u16 = 0xf81f;

const VERTEX: &str = "#version 330 core
in vec3 a_position;
in vec4 a_color;
in vec2 a_texture;
uniform vec2 u_texture_scale;
// Half the canvas's width in game pixels: 320 at 4:3 (see `host::aspect`).
uniform float u_half_width;
out vec4 v_color;
out vec3 v_texture;
void main() {
    gl_Position = vec4(a_position.x / u_half_width - 1.0, a_position.y / 240.0 - 1.0, 0.0, 1.0);
    v_color = a_color;
    v_texture = vec3(a_texture * u_texture_scale, a_position.z);
}
";

const FRAGMENT: &str = "#version 330 core
uniform sampler2D u_texture;
uniform int u_textured;
// Each combine unit: its mode, factor, local source and other source.
uniform ivec4 u_color;
uniform ivec4 u_alpha;
uniform int u_color_invert;
uniform int u_alpha_invert;
uniform vec4 u_constant;
uniform int u_chroma;
uniform vec3 u_chroma_value;
uniform int u_alpha_test;
uniform float u_alpha_reference;
uniform int u_fog_mode;
uniform vec3 u_fog_color;
uniform float u_fog_table[64];
// A sprite of two draws (`Cutout`): 1 is its mask, 2 its filling.
uniform int u_cutout;
in vec4 v_color;
in vec3 v_texture;
out vec4 o_color;

vec4 combine(ivec4 unit, int invert, vec4 local, vec4 other, float local_alpha, float other_alpha, float texture_alpha) {
    vec4 scale;
    int pick = unit.y;
    if (pick == 0) scale = vec4(0.0);
    else if (pick == 1) scale = local;
    else if (pick == 2) scale = vec4(other_alpha);
    else if (pick == 3) scale = vec4(local_alpha);
    else if (pick == 4) scale = vec4(texture_alpha);
    else if (pick == 9) scale = 255.0 - local;
    else if (pick == 10) scale = vec4(255.0 - other_alpha);
    else if (pick == 11) scale = vec4(255.0 - local_alpha);
    else if (pick == 12) scale = vec4(255.0 - texture_alpha);
    else scale = vec4(255.0);
    scale /= 255.0;
    vec4 value;
    int mode = unit.x;
    if (mode == 0) value = vec4(0.0);
    else if (mode == 1) value = local;
    else if (mode == 2) value = vec4(local_alpha);
    else if (mode == 3) value = other * scale;
    else if (mode == 4) value = other * scale + local;
    else if (mode == 5) value = other * scale + local_alpha;
    else if (mode == 6) value = (other - local) * scale;
    else if (mode == 7) value = (other - local) * scale + local;
    else if (mode == 8) value = (other - local) * scale + local_alpha;
    else if (mode == 9) value = -local * scale;
    else if (mode == 16) value = -local * scale + local;
    else if (mode == 17) value = -local * scale + local_alpha;
    else value = local;
    value = clamp(value, 0.0, 255.0);
    return invert != 0 ? 255.0 - value : value;
}

vec4 local_of(int source) {
    return source == 1 ? u_constant : v_color;
}

vec4 other_of(int source, vec4 texel) {
    return source == 1 ? texel : (source == 2 ? u_constant : v_color);
}

bool passes(int test, float value, float reference) {
    if (test == 0) return false;
    if (test == 1) return value < reference;
    if (test == 2) return value == reference;
    if (test == 3) return value <= reference;
    if (test == 4) return value > reference;
    if (test == 5) return value != reference;
    if (test == 6) return value >= reference;
    return true;
}

// The table holds four entries for each power of two, at 8/8, 8/7, 8/6 and
// 8/5 of it.
float table_depth(int index) {
    return exp2(float(3 + (index >> 2))) / float(8 - (index & 3));
}

float fog_amount(float w) {
    w = max(w, 1.0);
    float power = floor(log2(w));
    float part = w / exp2(power);
    int step = int(part >= 8.0 / 7.0) + int(part >= 8.0 / 6.0) + int(part >= 8.0 / 5.0);
    int index = clamp(int(power) * 4 + step, 0, 62);
    float near = table_depth(index);
    float far = table_depth(index + 1);
    float between = clamp((w - near) / (far - near), 0.0, 1.0);
    return mix(u_fog_table[index], u_fog_table[index + 1], between);
}

void main() {
    float oow = v_texture.z;
    float w = 1.0 / oow;
    vec4 texel = vec4(255.0);
    if (u_textured != 0) {
        texel = texture(u_texture, v_texture.xy * w) * 255.0;
    }
    if (u_cutout == 1) {
        // How much of the four nearest texels isn't cut out. The edge runs where
        // it's half, and is one pixel wide at any size.
        float covered = texel.a / 255.0;
        float edge = clamp((covered - 0.5) / max(fwidth(covered), 0.001) + 0.5, 0.0, 1.0);
        if (edge <= 0.0) {
            discard;
        }
        o_color = vec4(0.0, 0.0, 0.0, edge);
        gl_FragDepth = clamp(oow, 0.0, 1.0);
        return;
    }
    if (u_cutout == 2) {
        // Cut-out texels are black: without their share the edge isn't darkened.
        texel = vec4(min(texel.rgb * 255.0 / max(texel.a, 1.0), 255.0), 255.0);
    }
    if (u_chroma != 0 && all(equal(floor(texel.rgb + 0.5), u_chroma_value))) {
        discard;
    }
    float alpha_local = local_of(u_alpha.z).a;
    float alpha_other = other_of(u_alpha.w, texel).a;
    float alpha = combine(u_alpha, u_alpha_invert, vec4(alpha_local), vec4(alpha_other), alpha_local, alpha_other, texel.a).a;
    if (!passes(u_alpha_test, alpha, u_alpha_reference)) {
        discard;
    }
    vec4 color_local = local_of(u_color.z);
    vec4 color_other = other_of(u_color.w, texel);
    vec3 color = combine(u_color, u_color_invert, color_local, color_other, color_local.a, color_other.a, texel.a).rgb;
    float fog = 0.0;
    int fog_mode = u_fog_mode & 3;
    if (fog_mode == 2) fog = fog_amount(w) / 255.0;
    else if (fog_mode == 1) fog = v_color.a / 255.0;
    if (fog > 0.0) {
        color += (u_fog_color - color) * fog;
    }
    o_color = vec4(color, alpha) / 255.0;
    gl_FragDepth = clamp(oow, 0.0, 1.0);
}
";

struct Uniforms {
    texture_scale: i32,
    textured: i32,
    color: i32,
    alpha: i32,
    color_invert: i32,
    alpha_invert: i32,
    constant: i32,
    chroma: i32,
    chroma_value: i32,
    alpha_test: i32,
    alpha_reference: i32,
    fog_mode: i32,
    fog_color: i32,
    fog_table: i32,
    cutout: i32,
}

/// A texture that can be drawn to.
struct Target {
    framebuffer: u32,
    texture: u32,
}

impl Target {
    fn new(gl: &Gl, width: i32, height: i32, filter: i32, depth: Option<u32>) -> Result<Target, String> {
        let texture = gl.texture(filter);
        let mut framebuffer = 0;
        unsafe {
            (gl.tex_image)(gl::TEXTURE_2D, 0, gl::RGBA8 as i32, width, height, 0, gl::RGBA, gl::UNSIGNED_BYTE, std::ptr::null());
            (gl.gen_framebuffers)(1, &mut framebuffer);
            (gl.bind_framebuffer)(gl::FRAMEBUFFER, framebuffer);
            (gl.framebuffer_texture)(gl::FRAMEBUFFER, gl::COLOR_ATTACHMENT0, gl::TEXTURE_2D, texture, 0);
            if let Some(depth) = depth {
                (gl.framebuffer_texture)(gl::FRAMEBUFFER, gl::DEPTH_ATTACHMENT, gl::TEXTURE_2D, depth, 0);
            }
            let status = (gl.check_framebuffer)(gl::FRAMEBUFFER);
            if status != gl::FRAMEBUFFER_COMPLETE {
                return Err(format!("a {width}x{height} buffer can't be drawn to (status {status:#x})"));
            }
            (gl.clear_color)(0.0, 0.0, 0.0, 1.0);
            (gl.color_mask)(1, 1, 1, 1);
            (gl.disable)(gl::SCISSOR_TEST);
            (gl.clear)(gl::COLOR_BUFFER_BIT);
        }
        Ok(Target { framebuffer, texture })
    }
}

pub struct Gpu {
    gl: &'static Gl,
    width: i32,
    height: i32,
    /// Buffer pixels to a game pixel: down, and across the game's 2D (the
    /// height over 480, such as 2.25 for 1080).
    unit: f32,
    /// Buffer pixels to a game pixel across the 3D: the width over the
    /// canvas's game columns, `unit` but for the canvas's even width.
    across: f32,
    /// Where the game's 640 columns start on the canvas, in buffer pixels:
    /// 0 at 4:3 (see `host::aspect`).
    margin: i32,
    /// The two buffers the game swaps, which share one depth buffer.
    buffers: [Target; 2],
    /// The last 3D frame without its pointer (see `Glide::scene`).
    scene: Target,
    /// What was under the pointer before it was drawn.
    pointer: Target,
    /// The same for a pointer drawn on the front buffer (`Glide::kept_front`), or an
    /// item it holds: as large as the picture, so an area of any shape fits.
    front_pointer: Target,
    /// A buffer at the game's own size, for reading pixels back.
    small: Target,
    /// The game's 2D, as it wrote it to the frame buffer: one texture for
    /// each of the last few writes, taken in turn (see `write_flat`).
    flat: [u32; FLAT_TEXTURES],
    next_flat: usize,
    cover: Cover,
    program: u32,
    uniforms: Uniforms,
    array: u32,
    buffer: u32,
    /// Textures on the card, by the address of the decoded texture, which is
    /// kept here so that the address stays its own.
    textures: HashMap<usize, (Arc<Texture>, u32)>,
    /// The same with clear texels for the black ones, for sprites' cut-out edges.
    cutout_textures: HashMap<usize, (Arc<Texture>, u32)>,
    vertices: Vec<f32>,
    /// Each buffer's multisampled copy, and the samples per pixel (1 is off).
    msaa: [recomp_msaa::Multisampled; 2],
    pub samples: i32,
}

fn rgb(color: u32) -> [f32; 3] {
    [((color >> 16) & 255) as f32, ((color >> 8) & 255) as f32, (color & 255) as f32]
}

/// Glide's depth tests compare `w`, and the depth buffer holds `1/w`, so
/// less and greater change places.
fn depth_function(function: u32) -> u32 {
    const LESS: u32 = 0x201;
    const EQUAL: u32 = 0x202;
    const LEQUAL: u32 = 0x203;
    const GREATER: u32 = 0x204;
    const NOTEQUAL: u32 = 0x205;
    const GEQUAL: u32 = 0x206;
    match function {
        0 => gl::NEVER,
        1 => GREATER,
        2 => EQUAL,
        3 => GEQUAL,
        4 => LESS,
        5 => NOTEQUAL,
        6 => LEQUAL,
        _ => gl::ALWAYS,
    }
}

/// Glide's blend factors, as `glide_raster::blend_factor` reads them. The
/// buffers' alpha is Glide's alpha buffer.
fn blend_factor(factor: u32, for_destination: bool) -> u32 {
    match factor {
        0 => gl::ZERO,
        1 => gl::SRC_ALPHA,
        2 => if for_destination { gl::SRC_COLOR } else { gl::DST_COLOR },
        3 => gl::DST_ALPHA,
        5 => gl::ONE_MINUS_SRC_ALPHA,
        6 => if for_destination { gl::ONE_MINUS_SRC_COLOR } else { gl::ONE_MINUS_DST_COLOR },
        7 => gl::ONE_MINUS_DST_ALPHA,
        15 if for_destination => gl::SRC_COLOR,
        _ => gl::ONE,
    }
}

/// What a run of triangles is to a sprite with cut-out edges. Lands of Lore II
/// draws one twice: first its texture unfiltered, without the black (chroma key)
/// texels, which leaves 255 in the alpha buffer where the sprite is, and then the
/// same quad filtered, blended by that alpha, which it clears. The mask is made
/// of whole texels, so the edge has steps of several pixels on a large picture,
/// and the filtering mixes the black into it. Here the mask is filtered as well,
/// into an alpha that blends the edge, and the filling leaves the black out.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Cutout {
    No,
    Mask,
    Filling,
}

/// The first draw of such a sprite. Black, the key, is what filtering mixes in.
fn draws_mask(pipeline: &Pipeline) -> bool {
    pipeline.chroma
        && pipeline.chroma_value & 0xff_ffff == 0
        && !pipeline.filter.magnify
        && pipeline.blend == [4, 0]
        && pipeline.alpha_blend == [4, 0]
        && pipeline.color_write
        && pipeline.alpha_write
        && !pipeline.depth_write
}

/// The second. With the game's bilinear filtering off it isn't filtered, and the
/// sprite is drawn as the game does.
fn fills_mask(pipeline: &Pipeline) -> bool {
    !pipeline.chroma && pipeline.filter.magnify && pipeline.blend == [3, 7] && pipeline.alpha_blend == [0, 0]
}

/// Whether two runs draw the same quads: the same places on the screen and in the
/// texture. The lighting may differ.
fn same_quads(one: &[f32], other: &[f32]) -> bool {
    const PLACES: [usize; 4] = [0, 1, 7, 8];
    one.len() == other.len() && one.chunks(FLOATS).zip(other.chunks(FLOATS)).all(|(a, b)| PLACES.iter().all(|&at| a[at] == b[at]))
}

/// What each run is, from its settings and vertices. A mask counts only with its
/// filling right after it, on the same quad. Their textures can't tell: for plants
/// with a shadow the game changes a palette colour between the two.
fn cutouts(runs: &[(&Pipeline, &[f32])]) -> Vec<Cutout> {
    let mut found = vec![Cutout::No; runs.len()];
    for first in 0..runs.len().saturating_sub(1) {
        let ((mask, place), (filling, over)) = (runs[first], runs[first + 1]);
        if draws_mask(mask) && fills_mask(filling) && same_quads(place, over) {
            found[first] = Cutout::Mask;
            found[first + 1] = Cutout::Filling;
        }
    }
    found
}

/// A texel for a cut-out sprite: a black one is clear, so that filtering gives
/// how much of a pixel is covered.
fn cutout_texel(texel: u32) -> u32 {
    if texel & 0xff_ffff == 0 { 0 } else { texel | 0xff00_0000 }
}

/// A clip window in game pixels as buffer pixels: left, top, right, bottom,
/// `across` and `unit` buffer pixels to a game pixel.
fn scissor(clip: [i32; 4], across: f32, unit: f32) -> [i32; 4] {
    let [left, top, right, bottom] = clip.map(|edge| edge.max(0) as f32);
    [(left * across).round() as i32, (top * unit).round() as i32, (right * across).round() as i32, (bottom * unit).round() as i32]
}

/// The buffer rows that show the game's rows `first` to `first + count` in
/// a picture `height` buffer rows high: first and count. A buffer row shows
/// the game row its middle falls in, as the keyed cover picks it
/// (`gl::texel_of`), in whole numbers, so no row of another (stale) part of
/// the texture is let through, also where a middle falls on a row's edge.
fn buffer_rows(first: i32, count: i32, height: i32) -> [i32; 2] {
    let rows = GAME_HEIGHT as i32;
    // The first buffer row whose middle is in game row `row` or below it:
    // (2 at + 1) rows >= 2 height row, rounded up.
    let start_of = |row: i32| -(-(2 * height * row - rows)).div_euclid(2 * rows);
    let (start, end) = (start_of(first), start_of(first + count));
    [start, end - start]
}

impl Gpu {
    /// Sets up the buffers and the shader for a picture of `size` pixels, such
    /// as 2560x1440, on a canvas `canvas` game columns wide (640 at 4:3, 854 at
    /// 16:9), the game's 640 columns in its middle.
    pub fn new(gl: &'static Gl, size: (usize, usize), canvas: usize) -> Result<Gpu, String> {
        let (width, height) = (size.0 as i32, size.1 as i32);
        let unit = height as f32 / GAME_HEIGHT as f32;
        let across = width as f32 / canvas as f32;
        let margin = super::glide::margin_pixels(size.0, across) as i32;
        let pointer = (POINTER_AREA.0 as f32 * across).ceil() as i32 + 2;
        let pointer = (pointer, (POINTER_AREA.1 as f32 * unit).ceil() as i32 + 2);
        let program = gl.program(VERTEX, FRAGMENT, &[c"a_position", c"a_color", c"a_texture"])?;
        let uniform = |name| gl.uniform(program, name);
        let uniforms = Uniforms {
            texture_scale: uniform(c"u_texture_scale"),
            textured: uniform(c"u_textured"),
            color: uniform(c"u_color"),
            alpha: uniform(c"u_alpha"),
            color_invert: uniform(c"u_color_invert"),
            alpha_invert: uniform(c"u_alpha_invert"),
            constant: uniform(c"u_constant"),
            chroma: uniform(c"u_chroma"),
            chroma_value: uniform(c"u_chroma_value"),
            alpha_test: uniform(c"u_alpha_test"),
            alpha_reference: uniform(c"u_alpha_reference"),
            fog_mode: uniform(c"u_fog_mode"),
            fog_color: uniform(c"u_fog_color"),
            fog_table: uniform(c"u_fog_table"),
            cutout: uniform(c"u_cutout"),
        };
        let depth = gl.texture(gl::NEAREST);
        let flat = [(); FLAT_TEXTURES].map(|_| gl.texture(gl::NEAREST));
        let (mut array, mut buffer) = (0, 0);
        unsafe {
            (gl.bind_texture)(gl::TEXTURE_2D, depth);
            (gl.tex_image)(gl::TEXTURE_2D, 0, gl::DEPTH_COMPONENT32F as i32, width, height, 0, gl::DEPTH_COMPONENT, gl::FLOAT, std::ptr::null());
            for texture in flat {
                (gl.bind_texture)(gl::TEXTURE_2D, texture);
                (gl.tex_image)(gl::TEXTURE_2D, 0, gl::RGB8 as i32, GAME_WIDTH as i32, GAME_HEIGHT as i32, 0, gl::RGB, gl::UNSIGNED_SHORT_5_6_5, std::ptr::null());
            }
            (gl.pixel_store)(gl::UNPACK_ALIGNMENT, 1);
            (gl.pixel_store)(gl::PACK_ALIGNMENT, 1);
            (gl.gen_vertex_arrays)(1, &mut array);
            (gl.bind_vertex_array)(array);
            (gl.gen_buffers)(1, &mut buffer);
            (gl.bind_buffer)(gl::ARRAY_BUFFER, buffer);
            let stride = (FLOATS * 4) as i32;
            for (location, (count, first)) in [(3, 0), (4, 3), (2, 7)].into_iter().enumerate() {
                (gl.enable_attribute)(location as u32);
                (gl.attribute_pointer)(location as u32, count, gl::FLOAT, 0, stride, (first * 4) as *const c_void);
            }
            (gl.use_program)(program);
            (gl.uniform_1i)(gl.uniform(program, c"u_texture"), 0);
            (gl.uniform_1f)(gl.uniform(program, c"u_half_width"), canvas as f32 / 2.0);
        }
        let buffers = [Target::new(gl, width, height, gl::LINEAR, Some(depth))?, Target::new(gl, width, height, gl::LINEAR, Some(depth))?];
        let gpu = Gpu {
            gl,
            width,
            height,
            unit,
            across,
            margin,
            buffers,
            scene: Target::new(gl, width, height, gl::NEAREST, None)?,
            pointer: Target::new(gl, pointer.0, pointer.1, gl::NEAREST, None)?,
            front_pointer: Target::new(gl, width, height, gl::NEAREST, None)?,
            small: Target::new(gl, GAME_WIDTH as i32, GAME_HEIGHT as i32, gl::NEAREST, None)?,
            flat,
            next_flat: 0,
            cover: Cover::new(gl)?,
            program,
            uniforms,
            array,
            buffer,
            textures: HashMap::new(),
            cutout_textures: HashMap::new(),
            vertices: Vec::new(),
            msaa: [recomp_msaa::Multisampled::new(), recomp_msaa::Multisampled::new()],
            // `RECOMP_MSAA`, from the launcher's row or `--msaa=N`.
            samples: recomp_msaa::card().map_or(1, |card| card.level(recomp_msaa::chosen(1))),
        };
        let error = unsafe { (gl.get_error)() };
        if error != 0 {
            return Err(format!("OpenGL error {error:#x} while setting up"));
        }
        Ok(gpu)
    }

    /// The buffer's picture, for the window: the front buffer, resolved at the swap.
    pub fn texture(&self, buffer: usize) -> u32 {
        self.buffers[buffer].texture
    }

    /// Where 3D drawn on a buffer goes: its multisampled copy when anti-aliasing is on, which
    /// first takes the buffer's picture when that is newer (2D written since).
    fn drawing(&mut self, buffer: usize) -> u32 {
        let plain = self.buffers[buffer].framebuffer;
        let Some(card) = recomp_msaa::card() else { return plain };
        let shape = recomp_msaa::Shape { width: self.width, height: self.height, count: self.samples, far: 0.0 };
        // The two buffers share one depth buffer, as they do without anti-aliasing.
        let shared = self.msaa[1 - buffer].depth();
        let drawing = self.msaa[buffer].drawing(card, shape, plain, shared);
        if drawing.start_from_texture {
            self.aim(drawing.framebuffer, self.width, self.height);
            unsafe { (self.gl.disable)(gl::BLEND) };
            self.cover.draw(self.gl, self.buffers[buffer].texture, false);
        }
        drawing.framebuffer
    }

    /// Brings a buffer's own picture up to date with what was drawn into its samples, before it
    /// is read or written another way.
    pub fn resolve(&mut self, buffer: usize) {
        if let Some(card) = recomp_msaa::card() {
            self.msaa[buffer].resolve(card, self.buffers[buffer].framebuffer, self.width, self.height);
        }
    }

    /// Changes the samples per pixel (the anti-aliasing hotkey): both buffers keep their
    /// pictures, and get new samples at their next draw. The caller has drawn what was queued.
    pub fn set_samples(&mut self, samples: i32) {
        if let Some(card) = recomp_msaa::card() {
            // The buffer that borrows the other's depth goes first.
            let order = if self.msaa[0].borrows_depth() { [0, 1] } else { [1, 0] };
            for buffer in order {
                self.msaa[buffer].clear(card, self.buffers[buffer].framebuffer, self.width, self.height);
            }
        }
        self.samples = samples;
    }

    /// Draws to all of a buffer.
    fn aim(&self, framebuffer: u32, width: i32, height: i32) {
        unsafe {
            (self.gl.bind_framebuffer)(gl::FRAMEBUFFER, framebuffer);
            (self.gl.viewport)(0, 0, width, height);
        }
    }

    /// Copies an area between buffers: x, y, width and height in each.
    fn copy(&self, from: u32, source: [i32; 4], to: u32, target: [i32; 4]) {
        let gl = self.gl;
        unsafe {
            (gl.bind_framebuffer)(gl::READ_FRAMEBUFFER, from);
            (gl.bind_framebuffer)(gl::DRAW_FRAMEBUFFER, to);
            (gl.disable)(gl::SCISSOR_TEST);
            (gl.color_mask)(1, 1, 1, 1);
            let [sx, sy, sw, sh] = source;
            let [tx, ty, tw, th] = target;
            (gl.blit_framebuffer)(sx, sy, sx + sw, sy + sh, tx, ty, tx + tw, ty + th, gl::COLOR_BUFFER_BIT, gl::NEAREST as u32);
        }
    }

    fn whole(&self) -> [i32; 4] {
        [0, 0, self.width, self.height]
    }

    /// The game's 640 columns of a buffer: all of it at 4:3.
    fn middle(&self) -> [i32; 4] {
        [self.margin, 0, self.width - 2 * self.margin, self.height]
    }

    /// Blackens a buffer left and right of the game's 640 columns.
    pub fn clear_margins(&mut self, buffer: usize) {
        let gl = self.gl;
        let margin = self.margin;
        let right = self.width - margin;
        // Over the buffer's own picture, as `write_flat`: the next 3D starts its samples from it.
        self.resolve(buffer);
        self.msaa[buffer].written();
        self.aim(self.buffers[buffer].framebuffer, self.width, self.height);
        unsafe {
            (gl.enable)(gl::SCISSOR_TEST);
            (gl.color_mask)(1, 1, 1, 1);
            (gl.clear_color)(0.0, 0.0, 0.0, 1.0);
            for [x, width] in [[0, margin], [right, self.width - right]] {
                (gl.scissor)(x, 0, width, self.height);
                (gl.clear)(gl::COLOR_BUFFER_BIT);
            }
            (gl.disable)(gl::SCISSOR_TEST);
        }
    }

    /// The card's copy of a decoded texture, made the first time it's drawn.
    fn upload(&mut self, texture: &Arc<Texture>, cutout: bool) -> u32 {
        let key = Arc::as_ptr(texture) as usize;
        let copies = if cutout { &self.cutout_textures } else { &self.textures };
        if let Some((_, name)) = copies.get(&key) {
            return *name;
        }
        let gl = self.gl;
        let name = gl.texture(gl::LINEAR);
        unsafe {
            for (level, data) in texture.levels.iter().enumerate() {
                let cleared: Vec<u32> = if cutout { data.texels.iter().map(|&texel| cutout_texel(texel)).collect() } else { Vec::new() };
                let texels = if cutout { &cleared } else { &data.texels };
                // 0xAARRGGBB in memory is blue first.
                (gl.tex_image)(gl::TEXTURE_2D, level as i32, gl::RGBA8 as i32, data.width as i32, data.height as i32, 0, gl::BGRA, gl::UNSIGNED_BYTE, texels.as_ptr() as *const c_void);
            }
            (gl.tex_parameter)(gl::TEXTURE_2D, gl::TEXTURE_MAX_LEVEL, texture.levels.len() as i32 - 1);
            // The level a Voodoo picked at 640x480, not at the picture's
            // size: `scale` times the pixels means log2(scale) levels
            // sharper. The original's distant and slanted ground is soft and
            // smeared along the slope (the briefings' fly-overs in the
            // user's recording); picked at the full size it came out crisp
            // and blotchy. OpenGL, like the Voodoo, takes the steeper of the
            // two screen directions, so slopes blur along their length.
            (gl.tex_parameter_float)(gl::TEXTURE_2D, gl::TEXTURE_LOD_BIAS, self.unit.log2());
        }
        let copies = if cutout { &mut self.cutout_textures } else { &mut self.textures };
        copies.insert(key, (Arc::clone(texture), name));
        name
    }

    /// Drops the card's copies of textures the game has replaced. Call once a frame.
    pub fn collect(&mut self) {
        let gl = self.gl;
        // The cut-out copies first, which keep a texture in use only while the game does:
        // the plain copy, if there is one, holds it as well.
        let plain = &self.textures;
        self.cutout_textures.retain(|key, (texture, name)| {
            let used = Arc::strong_count(texture) > 1 + plain.contains_key(key) as usize;
            if !used {
                unsafe { (gl.delete_textures)(1, name) };
            }
            used
        });
        self.textures.retain(|_, (texture, name)| {
            let used = Arc::strong_count(texture) > 1;
            if !used {
                unsafe { (gl.delete_textures)(1, name) };
            }
            used
        });
    }

    /// Sets the card up for triangles drawn with these settings.
    fn apply(&mut self, pipeline: &Pipeline, texture: Option<&Arc<Texture>>, cutout: Cutout) {
        const DEPTH_DISABLED: u32 = 0;
        let name = texture.map(|texture| self.upload(texture, cutout != Cutout::No));
        let (gl, uniforms) = (self.gl, &self.uniforms);
        unsafe {
            let [left, top, right, bottom] = scissor(pipeline.clip, self.across, self.unit);
            (gl.enable)(gl::SCISSOR_TEST);
            (gl.scissor)(left, top, (right - left).max(0), (bottom - top).max(0));
            // A smooth mask is alpha alone: its filling brings the colour.
            let write = (pipeline.color_write && cutout != Cutout::Mask) as u8;
            (gl.uniform_1i)(uniforms.cutout, cutout as i32);
            (gl.color_mask)(write, write, write, pipeline.alpha_write as u8);
            // The depth is written with testing off too, which OpenGL only
            // does while the test is on.
            if pipeline.depth_mode != DEPTH_DISABLED || pipeline.depth_write {
                (gl.enable)(gl::DEPTH_TEST);
                (gl.depth_func)(if pipeline.depth_mode != DEPTH_DISABLED { depth_function(pipeline.depth_function) } else { gl::ALWAYS });
            } else {
                (gl.disable)(gl::DEPTH_TEST);
            }
            (gl.depth_mask)(pipeline.depth_write as u8);
            if pipeline.blend == [4, 0] && pipeline.alpha_blend == [4, 0] {
                (gl.disable)(gl::BLEND);
            } else {
                (gl.enable)(gl::BLEND);
                // The alpha buffer takes its own two factors (Glide's are zero or one).
                let alpha_factor = |factor: u32| if factor == 0 { gl::ZERO } else { gl::ONE };
                (gl.blend_func_separate)(
                    blend_factor(pipeline.blend[0], false),
                    blend_factor(pipeline.blend[1], true),
                    alpha_factor(pipeline.alpha_blend[0]),
                    alpha_factor(pipeline.alpha_blend[1]),
                );
            }
            let unit = |at: i32, invert: i32, unit: &super::glide_raster::Combine| {
                (gl.uniform_4i)(at, unit.function as i32, unit.factor as i32, unit.local as i32, unit.other as i32);
                (gl.uniform_1i)(invert, unit.invert as i32);
            };
            unit(uniforms.color, uniforms.color_invert, &pipeline.color);
            unit(uniforms.alpha, uniforms.alpha_invert, &pipeline.alpha);
            let [red, green, blue] = rgb(pipeline.constant);
            (gl.uniform_4f)(uniforms.constant, red, green, blue, (pipeline.constant >> 24) as f32);
            (gl.uniform_1i)(uniforms.chroma, pipeline.chroma as i32);
            let [red, green, blue] = rgb(pipeline.chroma_value);
            (gl.uniform_3f)(uniforms.chroma_value, red, green, blue);
            (gl.uniform_1i)(uniforms.alpha_test, pipeline.alpha_test as i32);
            (gl.uniform_1f)(uniforms.alpha_reference, pipeline.alpha_reference);
            (gl.uniform_1i)(uniforms.fog_mode, pipeline.fog_mode as i32);
            let [red, green, blue] = rgb(pipeline.fog_color);
            (gl.uniform_3f)(uniforms.fog_color, red, green, blue);
            if pipeline.fog_mode & 3 == 2 {
                let table = pipeline.fog_table.map(|entry| entry as f32);
                (gl.uniform_1fv)(uniforms.fog_table, table.len() as i32, table.as_ptr());
            }
            (gl.uniform_1i)(uniforms.textured, name.is_some() as i32);
            if let (Some(name), Some(texture)) = (name, texture) {
                (gl.bind_texture)(gl::TEXTURE_2D, name);
                let near = if pipeline.filter.magnify || cutout == Cutout::Mask { gl::LINEAR } else { gl::NEAREST };
                let far = if pipeline.filter.minify { gl::LINEAR_MIPMAP_LINEAR } else { gl::NEAREST_MIPMAP_NEAREST };
                (gl.tex_parameter)(gl::TEXTURE_2D, gl::TEXTURE_MAG_FILTER, near);
                (gl.tex_parameter)(gl::TEXTURE_2D, gl::TEXTURE_MIN_FILTER, far);
                // Some drivers filter a point-sampled texture too when this is on.
                gl.set_anisotropy(pipeline.filter.minify && (pipeline.filter.magnify || cutout == Cutout::Mask));
                let wrap = |clamp: bool| if clamp { gl::CLAMP_TO_EDGE } else { gl::REPEAT };
                (gl.tex_parameter)(gl::TEXTURE_2D, gl::TEXTURE_WRAP_S, wrap(pipeline.clamp[0]));
                (gl.tex_parameter)(gl::TEXTURE_2D, gl::TEXTURE_WRAP_T, wrap(pipeline.clamp[1]));
                // Coordinates run to 256 along the texture's longer side.
                (gl.uniform_2f)(uniforms.texture_scale, 1.0 / (256.0 * texture.s_scale), 1.0 / (256.0 * texture.t_scale));
            }
        }
    }

    /// Draws queued triangles into a buffer, in order.
    pub fn draw(&mut self, buffer: usize, snapshots: &[Snapshot], triangles: &[(u32, [Vertex; 3])]) {
        const CULL_NEGATIVE: u32 = 1;
        const CULL_POSITIVE: u32 = 2;
        // Runs of triangles that share a snapshot: its number, first vertex and count.
        let mut runs: Vec<(u32, i32, i32)> = Vec::new();
        self.vertices.clear();
        for (snapshot, corners) in triangles {
            let [a, b, c] = corners;
            let area = (b.x - a.x) as f64 * (c.y - a.y) as f64 - (c.x - a.x) as f64 * (b.y - a.y) as f64;
            let cull = snapshots[*snapshot as usize].pipeline.cull;
            if area == 0.0 || !area.is_finite() || (cull == CULL_NEGATIVE && area < 0.0) || (cull == CULL_POSITIVE && area > 0.0) {
                continue;
            }
            let first = (self.vertices.len() / FLOATS) as i32;
            for v in corners {
                self.vertices.extend_from_slice(&[v.x, v.y, v.oow, v.r, v.g, v.b, v.a, v.sow, v.tow]);
            }
            match runs.last_mut() {
                Some((last, _, count)) if *last == *snapshot => *count += 3,
                _ => runs.push((*snapshot, first, 3)),
            }
        }
        if runs.is_empty() {
            return;
        }
        let gl = self.gl;
        let framebuffer = self.drawing(buffer);
        self.aim(framebuffer, self.width, self.height);
        unsafe {
            (gl.use_program)(self.program);
            (gl.bind_vertex_array)(self.array);
            (gl.bind_buffer)(gl::ARRAY_BUFFER, self.buffer);
            (gl.buffer_data)(gl::ARRAY_BUFFER, (self.vertices.len() * 4) as isize, self.vertices.as_ptr() as *const c_void, gl::STREAM_DRAW);
            (gl.active_texture)(gl::TEXTURE0);
        }
        let settings: Vec<(&Pipeline, &[f32])> = runs
            .iter()
            .map(|(snapshot, first, count)| {
                let (start, end) = (*first as usize * FLOATS, (first + count) as usize * FLOATS);
                (&snapshots[*snapshot as usize].pipeline, &self.vertices[start..end])
            })
            .collect();
        let cutouts = cutouts(&settings);
        for ((snapshot, first, count), cutout) in runs.into_iter().zip(cutouts) {
            let snapshot = &snapshots[snapshot as usize];
            self.apply(&snapshot.pipeline, snapshot.texture.as_ref(), cutout);
            unsafe { (gl.draw_arrays)(gl::TRIANGLES, first, count) };
        }
    }

    /// Clears a buffer's colour, as 0xAARRGGBB, its depth, as `1/w`, or both.
    pub fn clear(&mut self, buffer: usize, color: Option<u32>, depth: Option<f32>) {
        let gl = self.gl;
        let framebuffer = self.drawing(buffer);
        self.aim(framebuffer, self.width, self.height);
        let mut what = 0;
        unsafe {
            (gl.disable)(gl::SCISSOR_TEST);
            if let Some(color) = color {
                let [red, green, blue] = rgb(color);
                (gl.color_mask)(1, 1, 1, 1);
                (gl.clear_color)(red / 255.0, green / 255.0, blue / 255.0, (color >> 24) as f32 / 255.0);
                what |= gl::COLOR_BUFFER_BIT;
            }
            if let Some(depth) = depth {
                (gl.depth_mask)(1);
                (gl.clear_depth)(depth.clamp(0.0, 1.0) as f64);
                what |= gl::DEPTH_BUFFER_BIT;
            }
            (gl.clear)(what);
        }
    }

    /// Draws the game's 2D over a buffer: 640x480 pixels of 5-6-5 colour, where
    /// the marker colour means the game wrote nothing. `blend` is Glide's
    /// source and destination factors, for writes through the pixel pipeline;
    /// `[4, 0]` (one, zero) copies.
    ///
    /// Only the rows the game wrote are sent and drawn: a mission frame writes
    /// a few strips of HUD, and sending all 640x480 several times a frame,
    /// into one texture the card was still reading, made the driver wait.
    /// Each write takes the next of `FLAT_TEXTURES` textures for that reason.
    /// `side` shifts it by the margin out to one side (`wide_hud`).
    pub fn write_flat(&mut self, buffer: usize, pixels: &[u16], blend: [u32; 2], side: Side) {
        let width = GAME_WIDTH as usize;
        let written = |row: &[u16]| row.iter().any(|&pixel| pixel != FLAT_UNWRITTEN);
        let Some(first) = pixels.chunks(width).position(written) else { return };
        let last = pixels.chunks(width).rposition(written).unwrap_or(first);
        let rows = (last - first + 1) as i32;
        let gl = self.gl;
        // Over the buffer's own picture, which the next 3D starts its samples from.
        self.resolve(buffer);
        self.msaa[buffer].written();
        self.aim(self.buffers[buffer].framebuffer, self.width, self.height);
        // Over the game's columns only, in the middle of a wider canvas, or
        // as wide shifted out to an edge; all of the buffer at 4:3.
        let [x, y, area_width, area_height] = self.middle();
        let x = match side {
            Side::Left => 0,
            Side::Middle => x,
            Side::Right => 2 * x,
        };
        let area = [x, y, area_width, area_height];
        unsafe { (gl.viewport)(x, y, area_width, area_height) };
        self.next_flat = (self.next_flat + 1) % FLAT_TEXTURES;
        let texture = self.flat[self.next_flat];
        unsafe {
            (gl.active_texture)(gl::TEXTURE0);
            (gl.bind_texture)(gl::TEXTURE_2D, texture);
            (gl.tex_sub_image)(gl::TEXTURE_2D, 0, 0, first as i32, width as i32, rows, gl::RGB, gl::UNSIGNED_SHORT_5_6_5, pixels[first * width..].as_ptr() as *const c_void);
            if blend == [4, 0] {
                (gl.disable)(gl::BLEND);
            } else {
                (gl.enable)(gl::BLEND);
                (gl.blend_func)(blend_factor(blend[0], false), blend_factor(blend[1], true));
            }
        }
        // The buffer's rows run as the game's do, so the rows sent are the
        // rows drawn, `unit` buffer rows to each.
        self.cover.draw_rows(gl, texture, area, buffer_rows(first as i32, rows, area_height));
        unsafe { (gl.disable)(gl::BLEND) };
    }

    /// Reads a buffer back at the game's size, for a frame buffer lock that reads.
    pub fn read_flat(&mut self, buffer: usize, pixels: &mut [u16]) {
        let small = [0, 0, GAME_WIDTH as i32, GAME_HEIGHT as i32];
        self.resolve(buffer);
        self.copy(self.buffers[buffer].framebuffer, self.middle(), self.small.framebuffer, small);
        unsafe {
            (self.gl.bind_framebuffer)(gl::READ_FRAMEBUFFER, self.small.framebuffer);
            (self.gl.read_pixels)(0, 0, small[2], small[3], gl::RGB, gl::UNSIGNED_SHORT_5_6_5, pixels.as_mut_ptr() as *mut c_void);
        }
    }

    /// A buffer's pixels as 0xRRGGBB, for a screenshot.
    pub fn read(&self, buffer: usize) -> (usize, usize, Vec<u32>) {
        let mut pixels = vec![0u32; (self.width * self.height) as usize];
        unsafe {
            (self.gl.bind_framebuffer)(gl::READ_FRAMEBUFFER, self.buffers[buffer].framebuffer);
            (self.gl.read_pixels)(0, 0, self.width, self.height, gl::BGRA, gl::UNSIGNED_BYTE, pixels.as_mut_ptr() as *mut c_void);
        }
        (self.width as usize, self.height as usize, pixels)
    }

    /// Keeps an area of a buffer, in its pixels, from before the pointer is drawn there.
    pub fn keep_under_pointer(&mut self, buffer: usize, area: [i32; 4]) {
        let [_, _, width, height] = area;
        self.resolve(buffer);
        self.copy(self.buffers[buffer].framebuffer, area, self.pointer.framebuffer, [0, 0, width, height]);
    }

    /// Keeps an area of the front buffer, for `put_back_front`.
    pub fn keep_front(&mut self, buffer: usize, area: [i32; 4]) {
        let [_, _, width, height] = area;
        self.resolve(buffer);
        self.copy(self.buffers[buffer].framebuffer, area, self.front_pointer.framebuffer, [0, 0, width, height]);
    }

    /// Puts the kept area back over the buffer's own picture, as `write_flat` writes.
    pub fn put_back_front(&mut self, buffer: usize, area: [i32; 4]) {
        let [_, _, width, height] = area;
        self.resolve(buffer);
        self.copy(self.front_pointer.framebuffer, [0, 0, width, height], self.buffers[buffer].framebuffer, area);
        self.msaa[buffer].written();
    }

    /// Makes the scene from a buffer, with the kept area put back over the pointer.
    pub fn keep_scene(&mut self, buffer: usize, under_pointer: Option<[i32; 4]>) {
        self.resolve(buffer);
        self.copy(self.buffers[buffer].framebuffer, self.whole(), self.scene.framebuffer, self.whole());
        if let Some(area) = under_pointer {
            let [_, _, width, height] = area;
            self.copy(self.pointer.framebuffer, [0, 0, width, height], self.scene.framebuffer, area);
        }
    }

    /// Starts a buffer from the scene.
    pub fn restore_scene(&mut self, buffer: usize) {
        // The whole picture is replaced: what the samples held is dropped.
        self.copy(self.scene.framebuffer, self.whole(), self.buffers[buffer].framebuffer, self.whole());
        self.msaa[buffer].written();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The settings of Lands of Lore II's two draws of a plant (`--glide-tally`).
    fn plant() -> [Pipeline; 2] {
        let filter = |magnify| crate::host::glide_raster::Filter { minify: true, magnify };
        [
            Pipeline { chroma: true, alpha_write: true, filter: filter(false), ..Default::default() },
            Pipeline { blend: [3, 7], alpha_blend: [0, 0], alpha_write: true, filter: filter(true), ..Default::default() },
        ]
    }

    /// A triangle's vertices `at` a place, lit by `light`.
    fn quad(at: f32, light: f32) -> Vec<f32> {
        (0..3).flat_map(|corner| [at + corner as f32, at, 1.0, light, light, light, 255.0, corner as f32, 0.0]).collect()
    }

    #[test]
    fn a_plants_two_draws_are_its_mask_and_its_filling() {
        let [mask, filling] = plant();
        let wall = Pipeline { alpha_blend: [0, 0], alpha_write: true, ..Default::default() };
        let (one, one_lit, two) = (quad(1.0, 255.0), quad(1.0, 90.0), quad(2.0, 255.0));
        let runs = [(&wall, &two[..]), (&mask, &one), (&filling, &one_lit), (&mask, &two), (&filling, &two), (&wall, &two)];
        assert_eq!(cutouts(&runs), [Cutout::No, Cutout::Mask, Cutout::Filling, Cutout::Mask, Cutout::Filling, Cutout::No]);
        assert!(cutouts(&[]).is_empty());
    }

    #[test]
    fn a_mask_without_its_filling_is_drawn_as_the_game_does() {
        let [mask, filling] = plant();
        let (one, two) = (quad(1.0, 255.0), quad(2.0, 255.0));
        assert_eq!(cutouts(&[(&mask, &one)]), [Cutout::No]);
        assert_eq!(cutouts(&[(&mask, &one), (&filling, &two)]), [Cutout::No; 2]);
        assert_eq!(cutouts(&[(&mask, &one), (&filling, &[one.clone(), two].concat())]), [Cutout::No; 2]);
        assert_eq!(cutouts(&[(&filling, &one), (&mask, &one)]), [Cutout::No; 2]);
        // The game's bilinear filtering is off: whole texels, as it wants them.
        let unfiltered = Pipeline { filter: mask.filter, ..plant()[1].clone() };
        assert_eq!(cutouts(&[(&mask, &one), (&unfiltered, &one)]), [Cutout::No; 2]);
    }

    #[test]
    fn only_black_texels_are_cut_out() {
        assert_eq!([0xff00_0000, 0xff00_0001, 0x0012_3456].map(cutout_texel), [0, 0xff00_0001, 0xff12_3456]);
    }

    #[test]
    fn whole_scales_give_what_they_gave() {
        assert_eq!(scissor([0, 0, 640, 480], 3.0, 3.0), [0, 0, 1920, 1440]);
        assert_eq!(buffer_rows(10, 5, 1440), [30, 15]);
    }

    #[test]
    fn standard_heights_cover_each_row_once() {
        // 1080 high, 2.25 rows to a game row: the rows of two writes, one
        // under the other, meet with no gap and no overlap.
        let [a, a_count] = buffer_rows(0, 7, 1080);
        let [b, b_count] = buffer_rows(7, 9, 1080);
        assert_eq!((a, a + a_count), (0, b));
        assert_eq!(b + b_count, buffer_rows(0, 16, 1080)[1]);
        let [_, all] = buffer_rows(0, 480, 1080);
        assert_eq!(all, 1080);
        // 1920x1080 at 16:9: 854 game pixels across.
        assert_eq!(scissor([0, 0, 854, 480], 1920.0 / 854.0, 2.25), [0, 0, 1920, 1080]);
    }

    #[test]
    fn a_writes_rows_show_only_its_own_texels() {
        // Every buffer row a write of one game row draws shows that row in
        // the cover's shader, and no other buffer row does: the row beside
        // a write is a stale one. At 1080, rows 67, 112 and 985 have their
        // middles on a game row's edge (the user's thin lines, 2026-12-13
        // and 2026-12-14); they go to the row below the edge, 30, 50, 438.
        for height in [480, 600, 720, 768, 800, 900, 960, 1050, 1080, 1200, 1440, 1536, 1600, 2160, 2880] {
            for row in 0..GAME_HEIGHT as i32 {
                let [start, count] = buffer_rows(row, 1, height);
                assert!(count >= 1, "{height}: game row {row} gets no buffer row");
                for at in (start - 1..=start + count).filter(|at| (0..height).contains(at)) {
                    let inside = (start..start + count).contains(&at);
                    let shown = gl::texel_of(at, GAME_HEIGHT as i32, height);
                    assert_eq!(shown == row, inside, "{height}: buffer row {at}, game row {row}");
                }
            }
        }
        for (at, row) in [(67, 30), (112, 50), (985, 438)] {
            assert_eq!(gl::texel_of(at, GAME_HEIGHT as i32, 1080), row);
            assert_eq!(buffer_rows(row, 1, 1080)[0], at);
        }
    }
}
