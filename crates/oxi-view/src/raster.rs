//! A picture into pixels, by Vello's CPU renderer: whole or only where it changed, on one thread or
//! several.
//!
//! The window is cut into pieces of equal height, over its whole width. A frame's drawing commands
//! are held against the last frame's (`Painted::changed`); a piece none of the changed ones
//! reaches keeps its pixels. The others are drawn by the threads there are, each piece by whoever is
//! free, each thread with a renderer of its own that is never resized, so it keeps its glyphs.
//!
//! Pieces are a multiple of 4 rows high, Vello's own tile, and so come out as they would in one
//! picture: a test holds every way of drawing against the plainest, pixel for pixel.

use std::ops::Range;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, PoisonError, mpsc};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use imaging_vello_cpu::VelloCpuRenderer;
use masonry::imaging::record::{Command, Glyph, Scene, replay, replay_transformed};
use masonry::imaging::render::{ImageBufferFormat, ImageBufferTarget, ImageRenderer};
use masonry::imaging::{
    BlurredRoundedRect, ClipRef, ContextRef, FillRef, GlyphRunRef, GroupRef, PaintSink, StrokeRef,
};
use masonry::kurbo::{Affine, Rect, Shape};

/// How a picture is made into pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Way {
    /// Threads that draw, at least one. Only one does while little is drawn, however many there are:
    /// to wake the others then takes longer than they save.
    pub threads: usize,
    /// Only what changed, not the whole window.
    pub changed_only: bool,
}

/// The rows of a piece: Vello's tile is 4 rows.
const PIECE: usize = 32 * 4;

/// So many pieces the caller draws alone. Measured on a phone: a small change (five pieces or so) took one thread 1.1
/// ms and four 2.1; the whole window (nineteen) took one 5.4 and four 3.8. The two meet at about ten.
const ALONE: usize = 9;

/// Rows of the window something reaches: from, and up to.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Reach(f64, f64);

impl Reach {
    /// It draws nothing itself.
    const NONE: Reach = Reach(f64::INFINITY, f64::NEG_INFINITY);
    /// It may draw anywhere.
    const ALL: Reach = Reach(f64::NEG_INFINITY, f64::INFINITY);

    fn of(shape: Rect, transform: Affine) -> Reach {
        let b = transform.transform_rect_bbox(shape);
        if b.is_finite() {
            // Half a pixel more for the edge's softening, and half for rounding.
            Reach(b.y0 - 1.0, b.y1 + 1.0)
        } else {
            Reach::ALL
        }
    }

    fn meets(self, from: f64, to: f64) -> bool {
        self.0 < to && self.1 > from
    }
}

/// A picture as drawing commands in the window's pixels, and the rows each of them reaches.
#[derive(Clone, Debug)]
struct Painted {
    scene: Scene,
    reach: Vec<Reach>,
}

/// Works out how far each command of a scene reaches, one entry a command.
struct Reaches(Vec<Reach>);

impl PaintSink for Reaches {
    fn push_context(&mut self, _: ContextRef<'_>) {
        self.0.push(Reach::NONE);
    }
    fn pop_context(&mut self) {
        self.0.push(Reach::NONE);
    }
    fn push_clip(&mut self, _: ClipRef<'_>) {
        self.0.push(Reach::NONE);
    }
    fn pop_clip(&mut self) {
        self.0.push(Reach::NONE);
    }
    fn push_group(&mut self, _: GroupRef<'_>) {
        self.0.push(Reach::NONE);
    }
    fn pop_group(&mut self) {
        self.0.push(Reach::NONE);
    }
    fn fill(&mut self, draw: FillRef<'_>) {
        let shape = draw.shape.to_owned().to_path(0.1).bounding_box();
        self.0.push(Reach::of(shape, draw.transform));
    }
    fn stroke(&mut self, draw: StrokeRef<'_>) {
        // A mitred corner reaches further than half the width, by at most the limit.
        let out = draw.stroke.width / 2.0 * draw.stroke.miter_limit.max(1.5);
        let shape = draw.shape.to_owned().to_path(0.1).bounding_box();
        self.0
            .push(Reach::of(shape.inflate(out, out), draw.transform));
    }
    fn glyph_run(&mut self, draw: GlyphRunRef<'_>, glyphs: &mut dyn Iterator<Item = Glyph>) {
        if draw.glyph_transform.is_some() {
            self.0.push(Reach::ALL);
            return;
        }
        // Two ems about each glyph's origin: further than a letter of any font used here.
        let out = f64::from(draw.font_size) * 2.0;
        let mut all: Option<Rect> = None;
        for glyph in glyphs {
            let (x, y) = (f64::from(glyph.x), f64::from(glyph.y));
            let here = Rect::new(x - out, y - out, x + out, y + out);
            all = Some(all.map_or(here, |r| r.union(here)));
        }
        self.0
            .push(all.map_or(Reach::NONE, |r| Reach::of(r, draw.transform)));
    }
    fn blurred_rounded_rect(&mut self, _: BlurredRoundedRect) {
        self.0.push(Reach::ALL);
    }
}

