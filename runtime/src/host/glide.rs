//! Glide 2, the 3dfx API, drawn by the graphics card through OpenGL, or by a
//! software rasterizer where there's no window or no usable OpenGL.
//!
//! The game addresses a 640x480 card. Triangles are scaled up and drawn at
//! `scale` times that, so 3D is sharper than the card could manage, while 2D
//! from the linear frame buffer is scaled up by repeating pixels. A function the
//! game never calls stays a stub, sized from its decorated name.
//!
//! This file holds what both renderers share: the calls, the state, and the
//! rules for the frame buffer. `glide_gl` draws on the card and `glide_raster`
//! on the processor.

use super::glide_gl::Gpu;
use super::glide_raster::{self as raster, Batch, Combine, Managed, Screen, State, Vertex};
use super::aspect;
use super::surface::{self, Status};
use super::wide_hud;
pub use super::wide_hud::Side;
use crate::cpu::{Cpu, GuestFn};
use std::sync::Mutex;

use super::{GAME_HEIGHT as HEIGHT, GAME_WIDTH as WIDTH};
/// Marks 2D pixels the game didn't write, so 3D shows through them.
const UNWRITTEN: u16 = 0xf81f;
/// The blending of a 2D pass that darkens what is under it (source times
/// zero, plus the 3D times its own factor): the radar's dark disc, and a
/// darkened box over the top left (lfb trace of zone wide-briefing).
const DARKEN_BLEND: [u32; 2] = [0, 15];
/// The HUD's corner panels and the bar's ends out at the edges of a wider
/// picture (`wide_hud`). Off (user, 2026-12-13: "merge the old hud"): on the
/// graphics card at 1920x1080 it flickered with green lines and the bar's
/// new stretch showed joins; the work goes on in branch `wide-hud`
/// (`docs/widescreen.md`, step 5a).
const HUD_TO_EDGES: bool = false;
const TEXTURE_MEMORY: u32 = 4 << 20;

pub struct Glide {
    /// The processor's whole scale of the game's pixels. The graphics card
    /// draws at any height instead (`unit`).
    pub scale: usize,
    /// Buffer pixels to a game pixel, down and across the game's 2D: the 3D
    /// height over 480, such as 2.25 for 1080 (user, 2026-12-12: the standard
    /// 720p, 1080p, 1440p). The processor's is `scale`.
    pub unit: f32,
    /// Buffer pixels to a game column: the same, but for the canvas's even width
    /// (`host::aspect`).
    across: f32,
    /// The canvas's width in game pixels (`host::aspect`): 640, or wider for
    /// a wider picture, whose middle 640 columns hold the game's 2D.
    pub canvas: usize,
    /// Where those columns start, in buffer pixels: 320 for 2560x1440 at 16:9.
    pub margin: usize,
    /// True once this frame's 2D covered all 640x480, as a menu's does: the
    /// margins are cleared at the swap then (see `buffer_swap`).
    covered: bool,
    /// Whether the world was drawn this frame in a view as wide as the canvas
    /// (`drew_wide_view`). Without it, there's nothing beside the game's 640 columns.
    wide: bool,
    /// Where the triangles drawn now go: a part of the interface at one edge of a wide view
    /// is drawn in the game's own columns and moved there (`draw_at_side`).
    side: Side,
    /// The same for the area of the front buffer under the pointer (`set_region_side`).
    region_side: Side,
    /// True once this frame's 2D framed the screen: it wrote the first and
    /// last columns on nearly every row, as a briefing's frame does over its
    /// 3D (user, 2026-12-12: briefings stay 4:3). The margins are cleared at
    /// the swap then, 3D or not: the middle 640 columns of the wide view are
    /// the 4:3 picture. A mission's HUD leaves those columns alone.
    framed: bool,
    /// Whether the last frame was framed: a frame's first 2D can come before
    /// the pass that frames it.
    framed_before: bool,
    /// Whether the frame in front has black sides, a menu or a briefing
    /// (`front_is_middle_only`).
    front_middle_only: bool,
    /// Whether the log said so once.
    told_framed: bool,
    /// Whether the log said once that the HUD went to the edges.
    told_hud: bool,
    pub width: usize,
    pub height: usize,
    /// The graphics card's renderer. With it, the buffers below stay empty.
    gpu: Option<Gpu>,
    pub buffers: [Vec<u32>; 2],
    pub back: usize,
    pub depth: Vec<f32>,
    /// The card's alpha buffer (the processor's drawing only; the graphics card has its own).
    pub alpha: Vec<u8>,
    pub lfb: u32,
    /// What a lock of the aux (depth) buffer reads, kept apart from `lfb`:
    /// Extreme Assault 1.1 reads it three times a frame, for depth tests of
    /// single points, while its write lock of the 2D stays held in `lfb`.
    /// Sharing the memory put a 640x480 copy of the 3D into the 2D, and each
    /// swap drew it over the scene, so missions showed at 640x480 at any
    /// resolution. It reads as the farthest depth everywhere: the runtime's
    /// depth isn't the Voodoo's format, so the game's tests (lights and the
    /// sun) always find their points unhidden.
    aux_lfb: u32,
    /// A buffer the game locked for writing and hasn't unlocked. Extreme
    /// Assault's first versions lock the back buffer once and swap with it
    /// still locked: the card showed whatever was in its memory, so each swap
    /// takes in what the game wrote since.
    held: Option<u32>,
    /// A write lock through the pixel pipeline (see `Pipeline`).
    pipeline: Option<Pipeline>,
    /// Pixels of 2D blended rather than copied: this frame's so far, and the
    /// last whole frame's, for the script's `blended:` check.
    blended: (u64, u64),
    /// The same for 2D copied, for the script's `copied:` check.
    copied: (u64, u64),
    pub frames: u64,
    /// Counts swaps and writes to the front buffer: each is a new picture to show.
    pub updates: u64,
    /// `grRenderBuffer(FRONT)` is in force: triangles go to the picture on show
    /// (the game's pointer, over a menu that doesn't swap).
    render_front: bool,
    /// When the picture on show, and the pointer drawn on it, goes to the window.
    pub front_pointer: super::front_pointer::FrontPointer,
    /// What the game last read from the front buffer to put back later.
    kept_front: Option<KeptFront>,
    /// True once this frame has drawn triangles or cleared the buffer.
    drew_3d: bool,
    /// For the `modes` trace: triangles drawn this frame by their settings.
    mode_tally: Option<std::collections::BTreeMap<String, u64>>,
    /// The same in the order drawn, a run of one setting at a time, for the
    /// tally's one frame with its draw order.
    draw_order: Vec<(String, u64)>,
    /// While frames draw no 3D: the last 3D frame, without its pointer. Each
    /// such frame starts from it, as a 3D frame starts from a fresh render.
    /// Incubation's load and save window draws only itself and the pointer
    /// each frame, so without this the pointer left a trail outside it.
    scene: Option<Vec<u32>>,
    /// The same for the graphics card, which keeps the scene itself.
    scene_on_card: bool,
    /// True once this frame has started from `scene`.
    restored: bool,
    /// The pixels around the pointer just before the latest 2D write of a 3D
    /// frame, which come before the pointer is drawn: x, y, width, pixels.
    under_pointer: (usize, usize, usize, Vec<u32>),
    /// The same area on the graphics card, which keeps the pixels itself: x,
    /// y, width and height.
    under_pointer_on_card: Option<[i32; 4]>,
    pub state: State,
    batch: Batch,
    unshown: Unshown,
    pool: super::pool::Pool,
    /// For the script's `fps` step: seconds drawing, seconds on 2D, and 2D locks.
    pub spent: [f64; 5],
    /// Where the time stood at the last line of `log_timings`.
    timings: Option<Timings>,
    last_swap: std::time::Instant,
    /// The refresh the last picture was swapped in at (`refresh_for`).
    refresh: std::time::Instant,
    /// The longest frame since the `fps` step last read it, in seconds.
    pub longest_frame: f64,
}

/// A blending mode of pixel-pipeline writes: Glide's source and destination
/// factors, and whether the colour combine inverts the written colour.
type Mode = ([u32; 2], bool);

/// The pixels of a write lock through the pixel pipeline. The card blended
/// each pixel as it was written, with the blending then set. Extreme
/// Assault's Glide program writes its 2D this way, changing the blending
/// about 40 times a frame: the cockpit frame copied, its shadow, the text
/// boxes and the radar multiplied over the 3D, and text and blips added. Each
/// change of mode records which pixels were written since, under which mode,
/// and the lock's end takes them in with one pass for each mode. A pixel
/// written twice keeps its last write, as where text lies on a box.
struct Pipeline {
    /// The frame buffer as it was at the last change of mode, `WIDTH` to a row.
    before: Vec<u16>,
    /// Each pixel's last write not yet taken in, or `UNWRITTEN`.
    values: Vec<u16>,
    /// The mode each of those was written under: an index into `modes`.
    mode_of: Vec<u8>,
    /// The modes met since the last taking in, in the order met.
    modes: Vec<Mode>,
    /// The mode now in force.
    current: u8,
    /// The rows holding writes not yet taken in: first, and one past the last.
    /// Mission frames change modes about 20 times while writing a few strips
    /// of HUD, so only these rows are gone through.
    rows: (usize, usize),
}

impl Pipeline {
    fn new(mode: Mode) -> Pipeline {
        Pipeline { before: vec![UNWRITTEN; WIDTH * HEIGHT], values: vec![UNWRITTEN; WIDTH * HEIGHT], mode_of: vec![0; WIDTH * HEIGHT], modes: vec![mode], current: 0, rows: (HEIGHT, 0) }
    }

    /// After the writes were taken in: nothing waits, in the mode now in force.
    fn taken_in(&mut self) {
        let (first, end) = self.rows;
        if first < end {
            self.values[first * WIDTH..end * WIDTH].fill(UNWRITTEN);
        }
        self.rows = (HEIGHT, 0);
        self.modes = vec![self.modes[self.current as usize]];
        self.current = 0;
    }
}

/// An area of the front buffer that `grLfbReadRegion` copied to the game, kept
/// at the picture's own size too: the game's copy is 640x480's pixels, and put
/// back over a larger picture it was a blocky patch where the pointer had been.
struct KeptFront {
    /// Game pixels: x, y, width, height.
    region: [u32; 4],
    /// What the game was given, to tell its own copy coming back from another picture.
    given: Vec<u16>,
    /// The processor's pixels; the graphics card keeps its own.
    pixels: Vec<u32>,
}

impl Glide {
    fn new(cpu: &mut Cpu) -> Glide {
        // The loader sets the height from the launcher or `--height=`; a run
        // without the loader may give the earlier `RECOMP_SCALE`, 480 times it.
        let env = |name: &str| std::env::var(name).ok().and_then(|value| value.parse::<usize>().ok());
        // 0 (none chosen) is the display's height; any other the nearest the shape offers.
        let wanted = env("RECOMP_HEIGHT").or(env("RECOMP_SCALE").map(|scale| scale * HEIGHT)).unwrap_or(super::aspect::DISPLAY_HEIGHT);
        let canvas = super::aspect::canvas_width();
        let fitted = super::aspect::fit_height(super::aspect::chosen(), super::aspect::display(), wanted);
        // On the card, the picture's own standard size: 2560x1440 at 16:9.
        let card = (super::aspect::pixel_width(fitted, super::aspect::canvas_shape()), fitted);
        let lfb = cpu.allocate((LFB_STRIDE * HEIGHT * 2) as u32);
        let aux_lfb = cpu.allocate((LFB_STRIDE * HEIGHT * 2) as u32);
        // The farthest depth everywhere, 0xffff in each pixel.
        cpu.fill(aux_lfb, (LFB_STRIDE * HEIGHT * 2) as u32, 0xff);
        let mut state = State::default();
        state.clip = [0, 0, canvas as i32, HEIGHT as i32];
        // The window has OpenGL unless `--drawing=processor` asked for none or the
        // machine has none. If the card can't be set up, the processor draws.
        let gpu = cpu.host.video.as_ref().and_then(|video| video.gl()).and_then(|gl| match Gpu::new(gl, card, canvas) {
            Ok(gpu) => Some(gpu),
            Err(problem) => {
                println!("Glide is drawn by the processor: {problem}");
                None
            }
        });
        // The processor repeats each game pixel a whole number of times: the
        // next whole scale up (1080 is drawn at 1440 there).
        let scale = fitted.div_ceil(HEIGHT);
        let (width, height, unit) = match gpu {
            Some(_) => (card.0, card.1, card.1 as f32 / HEIGHT as f32),
            None => (canvas * scale, HEIGHT * scale, scale as f32),
        };
        let across = width as f32 / canvas as f32;
        let margin = margin_pixels(width, across);
        println!("Glide at {width}x{height}, drawn by the {}", if gpu.is_some() { "graphics card" } else { "processor" });
        if gpu.is_none() && height != fitted {
            println!("the processor draws whole multiples of 640x480: {height} high, not the {fitted} asked for");
        }
        if canvas != WIDTH {
            println!("Glide canvas {canvas}x{HEIGHT} game pixels: the game's 640 columns from x {margin} of {width}");
        }
        let pixels = if gpu.is_some() { 0 } else { width * height };
        Glide {
            scale,
            unit,
            across,
            canvas,
            margin,
            covered: false,
            wide: false,
            side: Side::Middle,
            region_side: Side::Middle,
            framed: false,
            framed_before: false,
            // Until a frame has the world in a wide view.
            front_middle_only: canvas != WIDTH,
            told_framed: false,
            told_hud: false,
            width,
            height,
            gpu,
            buffers: [vec![0; pixels], vec![0; pixels]],
            back: 0,
            depth: vec![0.0; pixels],
            alpha: vec![0; pixels],
            lfb,
            aux_lfb,
            held: None,
            pipeline: None,
            blended: (0, 0),
            copied: (0, 0),
            frames: 0,
            updates: 0,
            render_front: false,
            front_pointer: Default::default(),
            kept_front: None,
            drew_3d: false,
            scene: None,
            scene_on_card: false,
            restored: false,
            under_pointer: (0, 0, 0, Vec::new()),
            under_pointer_on_card: None,
            state,
            batch: Batch::default(),
            unshown: Unshown::default(),
            pool: super::pool::Pool::new(
                std::env::var("RECOMP_THREADS").ok().and_then(|s| s.parse().ok())
                    .or(std::thread::available_parallelism().ok().map(usize::from))
                    .unwrap_or(1),
            ),
            spent: [0.0; 5],
            timings: None,
            last_swap: std::time::Instant::now(),
            refresh: std::time::Instant::now(),
            longest_frame: 0.0,
            mode_tally: None,
            draw_order: Vec::new(),
        }
    }

