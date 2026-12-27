//! Java package `android.view`.

pub mod inputmethod;

mod action_mode;
mod action_mode_callback;
mod attached_surface_control;
mod display;
mod haptic_feedback_constants;
mod key_event;
mod menu;
mod menu_item;
mod surface;
mod surface_control;
mod surface_control_builder;
mod surface_control_transaction;
#[allow(
    clippy::module_inception,
    reason = "the class of the package's own name"
)]
mod view;
mod view_configuration;
mod view_group;
mod view_group_layout_params;
mod view_on_apply_window_insets_listener;
mod window;
mod window_insets;
mod window_insets_controller;
mod window_insets_type;

pub use action_mode::ActionMode;
pub use action_mode_callback::{
    ActionModeCallback, ActionModeCallbackImpl, ActionModeCallbackRust,
};
pub use attached_surface_control::AttachedSurfaceControl;
pub use display::Display;
pub use haptic_feedback_constants::HapticFeedbackConstants;
pub use key_event::KeyEvent;
pub use menu::Menu;
pub use menu_item::MenuItem;
pub use surface::Surface;
pub use surface_control::SurfaceControl;
pub use surface_control_builder::SurfaceControlBuilder;
pub use surface_control_transaction::SurfaceControlTransaction;
pub use view::View;
pub use view_configuration::{ViewConfiguration, ViewParent};
pub use view_group::ViewGroup;
pub use view_group_layout_params::ViewGroupLayoutParams;
pub use view_on_apply_window_insets_listener::{
    ViewOnApplyWindowInsetsListener, ViewOnApplyWindowInsetsListenerImpl,
    ViewOnApplyWindowInsetsListenerRust,
};
pub use window::Window;
pub use window_insets::WindowInsets;
pub use window_insets_controller::WindowInsetsController;
pub use window_insets_type::WindowInsetsType;