/// Passes on the commands of a scene that reach one piece, and all clips and groups.
struct Only<'a> {
    to: &'a mut dyn PaintSink,
    reach: std::slice::Iter<'a, Reach>,
    rows: (f64, f64),
}

impl Only<'_> {
    fn next(&mut self) -> bool {
        self.reach
            .next()
            .is_none_or(|r| r.meets(self.rows.0, self.rows.1))
    }
}

impl PaintSink for Only<'_> {
    fn push_context(&mut self, _: ContextRef<'_>) {
        self.next();
    }
    fn pop_context(&mut self) {
        self.next();
    }
    fn push_clip(&mut self, clip: ClipRef<'_>) {
        self.next();
        self.to.push_clip(clip);
    }
    fn pop_clip(&mut self) {
        self.next();
        self.to.pop_clip();
    }
    fn push_group(&mut self, group: GroupRef<'_>) {
        self.next();
        self.to.push_group(group);
    }
    fn pop_group(&mut self) {
        self.next();
        self.to.pop_group();
    }
    fn fill(&mut self, draw: FillRef<'_>) {
        if self.next() {
            self.to.fill(draw);
        }
    }
    fn stroke(&mut self, draw: StrokeRef<'_>) {
        if self.next() {
            self.to.stroke(draw);
        }
    }
    fn glyph_run(&mut self, draw: GlyphRunRef<'_>, glyphs: &mut dyn Iterator<Item = Glyph>) {
        if self.next() {
            self.to.glyph_run(draw, glyphs);
        }
    }
    fn blurred_rounded_rect(&mut self, draw: BlurredRoundedRect) {
        if self.next() {
            self.to.blurred_rounded_rect(draw);
        }
    }
}

impl Painted {
    fn new(scene: Scene) -> Painted {
        let mut reaches = Reaches(Vec::with_capacity(scene.commands().len()));
        replay(&scene, &mut reaches);
        Painted {
            scene,
            reach: reaches.0,
        }
    }

    /// The rows where this picture may differ from `last`: every pixel that does is in one of them.
    fn changed(&self, last: &Painted) -> Vec<Reach> {
        let (a, b) = (last.scene.commands(), self.scene.commands());
        if self.reach.len() != b.len() || last.reach.len() != a.len() {
            return vec![Reach::ALL];
        }
        let same = |i: usize, j: usize| match (&a[i], &b[j]) {
            (Command::Draw(x), Command::Draw(y)) => {
                last.scene.draw_op(*x) == self.scene.draw_op(*y)
            }
            (Command::PushClip(x), Command::PushClip(y)) => {
                last.scene.clip(*x) == self.scene.clip(*y)
            }
            (Command::PopClip, Command::PopClip)
            | (Command::PushContext(_), Command::PushContext(_))
            | (Command::PopContext, Command::PopContext) => true,
            // A group is not looked into: none is used here.
            _ => false,
        };
        let draws = |scene: &[Command], i: usize| matches!(scene[i], Command::Draw(_));
        let mut out = Vec::new();
        if a.len() == b.len() {
            for i in 0..a.len() {
                if !same(i, i) {
                    if !(draws(a, i) && draws(b, i)) {
                        return vec![Reach::ALL];
                    }
                    out.extend([last.reach[i], self.reach[i]]);
                }
            }
            return out;
        }
        // Something came or went: what is the same before it and after it stays.
        let most = a.len().min(b.len());
        let before = (0..most).take_while(|&i| same(i, i)).count();
        let after = (0..most - before)
            .take_while(|&i| same(a.len() - 1 - i, b.len() - 1 - i))
            .count();
        for (scene, reach, all) in [(a, &last.reach, a.len()), (b, &self.reach, b.len())] {
            let middle = before..all - after;
            if !middle.clone().all(|i| draws(scene, i)) {
                return vec![Reach::ALL];
            }
            out.extend_from_slice(&reach[middle]);
        }
        out
    }
}

