//! The helicopter's HUD at the edges of a wider picture (user, 2026-12-13:
//! "move the hud on the upside to the edges ... with a similar space to the
//! edge like the 4:3 one. also the bar on the bottom should be wider and have
//! left and right the same space like in 4:3").
//!
//! The game draws its HUD as 2D into the frame buffer's 640 columns, which
//! the runtime puts in the middle of the wide canvas. On a mission frame
//! (`Glide::hud_to_edges`), each pass of that 2D is split by place: the
//! panels in the corners go out by the margin, so they keep the few pixels
//! from the edge they have at 4:3, and the bottom bar's two end caps go out
//! with them, the gaps between filled with the bar's plain inside. What is
//! between stays: the health bar, the sight, the scrolling message in the bar.
//! No game addresses, so 1.23, 1.1 and the German program get it alike.
//!
//! The places are the game's (640x480), measured on its HUD (`docs/widescreen.md`,
//! "HUD at the edges").

/// Where a pixel of the HUD goes: out to the left, staying, or out to the right.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Side {
    Left,
    Middle,
    Right,
}

impl Side {
    /// How far to the right this moves something, on a canvas with this margin.
    pub fn columns(self, margin: i32) -> i32 {
        match self {
            Side::Left => -margin,
            Side::Middle => 0,
            Side::Right => margin,
        }
    }

    /// The side nearer to a column. Counted from there, all of a pointer in that column is
    /// inside the game's 640, also one beside them.
    pub fn nearest(x: i32) -> Side {
        if x < WIDTH as i32 / 2 { Side::Left } else { Side::Right }
    }
}

const WIDTH: usize = 640;
const HEIGHT: usize = 480;

/// A box of the game's 2D, `x0..x1` by `y0..y1`.
struct Area {
    x0: usize,
    y0: usize,
    x1: usize,
    y1: usize,
    side: Side,
}

impl Area {
    fn holds(&self, x: usize, y: usize) -> bool {
        (self.x0..self.x1).contains(&x) && (self.y0..self.y1).contains(&y)
    }
}

/// The first row of the bottom bar; the score box and the radar stand on it.
pub const BAR_TOP: usize = 452;
/// The bar's end caps: its first and last few columns, with its border.
pub const CAP: usize = 12;

/// A column of the bar's plain inside, just inside its left cap and left of
/// where the message's letters reach, whose rows fill the bar where it
/// grows. The bar is shaded from top to bottom, not along a row, so one
/// column repeated matches it (zone wide-briefing at 16:9); a row's main
/// colour does not, there being none.
pub const FILL_COLUMN: usize = 9;

const AREAS: [Area; 6] = [
    // The weapons panel, top left, and the missiles and kills, top right.
    Area { x0: 0, y0: 0, x1: 190, y1: 90, side: Side::Left },
    Area { x0: 470, y0: 0, x1: WIDTH, y1: 90, side: Side::Right },
    // The time and score box and the radar, on the bar's ends.
    Area { x0: 0, y0: 380, x1: 190, y1: BAR_TOP, side: Side::Left },
    Area { x0: 470, y0: 320, x1: WIDTH, y1: BAR_TOP, side: Side::Right },
    // The bar's end caps.
    Area { x0: 0, y0: BAR_TOP, x1: CAP, y1: HEIGHT, side: Side::Left },
    Area { x0: WIDTH - CAP, y0: BAR_TOP, x1: WIDTH, y1: HEIGHT, side: Side::Right },
];

/// Where a pixel at `x`, `y` of the game's 2D goes.
pub fn side_of(x: usize, y: usize) -> Side {
    AREAS.iter().find(|area| area.holds(x, y)).map_or(Side::Middle, |area| area.side)
}

/// One pass of the game's 2D (640x480, `unwritten` where it wrote nothing)
/// split into the three sides, each still 640x480 in the game's places, to
/// be drawn shifted by the margin to its side. `gap` is the margin in game
/// pixels: the bar's fill reaches that far in from each cap. None when
/// nothing moves.
///
/// Every pass is split alike: the panels are added onto the 3D (one plus
/// one), so a dark strut of the cockpit under a panel darkens it by itself,
/// and the radar's dark disc is its own multiplying pass, which goes with it.
pub fn split(pixels: &[u16], unwritten: u16, gap: usize) -> Option<[Vec<u16>; 3]> {
    let moves = |at: usize| pixels[at] != unwritten && side_of(at % WIDTH, at / WIDTH) != Side::Middle;
    if gap == 0 || !(0..pixels.len()).any(moves) {
        return None;
    }
    let mut sides = [vec![unwritten; WIDTH * HEIGHT], vec![unwritten; WIDTH * HEIGHT], vec![unwritten; WIDTH * HEIGHT]];
    for (at, &pixel) in pixels.iter().enumerate() {
        if pixel == unwritten {
            continue;
        }
        sides[side_of(at % WIDTH, at / WIDTH) as usize][at] = pixel;
    }
    {
        // The bar grows by the gap at each end: its plain inside, row by row,
        // drawn with the caps, from where each cap ends to where the bar's
        // middle starts.
        let gap = gap.min(WIDTH - 2 * CAP);
        for y in BAR_TOP..HEIGHT {
            let row = y * WIDTH;
            let fill = pixels[row + FILL_COLUMN];
            if fill == unwritten {
                continue;
            }
            sides[Side::Left as usize][row + CAP..row + CAP + gap].fill(fill);
            sides[Side::Right as usize][row + WIDTH - CAP - gap..row + WIDTH - CAP].fill(fill);
        }
    }
    Some(sides)
}