    fn draw(&mut self, vertices: [Vertex; 3]) {
        if let Some(tally) = self.mode_tally.as_mut() {
            let s = &self.state;
            let texture = s.source.and_then(|source| s.textures.get(&source)).map_or("none".to_string(), |texture| format!("format {} translucent {}", texture.format, texture.translucent));
            let key = format!(
                "blend {:?}/{:?} color {}/{}/{}/{} alpha {}/{}/{}/{} depth {}/{} write {}/{} alpha write {} clip {:?} chroma {}/{:#x} alpha test {}/{} filter {:?} texture {}",
                s.blend, s.alpha_blend, s.color.function, s.color.factor, s.color.local, s.color.other, s.alpha.function, s.alpha.factor, s.alpha.local, s.alpha.other,
                s.depth_mode, s.depth_function, s.color_write, s.depth_write, s.alpha_write, s.clip, s.chroma, s.chroma_value, s.alpha_test, s.alpha_reference, s.filter,
                texture
            );
            match self.draw_order.last_mut() {
                Some((last, count)) if *last == key => *count += 1,
                _ => self.draw_order.push((key.clone(), 1)),
            }
            *tally.entry(key).or_insert(0) += 1;
        }
        let margin = super::aspect::margin_of(self.canvas) as f32;
        // The world's last column is the wide view's, any other picture's the screen's. What
        // is moved to the right edge ends there with the screen's last.
        let shift = self.side.columns(margin as i32) as f32;
        let right = WIDTH as f32 + if self.wide { margin - shift } else { 0.0 };
        // All the game draws, world and interface, is in its own 640 columns
        // (`mods/widescreen.rs`), which are in the middle of the canvas.
        let vertices = reach_the_last_pixel(vertices, right).map(|vertex| Vertex { x: vertex.x + margin + shift, ..vertex });
        // No `widen` here, unlike Extreme Assault's terrain: Lands of Lore's
        // world has no T-junction gaps, and widened sliver triangles (a wall's
        // edge on end) drew one-pixel lines that flickered (user, 2026-12-21).
        // The slivers themselves go: see `is_sliver`.
        if self.state.blend == [4, 0] && self.state.depth_mode != 0 && is_sliver(&vertices) {
            return;
        }
        self.batch.push(&self.state, vertices);
        if self.unshown.add(&vertices) {
            self.flush();
            let now = std::time::Instant::now();
            self.refresh = refresh_for(self.refresh, now, 1);
            std::thread::sleep(self.refresh.saturating_duration_since(now));
        }
    }

    /// Draws the queued triangles. This comes before anything that touches the
    /// buffers another way.
    fn flush(&mut self) {
        if self.batch.is_empty() {
            return;
        }
        // Drawn on the picture on show, a pointer is no 3D frame; the window
        // shows it at once.
        let target = if self.render_front { 1 - self.back } else { self.back };
        if self.render_front {
            self.updates += 1;
        } else {
            self.drew_3d = true;
        }
        let started = std::time::Instant::now();
        if let Some(gpu) = self.gpu.as_mut() {
            let (snapshots, triangles) = self.batch.take();
            gpu.draw(target, &snapshots, &triangles);
            if self.render_front {
                gpu.resolve(target);
            }
        } else {
            self.batch.draw(Screen {
                color: &mut self.buffers[target],
                alpha: &mut self.alpha,
                depth: &mut self.depth,
                width: self.width,
                height: self.height,
                scale: self.scale,
                pool: &self.pool,
            });
        }
        self.spent[0] += started.elapsed().as_secs_f64();
    }

    /// A fan, as Glide draws polygons.
    fn draw_fan(&mut self, vertices: &[Vertex]) {
        for pair in 1..vertices.len().saturating_sub(1) {
            self.draw([vertices[0], vertices[pair], vertices[pair + 1]]);
        }
    }
}

/// How much was drawn since the last swap. The Voodoo held a program back once its
/// queue was full; ours has no end. Lands of Lore II's fade before another level draws
/// full screens for half a second without a swap: they were queued by the hundred
/// thousand, and drawing them took minutes with the screen black (2026-12-23).
#[derive(Default)]
struct Unshown {
    /// Full screens of triangles.
    screens: f32,
}

impl Unshown {
    /// Far more than a frame has: the Voodoo filled two or three between refreshes.
    const MOST: f32 = 32.0;

    /// Counts a triangle. True when the queue is to be drawn, at most once a refresh.
    fn add(&mut self, [a, b, c]: &[Vertex; 3]) -> bool {
        if self.screens >= Self::MOST {
            self.screens = 0.0;
        }
        let area = ((b.x - a.x) * (c.y - a.y) - (c.x - a.x) * (b.y - a.y)).abs() / 2.0;
        self.screens += (area / (WIDTH * HEIGHT) as f32).min(1.0);
        self.screens >= Self::MOST
    }

    fn swapped(&mut self) {
        self.screens = 0.0;
    }
}

/// Where the game's columns start in a picture this wide, in its own pixels.
pub(super) fn margin_pixels(width: usize, across: f32) -> usize {
    ((width as f32 - WIDTH as f32 * across) / 2.0).round().max(0.0) as usize
}

/// The game's 3D view ends at x 639 and y 478.8, a pixel short of the screen,
/// and its frames are never cleared: the last column and row keep whatever
/// was drawn there before (a blue line from the level's fade-in, user,
/// 2026-12-21). A corner less than two pixels from the right edge, `right`, or
/// the bottom one moves to the edge, so the world covers them.
fn reach_the_last_pixel(mut vertices: [Vertex; 3], right: f32) -> [Vertex; 3] {
    const REACH: f32 = 2.0;
    for vertex in &mut vertices {
        if vertex.x > right - REACH && vertex.x < right {
            vertex.x = right;
        }
        if vertex.y > HEIGHT as f32 - REACH && vertex.y < HEIGHT as f32 {
            vertex.y = HEIGHT as f32;
        }
    }
    vertices
}

/// The narrowest an opaque world triangle may be, in game pixels, to be drawn.
const SLIVER: f32 = 0.5;

/// A triangle narrower than half a game pixel at its narrowest: a wall seen
/// edge on, say. On the Voodoo, at 640x480, such a triangle covers a pixel
/// centre now and then; drawn at three times the resolution it covers whole
/// columns of them and shows as a one-pixel line that comes and goes as the
/// view moves (user's shots 2026-12-21: a hairline at the cave entrance, short
/// lines in dark doorways). The narrowest width is the shortest altitude, twice
/// the area over the longest edge.
fn is_sliver(vertices: &[Vertex; 3]) -> bool {
    let [a, b, c] = vertices;
    let area2 = ((b.x - a.x) * (c.y - a.y) - (c.x - a.x) * (b.y - a.y)).abs();
    let length = |p: &Vertex, q: &Vertex| ((p.x - q.x).powi(2) + (p.y - q.y).powi(2)).sqrt();
    let longest = length(a, b).max(length(b, c)).max(length(c, a));
    longest > 0.0 && area2 / longest < SLIVER
}

/// Runs something on the Glide state, if the card is open.
fn with_state(cpu: &mut Cpu, change: impl FnOnce(&mut State)) -> u32 {
    if let Some(glide) = cpu.host.glide.as_mut() {
        change(&mut glide.state);
    }
    0
}

fn combine_arguments(cpu: &Cpu) -> Combine {
    Combine { function: cpu.arg(0), factor: cpu.arg(1), local: cpu.arg(2), other: cpu.arg(3), invert: cpu.arg(4) != 0 }
}

fn draw_triangle(cpu: &mut Cpu) -> u32 {
    let vertices = [0, 1, 2].map(|index| raster::read_vertex(cpu, cpu.arg(index)));
    if let Some(glide) = cpu.host.glide.as_mut() {
        glide.draw(vertices);
    }
    0
}

/// `grDrawLine(a, b)`: a line one game pixel wide, as two triangles.
fn draw_line(cpu: &mut Cpu) -> u32 {
    let ends = [0, 1].map(|index| raster::read_vertex(cpu, cpu.arg(index)));
    if let Some(glide) = cpu.host.glide.as_mut() {
        glide.draw_fan(&line_quad(ends[0], ends[1]));
    }
    0
}

/// The four corners of a line one game pixel wide from `a` to `b`: each end
/// moved half a pixel to either side, at right angles to the line. A line of
/// no length is a one-pixel square.
fn line_quad(a: Vertex, b: Vertex) -> [Vertex; 4] {
    let (dx, dy) = (b.x - a.x, b.y - a.y);
    let length = (dx * dx + dy * dy).sqrt();
    let (nx, ny) = if length > 0.0 { (-dy / length * 0.5, dx / length * 0.5) } else { (0.0, 0.5) };
    let side = |v: Vertex, sign: f32| Vertex { x: v.x + nx * sign, y: v.y + ny * sign, ..v };
    [side(a, 1.0), side(b, 1.0), side(b, -1.0), side(a, -1.0)]
}

fn draw_vertex_list(cpu: &mut Cpu) -> u32 {
    let vertices = raster::read_list(cpu, cpu.arg(0), cpu.arg(1));
    if let Some(glide) = cpu.host.glide.as_mut() {
        glide.draw_fan(&vertices);
    }
    0
}

fn draw_indexed(cpu: &mut Cpu) -> u32 {
    const VERTEX_SIZE: u32 = 60;
    let (count, indices, list) = (cpu.arg(0), cpu.arg(1), cpu.arg(2));
    let vertices: Vec<Vertex> = (0..count).map(|at| raster::read_vertex(cpu, list + cpu.r32(indices + at * 4) * VERTEX_SIZE)).collect();
    if let Some(glide) = cpu.host.glide.as_mut() {
        glide.draw_fan(&vertices);
    }
    0
}

fn texture_download(cpu: &mut Cpu) -> u32 {
    let (start, info) = (cpu.arg(1), cpu.arg(3));
    if tally_wanted(cpu) {
        // The texture's formats, each once: which ones carry transparency.
        static FORMATS: std::sync::Mutex<std::collections::BTreeSet<u32>> = std::sync::Mutex::new(std::collections::BTreeSet::new());
        let format = cpu.r32(info + 12);
        if FORMATS.lock().unwrap().insert(format) {
            println!("texture format {format}: lods {}..{} aspect {}", cpu.r32(info + 4), cpu.r32(info), cpu.r32(info + 8));
        }
    }
    if let Some(mut glide) = cpu.host.glide.take() {
        raster::download(cpu, &mut glide.state, start, info);
        cpu.host.glide = Some(glide);
    }
    0
}

/// Keeps `gu` handles apart from the card addresses the `gr` calls use.
const MANAGED_KEY: u32 = 0x8000_0000;

fn managed_allocate(cpu: &mut Cpu) -> u32 {
    let managed = Managed {
        small: cpu.arg(6),
        large: cpu.arg(7),
        aspect: cpu.arg(8),
        format: cpu.arg(4),
        clamp: [cpu.arg(9) != 0, cpu.arg(10) != 0],
        filter: raster::Filter::new(cpu.arg(11), cpu.arg(12)),
    };
    let Some(glide) = cpu.host.glide.as_mut() else { return 0 };
    glide.state.managed.push(managed);
    glide.state.managed.len() as u32 - 1
}

fn managed_download(cpu: &mut Cpu) -> u32 {
    let (handle, source) = (cpu.arg(0), cpu.arg(1));
    if let Some(mut glide) = cpu.host.glide.take() {
        if let Some(texture) = glide.state.managed.get(handle as usize).copied() {
            let sizes = (texture.small, texture.large, texture.aspect, texture.format);
            raster::download_levels(cpu, &mut glide.state, MANAGED_KEY | handle, sizes, source);
        }
        cpu.host.glide = Some(glide);
    }
    0
}

fn managed_source(cpu: &mut Cpu) -> u32 {
    let handle = cpu.arg(0);
    with_state(cpu, |state| {
        if let Some(texture) = state.managed.get(handle as usize).copied() {
            state.source = Some(MANAGED_KEY | handle);
            raster::refresh_palette(state, MANAGED_KEY | handle);
            state.clamp = texture.clamp;
            state.filter = texture.filter;
        }
    })
}

