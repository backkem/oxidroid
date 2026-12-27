//! Two small apps, what a finger does to them and when, and what is seen: each frame's rows and the sum of its
//! pixels, a line each, as `record.txt` has them. Whoever takes this module names the interface it is to run them on:
//! `super::host`, and there the apps, `super::{Counter, List}`.

use std::fmt::Write;
use std::sync::Arc;
use std::time::Duration;

use masonry::layout::Length;
use masonry::peniko::Blob;
use xilem_masonry::WidgetView;
use xilem_masonry::style::Style;
use xilem_masonry::view::{MainAxisAlignment, flex_col, label, portal, text_button};

use super::host::raster::Way;
use super::host::{App, Device, Fonts, Insets, Letters, Touch, Ui};
use super::{Counter, List};

/// What was seen when this was written: by the code of `oxidroid-xilem` before it was divided.
///
/// Of six pictures there are two, and a run has to have all of the one or all of the other: Vello multiplies and adds
/// in one step where the processor can (AVX2, ARM64), and in two where it cannot (WebAssembly), which rounds once more.
/// Up to seven pixels of 631,800 are then lighter or darker by 1 of 255.
///
/// So much is allowed, and no more: a pixel by 1 of 255. A phone's own mathematics may do it to others. A sum that is
/// not here says only that something differs; it may be added when the pixels were compared and none is further off.
const SEEN: &str = include_str!("record.txt");

pub const DEVICE: Device = Device {
    insets: Insets {
        left: 0.0,
        top: 0.0,
        right: 0.0,
        bottom: 0.0,
    },
    dark: true,
    letters: Letters::DRAWN,
    still: false,
};

/// The screen of `examples/counter`.
pub fn counter(count: u32) -> impl WidgetView<Counter> + use<> {
    flex_col((
        label(count.to_string()).text_size(48.0),
        text_button("One more", |app: &mut Counter| app.count += 1),
    ))
    .main_axis_alignment(MainAxisAlignment::Center)
}

/// More rows than fit.
pub fn list(chosen: Option<u32>) -> impl WidgetView<List> + use<> {
    let row = move |row: u32| {
        let words = match chosen == Some(row) {
            true => format!("This is row {row}: Ça, là, où?"),
            false => format!("Row {row}"),
        };
        text_button(words, move |app: &mut List| app.chosen = Some(row))
            .corner_radius(Length::px(f64::from(row) * 2.0))
    };
    portal(flex_col((0..24).map(row).collect::<Vec<_>>()))
}

struct Record<A: App> {
    ui: Ui<A>,
    lines: String,
}

impl<A: App> Record<A> {
    fn new(app: A, threads: usize) -> Record<A> {
        let font = include_bytes!("../../../oxidroid-xilem/tests/fonts/Roboto-Regular.ttf");
        let fonts = Fonts::Only(Blob::new(Arc::new(font)));
        let way = match threads {
            1 => |_: &A, _: Duration| Way {
                threads: 1,
                changed_only: true,
            },
            _ => |_: &A, _: Duration| Way {
                threads: 3,
                changed_only: true,
            },
        };
        let ui = Ui::new(app, DEVICE, (540, 1170), 1.5, fonts, way).expect("an interface");
        let mut record = Record {
            ui,
            lines: String::new(),
        };
        record.frame(0);
        record
    }

    fn touch(&mut self, touch: Touch, at: u64) {
        let wants = self.ui.touch(touch, ms(at));
        writeln!(self.lines, "{at} ms: {touch:?}, frame {}", wants.frame).expect("a string");
    }