/// The side every written pixel of a pass belongs to, if they all belong to
/// one moving side; None for a pass in the middle, across sides, or empty.
pub fn one_side(pixels: &[u16], unwritten: u16) -> Option<Side> {
    let mut sides = (0..pixels.len()).filter(|&at| pixels[at] != unwritten).map(|at| side_of(at % WIDTH, at / WIDTH));
    let first = sides.next()?;
    (first != Side::Middle && sides.all(|side| side == first)).then_some(first)
}

#[cfg(test)]
mod tests {
    use super::*;

    const NONE: u16 = 0xf81f;

    fn picture(points: &[(usize, usize, u16)]) -> Vec<u16> {
        let mut pixels = vec![NONE; WIDTH * HEIGHT];
        for &(x, y, value) in points {
            pixels[y * WIDTH + x] = value;
        }
        pixels
    }

    #[test]
    fn the_corner_panels_go_out_and_the_middle_stays() {
        assert_eq!(side_of(10, 10), Side::Left);
        assert_eq!(side_of(600, 40), Side::Right);
        assert_eq!(side_of(320, 10), Side::Middle); // the health bar
        assert_eq!(side_of(320, 240), Side::Middle); // the sight
        assert_eq!(side_of(20, 240), Side::Middle); // a target ring at the side
        assert_eq!(side_of(60, 430), Side::Left); // the score
        assert_eq!(side_of(580, 400), Side::Right); // the radar
        assert_eq!(side_of(300, 465), Side::Middle); // the bar's message
        assert_eq!((side_of(3, 465), side_of(636, 465)), (Side::Left, Side::Right));
    }

    #[test]
    fn a_pointer_beside_the_games_columns_is_whole_from_its_side() {
        const POINTER: i32 = 32;
        let width = WIDTH as i32;
        for margin in [107, 170] {
            for x in -margin..width + margin {
                let from_side = x - Side::nearest(x).columns(margin);
                assert!((0..width).contains(&from_side), "{x}");
                // Nothing is cut but what is past the canvas's own edge.
                assert!(from_side + POINTER <= width || x + POINTER > width + margin, "{x}");
            }
        }
    }

    #[test]
    fn a_pass_with_nothing_in_the_corners_stays_whole() {
        assert!(split(&picture(&[(320, 10, 1), (320, 465, 2)]), NONE, 107).is_none());
        // At 4:3 there is no margin to go into.
        assert!(split(&picture(&[(10, 10, 1)]), NONE, 0).is_none());
    }

    #[test]
    fn the_bar_grows_by_the_gap_from_its_plain_inside() {
        let row = 465;
        // The bar's row: its plain colour 5 from the fill column (inside the
        // left cap) on, a letter 9 of the message.
        let mut points: Vec<_> = (FILL_COLUMN..WIDTH - CAP).map(|x| (x, row, 5)).collect();
        points.extend([(2, row, 7), (300, row, 9), (637, row, 8), (10, 10, 1)]);
        let pixels = picture(&points);
        let [left, middle, right] = split(&pixels, NONE, 107).unwrap();
        let at = |x: usize, y: usize| y * WIDTH + x;
        // The caps go out; the message stays.
        assert_eq!((left[at(2, row)], right[at(637, row)], middle[at(300, row)]), (7, 8, 9));
        // Drawn 107 to the left, the left fill runs from the cap's end to the
        // bar's middle, which starts at CAP: game x CAP..CAP + 107.
        assert!((CAP..CAP + 107).all(|x| left[at(x, row)] == 5));
        assert!((WIDTH - CAP - 107..WIDTH - CAP).all(|x| right[at(x, row)] == 5));
        assert_eq!(left[at(CAP + 107, row)], NONE);
        // The panel went left, and nothing is drawn twice.
        assert_eq!((left[at(10, 10)], middle[at(10, 10)]), (1, NONE));
    }

    #[test]
    fn the_messages_letters_never_fill_the_bar() {
        // A pass with the message alone: a few letters along the bar's row.
        let row = 465;
        let points: Vec<_> = (200..260).map(|x| (x, row, 9)).chain([(2, row, 7)]).collect();
        let [left, _, right] = split(&picture(&points), NONE, 107).unwrap();
        assert!((CAP..CAP + 107).all(|x| left[row * WIDTH + x] == NONE));
        assert!(right.iter().all(|&pixel| pixel == NONE));
    }

    #[test]
    fn a_darkened_box_moves_only_when_it_is_all_in_one_corner() {
        // The radar's dark disc (x 546-626, y 355-446 in the trace) goes right.
        assert_eq!(one_side(&picture(&[(546, 355, 1), (626, 446, 1)]), NONE), Some(Side::Right));
        // The box over the top left (x 19-265, y 20-226) reaches past the panel.
        assert_eq!(one_side(&picture(&[(19, 20, 1), (265, 226, 1)]), NONE), None);
        assert_eq!(one_side(&picture(&[(320, 10, 1)]), NONE), None);
        assert_eq!(one_side(&picture(&[]), NONE), None);
    }
}