fn palette_download(cpu: &mut Cpu) -> u32 {
    const TABLE_PALETTE: u32 = 2;
    let (kind, table) = (cpu.arg(1), cpu.arg(2));
    if tally_wanted(cpu) {
        // The top byte of each entry, which the card may read as alpha: how
        // many entries have each value, listed once per distinct set.
        static SEEN: std::sync::Mutex<std::collections::BTreeSet<String>> = std::sync::Mutex::new(std::collections::BTreeSet::new());
        let mut histogram = std::collections::BTreeMap::new();
        for index in 0..256 {
            *histogram.entry(cpu.r32(table + index * 4) >> 24).or_insert(0u32) += 1;
        }
        let text = format!("palette table kind {kind}: top bytes {histogram:x?}; first entries {:#x} {:#x} {:#x}", cpu.r32(table), cpu.r32(table + 4), cpu.r32(table + 8));
        if SEEN.lock().unwrap().insert(format!("{kind} {histogram:?}")) {
            println!("{text}");
        }
    }
    if kind == TABLE_PALETTE {
        if let Some(mut glide) = cpu.host.glide.take() {
            raster::download_palette(cpu, &mut glide.state, table);
            cpu.host.glide = Some(glide);
        }
    }
    0
}

fn clip_window(cpu: &mut Cpu) -> u32 {
    let clip = [0, 1, 2, 3].map(|index| cpu.arg(index) as i32);
    let Some(glide) = cpu.host.glide.as_mut() else { return 0 };
    glide.state.clip = wide_clip(clip, glide.canvas as i32, glide.side);
    0
}

/// A clip window the game sets, on a canvas `canvas` wide. The game counts from its own 640
/// columns' first; its literal `0, 0, 640, 480`, set after each smaller window, means no
/// limit, so the whole canvas. A smaller window moves to the side what is drawn in it does.
fn wide_clip([left, top, right, bottom]: [i32; 4], canvas: i32, side: Side) -> [i32; 4] {
    let margin = super::aspect::margin_of(canvas as usize) as i32;
    let first = margin + side.columns(margin);
    let (left, right) = if left <= 0 && right == WIDTH as i32 { (0, canvas) } else { (left + first, right + first) };
    [left.clamp(0, canvas), top.max(0), right.clamp(0, canvas), bottom.clamp(0, HEIGHT as i32)]
}

/// The older one-argument way of choosing a colour combine.
fn color_combine_preset(cpu: &mut Cpu) -> u32 {
    let (function, factor, local, other) = match cpu.arg(0) {
        0 => (0, 0, 0, 0),    // Zero.
        1 => (1, 0, 1, 0),    // The constant colour.
        2 => (1, 0, 0, 0),    // The iterated colour.
        4 => (3, 8, 0, 1),    // The texture.
        5 => (3, 1, 1, 1),    // Texture times constant.
        6 => (3, 1, 0, 1),    // Texture times iterated.
        _ => (3, 8, 0, 1),
    };
    with_state(cpu, |state| state.color = Combine { function, factor, local, other, invert: false })
}

fn generate_fog(cpu: &mut Cpu) -> u32 {
    let (at, near, far) = (cpu.arg(0), f32::from_bits(cpu.arg(1)), f32::from_bits(cpu.arg(2)));
    let mut table = [0u8; 64];
    raster::linear_fog(&mut table, near, far);
    for (index, value) in table.iter().enumerate() {
        cpu.w8(at + index as u32, *value);
    }
    0
}

fn fog_table(cpu: &mut Cpu) -> u32 {
    let at = cpu.arg(0);
    let mut table = [0u8; 64];
    for (index, entry) in table.iter_mut().enumerate() {
        *entry = cpu.r8(at + index as u32);
    }
    with_state(cpu, |state| state.fog_table = table)
}

fn expand(pixel: u16) -> u32 {
    let (r, g, b) = ((pixel >> 11) as u32, ((pixel >> 5) & 63) as u32, (pixel & 31) as u32);
    ((r * 255 / 31) << 16) | ((g * 255 / 63) << 8) | (b * 255 / 31)
}

fn reduce(pixel: u32) -> u16 {
    let (r, g, b) = ((pixel >> 19) & 31, (pixel >> 10) & 63, (pixel >> 3) & 31);
    ((r << 11) | (g << 5) | b) as u16
}

const WRITE_ONLY: u32 = 1;
const FRONT_BUFFER: u32 = 0;

/// The game pixels around the pointer's hot spot its image can cover: left,
/// up, right and down.
const POINTER_REACH: [i32; 4] = [16, 16, 32, 48];

impl Glide {
    /// The pointer's area in buffer pixels: x, y, width, height.
    fn pointer_area(&self, pointer: (u32, u32)) -> (usize, usize, usize, usize) {
        let (unit, x, y) = (self.unit, pointer.0 as i32 as f32, pointer.1 as f32);
        let across = |game: f32| self.margin as f32 + game * self.across;
        let left = across((x - POINTER_REACH[0] as f32).max(0.0)) as i32;
        let top = ((y - POINTER_REACH[1] as f32).max(0.0) * unit) as i32;
        let right = (across(x + POINTER_REACH[2] as f32).ceil() as i32).min(self.width as i32);
        let bottom = (((y + POINTER_REACH[3] as f32) * unit).ceil() as i32).min(self.height as i32);
        (left as usize, top as usize, (right - left).max(0) as usize, (bottom - top).max(0) as usize)
    }

    /// Keeps what's around the pointer before a 2D write in a 3D frame. The
    /// last such write draws the pointer, so this ends up holding what's under it.
    fn keep_under_pointer(&mut self, pointer: (u32, u32)) {
        let (x, y, width, height) = self.pointer_area(pointer);
        if let Some(gpu) = self.gpu.as_mut() {
            let area = [x as i32, y as i32, width as i32, height as i32];
            self.under_pointer_on_card = (width > 0 && height > 0).then_some(area);
            if width > 0 && height > 0 {
                gpu.keep_under_pointer(self.back, area);
            }
            return;
        }
        let buffer = &self.buffers[self.back];
        let mut pixels = Vec::with_capacity(width * height);
        for row in y..y + height {
            pixels.extend_from_slice(&buffer[row * self.width + x..row * self.width + x + width]);
        }
        self.under_pointer = (x, y, width, pixels);
    }

    /// A region of the game's pixels in buffer pixels: x, y, width and height,
    /// whole pixels that cover it.
    fn region_area(&self, [x, y, width, height]: [u32; 4]) -> [i32; 4] {
        covering_area([x, y, width, height], [self.across, self.unit], [self.region_margin(self.region_side), self.width as i32, self.height as i32])
    }

    /// The buffer column a region's column 0 is at, when it goes to `side`.
    fn region_margin(&self, side: Side) -> i32 {
        self.margin as i32 + side.columns(self.margin as i32)
    }

    /// The side of a region of this size in this buffer: only the pointer's has one.
    fn side_of_region(&self, buffer: u32, region: [u32; 4]) -> Side {
        if buffer == FRONT_BUFFER && pointer_sized(region) { self.region_side } else { Side::Middle }
    }

    /// Keeps an area of the front buffer at its own size. `flat` is the picture as
    /// the game reads it. An area larger than the game's own buffer isn't kept.
    fn keep_front(&mut self, region: [u32; 4], flat: &[u16]) {
        if !pointer_sized(region) {
            return;
        }
        let front = 1 - self.back;
        let area = self.region_area(region);
        let [x, y, across, down] = area;
        if across <= 0 || down <= 0 {
            return;
        }
        let mut pixels = Vec::new();
        if let Some(gpu) = self.gpu.as_mut() {
            gpu.keep_front(front, area);
        } else {
            for row in y as usize..(y + down) as usize {
                let at = row * self.width + x as usize;
                pixels.extend_from_slice(&self.buffers[front][at..at + across as usize]);
            }
        }
        self.kept_front = Some(KeptFront { region, given: region_pixels(flat, region), pixels });
    }

    /// Puts the kept area back, when the game gives back what it read there.
    /// False when the pixels are a picture of the game's own.
    fn put_back_front(&mut self, region: [u32; 4], flat: &[u16]) -> bool {
        let pixels = region_pixels(flat, region);
        let same = self.kept_front.as_ref().is_some_and(|kept| kept.region == region && kept.given == pixels);
        if !same {
            // A placeholder whose area is gone has nothing to put back, and is never drawn.
            return self.gpu.is_some() && pointer_sized(region) && pixels == region_pixels(&placeholder(region), region);
        }
        let front = 1 - self.back;
        let area = self.region_area(region);
        if let Some(gpu) = self.gpu.as_mut() {
            gpu.put_back_front(front, area);
        } else if let Some(kept) = &self.kept_front {
            let [x, y, across, _] = area;
            for (row, line) in kept.pixels.chunks(across as usize).enumerate() {
                let at = (y as usize + row) * self.width + x as usize;
                self.buffers[front][at..at + line.len()].copy_from_slice(line);
            }
        }
        true
    }

    /// Starts a frame that draws no 3D from the last 3D frame, without its
    /// pointer, as a fresh render would.
    fn start_from_scene(&mut self) {
        if self.restored {
            return;
        }
        self.restored = true;
        if let Some(gpu) = self.gpu.as_mut() {
            if !self.scene_on_card {
                gpu.keep_scene(1 - self.back, self.under_pointer_on_card);
                self.scene_on_card = true;
            }
            gpu.restore_scene(self.back);
            return;
        }
        if self.scene.is_none() {
            // The front buffer still shows the last 3D frame.
            let mut scene = self.buffers[1 - self.back].clone();
            let (x, y, width, ref pixels) = self.under_pointer;
            if width > 0 {
                for (row, line) in pixels.chunks(width).enumerate() {
                    let at = (y + row) * self.width + x;
                    scene[at..at + width].copy_from_slice(line);
                }
            }
            self.scene = Some(scene);
        }
        let back = self.back;
        if let Some(scene) = &self.scene {
            self.buffers[back].copy_from_slice(scene);
        }
    }

    /// Blackens the back buffer left and right of the game's 640 columns.
    fn clear_margins(&mut self) {
        let back = self.back;
        if let Some(gpu) = self.gpu.as_mut() {
            gpu.clear_margins(back);
            return;
        }
        let (left, right) = (self.margin, self.margin + WIDTH * self.scale);
        for line in self.buffers[back].chunks_mut(self.width) {
            line[..left].fill(0);
            line[right..].fill(0);
        }
    }

    /// The buffer a frame buffer lock names. Modal screens, such as Incubation's
    /// load and save window, draw on the front buffer and never swap.
    fn locked(&self, buffer: u32) -> usize {
        if buffer == FRONT_BUFFER { 1 - self.back } else { self.back }
    }
}

/// The whole buffer pixels a region of game pixels touches: x, y, width and
/// height. `across` by `unit` buffer pixels make a game pixel; the bounds are the game's
/// first column, and the buffer's width and height.
fn covering_area([x, y, width, height]: [u32; 4], [across, unit]: [f32; 2], [margin, buffer_width, buffer_height]: [i32; 3]) -> [i32; 4] {
    let left = (margin + (x as f32 * across).floor() as i32).min(buffer_width);
    let top = ((y as f32 * unit).floor() as i32).min(buffer_height);
    let right = (margin + ((x + width) as f32 * across).ceil() as i32).min(buffer_width);
    let bottom = (((y + height) as f32 * unit).ceil() as i32).min(buffer_height);
    [left, top, right - left, bottom - top]
}

/// A region's pixels out of a 640x480 picture, row by row, cut at its edges.
fn region_pixels(flat: &[u16], [x, y, width, height]: [u32; 4]) -> Vec<u16> {
    let columns = (x as usize).min(WIDTH)..((x + width) as usize).min(WIDTH);
    ((y as usize).min(HEIGHT)..((y + height) as usize).min(HEIGHT))
        .flat_map(|row| flat[row * WIDTH + columns.start..row * WIDTH + columns.end].iter().copied())
        .collect()
}

/// The most pixels the game keeps from under its pointer: its buffer, listing
/// 0x2811f0, has 0x8000 bytes.
const MOST_UNDER_POINTER: u32 = 0x8000 / 2;

/// Whether a region of the front buffer the game reads can be what's under its
/// pointer: the hand, or an item it holds, which is larger (a shard 49x58). The
/// game reads one pixel first, which is no pointer.
fn pointer_sized([_, _, width, height]: [u32; 4]) -> bool {
    (2..=MOST_UNDER_POINTER).contains(&width.saturating_mul(height))
}

/// A picture with made-up pixels in a region, given to the game in place of
/// what's under its pointer. Westwood's only gives them back (its buffer, listing
/// 0x2811f0, has no other use), and the card keeps the area itself. Reading the
/// real ones waited until the card had finished the frame, every frame, so the
/// game and the card never worked at the same time.
fn placeholder([x, y, width, height]: [u32; 4]) -> Vec<u16> {
    let mut flat = vec![UNWRITTEN; WIDTH * HEIGHT];
    for row in (y as usize).min(HEIGHT)..((y + height) as usize).min(HEIGHT) {
        for column in (x as usize).min(WIDTH)..((x + width) as usize).min(WIDTH) {
            let at = row * WIDTH + column;
            // Through the same step as the game's own writes, so it compares equal.
            flat[at] = through_combine((at as u16).wrapping_mul(0x9e37) ^ 0x5a5a, false);
        }
    }
    flat
}

/// Pixels from one row of the linear frame buffer to the next. A Voodoo's
/// was always 2048 bytes, and some programs, such as Extreme Assault 1.1,
/// write rows that far apart without reading the stride the lock gives.
const LFB_STRIDE: usize = 1024;

/// The linear frame buffer in guest memory, which `allocate` aligns: rows
/// of `LFB_STRIDE` pixels, of which the first `WIDTH` show.
fn lfb_pixels(cpu: &Cpu, glide: &Glide) -> &'static mut [u16] {
    unsafe { std::slice::from_raw_parts_mut(cpu.memory.add(glide.lfb as usize) as *mut u16, LFB_STRIDE * HEIGHT) }
}

/// The frame buffer's shown pixels, `WIDTH` to a row.
fn lfb_read(cpu: &Cpu, glide: &Glide) -> Vec<u16> {
    lfb_pixels(cpu, glide).chunks(LFB_STRIDE).flat_map(|row| row[..WIDTH].iter().copied()).collect()
}

