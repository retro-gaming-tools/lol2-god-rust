//! The launcher's look, after the game's own menus: grained red-brown leather, headings in
//! green, rows in gold. Around it a heavy moulded frame of the menus' gold with a stud on each
//! corner; its curls, as in the game, were too ornate (user, 2026-12-23). All of it is computed
//! here; nothing is read or copied from the game.
//!
//! Readable first: text stands on dark panels that let only a trace of the grain through, with
//! a shadow, and the tests hold every text to a contrast (WCAG 2: 7:1, and 4.5:1 for what is
//! greyed out). Nothing is told by colour alone, since red and green look alike to some
//! players: the chosen row also has an arrow and a bright rim, the folder's state a tick or an
//! exclamation mark.

use super::*;

pub(super) type Colour = (u8, u8, u8);

/// The leather's own colour, before its grain.
pub(super) const LEATHER: Colour = (106, 44, 34);
/// The panels under text, and the chosen one.
pub(super) const PANEL: Colour = (30, 9, 10);
pub(super) const SELECTED: Colour = (92, 18, 20);
/// How much of a panel covers the leather: the rest lets the grain show faintly.
const COVER: f32 = 0.88;
/// The gold of the frame and of the chosen row's rim, and the bronze of the others' rims.
pub(super) const GOLD: Colour = (224, 172, 72);
const GOLD_LIGHT: Colour = (255, 226, 140);
const GOLD_DARK: Colour = (112, 66, 22);
/// The frame's groove, and its sides away from the light.
const GOLD_DEEP: Colour = (44, 22, 10);
pub(super) const BRONZE: Colour = (150, 102, 48);
/// Rows' names in the menus' gold, their values lighter.
pub(super) const TEXT: Colour = (244, 208, 112);
pub(super) const VALUE: Colour = (255, 240, 204);
/// The menus' green, for the title and what is well.
pub(super) const GOOD: Colour = (138, 240, 128);
pub(super) const BAD: Colour = (255, 182, 146);
/// Hints, and what can't be chosen.
pub(super) const DIM: Colour = (190, 168, 146);
/// Outside the frame, and its shadow on the leather.
const BLACK: Colour = (8, 3, 3);
/// Every text's shadow.
pub(super) const SHADOW: Colour = (10, 2, 2);

/// The backdrop's pixels to a unit of the launcher's screen: 1280x960, the size of the largest
/// window the launcher opens with.
const DENSITY: usize = 4;
const ACROSS: usize = WIDTH as usize * DENSITY;
const DOWN: usize = HEIGHT as usize * DENSITY;

/// The frame's bar in cross-section, as distances from the screen's edge and heights: a black
/// gap, a bevel up to a broad ridge, a groove, an inner lip, and down to the leather.
const PROFILE: [(f32, f32); 9] =
    [(0.0, 0.0), (GAP, 0.0), (1.2, 1.0), (2.0, 1.15), (2.5, 0.45), (3.0, 0.45), (3.4, 0.95), (3.8, 0.95), (BAR, 0.0)];
const GAP: f32 = 0.4;
/// Where the bar ends, from the screen's edge.
const BAR: f32 = 4.4;
/// The side of the block on each corner.
pub(super) const CORNER: f32 = 8.5;
/// How far the bar's shadow falls on the leather: away from the light, and towards it.
const SHADOWS: (f32, f32) = (4.5, 1.8);

fn mix(from: Colour, to: Colour, by: f32) -> Colour {
    let by = by.clamp(0.0, 1.0);
    let step = |a: u8, b: u8| (a as f32 + (b as f32 - a as f32) * by).round() as u8;
    (step(from.0, to.0), step(from.1, to.1), step(from.2, to.2))
}

/// A fixed random value from 0 to 1 for a place on a grid, so the leather is always the same.
fn grain_at(x: i32, y: i32, layer: u32) -> f32 {
    let mut hash = (x as u32).wrapping_mul(0x9e37_79b1) ^ (y as u32).wrapping_mul(0x85eb_ca77) ^ layer.wrapping_mul(0xc2b2_ae3d);
    hash = (hash ^ (hash >> 15)).wrapping_mul(0x2c1b_3c6d);
    hash = (hash ^ (hash >> 12)).wrapping_mul(0x297a_2d39);
    ((hash ^ (hash >> 15)) & 0xffff) as f32 / 65535.0
}

/// Smooth noise from 0 to 1, with bumps about `cell` pixels wide.
fn noise(x: f32, y: f32, cell: f32, layer: u32) -> f32 {
    let (x, y) = (x / cell, y / cell);
    let (left, top) = (x.floor(), y.floor());
    let ease = |t: f32| t * t * (3.0 - 2.0 * t);
    let (across, down) = (ease(x - left), ease(y - top));
    let at = |dx: i32, dy: i32| grain_at(left as i32 + dx, top as i32 + dy, layer);
    let upper = at(0, 0) + (at(1, 0) - at(0, 0)) * across;
    let lower = at(0, 1) + (at(1, 1) - at(0, 1)) * across;
    upper + (lower - upper) * down
}

