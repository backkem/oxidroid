//! Java package `android.view`.

mod haptic_feedback_constants;
#[allow(
    clippy::module_inception,
    reason = "the class of the package's own name"
)]
mod view;
mod view_on_apply_window_insets_listener;
mod window;
mod window_insets;
mod window_insets_controller;
mod window_insets_type;

pub use haptic_feedback_constants::HapticFeedbackConstants;
pub use view::View;
pub use view_on_apply_window_insets_listener::{
    ViewOnApplyWindowInsetsListener, ViewOnApplyWindowInsetsListenerImpl,
    ViewOnApplyWindowInsetsListenerRust,
};
pub use window::Window;
pub use window_insets::WindowInsets;
pub use window_insets_controller::WindowInsetsController;
pub use window_insets_type::WindowInsetsType;