/// Puts `WIDTH`-wide rows into the frame buffer, and marks the rest of each
/// row unwritten.
fn lfb_write(cpu: &Cpu, glide: &Glide, flat: &[u16]) {
    for (row, source) in lfb_pixels(cpu, glide).chunks_mut(LFB_STRIDE).zip(flat.chunks(WIDTH)) {
        row[..WIDTH].copy_from_slice(source);
        row[WIDTH..].fill(UNWRITTEN);
    }
}

fn lfb_lock(cpu: &mut Cpu) -> u32 {
    const INFO_POINTER: u32 = 4;
    const INFO_STRIDE: u32 = 8;
    const INFO_WRITE_MODE: u32 = 12;
    const INFO_ORIGIN: u32 = 16;
    let (kind, buffer, info) = (cpu.arg(0), cpu.arg(1), cpu.arg(5));
    if matches!(cpu.trace_filter.as_deref(), Some("lfb" | "tally")) {
        let glide = cpu.host.glide.as_ref();
        println!(
            "lfb lock kind {kind} buffer {buffer} mode {} origin {} pipeline {} from {:#x} frame {} 3d {} queued {}",
            cpu.arg(2),
            cpu.arg(3),
            cpu.arg(4),
            cpu.r32(cpu.esp),
            glide.map_or(0, |g| g.frames),
            glide.is_some_and(|g| g.drew_3d),
            glide.is_some_and(|g| !g.batch.is_empty())
        );
    }
    const AUX_BUFFER: u32 = 2;
    if kind & 1 != WRITE_ONLY && buffer == AUX_BUFFER {
        // The depth buffer, read from its own memory (see `Glide::aux_lfb`).
        // It was filled with the farthest depth (0xffff) when Glide opened.
        let Some(aux) = cpu.host.glide.as_ref().map(|glide| glide.aux_lfb) else { return 0 };
        cpu.w32(info + INFO_POINTER, aux);
        cpu.w32(info + INFO_STRIDE, LFB_STRIDE as u32 * 2);
        cpu.w32(info + INFO_WRITE_MODE, 0);
        cpu.w32(info + INFO_ORIGIN, 0);
        return 1;
    }
    let mut glide = cpu.host.glide.take().expect("Glide isn't open");
    glide.flush();
    let started = std::time::Instant::now();
    if kind & 1 == WRITE_ONLY && buffer != FRONT_BUFFER && !glide.drew_3d {
        glide.start_from_scene();
    }
    let locked = glide.locked(buffer);
    let mut flat = vec![UNWRITTEN; WIDTH * HEIGHT];
    let pixels = &mut flat[..];
    if kind & 1 == WRITE_ONLY {
        // Left unwritten: only what the program writes is taken in.
    } else if let Some(gpu) = glide.gpu.as_mut() {
        gpu.read_flat(locked, pixels);
    } else {
        // The game's columns, in the middle of a wider canvas.
        let source = &glide.buffers[locked];
        for (y, row) in pixels.chunks_mut(WIDTH).enumerate() {
            let line = &source[y * glide.scale * glide.width + glide.margin..];
            for (x, pixel) in row.iter_mut().enumerate() {
                *pixel = reduce(line[x * glide.scale]);
            }
        }
    }
    lfb_write(cpu, &glide, &flat);
    if kind & 1 == WRITE_ONLY {
        glide.held = Some(buffer);
        // The pixel pipeline, the lock's fifth argument: see `Glide::pipeline`.
        glide.pipeline = (cpu.arg(4) != 0).then(|| Pipeline::new((glide.state.blend, glide.state.color.invert)));
    }
    cpu.w32(info + INFO_POINTER, glide.lfb);
    cpu.w32(info + INFO_STRIDE, LFB_STRIDE as u32 * 2);
    cpu.w32(info + INFO_WRITE_MODE, 0);
    cpu.w32(info + INFO_ORIGIN, 0);
    glide.spent[1] += started.elapsed().as_secs_f64();
    glide.spent[2] += 1.0;
    cpu.host.glide = Some(glide);
    1
}

/// `grRenderBuffer`: which picture the triangles go to, the one on show
/// (FRONT, 0) or the one being made. Westwood's pointer is drawn on the front
/// buffer, between a `grLfbReadRegion` of what's under it and the
/// `grLfbWriteRegion` that puts that back.
fn render_buffer(cpu: &mut Cpu) -> u32 {
    let front = cpu.arg(0) == FRONT_BUFFER;
    if let Some(glide) = cpu.host.glide.as_mut() {
        glide.flush();
        if glide.render_front && !front {
            // The pointer, or a piece of the picture: `front_pointer` tells them apart.
            glide.front_pointer.drawn();
        }
        super::front_pointer::trace(if front { "renders to the front" } else { "renders to the back" });
        glide.render_front = front;
    }
    0
}

/// Pixels per row `grLfbReadRegion` and `grLfbWriteRegion` take: only RGB 565
/// (format 0) is made sense of.
const LFB_565: u32 = 0;

/// `grLfbReadRegion(buffer, x, y, width, height, stride, data)`: copies a
/// rectangle of a buffer as 565 pixels, `stride` bytes a row, to the game's memory.
fn lfb_read_region(cpu: &mut Cpu) -> u32 {
    let (buffer, x, y, width, height, stride, data) = (cpu.arg(0), cpu.arg(1), cpu.arg(2), cpu.arg(3), cpu.arg(4), cpu.arg(5), cpu.arg(6));
    let Some(mut glide) = cpu.host.glide.take() else { return 0 };
    glide.flush();
    let locked = glide.locked(buffer);
    let first = glide.region_margin(glide.side_of_region(buffer, [x, y, width, height])) as usize;
    let started = std::time::Instant::now();
    let mut flat = vec![UNWRITTEN; WIDTH * HEIGHT];
    if glide.gpu.is_some() && buffer == FRONT_BUFFER && pointer_sized([x, y, width, height]) {
        flat = placeholder([x, y, width, height]);
    } else if let Some(gpu) = glide.gpu.as_mut() {
        gpu.read_flat(locked, &mut flat);
    } else {
        let source = &glide.buffers[locked];
        for (row_at, row) in flat.chunks_mut(WIDTH).enumerate() {
            let line = &source[row_at * glide.scale * glide.width + first..];
            for (column, pixel) in row.iter_mut().enumerate() {
                *pixel = reduce(line[column * glide.scale]);
            }
        }
    }
    if buffer == FRONT_BUFFER {
        super::front_pointer::trace(&format!("read {width}x{height} at {x},{y} of the front"));
        glide.keep_front([x, y, width, height], &flat);
        glide.front_pointer.read(std::time::Instant::now());
    }
    // Counted with the locks, for the script's `fps` step.
    glide.spent[1] += started.elapsed().as_secs_f64();
    glide.spent[2] += 1.0;
    cpu.host.glide = Some(glide);
    for row in 0..height.min(HEIGHT as u32) {
        let from = (y + row) as usize * WIDTH + x as usize;
        for column in 0..width {
            let at = from + column as usize;
            if (x + column) as usize >= WIDTH || (y + row) as usize >= HEIGHT {
                continue;
            }
            cpu.w16(data + row * stride + column * 2, flat[at]);
        }
    }
    1
}

/// `grLfbWriteRegion(buffer, x, y, format, width, height, stride, data)`:
/// puts a rectangle of 565 pixels from the game's memory into a buffer, as
/// they are, with no blending.
fn lfb_write_region(cpu: &mut Cpu) -> u32 {
    let (buffer, x, y, format, width, height, stride, data) =
        (cpu.arg(0), cpu.arg(1), cpu.arg(2), cpu.arg(3), cpu.arg(4), cpu.arg(5), cpu.arg(6), cpu.arg(7));
    if format != LFB_565 {
        return 0;
    }
    let mut flat = vec![UNWRITTEN; WIDTH * HEIGHT];
    for row in 0..height {
        for column in 0..width {
            if (x + column) as usize >= WIDTH || (y + row) as usize >= HEIGHT {
                continue;
            }
            let value = cpu.r16(data + row * stride + column * 2);
            flat[(y + row) as usize * WIDTH + (x + column) as usize] = through_combine(value, false);
        }
    }
    let Some(mut glide) = cpu.host.glide.take() else { return 0 };
    glide.flush();
    let locked = glide.locked(buffer);
    if buffer == FRONT_BUFFER {
        glide.updates += 1;
        glide.front_pointer.erased(std::time::Instant::now());
    }
    if buffer != FRONT_BUFFER || !glide.put_back_front([x, y, width, height], &flat) {
        let side = glide.side_of_region(buffer, [x, y, width, height]);
        draw_flat_at(&mut glide, locked, &flat, [4, 0], side);
    }
    cpu.host.glide = Some(glide);
    1
}

fn lfb_unlock(cpu: &mut Cpu) -> u32 {
    let (kind, target) = (cpu.arg(0), cpu.arg(1));
    if kind & 1 != WRITE_ONLY {
        return 1;
    }
    // Still held while committing, for `record_writes`.
    commit_lfb(cpu, target, false);
    if let Some(glide) = cpu.host.glide.as_mut() {
        glide.held = None;
        glide.pipeline = None;
    }
    1
}

/// Notes which pixels the game wrote since the last change of mode, under
/// the mode in force (see `Pipeline`). Rows the game didn't touch are passed
/// over whole. When a pixel is written again under another mode before its
/// earlier write was taken in, the waiting writes are drawn first, so the two
/// blend in the order the game made them: the cockpit frame's shadow is
/// multiplied over the text and box beneath it, not put in their place.
fn record_writes(cpu: &Cpu, glide: &mut Glide) {
    let memory = lfb_pixels(cpu, glide);
    let Some(pipeline) = glide.pipeline.as_ref() else { return };
    let (changed, overlaps) = pipeline.changes(memory);
    if overlaps {
        if let Some(target) = glide.held {
            draw_pending(cpu, glide, target);
        }
    }
    glide.pipeline.as_mut().unwrap().note(&changed);
}

impl Pipeline {
    /// The pixels of `memory` (rows `LFB_STRIDE` apart) that differ from
    /// `before`, and whether any of them lands on a write still waiting under
    /// another mode, which must be taken in first.
    fn changes(&self, memory: &[u16]) -> (Vec<(usize, u16)>, bool) {
        let mut changed = Vec::new();
        let mut overlaps = false;
        for y in 0..HEIGHT {
            let row = &memory[y * LFB_STRIDE..][..WIDTH];
            let base = y * WIDTH;
            if row == &self.before[base..base + WIDTH] {
                continue;
            }
            for (x, &pixel) in row.iter().enumerate() {
                let at = base + x;
                if pixel != self.before[at] {
                    overlaps |= self.values[at] != UNWRITTEN && self.mode_of[at] != self.current;
                    changed.push((at, pixel));
                }
            }
        }
        (changed, overlaps)
    }

    /// Notes these writes under the mode in force.
    fn note(&mut self, changed: &[(usize, u16)]) {
        for &(at, pixel) in changed {
            self.before[at] = pixel;
            self.values[at] = pixel;
            self.mode_of[at] = self.current;
        }
        if let (Some(&(first, _)), Some(&(last, _))) = (changed.first(), changed.last()) {
            self.rows = (self.rows.0.min(first / WIDTH), self.rows.1.max(last / WIDTH + 1));
        }
    }
}

/// Draws the pipeline writes not yet taken in, one pass for each mode, and
/// leaves nothing waiting.
fn draw_pending(cpu: &Cpu, glide: &mut Glide, target: u32) {
    let locked = glide.locked(target);
    let Some(mut pipeline) = glide.pipeline.take() else { return };
    let (first, end) = pipeline.rows;
    let span = first * WIDTH..end.max(first) * WIDTH;
    for (index, &(blend, invert)) in pipeline.modes.iter().enumerate() {
        let mut written = 0u64;
        let mut flat = vec![UNWRITTEN; WIDTH * HEIGHT];
        for at in span.clone() {
            let value = pipeline.values[at];
            if value != UNWRITTEN && pipeline.mode_of[at] as usize == index {
                flat[at] = through_combine(value, invert);
                written += 1;
            }
        }
        if written == 0 {
            continue;
        }
        if blend != [4, 0] {
            glide.blended.0 += written;
        }
        draw_flat(cpu, glide, target, locked, &flat, blend);
    }
    pipeline.taken_in();
    glide.pipeline = Some(pipeline);
}

/// Before the blending or the colour combine changes during a pixel-pipeline
/// write lock: when the mode changes with it, notes what was written under
/// the mode until now, and makes `next` the mode in force.
fn pipeline_mode(cpu: &mut Cpu, next: impl FnOnce(&State) -> Mode) {
    let Some(mut glide) = cpu.host.glide.take() else { return };
    if glide.held.is_some() && glide.pipeline.is_some() {
        let next = next(&glide.state);
        let current = glide.pipeline.as_ref().map(|pipeline| pipeline.modes[pipeline.current as usize]);
        if current != Some(next) {
            let started = std::time::Instant::now();
            record_writes(cpu, &mut glide);
            glide.spent[3] += started.elapsed().as_secs_f64();
            glide.spent[4] += 1.0;
            let pipeline = glide.pipeline.as_mut().unwrap();
            let index = pipeline.modes.iter().position(|mode| *mode == next).unwrap_or_else(|| {
                pipeline.modes.push(next);
                pipeline.modes.len() - 1
            });
            pipeline.current = index.min(u8::MAX as usize) as u8;
        }
    }
    cpu.host.glide = Some(glide);
}