/// The leather: a height for each pixel, lit from the top left, with slow light and dark
/// patches and a little darker towards the edges.
fn leather() -> Vec<Colour> {
    let mut heights = Vec::with_capacity(ACROSS * DOWN);
    for y in 0..DOWN {
        for x in 0..ACROSS {
            let (x, y) = (x as f32, y as f32);
            heights.push(noise(x, y, 8.0, 1) + noise(x + y * 0.5, y - x * 0.5, 5.0, 2) * 0.8);
        }
    }
    let mut pixels = Vec::with_capacity(ACROSS * DOWN);
    for y in 0..DOWN {
        for x in 0..ACROSS {
            let here = heights[y * ACROSS + x];
            let beyond = heights[(y + 2).min(DOWN - 1) * ACROSS + (x + 2).min(ACROSS - 1)];
            let relief = ((here - beyond) * 0.42).clamp(-0.32, 0.32);
            let patch = (noise(x as f32, y as f32, 150.0, 3) - 0.5) * 0.18;
            let (from_middle_x, from_middle_y) = (x as f32 / ACROSS as f32 - 0.5, y as f32 / DOWN as f32 - 0.5);
            let edge = (from_middle_x * from_middle_x + from_middle_y * from_middle_y) * 0.55;
            let light = 1.0 + relief + patch - edge;
            let step = |c: u8| (c as f32 * light).clamp(0.0, 255.0) as u8;
            pixels.push((step(LEATHER.0), step(LEATHER.1), step(LEATHER.2)));
        }
    }
    pixels
}

/// The bar's height at a distance from the screen's edge.
fn bar_height(distance: f32) -> f32 {
    PROFILE
        .windows(2)
        .find(|pair| distance <= pair[1].0)
        .map_or(0.0, |pair| pair[0].1 + (pair[1].1 - pair[0].1) * (distance - pair[0].0) / (pair[1].0 - pair[0].0))
}

/// The frame's height at a place, given its distances from the two nearest edges. The bars meet
/// under a block with a sunken field and a four-sided stud in it.
fn frame_height(from_side: f32, from_top: f32) -> f32 {
    const FIELD: f32 = 2.6;
    const STUD: f32 = 2.15;
    let (nearest, farthest) = (from_side.min(from_top), from_side.max(from_top));
    let inside = nearest.min(CORNER - farthest);
    if inside <= 0.0 {
        return bar_height(nearest.max(0.0));
    }
    let from_middle = (from_side - CORNER / 2.0).abs().max((from_top - CORNER / 2.0).abs());
    if from_middle < FIELD {
        1.0 + (STUD - from_middle).max(0.0) * 0.62
    } else {
        ((inside - 0.3) / 0.7).clamp(0.0, 1.0) * 1.6
    }
}

/// Whether a place is on the frame's gold.
fn on_frame(from_side: f32, from_top: f32) -> bool {
    let (nearest, farthest) = (from_side.min(from_top), from_side.max(from_top));
    (nearest > GAP && nearest < BAR) || (nearest > 0.3 && farthest < CORNER - 0.3)
}

/// The frame's gold at a place, lit from the top left, and darker down in the groove.
fn gold_at(x: f32, y: f32) -> Colour {
    const STEP: f32 = 0.5 / DENSITY as f32;
    let height = |x: f32, y: f32| frame_height(x.min(WIDTH - x), y.min(HEIGHT - y));
    let across = (height(x + STEP, y) - height(x - STEP, y)) / (2.0 * STEP);
    let down = (height(x, y + STEP) - height(x, y - STEP)) / (2.0 * STEP);
    let lit = (across * 0.5 + down * 0.62 + 0.6) / (across * across + down * down + 1.0).sqrt();
    let light = 0.06 + lit * 0.92 - (0.6 - height(x, y)).max(0.0) * 0.5;
    const PLAIN: f32 = 0.625;
    if light < 0.0 {
        mix(GOLD_DARK, GOLD_DEEP, light * -2.0)
    } else if light < PLAIN {
        mix(GOLD_DARK, GOLD, light / PLAIN)
    } else {
        mix(GOLD, GOLD_LIGHT, (light - PLAIN) / (1.0 - PLAIN))
    }
}

