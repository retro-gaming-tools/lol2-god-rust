//! When the picture on show may go to the window, for a game that draws its
//! mouse pointer on it after the swap.
//!
//! Westwood's menus and levels swap the buffers first and then draw the hand on
//! the front buffer; when the mouse moves in between, they put back what was
//! under the hand and draw it at its new place. On a Voodoo both gaps lasted
//! microseconds, less than a line of the display. Shown at each change, the
//! window got pictures without the hand, so it flickered (user, 2026-12-21).
//!
//! So a picture whose pointer is still to come waits for it, at most `LONGEST`:
//! a screen that has just hidden its pointer draws none.
//!
//! The loading screen hides its hourglass, draws a piece of the picture on the
//! front buffer too, and then reads what is under the hourglass and draws it. So once
//! a pointer was taken off a picture, only a drawing after that read is the pointer:
//! taken for it, the piece sent 51 of 133 pictures to the window without the hourglass
//! (user, 2026-12-26). A level makes every picture anew and draws its pointer right
//! after the swap with no read, as nothing will be put back. Asking for the read there
//! too sent every picture to the window twice, without its pointer and with it (user,
//! 2026-12-28: "with the inventory open items and the hand icon are flickering").

use std::time::{Duration, Instant};

/// The longest a picture waits for the program's next step towards its pointer,
/// about a frame at 60 a second. The steps are the swap (or the old pointer's
/// removal), the read of what will be under the new one, and the drawing. Measured
/// 2026-12-22 with OpenGL on the processor: 6 ms to the read, which waits for the
/// card, and 6 more to the drawing, so 4 ms in all was too short.
const LONGEST: Duration = Duration::from_millis(16);

/// Prints an event and the milliseconds since the last one, with `RECOMP_TRACE=pointer`.
pub fn trace(event: &str) {
    static WANTED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    static LAST: std::sync::Mutex<Option<Instant>> = std::sync::Mutex::new(None);
    if *WANTED.get_or_init(|| std::env::var("RECOMP_TRACE").is_ok_and(|value| value == "pointer")) {
        let now = Instant::now();
        let since = LAST.lock().unwrap().replace(now).map_or(0.0, |last| (now - last).as_secs_f64() * 1000.0);
        println!("pointer: {since:6.2} ms later {event}");
    }
}

#[derive(Default)]
pub struct FrontPointer {
    /// Whether the pointer was drawn on the picture now on show.
    drawn: bool,
    /// Whether what will be under the pointer was read, so it is drawn next.
    read: bool,
    /// Whether the pointer was taken off the picture now on show, and not drawn since.
    erased: bool,
    /// When a picture that waits for its pointer is shown without it.
    waits_until: Option<Instant>,
    /// Pictures shown, and those shown while their pointer was still to come,
    /// for the script's `fps` step.
    pub shown: u64,
    pub shown_without: u64,
    /// How often the pointer was drawn, for the script's `pointer:` step.
    pub times_drawn: u64,
}

impl FrontPointer {
    /// The buffers were swapped: the new picture has no pointer yet, and gets one
    /// if the last picture had it.
    pub fn swapped(&mut self, now: Instant) {
        trace(if self.drawn { "swapped, the last picture had it" } else { "swapped, the last picture had none" });
        self.waits_until = self.drawn.then(|| now + LONGEST);
        self.drawn = false;
        self.read = false;
        self.erased = false;
    }

    /// What was under the pointer was put back.
    pub fn erased(&mut self, now: Instant) {
        trace("erased");
        self.read = false;
        self.erased = true;
        self.waits_until = Some(now + LONGEST);
    }

    /// What will be under the pointer was read: it is drawn next. A picture that isn't
    /// waiting, whose pointer is on it or not wanted, doesn't start to.
    pub fn read(&mut self, now: Instant) {
        self.read = true;
        if self.waits_until.is_some() {
            self.waits_until = Some(now + LONGEST);
        }
    }

