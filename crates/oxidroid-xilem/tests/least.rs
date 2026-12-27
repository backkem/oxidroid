//! The least an app must say to be shown, and what the driver does for it, on the build machine: the app is
//! drawn with [`Plain`], which has nothing of its own.

use std::ops::Range;
use std::sync::Arc;
use std::time::Duration;

use masonry::layout::AsUnit;
use masonry::peniko::{Blob, Color};
use oxidroid_xilem::raster::Way;
use oxidroid_xilem::{
    App, Device, Fonts, Input, Insets, Last, LetGo, Letters, Look, Phase, Plain, Size, Touch, Ui,
    WayBack,
};
use xilem_masonry::WidgetView;
use xilem_masonry::style::Style;
use xilem_masonry::view::{flex_col, label, portal, sized_box, text_button};

const SIZE: (u32, u32) = (400, 800);

/// One screen that scrolls: how often there was news, a button that asks to share, and more than fits.
struct Least {
    wish: Option<&'static str>,
    news: u32,
    let_go: Option<LetGo>,
    /// What it heard of its window, and of touches of its own: those whose finger came down in the window's lowest
    /// tenth.
    windows: Vec<Option<Size>>,
    own: Vec<Phase>,
}

impl App for Least {
    type Look = Plain;

    fn begin(_: &[u8], _: &Device) -> Least {
        Least {
            wish: None,
            news: 0,
            let_go: None,
            windows: Vec::new(),
            own: Vec::new(),
        }
    }

    fn view(&mut self) -> impl WidgetView<Least> + use<> {
        let share = |app: &mut Least| app.wish = Some("share");
        let tall = sized_box(label("far down"))
            .fixed_width(100.px())
            .fixed_height(900.px())
            .background_color(Color::from_rgb8(0x20, 0x60, 0xa0));
        portal(flex_col((
            label(self.news.to_string()),
            text_button("Share", share),
            tall,
        )))
    }

    fn news(&mut self) {
        self.news += 1;
    }

    fn window(&mut self, window: Option<Size>) {
        self.windows.push(window);
    }

    fn touched(&mut self, touch: &Input) -> bool {
        let Input::Touch { phase, y, .. } = *touch else {
            return false;
        };
        let own = !self.own.is_empty() || y >= 720.0;
        if own {
            self.own.push(phase);
        }
        own
    }

    fn let_go(&mut self, how: LetGo) {
        self.let_go = Some(how);
    }
}

fn device(dark: bool) -> Device {
    Device {
        insets: Insets::default(),
        dark,
        letters: Letters::DRAWN,
        still: true,
    }
}

fn least() -> Ui<Least> {
    let font = include_bytes!("fonts/Roboto-Regular.ttf");
    let fonts = Fonts::Only(Blob::new(Arc::new(font)));
    let way = |_: &Least, _: Duration| Way {
        threads: 1,
        changed_only: true,
    };
    let app = Least::begin(&[], &device(false));
    let mut ui = Ui::new(app, device(false), SIZE, 2.0, fonts, way).expect("an interface");
    ui.draw(Duration::ZERO).expect("a frame");
    ui
}

fn draw(ui: &mut Ui<Least>) -> Option<Range<u32>> {
    ui.draw(Duration::ZERO).expect("a frame")
}

/// Whether the host is told that something was pressed.
fn tap(ui: &mut Ui<Least>, button: usize) -> bool {
    let at = ui.buttons()[button].center();
    let _ = ui.touch(Touch::Down(at.x, at.y), Duration::ZERO);
    ui.touch(Touch::Up(at.x, at.y), Duration::ZERO).acted
}

#[test]
fn what_an_app_does_not_say_is_androids_own() {
    let ui = least();
    assert_eq!(ui.app().way_back(), WayBack::Androids);
    assert_eq!(ui.app().light_bars(&device(false)), [false; 2]);
    assert!(ui.app().kept().is_empty());
}

#[test]
fn a_press_leaves_its_wish_for_the_host() {
    let mut ui = least();
    assert!(tap(&mut ui, 0));
    assert_eq!(ui.take(|app| app.wish.take()), Some("share"));
}

fn finger(phase: Phase, y: f32) -> Input {
    Input::Touch {
        phase,
        pointer: 0,
        pointers: 1,
        x: 200.0,
        y,
        at: Duration::ZERO,
    }
}