/// A pixel written through the pixel pipeline, as the colour combine makes it
/// before blending: inverted when the combine inverts (Extreme Assault's
/// shadows and the dark backgrounds it multiplies the 3D with). The written
/// colour stays the colour otherwise, whatever the combine's other input: with
/// the constant colour in its place, the HUD came out as flat panels.
fn through_combine(pixel: u16, invert: bool) -> u16 {
    if pixel == UNWRITTEN {
        return pixel;
    }
    let colour = if invert { !pixel } else { pixel };
    // The marker means "not written": move off it by the least step.
    if colour == UNWRITTEN { colour ^ 1 } else { colour }
}

/// One colour component blended as a Voodoo does, from 0 to 1: Glide's
/// source and destination factors, with no alpha in the frame buffer.
fn blend_component(source: f32, destination: f32, [from_source, from_destination]: [u32; 2]) -> f32 {
    let factor = |factor: u32, for_destination: bool| match factor {
        0 | 5 | 7 => 0.0,
        2 => if for_destination { source } else { destination },
        6 => if for_destination { 1.0 - source } else { 1.0 - destination },
        // As a destination factor, the source colour before fog; as a source
        // factor, alpha saturation, which is 0 without alpha.
        15 => if for_destination { source } else { 0.0 },
        _ => 1.0,
    };
    (source * factor(from_source, false) + destination * factor(from_destination, true)).clamp(0.0, 1.0)
}

/// A 0xRRGGBB pixel blended over another.
fn blend_pixel(source: u32, destination: u32, blend: [u32; 2]) -> u32 {
    [16, 8, 0].iter().fold(0, |out, shift| {
        let (s, d) = (((source >> shift) & 255) as f32 / 255.0, ((destination >> shift) & 255) as f32 / 255.0);
        out | (((blend_component(s, d, blend) * 255.0).round() as u32) << shift)
    })
}

/// Puts what the game wrote to the linear frame buffer into `target`. With
/// `whole`, all of it, copied, as at a swap made with the lock still held;
/// otherwise, for a pixel-pipeline lock, what was written since it was last
/// taken in, one pass for each blending mode (see `Pipeline`).
fn commit_lfb(cpu: &mut Cpu, target: u32, whole: bool) {
    let mut glide = cpu.host.glide.take().expect("Glide isn't open");
    glide.flush();
    let started = std::time::Instant::now();
    let locked = glide.locked(target);
    if target == FRONT_BUFFER {
        glide.updates += 1;
    } else if glide.drew_3d {
        glide.keep_under_pointer(cpu.host.pointer);
    }
    if whole || glide.pipeline.is_none() {
        let all = lfb_read(cpu, &glide);
        if let Some(pipeline) = glide.pipeline.as_mut() {
            pipeline.before.copy_from_slice(&all);
            pipeline.taken_in();
        }
        draw_flat(cpu, &mut glide, target, locked, &all, [4, 0]);
    } else {
        record_writes(cpu, &mut glide);
        draw_pending(cpu, &mut glide, target);
    }
    glide.spent[1] += started.elapsed().as_secs_f64();
    cpu.host.glide = Some(glide);
}

/// Whether 640x480 pixels of 2D (the marker for nothing written) frame the
/// screen: the first and the last column written on at least 9 rows in 10.
fn frames_the_screen(pixels: &[u16]) -> bool {
    let edges = pixels.chunks(WIDTH).filter(|row| row[0] != UNWRITTEN && row[WIDTH - 1] != UNWRITTEN).count();
    edges * 10 >= HEIGHT * 9
}

/// Draws 640x480 pixels of 2D, where the marker means nothing was written,
/// into a buffer, copied or blended.
fn draw_flat(cpu: &Cpu, glide: &mut Glide, target: u32, locked: usize, pixels: &[u16], blend: [u32; 2]) {
    if blend == [4, 0] {
        let copied = pixels.iter().filter(|&&pixel| pixel != UNWRITTEN).count();
        glide.copied.0 += copied as u64;
        glide.covered |= copied == WIDTH * HEIGHT;
    }
    if glide.margin > 0 && !glide.framed && frames_the_screen(pixels) {
        glide.framed = true;
        if !glide.told_framed {
            glide.told_framed = true;
            println!("widescreen: a 2D frame over the whole screen (a briefing's): black beside it");
        }
    }
    if cpu.trace_filter.as_deref() == Some("lfb") {
        let written: Vec<usize> = (0..pixels.len()).filter(|&at| pixels[at] != UNWRITTEN).collect();
        let (xs, ys) = (written.iter().map(|at| at % WIDTH), written.iter().map(|at| at / WIDTH));
        let (left, right) = (xs.clone().min().unwrap_or(0), xs.max().unwrap_or(0));
        let (top, bottom) = (ys.clone().min().unwrap_or(0), ys.max().unwrap_or(0));
        println!("lfb unlock buffer {target}: {} pixels written, x {left}-{right}, y {top}-{bottom}, blend {blend:?}", written.len());
    }
    if glide.hud_to_edges() {
        let gap = aspect::margin_of(glide.canvas);
        if blend == DARKEN_BLEND {
            // Split, a darkened box would show its seam twice over; it moves
            // only when the whole of it belongs to one corner.
            let side = wide_hud::one_side(pixels, UNWRITTEN).unwrap_or(Side::Middle);
            draw_flat_at(glide, locked, pixels, blend, side);
            return;
        }
        if let Some(sides) = wide_hud::split(pixels, UNWRITTEN, gap) {
            if !glide.told_hud {
                glide.told_hud = true;
                println!("widescreen: the HUD's corner panels and the bar's ends go {gap} game pixels out, to the edges");
            }
            for (side, flat) in [Side::Left, Side::Middle, Side::Right].into_iter().zip(&sides) {
                draw_flat_at(glide, locked, flat, blend, side);
            }
            return;
        }
    }
    draw_flat_at(glide, locked, pixels, blend, Side::Middle);
}

impl Glide {
    /// Whether this frame's 2D is a mission's HUD over its 3D, to be spread
    /// to the edges of a wider picture (`wide_hud`): 3D drawn, and no 2D
    /// framing the screen (a briefing's, or a cockpit's frame drawn around
    /// all of it) this frame or the last.
    fn hud_to_edges(&self) -> bool {
        HUD_TO_EDGES && self.margin > 0 && self.drew_3d && !self.framed && !self.framed_before && !self.covered
    }
}

/// Draws 640x480 pixels of 2D into a buffer, in the game's columns in the
/// middle of the canvas, or shifted by the margin to one side (`wide_hud`).
fn draw_flat_at(glide: &mut Glide, locked: usize, pixels: &[u16], blend: [u32; 2], side: Side) {
    if !pixels.iter().any(|&pixel| pixel != UNWRITTEN) {
        return;
    }
    if let Some(gpu) = glide.gpu.as_mut() {
        gpu.write_flat(locked, pixels, blend, side);
        return;
    }
    let (scale, width) = (glide.scale, glide.width);
    let offset = match side {
        Side::Left => 0,
        Side::Middle => glide.margin,
        Side::Right => 2 * glide.margin,
    };
    // Each game row covers `scale` rows of the buffer. Runs of written pixels
    // are widened once, then copied to each of those rows, and the rows are
    // shared out among the threads, since this runs at the full resolution.
    let rows_per_job = 8;
    let jobs = Mutex::new(glide.buffers[locked].chunks_mut(rows_per_job * scale * width).zip(pixels.chunks(rows_per_job * WIDTH)).collect::<Vec<_>>());
    let work = || {
        let mut wide = Vec::with_capacity(WIDTH * scale);
        loop {
            let job = jobs.lock().unwrap().pop();
            let Some((buffer, pixels)) = job else { break };
            for (lines, row) in buffer.chunks_mut(scale * width).zip(pixels.chunks(WIDTH)) {
                let mut x = 0;
                while x < row.len() {
                    if row[x] == UNWRITTEN {
                        x += 1;
                        continue;
                    }
                    let start = x;
                    while x < row.len() && row[x] != UNWRITTEN {
                        x += 1;
                    }
                    wide.clear();
                    for &value in &row[start..x] {
                        let colour = expand(value);
                        wide.extend(std::iter::repeat_n(colour, scale));
                    }
                    for line in lines.chunks_mut(width) {
                        let target = &mut line[offset + start * scale..offset + x * scale];
                        if blend == [4, 0] {
                            target.copy_from_slice(&wide);
                        } else {
                            for (pixel, &colour) in target.iter_mut().zip(&wide) {
                                *pixel = blend_pixel(colour, *pixel, blend);
                            }
                        }
                    }
                }
            }
        }
    };
    glide.pool.run(&work);
}

/// Whether each frame's triangles and clears are listed with the settings
/// they were drawn with: `RECOMP_TRACE=tally`, or the option `--glide-tally`,
/// which a `./port try` run can pass (the trace would list every DOS call too).
fn tally_wanted(cpu: &Cpu) -> bool {
    static OPTION: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *OPTION.get_or_init(|| std::env::args().any(|argument| argument == "--glide-tally")) || cpu.trace_filter.as_deref() == Some("tally")
}

fn buffer_clear(cpu: &mut Cpu) -> u32 {
    const FAR: u32 = 0xffff;
    let (color, alpha, depth) = (cpu.arg(0), cpu.arg(1) & 0xff, cpu.arg(2) & 0xffff);
    let trace_modes = tally_wanted(cpu);
    if let Some(glide) = cpu.host.glide.as_mut() {
        glide.flush();
        if trace_modes {
            println!("frame {} clear colour {color:#x} ({}) alpha {alpha:#x} ({}) depth {depth:#x} ({})", glide.frames, glide.state.color_write, glide.state.alpha_write, glide.state.depth_write);
        }
        // Only clearing the colour starts a fresh picture. Incubation's load
        // and save window clears just the depth each frame.
        glide.drew_3d |= glide.state.color_write;
        let (back, depth_write, color_write) = (glide.back, glide.state.depth_write, glide.state.color_write);
        if let Some(gpu) = glide.gpu.as_mut() {
            // The card's depth buffer holds 1/w, so the farthest is 0.
            let far = if depth == FAR { 0.0 } else { 1.0 / depth as f32 };
            if depth_write || color_write {
                gpu.clear(back, color_write.then_some(color & 0xff_ffff | alpha << 24), depth_write.then_some(far));
            }
            return 0;
        }
        if glide.state.depth_write {
            glide.depth.fill(if depth == FAR { f32::INFINITY } else { depth as f32 });
        }
        if glide.state.color_write {
            let back = glide.back;
            glide.buffers[back].fill(color & 0xff_ffff);
            glide.alpha.fill(alpha as u8);
        }
    }
    0
}

/// The sums `log_timings` compares, in seconds: drawing 3D, 2D and reading
/// back, putting pictures on screen, asleep.
struct Timings {
    since: std::time::Instant,
    frames: u64,
    /// Textures decoded again after a palette change (`raster::Decodings`).
    decoded: u64,
    sums: [f64; 4],
}

/// One line of milliseconds a frame. The rest is the game's own code, with what
/// it spends asking its clock when it is early.
fn timings_line(seconds: f64, frames: u64, [drawing, flat, showing, asleep]: [f64; 4]) -> String {
    let frames = frames.max(1) as f64;
    let each = |sum: f64| sum.max(0.0) / frames * 1000.0;
    let rest = seconds - drawing - flat - showing - asleep;
    format!(
        "{:.1} frames a second, {:.1} ms each: 3D {:.1}, 2D and reading back {:.1}, showing {:.1}, asleep {:.1}, the game and the rest {:.1}",
        frames / seconds, each(seconds), each(drawing), each(flat), each(showing), each(asleep), each(rest)
    )
}

/// While the frame counter is shown, says in the log where a frame's time goes,
/// for a player's machine that can't be measured here.
fn log_timings(cpu: &mut Cpu) {
    const EVERY: f64 = 5.0;
    let shown = super::video::stats_shown(cpu);
    let (presented, waited) = (cpu.host.presented, cpu.host.waited);
    let Some(glide) = cpu.host.glide.as_mut() else { return };
    if !shown {
        glide.timings = None;
        return;
    }
    let sums = [glide.spent[0], glide.spent[1], presented, waited];
    if let Some(last) = &glide.timings {
        let seconds = last.since.elapsed().as_secs_f64();
        if seconds < EVERY {
            return;
        }
        let spent = std::array::from_fn(|at| sums[at] - last.sums[at]);
        let frames = glide.frames - last.frames;
        let decoded = (glide.state.decodings.count - last.decoded) as f64 / frames.max(1) as f64;
        crate::runlog::line(&format!("{}; {decoded:.1} textures decoded again a frame", timings_line(seconds, frames, spent)));
    }
    glide.timings = Some(Timings { since: std::time::Instant::now(), frames: glide.frames, decoded: glide.state.decodings.count, sums });
}

/// The time between two of the Voodoo's refreshes, at 60 a second.
const VOODOO_REFRESH: std::time::Duration = std::time::Duration::from_nanos(16_666_667);

/// The refresh a swap at `now` waits for, `interval` after the `last` one. It counts
/// from the refresh and not from when the last picture was finished, or the drawing's
/// time came on top of each wait (Lands of Lore II: 55 frames a second, not 60). A
/// picture a little late keeps the beat; after a longer pause a new one begins.
fn refresh_for(last: std::time::Instant, now: std::time::Instant, interval: u32) -> std::time::Instant {
    let due = last + VOODOO_REFRESH * interval;
    if now.saturating_duration_since(due) > VOODOO_REFRESH { now } else { due }
}

