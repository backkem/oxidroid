//! A mouse, a keyboard and a clipboard, for a window that has them: what a phone's host never tells the interface.

use std::sync::Arc;
use std::time::Duration;

use masonry::accesskit::{Action, Role};
use masonry::core::keyboard::{Code, Key, KeyState, NamedKey};
use masonry::core::{
    CursorIcon, KeyboardEvent, PointerButton, PointerButtonEvent, PointerEvent, PointerId,
    PointerInfo, PointerScrollEvent, PointerState, PointerType, PointerUpdate, ScrollDelta,
    TextEvent,
};
use masonry::dpi::PhysicalPosition;
use masonry::layout::AsUnit;
use masonry::peniko::Blob;
use oxidroid_xilem::raster::Way;
use oxidroid_xilem::{App, Device, Fonts, Insets, Letters, Plain, Ui};
use xilem_masonry::WidgetView;
use xilem_masonry::view::{flex_col, label, portal, sized_box, text_button, text_input};

/// A text, a button that counts, and more than fits.
#[derive(Default)]
struct Desk {
    text: String,
    pressed: u32,
}

impl App for Desk {
    type Look = Plain;

    fn begin(_: &[u8], _: &Device) -> Desk {
        Desk::default()
    }

    fn view(&mut self) -> impl WidgetView<Desk> + use<> {
        portal(flex_col((
            text_input(self.text.clone(), |desk: &mut Desk, text| desk.text = text),
            text_button("Count", |desk: &mut Desk| desk.pressed += 1),
            sized_box(label("far down")).fixed_height(900.px()),
            text_button("Last", |desk: &mut Desk| desk.pressed += 100),
        )))
    }
}

fn desk() -> Ui<Desk> {
    let device = Device {
        insets: Insets::default(),
        dark: true,
        letters: Letters::DRAWN,
        still: true,
    };
    let font = include_bytes!("fonts/Roboto-Regular.ttf");
    let way = |_: &Desk, _: Duration| Way {
        threads: 1,
        changed_only: false,
    };
    let app = Desk::begin(&[], &device);
    let fonts = Fonts::Only(Blob::new(Arc::new(font)));
    let mut ui = Ui::new(app, device, (400, 400), 1.0, fonts, way).expect("an interface");
    ui.draw(Duration::ZERO).expect("a frame");
    ui
}

const MOUSE: PointerInfo = PointerInfo {
    pointer_id: Some(PointerId::PRIMARY),
    persistent_device_id: None,
    pointer_type: PointerType::Mouse,
};

fn at(x: f64, y: f64) -> PointerState {
    PointerState {
        position: PhysicalPosition::new(x, y),
        ..PointerState::default()
    }
}

fn button(state: PointerState) -> PointerButtonEvent {
    PointerButtonEvent {
        pointer: MOUSE,
        button: Some(PointerButton::Primary),
        state,
    }
}

fn click(ui: &mut Ui<Desk>, (x, y): (f64, f64)) {
    let _ = ui.pointer(PointerEvent::Move(PointerUpdate {
        pointer: MOUSE,
        current: at(x, y),
        coalesced: Vec::new(),
        predicted: Vec::new(),
    }));
    let _ = ui.pointer(PointerEvent::Down(button(at(x, y))));
    let _ = ui.pointer(PointerEvent::Up(button(at(x, y))));
}

fn key(ui: &mut Ui<Desk>, key: Key) -> bool {
    [KeyState::Down, KeyState::Up]
        .into_iter()
        .fold(false, |taken, state| {
            let event = KeyboardEvent {
                state,
                key: key.clone(),
                code: Code::Unidentified,
                ..KeyboardEvent::default()
            };
            taken | ui.text(TextEvent::Keyboard(event)).0
        })
}

/// The middle of what has this name.
fn named(ui: &mut Ui<Desk>, name: &str) -> (f64, f64) {
    let nth = usize::from(name != "Count");
    let there = ui.buttons()[nth].center();
    (there.x, there.y)
}

#[test]
fn a_mouse_presses_at_once_and_its_wheel_scrolls() {
    let mut ui = desk();
    let _ = ui.take_asked();
    let count = named(&mut ui, "Count");
    click(&mut ui, count);
    assert_eq!(ui.app().pressed, 1);

    // Over a text it looks as over a text.
    let _ = ui.pointer(PointerEvent::Move(PointerUpdate {
        pointer: MOUSE,
        current: at(count.0, count.1 - 34.0),
        coalesced: Vec::new(),
        predicted: Vec::new(),
    }));
    assert_eq!(ui.take_asked().cursor, Some(CursorIcon::Text));

    let _ = ui.pointer(PointerEvent::Scroll(PointerScrollEvent {
        pointer: MOUSE,
        delta: ScrollDelta::PixelDelta(PhysicalPosition::new(0.0, -2000.0)),
        state: at(200.0, 200.0),
    }));
    ui.draw(Duration::ZERO).expect("a frame");
    let last = named(&mut ui, "Last");
    assert!(last.1 < 400.0, "it is still out of sight: {last:?}");
    click(&mut ui, last);
    assert_eq!(ui.app().pressed, 101);
}

#[test]
fn a_keyboard_writes_and_goes_from_one_to_the_next() {
    let mut ui = desk();
    let _ = ui.focus(true);
    // What scrolls has the keys first, and then the text in it.
    assert!(key(&mut ui, Key::Named(NamedKey::Tab)));
    assert!(key(&mut ui, Key::Named(NamedKey::Tab)));
    assert_eq!(ui.take_asked().writes, Some(true));
    for letter in ["h", "i"] {
        assert!(key(&mut ui, Key::Character(letter.into())));
    }
    let _ = ui.text(TextEvent::ClipboardPaste(" there".into()));
    assert_eq!(ui.app().text, "hi there");

    // To the button, which Enter presses; and the text is no longer written.
    assert!(key(&mut ui, Key::Named(NamedKey::Tab)));
    assert_eq!(ui.take_asked().writes, Some(false));
    let _ = key(&mut ui, Key::Named(NamedKey::Enter));
    assert_eq!(ui.app().pressed, 1);
    assert!(
        !key(&mut ui, Key::Named(NamedKey::F5)),
        "nobody has a use for it"
    );
}

#[test]
fn who_does_not_see_it_brings_it_into_sight_and_presses_it() {
    let mut ui = desk();
    let buttons = ui.spoken();
    let mut buttons = buttons
        .iter()
        .filter(|(_, node)| node.role() == Role::Button);
    let last = buttons.nth(1).expect("the last button").0;
    assert!(ui.buttons()[1].y0 > 400.0);
    let _ = ui.access(last, Action::ScrollIntoView);
    ui.draw(Duration::ZERO).expect("a frame");
    assert!(ui.buttons()[1].y1 <= 400.0);
    let _ = ui.access(last, Action::Click);
    assert_eq!(ui.app().pressed, 100);
}
