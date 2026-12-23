//! An answer that Java gives later, by calling back, as a future: what a binding returns for a
//! method that answers through a callback interface (`OutcomeReceiver` and its like). No async
//! runtime: any executor polls it, the callback's thread wakes it.

use core::future::Future;
use core::pin::Pin;
use core::task::{Context, Poll, Waker};
use std::sync::{Arc, Mutex};

struct Slot<T> {
    value: Option<T>,
    waker: Option<Waker>,
    /// The answerer is gone, with or without giving.
    done: bool,
}

/// The giving half: given to the callback.
pub struct Answerer<T> {
    slot: Arc<Mutex<Slot<T>>>,
}

/// The waiting half: a future of the answer, or of `None` when the answerer is gone without
/// giving one (Java dropped the callback).
pub struct Answer<T> {
    slot: Arc<Mutex<Slot<T>>>,
}

/// A new answer and the one who will give it.
pub fn answer<T>() -> (Answerer<T>, Answer<T>) {
    let slot = Arc::new(Mutex::new(Slot {
        value: None,
        waker: None,
        done: false,
    }));
    (Answerer { slot: slot.clone() }, Answer { slot })
}

fn lock<T>(slot: &Mutex<Slot<T>>) -> std::sync::MutexGuard<'_, Slot<T>> {
    slot.lock().unwrap_or_else(|p| p.into_inner())
}

impl<T> Answerer<T> {
    /// Gives the answer, and wakes whoever waits.
    pub fn give(self, value: T) {
        lock(&self.slot).value = Some(value);
        // `Drop` marks it done and wakes.
    }
}

impl<T> Drop for Answerer<T> {
    fn drop(&mut self) {
        let waker = {
            let mut s = lock(&self.slot);
            s.done = true;
            s.waker.take()
        };
        if let Some(w) = waker {
            w.wake();
        }
    }
}

impl<T> Future for Answer<T> {
    type Output = Option<T>;
    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<T>> {
        let mut s = lock(&self.slot);
        if let Some(v) = s.value.take() {
            return Poll::Ready(Some(v));
        }
        if s.done {
            return Poll::Ready(None);
        }
        s.waker = Some(cx.waker().clone());
        Poll::Pending
    }
}
