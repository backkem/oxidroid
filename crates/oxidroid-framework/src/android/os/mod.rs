//! Java package `android.os`.

mod battery_manager;
mod binder;
mod bundle;
mod looper;
mod outcome_receiver;
mod persistable_bundle;
mod power_manager;

pub use battery_manager::BatteryManager;
pub use binder::Binder;
pub use bundle::{Bundle, IBinder, Parcelable};
pub use looper::Looper;
pub(crate) use outcome_receiver::Once;
pub use outcome_receiver::{Outcome, OutcomeReceiver, OutcomeReceiverImpl, OutcomeReceiverRust};
pub use persistable_bundle::PersistableBundle;
pub use power_manager::PowerManager;