/// One piece of the window: its rows, and their pixels (RGBA, rows packed, [`PIECE`] of them).
struct Piece {
    index: usize,
    pixels: Vec<u8>,
}

/// One frame's work, shared by the threads.
struct Work {
    painted: Arc<Painted>,
    width: u16,
    pieces: Vec<Mutex<Option<Piece>>>,
    next: AtomicUsize,
    done: mpsc::Sender<Result<Piece, String>>,
}

/// Draws pieces of `work` until none is left.
fn draw(work: &Work, renderer: &mut VelloCpuRenderer) {
    loop {
        let i = work.next.fetch_add(1, Ordering::Relaxed);
        let Some(slot) = work.pieces.get(i) else {
            return;
        };
        let Some(mut piece) = slot.lock().unwrap_or_else(PoisonError::into_inner).take() else {
            continue;
        };
        let top = (piece.index * PIECE) as f64;
        let width = usize::from(work.width);
        let mut source = |sink: &mut dyn PaintSink| {
            let mut only = Only {
                to: sink,
                reach: work.painted.reach.iter(),
                rows: (top, top + PIECE as f64),
            };
            replay_transformed(
                &work.painted.scene,
                &mut only,
                Affine::translate((0.0, -top)),
            );
        };
        let target = ImageBufferTarget {
            data: &mut piece.pixels,
            width: u32::from(work.width),
            height: PIECE as u32,
            bytes_per_row: width * 4,
            format: ImageBufferFormat::Rgba8Unorm,
        };
        let drawn = renderer
            .render_source_into(&mut source, target)
            .map(|()| piece)
            .map_err(|e| format!("{e:?}"));
        if work.done.send(drawn).is_err() {
            return;
        }
    }
}

/// A thread that draws, until its sender is gone.
struct Drawer {
    work: Option<mpsc::Sender<Arc<Work>>>,
    thread: Option<JoinHandle<()>>,
}

impl Drawer {
    fn new(width: u16) -> std::io::Result<Drawer> {
        let (work, given) = mpsc::channel::<Arc<Work>>();
        let thread = std::thread::Builder::new()
            .name("raster".to_owned())
            .spawn(move || {
                let mut renderer = VelloCpuRenderer::new(width, PIECE as u16);
                for work in given {
                    draw(&work, &mut renderer);
                }
            })?;
        Ok(Drawer {
            work: Some(work),
            thread: Some(thread),
        })
    }
}

impl Drop for Drawer {
    fn drop(&mut self) {
        self.work = None;
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

/// The window's pixels, and what draws them.
pub struct Raster {
    way: Way,
    width: u16,
    height: u32,
    /// By index; one that failed to come back is made again.
    pieces: Vec<Option<Piece>>,
    /// What the pixels show, or none: nothing yet.
    shown: Option<Arc<Painted>>,
    /// The caller's own renderer: it draws too.
    own: VelloCpuRenderer,
    /// How long the last picture took to be held against the one before.
    compared: Duration,
    others: Vec<Drawer>,
}

impl std::fmt::Debug for Raster {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Raster")
            .field("way", &self.way)
            .field("width", &self.width)
            .field("height", &self.height)
            .finish_non_exhaustive()
    }
}

impl Raster {
    /// Pixels for a window of this size, none drawn yet.
    ///
    /// # Errors
    /// If the window is wider than Vello's renderer takes, or a thread cannot be made.
    pub fn new(width: u32, height: u32, way: Way) -> Result<Raster, String> {
        let width = u16::try_from(width).map_err(|_| "the window is too wide")?;
        let count = (height as usize).div_ceil(PIECE);
        let mut others = Vec::new();
        for _ in 1..way.threads {
            others.push(Drawer::new(width).map_err(|e| format!("no thread to draw: {e}"))?);
        }
        Ok(Raster {
            way,
            width,
            height,
            pieces: (0..count).map(|_| None).collect(),
            shown: None,
            own: VelloCpuRenderer::new(width, PIECE as u16),
            compared: Duration::ZERO,
            others,
        })
    }