fn buffer_swap(cpu: &mut Cpu) -> u32 {
    // The swap interval: how many of the Voodoo's refreshes, at 60 a second,
    // to wait since the last swap. Extreme Assault swaps its briefing static
    // (`DISTORT`) with 1, and its normal frames with 0; without the wait the
    // static went by in a few hundredths of a second on a fast display.
    let interval = cpu.arg(0).min(4);
    if cpu.trace_filter.as_deref() == Some("lfb") && interval > 0 {
        // Extreme Assault 1.1's swap wrapper (0x20a44e9) keeps its caller 36 bytes up.
        let since = cpu.host.glide.as_ref().map_or(0.0, |glide| glide.last_swap.elapsed().as_secs_f64() * 1000.0);
        println!("swap interval {interval} from {:#x}, its caller {:#x}, {since:.1} ms since the last", cpu.r32(cpu.esp), cpu.r32(cpu.esp + 36));
    }
    if let Some(glide) = cpu.host.glide.as_mut() {
        let now = std::time::Instant::now();
        glide.refresh = if interval > 0 { refresh_for(glide.refresh, now, interval) } else { now };
        let wait = glide.refresh.saturating_duration_since(now);
        if !wait.is_zero() {
            std::thread::sleep(wait);
            cpu.host.waited += now.elapsed().as_secs_f64();
        }
    }
    // A lock still held: its writes go to the picture being swapped in.
    if let Some(target) = cpu.host.glide.as_ref().and_then(|glide| glide.held) {
        commit_lfb(cpu, target, true);
    }
    let trace_modes = tally_wanted(cpu);
    if let Some(glide) = cpu.host.glide.as_mut() {
        glide.flush();
        if trace_modes {
            // Each setting once, at the frame it first appears: a level draws
            // the same few for thousands of frames.
            static SEEN: std::sync::Mutex<std::collections::BTreeSet<String>> = std::sync::Mutex::new(std::collections::BTreeSet::new());
            // The first frame of a scene (over 300 triangles), in drawing order.
            static ORDER_LISTED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
            let order = std::mem::take(&mut glide.draw_order);
            if order.iter().map(|run| run.1).sum::<u64>() > 300 && !ORDER_LISTED.swap(true, std::sync::atomic::Ordering::Relaxed) {
                for (index, (mode, count)) in order.iter().enumerate() {
                    println!("frame {} order {index}: {count} triangles: {mode}", glide.frames);
                }
            }
            for (mode, count) in glide.mode_tally.replace(Default::default()).unwrap_or_default() {
                if !SEEN.lock().unwrap().insert(mode.clone()) {
                    continue;
                }
                println!("frame {} {count} triangles: {mode}", glide.frames);
            }
        }
        // A menu, the map, a room or a movie on a wider canvas: black beside it, not what
        // is left there of the last frame of the world.
        let middle_only = glide.margin > 0 && !std::mem::take(&mut glide.wide);
        if middle_only {
            glide.clear_margins();
        }
        // The window shows such a frame's 640 columns at its full height.
        glide.front_middle_only = middle_only;
        glide.covered = false;
        glide.framed_before = glide.framed;
        glide.framed = false;
        // The finished picture, with its anti-aliasing, is what the window shows.
        if let Some(gpu) = glide.gpu.as_mut() {
            gpu.resolve(glide.back);
        }
        glide.back = 1 - glide.back;
        glide.unshown.swapped();
        glide.kept_front = None;
        if glide.drew_3d {
            glide.scene = None;
            glide.scene_on_card = false;
        }
        glide.state.decodings.next_frame();
        if let Some(gpu) = glide.gpu.as_mut() {
            gpu.collect();
        }
        glide.drew_3d = false;
        glide.restored = false;
        glide.blended = (0, glide.blended.0);
        glide.copied = (0, glide.copied.0);
        glide.frames += 1;
        glide.updates += 1;
        let now = std::time::Instant::now();
        let frame = (now - std::mem::replace(&mut glide.last_swap, now)).as_secs_f64();
        glide.longest_frame = glide.longest_frame.max(frame);
    }
    // Paced as DirectDraw's flips are; this also feeds the frame counter.
    // (Leaving the wait to the present alone, tried on 2026-11-19, changed
    // nothing on the player's machine and left the counter stale, at 3 fps:
    // the 30 fps were the game's own limiter, see `mods/glide.rs`.)
    super::ddraw::wait_for_refresh(cpu);
    // Only now: the wait above is longer than a picture waits for its pointer,
    // which the program draws once this returns.
    if let Some(glide) = cpu.host.glide.as_mut() {
        glide.front_pointer.swapped(std::time::Instant::now());
    }
    super::video::pump(cpu);
    log_timings(cpu);
    // Back into the game's columns when they are all there is again.
    let (first, last) = pointer_columns(cpu);
    cpu.host.pointer.0 = (cpu.host.pointer.0 as i32).clamp(first, last) as u32;
    super::script::between_frames(cpu);
    0
}

/// The world is about to be drawn in a view as wide as the canvas (`mods/widescreen.rs`).
pub fn drew_wide_view(cpu: &mut Cpu) {
    if let Some(glide) = cpu.host.glide.as_mut() {
        glide.wide = true;
    }
}

/// A picture of the game's own 640 columns was drawn over all of the view: this frame shows
/// no wide view any more, and gets black sides like any other such picture.
pub fn covered_wide_view(cpu: &mut Cpu) {
    if let Some(glide) = cpu.host.glide.as_mut() {
        glide.wide = false;
    }
}

/// What is drawn from now on goes to this side, if this frame has a wide view. Returns the
/// side until now, to go back to.
pub fn draw_at_side(cpu: &mut Cpu, side: Side) -> Side {
    let Some(glide) = cpu.host.glide.as_mut() else { return Side::Middle };
    std::mem::replace(&mut glide.side, if glide.wide { side } else { Side::Middle })
}

/// Where the area under the pointer is, whose region the game counts from its own first
/// column: a pointer beside the 640 columns is inside them once counted from its side.
pub fn set_region_side(cpu: &mut Cpu, side: Side) {
    if let Some(glide) = cpu.host.glide.as_mut() {
        glide.region_side = side;
    }
}

/// The side now in force there.
pub fn region_side(cpu: &Cpu) -> Side {
    cpu.host.glide.as_ref().map_or(Side::Middle, |glide| glide.region_side)
}

/// Whether the picture on show has the world in a wide view, and not only the game's 640
/// columns: the interface is at its edges then, and the pointer reaches them.
pub fn shows_wide_view(cpu: &Cpu) -> bool {
    cpu.host.glide.as_ref().is_some_and(|glide| glide.margin > 0 && !glide.front_middle_only)
}

/// The first and last column the pointer can be at, counted as the game does.
pub fn pointer_columns(cpu: &Cpu) -> (i32, i32) {
    let margin = if shows_wide_view(cpu) { aspect::margin() as i32 } else { 0 };
    (-margin, WIDTH as i32 - 1 + margin)
}

fn window_open(cpu: &mut Cpu) -> u32 {
    let glide = Glide::new(cpu);
    if let Some(video) = cpu.host.video.as_mut() {
        if video.gl().is_none() {
            video.use_glide_size(glide.width, glide.height);
        }
        video.use_canvas(glide.canvas, (glide.width, glide.height), glide.margin, super::aspect::canvas_shape());
    }
    cpu.host.glide = Some(glide);
    1
}

/// `grSstWinClose`: the game turns hardware acceleration off in its menu, and
/// its software renderer draws in video memory again. Glide is gone, so the
/// window shows the VGA picture (a black screen, until 2026-12-21, since the
/// closing call was answered 0 and Glide stayed open); `window_open` opens it
/// again when the game turns acceleration on.
fn window_close(cpu: &mut Cpu) -> u32 {
    if cpu.host.glide.take().is_some() {
        if let Some(video) = cpu.host.video.as_mut() {
            video.use_game_size();
        }
    }
    1
}

/// How many pixels of 2D the last whole frame blended through the pixel
/// pipeline rather than copied, for the script's `blended:` check.
pub fn blended_last_frame(cpu: &Cpu) -> u64 {
    cpu.host.glide.as_ref().map_or(0, |glide| glide.blended.1)
}

/// How many pixels of 2D the last whole frame copied over the 3D, for the
/// script's `copied:` check.
pub fn copied_last_frame(cpu: &Cpu) -> u64 {
    cpu.host.glide.as_ref().map_or(0, |glide| glide.copied.1)
}

/// The anti-aliasing hotkey: the next level (off, 2x, 4x, 8x, as far as the card goes). Returns
/// the level now and the most the card offers, or `None` when the card doesn't draw Glide.
pub fn step_msaa(cpu: &mut Cpu) -> Option<(i32, i32)> {
    let glide = cpu.host.glide.as_mut()?;
    glide.gpu.as_ref()?;
    let most = recomp_msaa::card().map_or(1, |card| card.most());
    glide.flush();
    let gpu = glide.gpu.as_mut()?;
    let wanted = recomp_msaa::next(gpu.samples, most);
    if wanted != gpu.samples {
        gpu.set_samples(wanted);
        eprintln!("anti-aliasing {wanted}x (changed in the game, the card offers {most}x)");
    }
    Some((gpu.samples, most))
}

/// The picture most recently swapped to the front, as 0xRRGGBB values, when
/// the processor draws.
pub fn front(cpu: &Cpu) -> Option<(usize, usize, &[u32])> {
    let glide = cpu.host.glide.as_ref().filter(|glide| glide.gpu.is_none())?;
    Some((glide.width, glide.height, &glide.buffers[1 - glide.back]))
}

/// Whether the picture in front has black sides on a wider canvas: a menu
/// (all 2D, no 3D) or a briefing (framed in 2D). The window then shows its
/// game columns at the window's full height, as FAKK 2 does its menus.
pub fn front_is_middle_only(cpu: &Cpu) -> bool {
    cpu.host.glide.as_ref().is_some_and(|glide| glide.front_middle_only)
}

/// The same picture as a texture, when the graphics card draws.
pub fn front_texture(cpu: &Cpu) -> Option<u32> {
    let glide = cpu.host.glide.as_ref()?;
    Some(glide.gpu.as_ref()?.texture(1 - glide.back))
}

/// The same picture read back from the graphics card, for a screenshot.
pub fn front_from_card(cpu: &Cpu) -> Option<(usize, usize, Vec<u32>)> {
    let glide = cpu.host.glide.as_ref()?;
    Some(glide.gpu.as_ref()?.read(1 - glide.back))
}

macro_rules! stubs {
    ($($bytes:literal)*) => {
        fn stub(bytes: u32) -> Option<GuestFn> {
            match bytes {
                $($bytes => Some((|cpu: &mut Cpu| cpu.finish(0, $bytes / 4)) as GuestFn),)*
                _ => None,
            }
        }
    };
}
stubs!(0 4 8 12 16 20 24 28 32 36 40 44 48 52 56 60 64);

/// A call the runtime doesn't act on yet (it did nothing before, as any
/// other function it doesn't know): with `--glide-tally`, the first few calls
/// of each are listed with their arguments, and the memory an argument that
/// looks like the game's own points at, to find what they mean.
fn unhandled(cpu: &mut Cpu, name: &'static str, arguments: u32) -> u32 {
    const LISTED: u32 = 12;
    const DUMPED: u32 = 3;
    if tally_wanted(cpu) {
        static CALLS: std::sync::Mutex<std::collections::BTreeMap<&'static str, u32>> = std::sync::Mutex::new(std::collections::BTreeMap::new());
        let calls = {
            let mut all = CALLS.lock().unwrap();
            let count = all.entry(name).or_insert(0);
            *count += 1;
            *count
        };
        if calls <= LISTED {
            let values: Vec<String> = (0..arguments).map(|index| format!("{:x}", cpu.arg(index))).collect();
            println!("glide call {name} #{calls}: {}", values.join(" "));
        }
        if calls <= DUMPED {
            for index in 0..arguments {
                let pointer = cpu.arg(index);
                if (0x0100_0000..0x3000_0000).contains(&pointer) {
                    let bytes: Vec<String> = (0..32).map(|offset| format!("{:02x}", cpu.r8(pointer + offset))).collect();
                    println!("  argument {index} points at {}", bytes.join(" "));
                }
            }
        }
    }
    0
}

fn query_hardware(cpu: &mut Cpu) -> u32 {
    const VOODOO: u32 = 0;
    let at = cpu.arg(0);
    cpu.w32(at, 1); // num_sst
    cpu.w32(at + 4, VOODOO);
    cpu.w32(at + 8, 4); // fbRam
    cpu.w32(at + 12, 2); // fbiRev
    cpu.w32(at + 16, 1); // nTexelfx
    cpu.w32(at + 20, 0); // sliDetect
    cpu.w32(at + 24, 1); // tmuRev
    cpu.w32(at + 28, 4); // tmuRam
    1
}

/// The functions `find` knows by name, as the Windows DLL spells them.
const KNOWN: &[&str] = &[
    "_grSstQueryHardware@4", "_grSstQueryBoards@4", "_grSstWinOpen@28", "_grSstWinClose@0", "_grSstScreenWidth@0", "_grSstScreenHeight@0",
    "_grLfbLock@24", "_grLfbUnlock@8", "_grBufferClear@12", "_grBufferSwap@4", "_guColorCombineFunction@4",
    "_guFogGenerateLinear@12", "_guTexAllocateMemory@60", "_guTexDownloadMipMap@12", "_guTexSource@4", "_guTexMemReset@0",
    "_guTexMemQueryAvail@4", "_grTexMinAddress@4", "_grTexMaxAddress@4", "_grTexTextureMemRequired@8", "_grTexCalcMemRequired@16",
    "_grTexDownloadMipMap@16", "_grTexDownloadTable@12", "_grTexSource@16", "_grTexFilterMode@12", "_grTexClampMode@12",
    "_grColorCombine@20", "_grAlphaCombine@20", "_grAlphaBlendFunction@16", "_grAlphaTestFunction@4", "_grAlphaTestReferenceValue@4",
    "_grChromakeyMode@4", "_grChromakeyValue@4", "_grConstantColorValue@4", "_grCullMode@4", "_grDepthBufferMode@4",
    "_grDepthBufferFunction@4", "_grDepthMask@4", "_grColorMask@8", "_grFogMode@4", "_grFogColorValue@4", "_grFogTable@4",
    "_grClipWindow@16", "_grDrawTriangle@12", "_grAADrawTriangle@24", "_grDrawPolygonVertexList@8",
    "_grDrawPlanarPolygonVertexList@8", "_grAADrawPolygonVertexList@8", "_grDrawPolygon@12", "_grDrawPlanarPolygon@12",
    "_grAADrawPolygon@12", "_grTexDownloadMipMapLevel@32", "_grTexDownloadMipMapLevelPartial@40", "_grTexDownloadTablePartial@20",
    "_grTexMultibase@8", "_grTexMultibaseAddress@20", "_grTexNCCTable@8", "_ConvertAndDownloadRLE@64",
    "_grLfbReadRegion@28", "_grLfbWriteRegion@32", "_grRenderBuffer@4", "_grDrawLine@8", "_grDitherMode@4", "_grTexCombine@28",
];