    /// Something was drawn on the picture: the pointer, unless one was taken off it and
    /// what is under the new one wasn't read yet. That is a piece of the picture, which
    /// goes on waiting.
    pub fn drawn(&mut self) {
        if !std::mem::take(&mut self.read) && self.erased {
            trace("drawn, not the pointer");
            return;
        }
        trace("drawn");
        self.drawn = true;
        self.erased = false;
        self.times_drawn += 1;
        self.waits_until = None;
    }

    /// Whether the picture may be shown now.
    pub fn may_show(&self, now: Instant) -> bool {
        self.waits_until.is_none_or(|until| now >= until)
    }

    /// Counts a picture that went to the window.
    pub fn note_shown(&mut self) {
        trace(if self.waits_until.is_some() { "shown WITHOUT" } else { "shown" });
        self.shown += 1;
        self.shown_without += self.waits_until.take().is_some() as u64;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_swapped_picture_waits_for_its_pointer() {
        let start = Instant::now();
        let mut front = FrontPointer::default();
        // No pointer yet: every swap is shown at once.
        front.swapped(start);
        assert!(front.may_show(start));
        front.read(start);
        front.drawn();
        assert!(front.may_show(start));
        // From now on a swap waits until the pointer is there.
        front.swapped(start);
        assert!(!front.may_show(start + Duration::from_millis(1)));
        front.read(start);
        front.drawn();
        assert!(front.may_show(start + Duration::from_millis(1)));
    }

    #[test]
    fn a_moved_pointer_is_not_shown_between_its_places() {
        let start = Instant::now();
        let mut front = FrontPointer::default();
        front.read(start);
        front.drawn();
        front.erased(start);
        assert!(!front.may_show(start));
        front.read(start);
        front.drawn();
        assert!(front.may_show(start));
    }

    #[test]
    fn reading_what_is_under_the_pointer_keeps_the_picture_waiting() {
        let start = Instant::now();
        let mut front = FrontPointer::default();
        // A read alone, such as a screenshot's, holds nothing back.
        front.read(start);
        assert!(front.may_show(start));
        front.read(start);
        front.drawn();
        front.swapped(start);
        // The times measured on a slow card: 6 ms to the read, 6 to the drawing, and more.
        let read = start + Duration::from_millis(12);
        front.read(read);
        assert!(!front.may_show(start + LONGEST));
        assert!(!front.may_show(read + Duration::from_millis(12)));
        front.read(start);
        front.drawn();
        assert!(front.may_show(read + Duration::from_millis(12)));
    }

    #[test]
    fn something_else_drawn_on_the_picture_is_not_the_pointer() {
        let start = Instant::now();
        let mut front = FrontPointer::default();
        front.read(start);
        front.drawn();
        // The loading screen hides its hourglass, draws a piece of the picture, and
        // only then reads what is under the hourglass and draws it again.
        front.erased(start);
        front.drawn();
        assert!(!front.may_show(start + Duration::from_millis(1)));
        front.read(start);
        assert!(!front.may_show(start + Duration::from_millis(1)));
        front.drawn();
        assert!(front.may_show(start + Duration::from_millis(1)));
        assert_eq!(front.times_drawn, 2);
    }

    #[test]
    fn a_levels_pointer_is_drawn_after_each_swap_with_no_read() {
        let start = Instant::now();
        let mut front = FrontPointer::default();
        front.swapped(start);
        front.drawn();
        for _ in 0..3 {
            assert!(front.may_show(start));
            front.note_shown();
            // The new picture stays back until the pointer is on it.
            front.swapped(start);
            assert!(!front.may_show(start + Duration::from_millis(1)));
            front.drawn();
        }
        assert_eq!((front.shown, front.shown_without, front.times_drawn), (3, 0, 4));
    }

    #[test]
    fn a_hidden_pointer_holds_one_picture_only_briefly() {
        let start = Instant::now();
        let mut front = FrontPointer::default();
        front.read(start);
        front.drawn();
        front.swapped(start);
        assert!(!front.may_show(start));
        assert!(front.may_show(start + LONGEST));
        front.note_shown();
        assert_eq!((front.shown, front.shown_without), (1, 1));
        // The next swap follows a picture without a pointer: no wait.
        front.swapped(start + LONGEST);
        assert!(front.may_show(start + LONGEST));
    }
}