    /// The way it draws.
    pub fn way(&self) -> Way {
        self.way
    }

    /// Makes the pixels show `scene`, in the window's pixels. Says which rows were drawn again: none, if nothing changed.
    ///
    /// # Errors
    /// What the renderer says when it cannot draw it; the pixels are then drawn whole next time.
    pub fn show(&mut self, scene: Scene) -> Result<Option<Range<u32>>, String> {
        let start = Instant::now();
        let painted = Arc::new(Painted::new(scene));
        let changed = match &self.shown {
            Some(last) if self.way.changed_only => painted.changed(last),
            _ => vec![Reach::ALL],
        };
        self.compared = start.elapsed();
        self.shown = None;
        let touched = |i: usize| {
            let top = (i * PIECE) as f64;
            changed.iter().any(|r| r.meets(top, top + PIECE as f64))
        };
        let width = usize::from(self.width);
        let mut work = Vec::new();
        for (index, slot) in self.pieces.iter_mut().enumerate() {
            if slot.is_none() || touched(index) {
                let piece = slot.take().unwrap_or_else(|| Piece {
                    index,
                    pixels: vec![0; width * PIECE * 4],
                });
                work.push(Mutex::new(Some(piece)));
            }
        }
        let count = work.len();
        let (done, results) = mpsc::channel();
        let work = Arc::new(Work {
            painted: painted.clone(),
            width: self.width,
            pieces: work,
            next: AtomicUsize::new(0),
            done,
        });
        let others = if count > ALONE { count - 1 } else { 0 };
        for other in self.others.iter().take(others) {
            if let Some(sender) = &other.work {
                // One that has died draws nothing: the rest draw its part.
                let _ = sender.send(work.clone());
            }
        }
        draw(&work, &mut self.own);
        drop(work);
        let mut rows: Option<Range<usize>> = None;
        let mut failed = None;
        // Ends when every thread has let go of the work, and with it of the sender.
        for result in results {
            match result {
                Ok(piece) => {
                    let i = piece.index;
                    rows = Some(match rows {
                        Some(r) => r.start.min(i)..r.end.max(i + 1),
                        None => i..i + 1,
                    });
                    self.pieces[i] = Some(piece);
                }
                Err(e) => failed = Some(e),
            }
        }
        if let Some(e) = failed {
            return Err(e);
        }
        if self.pieces.iter().any(Option::is_none) {
            return Err("a piece of the window was not drawn".to_owned());
        }
        self.shown = Some(painted);
        let end = self.height;
        Ok(rows.map(|r| (r.start * PIECE) as u32..((r.end * PIECE) as u32).min(end)))
    }

    /// How long it took, of the last picture shown, to find how far each command reaches and, when
    /// only what changed is drawn, to hold them against the picture before.
    pub fn compared(&self) -> Duration {
        self.compared
    }

    /// Row `y` of the pixels, RGBA; empty when it was never drawn or is not of the window.
    pub fn row(&self, y: u32) -> &[u8] {
        let bytes = usize::from(self.width) * 4;
        let y = if y < self.height {
            y as usize
        } else {
            return &[];
        };
        match self.pieces.get(y / PIECE) {
            Some(Some(piece)) => {
                let start = y % PIECE * bytes;
                piece.pixels.get(start..start + bytes).unwrap_or(&[])
            }
            _ => &[],
        }
    }

    /// Copies rows into a window's buffer of 32-bit pixels, `stride` pixels a row, in the window's
    /// `RGBX_8888` (red in the lowest byte); the rows' padding is left as it is. Rows the buffer
    /// does not hold are left out.
    pub fn copy_to(&self, rows: Range<u32>, buffer: &mut [u32], stride: usize) {
        for y in rows {
            let start = (y as usize).saturating_mul(stride);
            let Some(out) = buffer.get_mut(start..start.saturating_add(stride)) else {
                return;
            };
            for (&rgba, o) in self.row(y).as_chunks::<4>().0.iter().zip(out) {
                *o = u32::from_le_bytes(rgba);
            }
        }
    }
}