/// How much the frame's shadow darkens the leather at a place: longer at the top and left,
/// where the light comes from behind the bar.
fn shadow_at(x: f32, y: f32) -> f32 {
    [(x, SHADOWS.0), (y, SHADOWS.0), (WIDTH - x, SHADOWS.1), (HEIGHT - y, SHADOWS.1)]
        .map(|(distance, reach)| (1.0 - (distance - BAR).max(0.0) / reach).max(0.0))
        .into_iter()
        .fold(0.0, f32::max)
        .powf(1.5)
        * 0.78
}

/// The whole backdrop as RGBA bytes: the leather in its frame.
fn backdrop() -> Vec<u8> {
    let mut bytes = Vec::with_capacity(ACROSS * DOWN * 4);
    for (index, leather) in leather().into_iter().enumerate() {
        let (x, y) = (((index % ACROSS) as f32 + 0.5) / DENSITY as f32, ((index / ACROSS) as f32 + 0.5) / DENSITY as f32);
        let (from_side, from_top) = (x.min(WIDTH - x), y.min(HEIGHT - y));
        let nearest = from_side.min(from_top);
        let colour = if nearest >= CORNER.max(BAR + SHADOWS.0) {
            leather
        } else if on_frame(from_side, from_top) {
            gold_at(x, y)
        } else if nearest <= GAP {
            BLACK
        } else {
            mix(leather, BLACK, shadow_at(x, y))
        };
        bytes.extend([colour.0, colour.1, colour.2, 255]);
    }
    bytes
}

/// The backdrop as a texture of the renderer, or null, and then the screen is plain leather.
pub(super) unsafe fn backdrop_texture(library: Pointer, renderer: Pointer) -> Pointer {
    let create: unsafe extern "C" fn(Pointer, u32, c_int, c_int, c_int) -> Pointer = symbol(library, "SDL_CreateTexture");
    let update: unsafe extern "C" fn(Pointer, *const c_void, *const c_void, c_int) -> bool = symbol(library, "SDL_UpdateTexture");
    let texture = create(renderer, PIXELFORMAT_RGBA32, 0, ACROSS as c_int, DOWN as c_int);
    if !texture.is_null() {
        let pixels = backdrop();
        update(texture, std::ptr::null(), pixels.as_ptr() as *const c_void, (ACROSS * 4) as c_int);
    }
    texture
}

const TICK: [u8; 8] = [0x00, 0x01, 0x03, 0x86, 0xcc, 0x78, 0x30, 0x00];
const EXCLAMATION: [u8; 8] = [0x18, 0x18, 0x18, 0x18, 0x18, 0x00, 0x18, 0x18];

impl Sdl {
    /// The leather and its frame, under everything else.
    pub(super) fn draw_backdrop(&self) {
        self.color(LEATHER);
        unsafe {
            (self.clear)(self.renderer);
            if !self.backdrop.is_null() {
                (self.draw_texture)(self.renderer, self.backdrop, std::ptr::null(), std::ptr::null());
            }
        }
    }

    /// A dark panel with a rim and its corners off, the leather's grain faint under it.
    pub(super) fn panel(&self, [x, y, w, h]: [f32; 4], fill: Colour, rim: Colour) {
        unsafe {
            (self.set_color)(self.renderer, fill.0, fill.1, fill.2, (COVER * 255.0) as u8);
            (self.fill_rect)(self.renderer, [x + 1.0, y + 1.0, w - 2.0, h - 2.0].as_ptr());
        }
        for side in [[x + 1.0, y, w - 2.0, 1.0], [x + 1.0, y + h - 1.0, w - 2.0, 1.0], [x, y + 1.0, 1.0, h - 2.0], [x + w - 1.0, y + 1.0, 1.0, h - 2.0]] {
            self.rect(side, rim);
        }
    }

    /// A row or button: the chosen one is red with a gold rim, and an arrow points at it from
    /// the left, where the game's menus have their turning dagger.
    pub(super) fn button(&self, area: [f32; 4], chosen: bool) {
        self.panel(area, if chosen { SELECTED } else { PANEL }, if chosen { GOLD_LIGHT } else { BRONZE });
        if !chosen {
            return;
        }
        let [x, y, _, h] = area;
        let (left, middle) = (x - 6.0, (y + h / 2.0).floor());
        for (grow, colour) in [(1.0, SHADOW), (0.0, GOLD_LIGHT)] {
            for column in 0..4 {
                let reach = 3.0 - column as f32 + grow;
                self.rect([left + column as f32 - grow, middle - reach, 1.0 + grow, 2.0 * reach + 1.0], colour);
            }
        }
    }

