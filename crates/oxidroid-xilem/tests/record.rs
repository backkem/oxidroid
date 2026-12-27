//! `oxi-view`'s own record (its `tests/record.rs`) holds for an Android app as well.

mod host {
    pub use oxidroid_xilem::*;
}
#[path = "../../oxi-view/tests/record/mod.rs"]
mod record;

use host::{App, Device, Plain};
use xilem_masonry::WidgetView;

struct Counter {
    count: u32,
}

impl App for Counter {
    type Look = Plain;

    fn begin(_: &[u8], _: &Device) -> Counter {
        Counter { count: 0 }
    }

    fn view(&mut self) -> impl WidgetView<Counter> + use<> {
        record::counter(self.count)
    }
}

struct List {
    chosen: Option<u32>,
}

impl App for List {
    type Look = Plain;

    fn begin(_: &[u8], _: &Device) -> List {
        List { chosen: None }
    }

    fn view(&mut self) -> impl WidgetView<List> + use<> {
        record::list(self.chosen)
    }
}

#[test]
fn the_same_pixels() {
    record::holds(
        Counter::begin(&[], &record::DEVICE),
        List::begin(&[], &record::DEVICE),
        1,
    );
}
