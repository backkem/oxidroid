//! What an app looks like, as far as its host must know it: [`Look`], and [`Scroll`] for what moves under a
//! finger.

use std::time::Duration;

use masonry::accesskit::Role;
use masonry::core::{DefaultProperties, ErasedAction, Widget, WidgetMut, WidgetRef};
use masonry::layout::{AsUnit, Dim, Length};
use masonry::properties::Padding;
use masonry::theme::{ZYNC_800, default_property_set};
use masonry::widgets::ButtonPress;
use xilem_masonry::WidgetView;
use xilem_masonry::style::Style;
use xilem_masonry::view::{MainAxisAlignment, flex_col, flex_row, label, sized_box, text_button};

use crate::Device;

/// A look: what an app's views are drawn with, and the little of it that the host needs. An app that has none of
/// its own takes [`Plain`]; one that has says its theme, whether that is light, and what scrolls.
///
/// ```
/// use oxidroid_xilem::{Device, Look, Wheel};
///
/// struct Ours;
///
/// struct Theme { dark: bool, words: f32 }
///
/// impl Look for Ours {
///     type Theme = Theme;
///     type Scroll = Wheel;
///
///     fn theme(device: &Device) -> Theme {
///         Theme { dark: device.dark, words: device.letters.size(16.0) }
///     }
///
///     fn light(theme: &Theme) -> bool {
///         !theme.dark
///     }
/// }
/// ```
pub trait Look: 'static {
    /// What a view is drawn with: its colours, its distances.
    type Theme;

    /// What moves under a finger: [`Wheel`], if that is Masonry's own.
    type Scroll: Scroll;

    /// The theme on `device`: by day or by night, with the letters as large as its user has them.
    fn theme(device: &Device) -> Self::Theme;

    /// Whether the ground is light: Android then writes on its bars in dark.
    fn light(theme: &Self::Theme) -> bool;

    /// What Masonry's widgets have where a view says nothing.
    fn defaults() -> DefaultProperties {
        default_property_set()
    }

    /// Whether a widget's action is a press, to be felt under the finger.
    fn pressed(action: &ErasedAction) -> bool {
        action.is::<ButtonPress>()
    }

    /// The one thing the host shows by itself: a card over the app, `top` below the window's edge, that the app ended
    /// badly last time. `line` says it, in a sentence; `share` sends the whole of it, `close` takes the card away.
    /// An app that wants none of it says so (`App::TELLS_ENDING`).
    fn ended<S: 'static>(
        line: &str,
        top: f64,
        _theme: &Self::Theme,
        share: fn(&mut S),
        close: fn(&mut S),
    ) -> impl WidgetView<S> + use<Self, S> {
        let ways = flex_row((text_button("Share", share), text_button("Close", close)))
            .main_axis_alignment(MainAxisAlignment::End);
        let card = sized_box(flex_col((label(line), ways)))
            .padding(16.px())
            .corner_radius(8.px())
            .background_color(ZYNC_800);
        sized_box(card.dims((Dim::Stretch, Dim::MaxContent))).padding(Padding {
            top: Length::px(top + 8.0),
            ..Padding::horizontal(12.px())
        })
    }
}

/// What moves under a finger, and how it goes on when that lets go.
///
/// The host moves it, as a wheel would, and it has to. What a finger is about, a press or a drag, is known only once
/// it has gone some way; a widget of Masonry's takes the pointer as it comes down or never, so what scrolls cannot
/// take it from the button that has it, nor have that button wait before it looks pressed. The host waits, then lets
/// the button go. If a widget could take the pointer over, and Masonry's `Portal` heeded a drag, the host
/// would hand each touch on as it is, and this trait would be gone.
///
/// `Portal` heeds a wheel alone, so it stands still when the finger lets go. What goes on by itself is a widget of the
/// look's own: it answers a wheel too, and this says how it is held and let go.
pub trait Scroll: 'static {
    /// Whether `widget` is something that scrolls. What says yes though all of it is seen makes a press on
    /// it be shown a tenth of a second late, and does no other harm.
    fn scrolls(widget: &WidgetRef<'_, dyn Widget>) -> bool {
        widget.accessibility_role() == Role::ScrollView
    }

    /// A finger came down on it: it stands still from now on. Whether it was still going, and so the finger
    /// presses nothing.
    fn hold(_scroll: WidgetMut<'_, dyn Widget>) -> bool {
        false
    }

    /// The finger that moved it let go at `now`. `went` is where it was lately, the latest last, in logical pixels
    /// down the window, each with its time by the same clock. How fast it goes on, in logical pixels a second.
    fn let_go(
        _scroll: WidgetMut<'_, dyn Widget>,
        _went: &[(Duration, f64)],
        _now: Duration,
    ) -> f64 {
        0.0
    }
}

/// What scrolls by a wheel, as Masonry's `Portal` and `VirtualScroll` do: it goes as far as the finger does, and
/// stands still when that lets go.
#[derive(Clone, Copy, Debug)]
pub struct Wheel;

impl Scroll for Wheel {}

/// Masonry's own look, for an app that has none: light on dark, by day too.
#[derive(Clone, Copy, Debug)]
pub struct Plain;

impl Look for Plain {
    type Theme = ();
    type Scroll = Wheel;

    fn theme(_: &Device) {}

    fn light((): &()) -> bool {
        false
    }
}
