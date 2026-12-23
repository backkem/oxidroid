//! The smallest whole app: a word in the middle of the screen, and a square where the finger is, every pixel
//! written by hand.
//!
//! Android calls an activity on the app's main thread, which must be back soon. So the app has a thread of its
//! own that sleeps until it is told something or touched, and the main thread waits for it only where Android
//! takes back what the app was given: the window, the input.

#[cfg(any(test, target_os = "android"))]
mod paint;

#[cfg(target_os = "android")]
mod app;

#[cfg(target_os = "android")]
oxidroid_activity::activity!(app::begin);