/// A Glide function by a name in any case. DOS programs name them in upper
/// case, such as `_GRDRAWTRIANGLE@12`, as the DOS overlay `GLIDE2X.OVL` does.
pub fn find_ignoring_case(name: &str) -> Option<GuestFn> {
    let spelled = KNOWN.iter().find(|known| known.eq_ignore_ascii_case(name)).copied().unwrap_or(name);
    find(spelled)
}

pub fn find(name: &str) -> Option<GuestFn> {
    let known = super::table! { name;
        "_grSstQueryHardware@4" 1 |cpu| { query_hardware(cpu) }
        "_grSstQueryBoards@4" 1 |cpu| { let at = cpu.arg(0); cpu.w32(at, 1); 1 }
        "_grSstWinOpen@28" 7 |cpu| { window_open(cpu) }
        "_grSstWinClose@0" 0 |cpu| { window_close(cpu) }
        "_grSstScreenWidth@0" 0 |_cpu| { WIDTH as u32 }
        "_grSstScreenHeight@0" 0 |_cpu| { HEIGHT as u32 }
        "_grLfbLock@24" 6 |cpu| { lfb_lock(cpu) }
        "_grLfbUnlock@8" 2 |cpu| { lfb_unlock(cpu) }
        "_grBufferClear@12" 3 |cpu| { buffer_clear(cpu) }
        "_grBufferSwap@4" 1 |cpu| { buffer_swap(cpu) }
        "_guColorCombineFunction@4" 1 |cpu| { color_combine_preset(cpu) }
        "_guFogGenerateLinear@12" 3 |cpu| { generate_fog(cpu) }
        "_guTexAllocateMemory@60" 15 |cpu| { managed_allocate(cpu) }
        "_guTexDownloadMipMap@12" 3 |cpu| { managed_download(cpu) }
        "_guTexSource@4" 1 |cpu| { managed_source(cpu) }
        "_guTexMemReset@0" 0 |cpu| { with_state(cpu, |state| state.managed.clear()) }
        "_guTexMemQueryAvail@4" 1 |_cpu| { TEXTURE_MEMORY }
        "_grTexMinAddress@4" 1 |_cpu| { 0 }
        "_grTexMaxAddress@4" 1 |_cpu| { TEXTURE_MEMORY }
        "_grTexTextureMemRequired@8" 2 |cpu| {
            let info = cpu.arg(1);
            raster::memory_required(cpu.r32(info), cpu.r32(info + 4), cpu.r32(info + 8), cpu.r32(info + 12))
        }
        "_grTexCalcMemRequired@16" 4 |cpu| { raster::memory_required(cpu.arg(0), cpu.arg(1), cpu.arg(2), cpu.arg(3)) }
        "_grTexDownloadMipMap@16" 4 |cpu| { texture_download(cpu) }
        "_grTexDownloadTable@12" 3 |cpu| { palette_download(cpu) }
        "_grTexSource@16" 4 |cpu| { let start = cpu.arg(1); with_state(cpu, |state| { state.source = Some(start); raster::refresh_palette(state, start) }) }
        "_grTexFilterMode@12" 3 |cpu| { let filter = raster::Filter::new(cpu.arg(1), cpu.arg(2)); with_state(cpu, |state| state.filter = filter) }
        "_grTexClampMode@12" 3 |cpu| { let clamp = [cpu.arg(1) != 0, cpu.arg(2) != 0]; with_state(cpu, |state| state.clamp = clamp) }
        "_grColorCombine@20" 5 |cpu| { let unit = combine_arguments(cpu); pipeline_mode(cpu, |state| (state.blend, unit.invert)); with_state(cpu, |state| state.color = unit) }
        "_grAlphaCombine@20" 5 |cpu| { let unit = combine_arguments(cpu); with_state(cpu, |state| state.alpha = unit) }
        "_grAlphaBlendFunction@16" 4 |cpu| { let (blend, alpha_blend) = ([cpu.arg(0), cpu.arg(1)], [cpu.arg(2), cpu.arg(3)]); pipeline_mode(cpu, |state| (blend, state.color.invert)); with_state(cpu, |state| { state.blend = blend; state.alpha_blend = alpha_blend }) }
        "_grAlphaTestFunction@4" 1 |cpu| { let function = cpu.arg(0); with_state(cpu, |state| state.alpha_test = function) }
        "_grAlphaTestReferenceValue@4" 1 |cpu| { let value = (cpu.arg(0) & 255) as f32; with_state(cpu, |state| state.alpha_reference = value) }
        "_grChromakeyMode@4" 1 |cpu| { let on = cpu.arg(0) != 0; with_state(cpu, |state| state.chroma = on) }
        "_grChromakeyValue@4" 1 |cpu| { let value = cpu.arg(0); with_state(cpu, |state| state.chroma_value = value) }
        "_grConstantColorValue@4" 1 |cpu| { let value = cpu.arg(0); with_state(cpu, |state| state.constant = value) }
        "_grCullMode@4" 1 |cpu| { let mode = cpu.arg(0); with_state(cpu, |state| state.cull = mode) }
        "_grDepthBufferMode@4" 1 |cpu| { let mode = cpu.arg(0); with_state(cpu, |state| state.depth_mode = mode) }
        "_grDepthBufferFunction@4" 1 |cpu| { let function = cpu.arg(0); with_state(cpu, |state| state.depth_function = function) }
        "_grDepthMask@4" 1 |cpu| { let on = cpu.arg(0) != 0; with_state(cpu, |state| state.depth_write = on) }
        "_grColorMask@8" 2 |cpu| { let (on, alpha) = (cpu.arg(0) != 0, cpu.arg(1) != 0); with_state(cpu, |state| { state.color_write = on; state.alpha_write = alpha }) }
        "_grFogMode@4" 1 |cpu| { let mode = cpu.arg(0); with_state(cpu, |state| state.fog_mode = mode) }
        "_grFogColorValue@4" 1 |cpu| { let value = cpu.arg(0); with_state(cpu, |state| state.fog_color = value) }
        "_grFogTable@4" 1 |cpu| { fog_table(cpu) }
        "_grClipWindow@16" 4 |cpu| { clip_window(cpu) }
        "_grDrawTriangle@12" 3 |cpu| { draw_triangle(cpu) }
        "_grAADrawTriangle@24" 6 |cpu| { draw_triangle(cpu) }
        "_grDrawPolygonVertexList@8" 2 |cpu| { draw_vertex_list(cpu) }
        "_grDrawPlanarPolygonVertexList@8" 2 |cpu| { draw_vertex_list(cpu) }
        "_grAADrawPolygonVertexList@8" 2 |cpu| { draw_vertex_list(cpu) }
        "_grDrawPolygon@12" 3 |cpu| { draw_indexed(cpu) }
        "_grDrawPlanarPolygon@12" 3 |cpu| { draw_indexed(cpu) }
        "_grAADrawPolygon@12" 3 |cpu| { draw_indexed(cpu) }
        "_grTexDownloadMipMapLevel@32" 8 |cpu| { unhandled(cpu, "grTexDownloadMipMapLevel", 8) }
        "_grTexDownloadMipMapLevelPartial@40" 10 |cpu| { unhandled(cpu, "grTexDownloadMipMapLevelPartial", 10) }
        "_grTexDownloadTablePartial@20" 5 |cpu| { unhandled(cpu, "grTexDownloadTablePartial", 5) }
        "_grTexMultibase@8" 2 |cpu| { unhandled(cpu, "grTexMultibase", 2) }
        "_grTexMultibaseAddress@20" 5 |cpu| { unhandled(cpu, "grTexMultibaseAddress", 5) }
        "_grTexNCCTable@8" 2 |cpu| { unhandled(cpu, "grTexNCCTable", 2) }
        "_ConvertAndDownloadRLE@64" 16 |cpu| { unhandled(cpu, "ConvertAndDownloadRLE", 16) }
        "_grLfbReadRegion@28" 7 |cpu| { lfb_read_region(cpu) }
        "_grLfbWriteRegion@32" 8 |cpu| { lfb_write_region(cpu) }
        "_grRenderBuffer@4" 1 |cpu| { render_buffer(cpu) }
        "_grDrawLine@8" 2 |cpu| { draw_line(cpu) }
        "_grDitherMode@4" 1 |cpu| { unhandled(cpu, "grDitherMode", 1) }
        "_grTexCombine@28" 7 |cpu| { unhandled(cpu, "grTexCombine", 7) }
    };
    let ignored = IGNORED.iter().find(|(ignored, _)| ignored.eq_ignore_ascii_case(name));
    let not_needed = NOT_NEEDED.iter().find(|(skipped, _)| skipped.eq_ignore_ascii_case(name));
    if let Some(&(ignored, what)) = ignored {
        surface::reached_named("glide", ignored, Status::Ignored(what));
    } else if let Some(&(skipped, why)) = not_needed {
        surface::reached_named("glide", skipped, Status::NotNeeded(why));
    } else if known.is_some() {
        surface::reached_named("glide", name, Status::Implemented);
    }
    known.or_else(|| {
        let (_, bytes) = name.rsplit_once('@')?;
        let function = stub(bytes.parse().ok()?)?;
        if ignored.is_none() && not_needed.is_none() {
            // Answered 0 and nothing done, as a function the runtime doesn't know.
            surface::reached_named("glide", name, Status::Missing);
        }
        Some(function)
    })
}

/// Glide functions with nothing to do on a modern host, and why.
const NOT_NEEDED: &[(&str, &str)] = &[
    ("_grGlideInit@0", "there is no driver to start"),
    ("_grGlideShutdown@0", "there is no driver to shut down; `grSstWinClose` closes the window"),
    ("_grSstSelect@4", "there is one board, the window's"),
    ("_grSstControl@4", "the window is always shown; nothing to switch"),
    ("_grGammaCorrectionValue@4", "called once at start; the Gamma Correction slider works through the game's own palettes and calls nothing"),
    ("_grTexCombine@28", "called once at start: the texture unit passes its texture through, as the renderer does"),
];