    /// The tick or exclamation mark before the folder's state.
    pub(super) fn sign(&self, x: f32, y: f32, good: bool) {
        let (rows, colour) = if good { (TICK, GOOD) } else { (EXCLAMATION, BAD) };
        for (offset, colour) in [(1.0, SHADOW), (0.0, colour)] {
            for (row, bits) in rows.iter().enumerate() {
                for column in (0..8).filter(|column| bits & (0x80 >> column) != 0) {
                    self.rect([x + column as f32 + offset, y + row as f32 + offset, 1.0, 1.0], colour);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// WCAG 2's relative luminance and contrast.
    fn luminance((red, green, blue): Colour) -> f32 {
        let linear = |c: u8| {
            let c = c as f32 / 255.0;
            if c <= 0.03928 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
        };
        0.2126 * linear(red) + 0.7152 * linear(green) + 0.0722 * linear(blue)
    }

    fn contrast(one: Colour, other: Colour) -> f32 {
        let (one, other) = (luminance(one) + 0.05, luminance(other) + 0.05);
        one.max(other) / one.min(other)
    }

    /// A panel over the leather's brightest pixel, the worst place for light text.
    fn worst(panel: Colour) -> Colour {
        let brightest = leather().into_iter().max_by(|a, b| luminance(*a).total_cmp(&luminance(*b))).unwrap();
        mix(brightest, panel, COVER)
    }

    #[test]
    fn every_text_is_easy_to_read_on_its_panel() {
        for (name, panel) in [("panel", worst(PANEL)), ("chosen", worst(SELECTED))] {
            for (text, colour, least) in [("text", TEXT, 7.0), ("value", VALUE, 7.0), ("good", GOOD, 7.0), ("bad", BAD, 7.0), ("dim", DIM, 4.5)] {
                let found = contrast(colour, panel);
                assert!(found >= least, "{text} on {name}: {found:.1}");
            }
        }
        // Hints and the other tabs' names are dim on a plain panel, and are read, not skipped.
        assert!(contrast(DIM, worst(PANEL)) >= 7.0);
    }

    #[test]
    fn rows_and_the_chosen_one_stand_out() {
        // 3:1 is WCAG's least for the shape of a control.
        assert!(contrast(BRONZE, worst(PANEL)) >= 3.0);
        assert!(contrast(GOLD_LIGHT, worst(SELECTED)) >= 3.0);
        assert!(contrast(GOLD_LIGHT, BRONZE) >= 3.0);
    }

    #[test]
    fn the_grain_stays_faint_under_text() {
        let all = leather();
        let brightest = all.iter().copied().max_by(|a, b| luminance(*a).total_cmp(&luminance(*b))).unwrap();
        let darkest = all.iter().copied().min_by(|a, b| luminance(*a).total_cmp(&luminance(*b))).unwrap();
        assert!(contrast(mix(brightest, PANEL, COVER), mix(darkest, PANEL, COVER)) < 1.2);
    }

    #[test]
    fn the_frame_is_the_same_on_all_sides_and_clear_of_the_rows() {
        let bytes = backdrop();
        assert_eq!(bytes.len(), ACROSS * DOWN * 4);
        let at = |x: usize, y: usize| (bytes[(y * ACROSS + x) * 4], bytes[(y * ACROSS + x) * 4 + 1], bytes[(y * ACROSS + x) * 4 + 2]);
        for (x, y) in [(0, 0), (ACROSS - 1, 0), (0, DOWN - 1), (ACROSS - 1, DOWN - 1)] {
            assert_eq!(at(x, y), BLACK);
        }
        // Gold on the ridge of each side's bar.
        let sides = |deep: usize| [(ACROSS / 2, deep), (ACROSS / 2, DOWN - 1 - deep), (deep, DOWN / 2), (ACROSS - 1 - deep, DOWN / 2)];
        for (x, y) in sides((1.6 * DENSITY as f32) as usize) {
            assert!(contrast(at(x, y), BLACK) >= 3.0, "{x},{y}: {:?}", at(x, y));
        }
        // Its moulding shows on every side. Which part is bright depends on the side, since the
        // light comes from the top left.
        let bar: Vec<_> = ((GAP * DENSITY as f32).ceil() as usize..(BAR * DENSITY as f32) as usize).map(sides).collect();
        for side in 0..4 {
            let across: Vec<Colour> = bar.iter().map(|places| at(places[side].0, places[side].1)).collect();
            let brightest = across.iter().copied().max_by(|a, b| luminance(*a).total_cmp(&luminance(*b))).unwrap();
            let darkest = across.iter().copied().min_by(|a, b| luminance(*a).total_cmp(&luminance(*b))).unwrap();
            assert!(contrast(brightest, darkest) >= 3.0, "side {side}: {brightest:?} and {darkest:?}");
        }
        // Panels, their arrows and the hints keep clear of the bar and the corners.
        assert!(BAR < MARGIN - 7.0);
        assert!(CORNER <= MARGIN);
        assert!(HINTS[1] + HINTS[3] <= HEIGHT - BAR);
    }
}