/// A layer of the app's own has its touches: wherever a gesture goes, it stays with who had its first finger.
#[test]
fn a_gesture_is_all_the_apps_or_all_the_interfaces() {
    let mut ui = least();
    // Down on the interface, and dragged onto the layer: none of it is the app's.
    assert!(!ui.keeps(&finger(Phase::Down, 100.0)));
    assert!(!ui.keeps(&finger(Phase::Move, 750.0)));
    assert!(!ui.keeps(&finger(Phase::Up, 750.0)));
    // Down on the layer, and dragged off it.
    assert!(ui.keeps(&finger(Phase::Down, 750.0)));
    assert!(ui.keeps(&finger(Phase::Move, 100.0)));
    assert!(ui.keeps(&finger(Phase::Up, 100.0)));
    assert_eq!(ui.app().own, [Phase::Down, Phase::Move, Phase::Up]);
}

#[test]
fn an_app_that_hears_of_its_window_may_leave_a_wish() {
    let mut ui = least();
    let size = Size {
        width: 400,
        height: 800,
        scale: 2.0,
    };
    assert!(ui.laid(Some(size)).acted && ui.laid(None).acted);
    assert_eq!(ui.app().windows, [Some(size), None]);
}

/// The phone does what the app wishes only when the host is told that there may be a wish: a step back and
/// news leave one as a press does.
#[test]
fn a_wish_of_a_step_back_or_of_news_is_not_left_lying() {
    let mut ui = least();
    assert!(ui.back().acted && ui.news().acted);
    assert!(!ui.device(device(true)).acted);
}

#[test]
fn only_what_the_news_changed_is_drawn() {
    let mut ui = least();
    assert!(draw(&mut ui).is_none_or(|rows| rows.is_empty()));
    assert!(ui.change(App::news).frame);
    let rows = draw(&mut ui).expect("a word");
    assert!(rows.len() < 200, "only about the word: {rows:?}");
}

/// Masonry's own scrolling heeds a wheel and no finger: the driver makes the one of the other, also where the
/// finger came down on a button, which then is not pressed.
#[test]
fn a_finger_scrolls_what_heeds_a_wheel() {
    let mut ui = least();
    let button = ui.buttons()[0];
    let (at, ms) = (button.center(), Duration::from_millis);
    let _ = ui.touch(Touch::Down(at.x, at.y), ms(0));
    for step in 1..=10_u32 {
        let y = at.y - 20.0 * f64::from(step);
        let _ = ui.touch(Touch::Move(at.x, y), ms(8 * u64::from(step)));
    }
    let _ = ui.touch(Touch::Up(at.x, at.y - 200.0), ms(80));
    draw(&mut ui);
    assert_eq!(ui.app().wish, None);
    let went = button.y0 - ui.buttons()[0].y0;
    // All of the finger's way but what it took to be no press.
    assert!((180.0..=200.0).contains(&went), "{went}");
    // It is heard of, and nothing goes on by itself.
    let how = ui.app().let_go.expect("told");
    assert_eq!((how.speed, how.far), (0.0, -100.0));
}

#[test]
fn how_it_ended_lies_over_any_app() {
    let mut ui = least();
    let _ = ui.tell_ended(Last {
        line: "It stopped by itself.".to_owned(),
        text: "all of it".to_owned(),
    });
    assert_eq!(ui.place(), ("its one screen", true));
    draw(&mut ui);
    let count = ui.buttons().len();
    assert_eq!(count, 3, "the app's own, and the card's two");
    tap(&mut ui, count - 2);
    assert_eq!(ui.take_share().as_deref(), Some("all of it"));
    tap(&mut ui, count - 1);
    assert_eq!(ui.place(), ("its one screen", false));
    assert_eq!(ui.app().wish, None);
}

/// A look is a theme and a word on it; the rest has an answer.
#[test]
fn a_look_of_ones_own_needs_little() {
    struct Ours;
    impl Look for Ours {
        type Theme = bool;
        type Scroll = oxidroid_xilem::Wheel;
        fn theme(device: &Device) -> bool {
            device.dark
        }
        fn light(dark: &bool) -> bool {
            !dark
        }
    }
    struct One;
    impl App for One {
        type Look = Ours;
        fn begin(_: &[u8], _: &Device) -> One {
            One
        }
        fn view(&mut self) -> impl WidgetView<One> + use<> {
            label("one")
        }
    }
    assert_eq!(One.light_bars(&device(false)), [true; 2]);
    assert_eq!(One.light_bars(&device(true)), [false; 2]);
}