/// Glide functions the runtime answers without their effect: each is a
/// settings option or a quality the game offers, to look at one by one.
const IGNORED: &[(&str, &str)] = &[
    ("_grSstOrigin@4", "the origin is taken as the upper left, as the game sets it"),
    ("_grTexLodBiasValue@8", "the level-of-detail bias isn't applied"),
    ("_grTexMipMapMode@12", "the mip-map mode isn't read; the renderer picks a level itself"),
    ("_grTexDownloadMipMapLevel@32", "not acted on; --glide-tally lists its calls"),
    ("_grTexDownloadMipMapLevelPartial@40", "not acted on; --glide-tally lists its calls"),
    ("_grTexDownloadTablePartial@20", "not acted on; --glide-tally lists its calls"),
    ("_grTexMultibase@8", "not acted on; --glide-tally lists its calls"),
    ("_grTexMultibaseAddress@20", "not acted on; --glide-tally lists its calls"),
    ("_grTexNCCTable@8", "not acted on; --glide-tally lists its calls"),
    ("_ConvertAndDownloadRLE@64", "Westwood's own call, not acted on; --glide-tally lists its calls"),
    ("_grDitherMode@4", "not acted on: no dithering"),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_corner_just_short_of_the_screens_edge_moves_to_it() {
        let corner = |x: f32, y: f32| Vertex { x, y, r: 0.0, g: 0.0, b: 0.0, a: 0.0, oow: 1.0, sow: 0.0, tow: 0.0 };
        let moved = reach_the_last_pixel([corner(541.5, 87.0), corner(639.0, 87.0), corner(100.0, 478.8125)], 640.0);
        assert_eq!(moved.map(|v| (v.x, v.y)), [(541.5, 87.0), (640.0, 87.0), (100.0, 480.0)]);
        // Anything further in stays, and a full-screen quad's own edges too.
        let kept = reach_the_last_pixel([corner(0.0, 0.0), corner(640.0, 0.0), corner(637.5, 477.9)], 640.0);
        assert_eq!(kept.map(|v| (v.x, v.y)), [(0.0, 0.0), (640.0, 0.0), (637.5, 477.9)]);
    }

    /// The fade before another level (Lands of Lore II, 2026-12-23): full screens, one
    /// after the other, and no swap.
    #[test]
    fn drawing_without_a_swap_does_not_pile_up() {
        let corner = |x: f32, y: f32| Vertex { x, y, r: 0.0, g: 0.0, b: 0.0, a: 0.0, oow: 1.0, sow: 0.0, tow: 0.0 };
        let half = [corner(0.0, 0.0), corner(640.0, 0.0), corner(0.0, 480.0)];
        let mut unshown = Unshown::default();
        let drawn: Vec<usize> = (1..=200).filter(|_| unshown.add(&half)).collect();
        assert_eq!(drawn, [64, 128, 192]);
        // Frames that are shown never get there, however many there are.
        let mut unshown = Unshown::default();
        for _ in 0..100 {
            assert!((0..20).all(|_| !unshown.add(&half)));
            unshown.swapped();
        }
    }

    /// Turning hardware acceleration off in the game's menu calls `grSstWinClose`
    /// (the DOS overlay spells it in capitals) and `grGlideShutdown`. Closing Glide
    /// was a silent no-op once, and the window stayed black with the software
    /// renderer drawing behind it (user, 2026-12-21).
    #[test]
    fn a_kept_region_covers_its_pixels_at_any_size() {
        use super::covering_area;
        // 1080 high: 2.25 buffer pixels to a game pixel.
        assert_eq!(covering_area([10, 10, 20, 21], [2.25; 2], [0, 1440, 1080]), [22, 22, 46, 48]);
        // Beside a margin, and cut at the right and bottom edges.
        assert_eq!(covering_area([630, 470, 20, 21], [3.0; 2], [320, 2560, 1440]), [2210, 1410, 60, 30]);
        assert_eq!(covering_area([630, 470, 20, 21], [3.0; 2], [0, 1920, 1440]), [1890, 1410, 30, 30]);
        // Other pixels across than down: 3.6 and 3.
        assert_eq!(covering_area([10, 10, 20, 20], [3.6, 3.0], [0, 2304, 1440]), [36, 30, 72, 60]);
    }

    /// Frames that take time to draw and are now and then a little late still come at 60 a
    /// second, and none is hurried after a pause.
    #[test]
    fn a_swap_waits_from_refresh_to_refresh() {
        use super::{refresh_for, VOODOO_REFRESH};
        let start = std::time::Instant::now();
        let millis = std::time::Duration::from_millis;
        let mut refresh = start;
        for frame in 1..=60 {
            // Swapped after 2 ms of drawing, every tenth after 18 ms.
            let now = refresh + millis(if frame % 10 == 0 { 18 } else { 2 });
            refresh = refresh_for(refresh, now, 1);
        }
        assert_eq!(refresh - start, VOODOO_REFRESH * 60);
        assert_eq!(refresh_for(start, start + millis(2), 2), start + VOODOO_REFRESH * 2);
        let late = start + millis(500);
        assert_eq!(refresh_for(start, late, 1), late);
    }

    #[test]
    fn the_logs_timings_are_milliseconds_a_frame() {
        assert_eq!(
            super::timings_line(5.0, 200, [1.0, 0.5, 0.25, 2.0]),
            "40.0 frames a second, 25.0 ms each: 3D 5.0, 2D and reading back 2.5, showing 1.2, asleep 10.0, the game and the rest 6.2"
        );
    }

    /// The game gives the placeholder back as it came, also from a corner, and no
    /// pixel of it may read as "not written".
    #[test]
    fn a_placeholder_is_told_from_a_picture() {
        use super::{placeholder, pointer_sized, region_pixels, through_combine, UNWRITTEN};
        // The hand, the hand in two corners, a green shard (Log 58), the most the game keeps.
        for region in [[320, 240, 20, 21], [630, 470, 20, 21], [0, 0, 20, 21], [363, 156, 49, 58], [300, 200, 128, 128]] {
            assert!(pointer_sized(region));
            let given = region_pixels(&placeholder(region), region);
            assert!(!given.contains(&UNWRITTEN));
            let back: Vec<u16> = given.iter().map(|&pixel| through_combine(pixel, false)).collect();
            assert_eq!(back, given);
            // Nothing a game would draw: hardly two pixels are alike.
            let mut colours = given.clone();
            colours.sort();
            colours.dedup();
            assert!(colours.len() * 10 >= given.len() * 9, "{} of {}", colours.len(), given.len());
        }
        // One pixel, a whole picture (a screenshot) and nothing at all are read for real.
        for region in [[320, 240, 1, 1], [0, 0, 640, 480], [320, 240, 0, 21]] {
            assert!(!pointer_sized(region));
        }
    }

    #[test]
    fn a_regions_pixels_are_cut_at_the_pictures_edge() {
        use super::{region_pixels, HEIGHT, WIDTH};
        let mut flat = vec![0; WIDTH * HEIGHT];
        flat[479 * WIDTH + 638] = 7;
        flat[479 * WIDTH + 639] = 8;
        assert_eq!(region_pixels(&flat, [638, 479, 20, 21]), [7, 8]);
    }

    #[test]
    fn closing_glide_is_known_in_any_case() {
        assert!(KNOWN.iter().any(|known| known.eq_ignore_ascii_case("_GRSSTWINCLOSE@0")));
        assert!(NOT_NEEDED.iter().any(|(name, _)| name.eq_ignore_ascii_case("_GRGLIDESHUTDOWN@0")));
        assert!(!IGNORED.iter().any(|(name, _)| name.eq_ignore_ascii_case("_GRSSTWINCLOSE@0")));
    }

    #[test]
    fn a_line_is_drawn_one_game_pixel_wide() {
        let end = |x: f32, y: f32| Vertex { x, y, r: 1.0, g: 2.0, b: 3.0, a: 4.0, oow: 1.0, sow: 0.0, tow: 0.0 };
        // Along x: half a pixel up and down at both ends, colours kept.
        let quad = line_quad(end(10.0, 20.0), end(50.0, 20.0));
        assert_eq!(quad.map(|v| (v.x, v.y)), [(10.0, 20.5), (50.0, 20.5), (50.0, 19.5), (10.0, 19.5)]);
        assert!(quad.iter().all(|v| (v.r, v.g, v.b, v.a) == (1.0, 2.0, 3.0, 4.0)));
        // Not a sliver, so the world's sliver cull can't take it away.
        assert!(!is_sliver(&[quad[0], quad[1], quad[2]]));
        // No length: a one-pixel square.
        let dot = line_quad(end(5.0, 5.0), end(5.0, 5.0));
        assert_eq!(dot.map(|v| (v.x, v.y)), [(5.0, 5.5), (5.0, 5.5), (5.0, 4.5), (5.0, 4.5)]);
    }

    #[test]
    fn a_triangle_narrower_than_half_a_game_pixel_is_a_sliver() {
        let corner = |x: f32, y: f32| Vertex { x, y, r: 0.0, g: 0.0, b: 0.0, a: 0.0, oow: 1.0, sow: 0.0, tow: 0.0 };
        // A wall on end: 300 high, 0.2 wide.
        assert!(is_sliver(&[corner(100.0, 50.0), corner(100.2, 350.0), corner(100.0, 350.0)]));
        // Flat to a line: zero area.
        assert!(is_sliver(&[corner(10.0, 10.0), corner(20.0, 10.0), corner(30.0, 10.0)]));
        // A thin floor strip, one pixel high, is not.
        assert!(!is_sliver(&[corner(0.0, 400.0), corner(600.0, 400.0), corner(600.0, 401.0)]));
        // Nor an ordinary triangle; a point (all corners equal) is left to the card.
        assert!(!is_sliver(&[corner(10.0, 10.0), corner(60.0, 10.0), corner(10.0, 60.0)]));
        assert!(!is_sliver(&[corner(5.0, 5.0), corner(5.0, 5.0), corner(5.0, 5.0)]));
    }

    #[test]
    fn the_games_full_clip_takes_the_whole_canvas() {
        // The literal 0, 0, 640, 480 after each smaller window: the whole canvas, at 4:3
        // exactly as before.
        assert_eq!(wide_clip([0, 0, 640, 480], 640, Side::Middle), [0, 0, 640, 480]);
        assert_eq!(wide_clip([0, 0, 640, 480], 712, Side::Middle), [0, 0, 712, 480]);
        // A smaller window moves with what is drawn in it, also one that starts beside the
        // game's columns, and is cut at the canvas's edges.
        assert_eq!(wide_clip([10, 20, 300, 200], 640, Side::Middle), [10, 20, 300, 200]);
        assert_eq!(wide_clip([10, 20, 300, 200], 712, Side::Middle), [46, 20, 336, 200]);
        assert_eq!(wide_clip([-36, 0, 676, 480], 712, Side::Middle), [0, 0, 712, 480]);
        assert_eq!(wide_clip([-20, -5, 2000, 600], 712, Side::Middle), [16, 0, 712, 480]);
        // And to the side what is drawn in it goes to; no limit stays none.
        assert_eq!(wide_clip([550, 20, 640, 200], 712, Side::Right), [622, 20, 712, 200]);
        assert_eq!(wide_clip([0, 20, 40, 200], 712, Side::Left), [0, 20, 40, 200]);
        assert_eq!(wide_clip([0, 0, 640, 480], 712, Side::Right), [0, 0, 712, 480]);
    }

    #[test]
    fn the_worlds_last_column_is_the_wide_views() {
        let corner = |x: f32| Vertex { x, y: 100.0, r: 0.0, g: 0.0, b: 0.0, a: 0.0, oow: 1.0, sow: 0.0, tow: 0.0 };
        let xs = |right: f32| reach_the_last_pixel([corner(639.0), corner(675.0), corner(-36.0)], right).map(|v| v.x);
        assert_eq!(xs(676.0), [639.0, 676.0, -36.0]);
        assert_eq!(xs(640.0), [640.0, 675.0, -36.0]);
    }

    #[test]
    fn the_games_columns_are_in_the_middle_of_the_picture() {
        // 4:3: all of it. 16:9 in 2560x1440: 640 of 854 columns.
        assert_eq!(margin_pixels(1920, 1920.0 / 640.0), 0);
        assert_eq!(margin_pixels(1280, 1280.0 / 640.0), 0);
        assert!(margin_pixels(2560, 2560.0 / 854.0).abs_diff(320) <= 1);
    }

    #[test]
    fn a_briefings_frame_frames_the_screen_and_a_hud_does_not() {
        let mut pixels = vec![UNWRITTEN; WIDTH * HEIGHT];
        // A briefing's frame: both edge columns, top to bottom, a window inside.
        for row in pixels.chunks_mut(WIDTH) {
            row[..20].fill(0x1234);
            row[WIDTH - 20..].fill(0x1234);
        }
        assert!(frames_the_screen(&pixels));
        // A mission's HUD: panels in the corners and a bar along the bottom,
        // a few pixels in from the edges.
        let mut hud = vec![UNWRITTEN; WIDTH * HEIGHT];
        for (y, row) in hud.chunks_mut(WIDTH).enumerate() {
            if y < 70 || y > 410 {
                row[5..150].fill(0x1234);
                row[WIDTH - 150..WIDTH - 5].fill(0x1234);
            }
        }
        assert!(!frames_the_screen(&hud));
        // Nothing written: no frame.
        assert!(!frames_the_screen(&vec![UNWRITTEN; WIDTH * HEIGHT]));
    }

    #[test]
    fn mip_level_as_a_voodoo() {
        use super::super::glide_raster::voodoo_lod;
        let at = [(0.0, 0.0), (100.0, 0.0), (0.0, 100.0)];
        // One texel a pixel: the largest level.
        assert_eq!(voodoo_lod(at, [(0.0, 0.0), (100.0, 0.0), (0.0, 100.0)]), 0);
        // Four texels a pixel both ways: level 2.
        assert_eq!(voodoo_lod(at, [(0.0, 0.0), (400.0, 0.0), (0.0, 400.0)]), 2);
        // Slanted ground, squeezed 8 times one way only: the steeper way
        // counts, as on the card, so it blurs (level 3, not the area's 1.5).
        assert_eq!(voodoo_lod(at, [(0.0, 0.0), (100.0, 0.0), (0.0, 800.0)]), 3);
    }

    #[test]
    fn pixel_pipeline_blending() {
        // Copy, add, and multiply by the source (Extreme Assault's shadows).
        assert_eq!(blend_pixel(0x804020, 0x102030, [4, 0]), 0x804020);
        assert_eq!(blend_pixel(0x804020, 0x102030, [4, 4]), 0x906050);
        assert_eq!(blend_pixel(0x808080, 0xff4000, [0, 15]), 0x802000);
        // The inverted source of a shadow darkens by its own value.
        let mut state = State::default();
        state.color.invert = true;
        assert_eq!(through_combine(0x0000, state.color.invert), 0xffff);
        assert_eq!(through_combine(UNWRITTEN, state.color.invert), UNWRITTEN);
    }

    /// The cockpit frame's shadow, multiplied over text written just before
    /// it, must blend over the text, not replace it (the briefing's tip box
    /// lost its left part under the shadow).
    #[test]
    fn pipeline_overlapping_writes_are_taken_in_first() {
        let mut memory = vec![UNWRITTEN; LFB_STRIDE * HEIGHT];
        let mut pipeline = Pipeline::new(([4, 4], false));
        // Text, added, at (10, 5).
        memory[5 * LFB_STRIDE + 10] = 0xffff;
        let (changed, overlaps) = pipeline.changes(&memory);
        assert_eq!((changed.len(), overlaps), (1, false));
        pipeline.note(&changed);
        // The shadow mode: a write elsewhere doesn't overlap...
        pipeline.modes.push(([0, 15], true));
        pipeline.current = 1;
        memory[6 * LFB_STRIDE + 10] = 0x1234;
        assert_eq!(pipeline.changes(&memory), (vec![(6 * WIDTH + 10, 0x1234)], false));
        // ...but one over the waiting text does.
        memory[5 * LFB_STRIDE + 10] = 0x4321;
        assert!(pipeline.changes(&memory).1);
        // Once taken in, nothing waits, so it no longer overlaps.
        pipeline.taken_in();
        assert!(!pipeline.changes(&memory).1);
    }
}