    fn frame(&mut self, at: u64) {
        let rows = self.ui.draw(ms(at)).expect("a frame");
        let (width, height) = self.ui.window();
        let mut pixels = vec![0; (width * height) as usize];
        self.ui
            .pixels()
            .copy_to(0..height, &mut pixels, width as usize);
        // FNV-1a, 64 bits.
        let sum = pixels
            .iter()
            .flat_map(|pixel| pixel.to_le_bytes())
            .fold(0xcbf2_9ce4_8422_2325, |sum: u64, byte| {
                (sum ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
            });
        writeln!(self.lines, "{at} ms: rows {rows:?}, {sum:016x}").expect("a string");
    }
}

fn ms(at: u64) -> Duration {
    Duration::from_millis(at)
}

/// Two presses of the counter's button, one of them seen while it is held; one dragged off it.
fn counted(app: Counter, threads: usize) -> String {
    let mut it = Record::new(app, threads);
    let at = it.ui.buttons()[0].center();
    it.touch(Touch::Down(at.x, at.y), 100);
    it.frame(108);
    it.touch(Touch::Up(at.x, at.y), 160);
    it.frame(166);
    it.touch(Touch::Down(at.x + 3.0, at.y), 400);
    it.touch(Touch::Up(at.x + 3.0, at.y), 420);
    it.frame(425);
    it.touch(Touch::Down(at.x, at.y), 600);
    it.touch(Touch::Move(at.x, at.y + 300.0), 616);
    it.touch(Touch::Up(at.x, at.y + 300.0), 632);
    it.frame(640);
    assert_eq!(it.ui.app().count, 2);
    it.lines
}

/// The list dragged by a finger that came down on a row, let go, and a row then chosen.
fn listed(app: List, threads: usize) -> String {
    let mut it = Record::new(app, threads);
    it.touch(Touch::Down(270.0, 900.0), 50);
    for step in 1..=12_u32 {
        let (y, at) = (900.0 - 31.5 * f64::from(step), 50 + 16 * u64::from(step));
        it.ui.passed((270.0, y + 15.0), ms(at - 8));
        it.touch(Touch::Move(270.0, y), at);
        it.frame(at + 4);
    }
    it.touch(Touch::Up(270.0, 522.0), 250);
    it.frame(258);
    assert_eq!(it.ui.app().chosen, None, "a drag chooses nothing");
    let at = it.ui.buttons()[14].center();
    it.touch(Touch::Down(at.x, at.y), 500);
    let wants = it.ui.timers(ms(600));
    writeln!(it.lines, "600 ms: pressed, frame {}", wants.frame).expect("a string");
    it.frame(604);
    it.touch(Touch::Up(at.x, at.y), 650);
    it.frame(660);
    assert_eq!(it.ui.app().chosen, Some(14));
    it.lines
}

/// Runs both and holds what is seen against the record. Says in how many steps it was multiplied and added.
pub fn holds(counter: Counter, list: List, threads: usize) -> usize {
    let seen = format!(
        "# The counter.\n{}# The list.\n{}",
        counted(counter, threads),
        listed(list, threads)
    );
    if std::env::var_os("OXI_VIEW_RECORD").is_some() {
        println!("{seen}");
        return 0;
    }
    let records = [0, 1].map(recorded);
    if let Some(way) = records.iter().position(|record| *record == seen) {
        return way + 1;
    }
    // The first line that is in neither: held against the record that has more of what came before it.
    let same = |record: &String| {
        let lines = seen.lines().zip(record.lines());
        lines.take_while(|(seen, before)| seen == before).count()
    };
    let nearest = records.iter().max_by_key(|record| same(record));
    let nearest = nearest.expect("one of two");
    assert_eq!(
        seen.lines().nth(same(nearest)),
        nearest.lines().nth(same(nearest))
    );
    panic!("only the ends of lines differ from the record");
}

/// The record of one of the two ways to multiply and add: `SUM or OTHER` is a line that has a sum for each.
fn recorded(way: usize) -> String {
    let line = |line: &str| match line.split_once(" or ") {
        Some((_, other)) if way == 1 => {
            let (before, _) = line.rsplit_once(", ").expect("a sum");
            format!("{before}, {other}\n")
        }
        Some((one, _)) => format!("{one}\n"),
        None => format!("{line}\n"),
    };
    SEEN.lines().map(line).collect()
}
