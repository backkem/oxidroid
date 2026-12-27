//! The same taps, font and times give the same pixels wherever this runs: on Windows, on Linux, as a component; by
//! `oxidroid-xilem` (its own `tests/record.rs`) and without it.

mod host {
    pub use oxi_view::*;
}
#[path = "record/mod.rs"]
mod record;

use host::{App, Plain};
use xilem_masonry::WidgetView;

struct Counter {
    count: u32,
}

impl App for Counter {
    type Look = Plain;

    fn view(&mut self) -> impl WidgetView<Counter> + use<> {
        record::counter(self.count)
    }
}

struct List {
    chosen: Option<u32>,
}

impl App for List {
    type Look = Plain;

    fn view(&mut self) -> impl WidgetView<List> + use<> {
        record::list(self.chosen)
    }
}

#[test]
fn the_same_pixels() {
    record::holds(Counter { count: 0 }, List { chosen: None }, 1);
}

/// A component has one thread.
#[cfg(not(target_family = "wasm"))]
#[test]
fn the_same_pixels_by_several_threads() {
    record::holds(Counter { count: 0 }, List { chosen: None }, 3);
}
