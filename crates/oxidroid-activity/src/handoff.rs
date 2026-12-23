//! The hand-off from the main thread, where Android's callbacks arrive, to the app thread, where
//! the app runs: a queue of commands in order, each acknowledged when the app thread is done with
//! it, so that a callback that must not return before the app has acted (the window going away,
//! the input queue going away) can wait for exactly that.
//!
//! Beside it, for changes said from any thread to every app thread ([`Wakers`], [`Changes`],
//! [`Seen`]): a process may hold two activities, and so two app threads, at once.
//!
//! There is no Android in it. Waking the app thread is the caller's, by its looper's `Waker`.
//!
//! **The waits are not bounded, and need not be.** A wait ends when the app thread acknowledges
//! the command, or when the hand-off is closed. The app thread acknowledges every command it
//! takes (the acknowledgement is the [`Taken`] guard's drop, so no path forgets it) and closes the
//! hand-off when it ends ([`Closer`]), however it ends, by a panic
//! too. So a waiting main thread is never left with a live process and a dead app thread.

use std::collections::{BTreeMap, VecDeque};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Condvar, Mutex, MutexGuard, PoisonError};

/// A queue of commands from one thread to another, with acknowledgements.
pub struct Handoff<C> {
    inbox: Mutex<Inbox<C>>,
    changed: Condvar,
}

struct Inbox<C> {
    queue: VecDeque<(u64, C)>,
    /// The number of the last command posted.
    posted: u64,
    /// Every command up to this number is done.
    done: u64,
    /// The app thread has ended: nothing more is taken, every wait returns.
    closed: bool,
}

/// The number of a posted command, to wait for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Ticket(u64);

/// A command taken by the app thread. It is acknowledged when this is dropped: after the app
/// thread has acted on it.
pub struct Taken<'a, C> {
    handoff: &'a Handoff<C>,
    ticket: Ticket,
    command: Option<C>,
}

/// Closes the hand-off when dropped: the app thread holds one for as long as it runs.
pub struct Closer<'a, C>(&'a Handoff<C>);

impl<C> Default for Handoff<C> {
    fn default() -> Self {
        Handoff {
            inbox: Mutex::new(Inbox {
                queue: VecDeque::new(),
                posted: 0,
                done: 0,
                closed: false,
            }),
            changed: Condvar::new(),
        }
    }
}

impl<C> Handoff<C> {
    /// An empty hand-off.
    pub fn new() -> Self {
        Self::default()
    }

    fn inbox(&self) -> MutexGuard<'_, Inbox<C>> {
        // Nothing here panics while holding the lock, and a panic elsewhere aborts.
        self.inbox.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Main side: queues `command`. Once closed, the command is dropped at once, and its ticket
    /// counts as done.
    pub fn post(&self, command: C) -> Ticket {
        let mut inbox = self.inbox();
        inbox.posted += 1;
        let ticket = Ticket(inbox.posted);
        if inbox.closed {
            inbox.done = inbox.posted;
            drop(inbox);
            drop(command);
        } else {
            inbox.queue.push_back((ticket.0, command));
        }
        ticket
    }

    /// Main side: returns once the command of `ticket`, and every one before it, is done, or the
    /// hand-off is closed.
    pub fn wait(&self, ticket: Ticket) {
        let mut inbox = self.inbox();
        while inbox.done < ticket.0 && !inbox.closed {
            inbox = self
                .changed
                .wait(inbox)
                .unwrap_or_else(PoisonError::into_inner);
        }
    }

    /// App side: the next command, if one is queued.
    pub fn take(&self) -> Option<Taken<'_, C>> {
        let (n, command) = self.inbox().queue.pop_front()?;
        Some(Taken {
            handoff: self,
            ticket: Ticket(n),
            command: Some(command),
        })
    }

    /// App side: a guard that closes the hand-off when the app thread ends.
    pub fn closer(&self) -> Closer<'_, C> {
        Closer(self)
    }

    fn close(&self) {
        let left = {
            let mut inbox = self.inbox();
            inbox.closed = true;
            inbox.done = inbox.posted;
            std::mem::take(&mut inbox.queue)
        };
        self.changed.notify_all();
        // Commands no one will take are dropped here, outside the lock: a lease among them is
        // given back.
        drop(left);
    }
}

impl<C> Taken<'_, C> {
    /// The command, to act on. The guard stays, and acknowledges when dropped.
    pub fn command(&mut self) -> Option<C> {
        self.command.take()
    }

    /// Its number.
    pub fn ticket(&self) -> Ticket {
        self.ticket
    }
}

impl<C> Drop for Taken<'_, C> {
    fn drop(&mut self) {
        // A command not taken out is dropped before it is acknowledged.
        drop(self.command.take());
        let mut inbox = self.handoff.inbox();
        inbox.done = inbox.done.max(self.ticket.0);
        drop(inbox);
        self.handoff.changed.notify_all();
    }
}

impl<C> Drop for Closer<'_, C> {
    fn drop(&mut self) {
        self.0.close();
    }
}

/// The app threads a change must reach, each by its own entry. A process may hold two activities,
/// and so two app threads, at once (one made while the other is still going: an alias opened with
/// its task cleared, an answer from the lock screen): a thread that ends takes its own entry away
/// and leaves the other's.
pub struct Wakers<W> {
    entries: Mutex<(u64, BTreeMap<u64, W>)>,
}

impl<W> Default for Wakers<W> {
    fn default() -> Self {
        Self::new()
    }
}

impl<W> Wakers<W> {
    /// None yet.
    pub const fn new() -> Self {
        Self {
            entries: Mutex::new((0, BTreeMap::new())),
        }
    }

    /// Adds a thread's waker; the number to take it away by.
    pub fn add(&self, waker: W) -> u64 {
        let mut entries = self.entries.lock().unwrap_or_else(PoisonError::into_inner);
        entries.0 += 1;
        let id = entries.0;
        entries.1.insert(id, waker);
        id
    }

    /// Takes away the waker added as `id`, and no other.
    pub fn remove(&self, id: u64) {
        let mut entries = self.entries.lock().unwrap_or_else(PoisonError::into_inner);
        entries.1.remove(&id);
    }

    /// Calls `wake` with each waker there is.
    pub fn each(&self, mut wake: impl FnMut(&W)) {
        let entries = self.entries.lock().unwrap_or_else(PoisonError::into_inner);
        for waker in entries.1.values() {
            wake(waker);
        }
    }
}

/// A change said to every app thread: a number that goes up at each change. Each thread keeps the
/// last it has seen ([`Seen`]), so no thread takes the change from another.
pub struct Changes(AtomicU64);

impl Default for Changes {
    fn default() -> Self {
        Self::new()
    }
}

impl Changes {
    /// No change yet.
    pub const fn new() -> Self {
        Self(AtomicU64::new(0))
    }

    /// Says one more change.
    pub fn say(&self) {
        self.0.fetch_add(1, Ordering::AcqRel);
    }
}

/// What one thread has seen of a [`Changes`].
pub struct Seen(u64);

impl Seen {
    /// Everything said of `changes` so far.
    pub fn now(changes: &Changes) -> Self {
        Self(changes.0.load(Ordering::Acquire))
    }

    /// Whether `changes` has said something since this thread last looked; marks it seen.
    pub fn news(&mut self, changes: &Changes) -> bool {
        let now = changes.0.load(Ordering::Acquire);
        let news = now != self.0;
        self.0 = now;
        news
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::thread;

    /// A command that records, when the app thread acts on it, that it was acted on.
    struct Act(u64, Arc<Mutex<Vec<u64>>>);

    fn app_thread(h: Arc<Handoff<Act>>, stop_after: Option<u64>) -> thread::JoinHandle<()> {
        thread::spawn(move || {
            let _closer = h.closer();
            loop {
                let Some(mut taken) = h.take() else {
                    thread::yield_now();
                    continue;
                };
                if let Some(Act(n, log)) = taken.command() {
                    // Acting takes a while: a wait that returned early would not see it.
                    thread::sleep(std::time::Duration::from_micros(50));
                    log.lock().unwrap().push(n);
                    if stop_after == Some(n) {
                        return;
                    }
                }
            }
        })
    }

    /// Law: commands are acted on in the order posted, each once, and a wait returns only
    /// after its command (and every one before it) was acted on.
    #[test]
    fn in_order_and_waited_for() {
        for _ in 0..20 {
            let h = Arc::new(Handoff::new());
            let log = Arc::new(Mutex::new(Vec::new()));
            let app = app_thread(h.clone(), Some(200));
            for n in 1..=200 {
                let t = h.post(Act(n, log.clone()));
                if n % 7 == 0 {
                    h.wait(t);
                    let seen = log.lock().unwrap().clone();
                    assert_eq!(seen, (1..=n).collect::<Vec<_>>());
                }
            }
            app.join().unwrap();
            assert_eq!(*log.lock().unwrap(), (1..=200).collect::<Vec<_>>());
        }
    }

    /// Law: once the app thread has ended, every wait returns and every command posted or left
    /// in the queue is dropped (a lease in it is given back).
    #[test]
    fn closed_waits_return_and_commands_are_dropped() {
        static DROPPED: AtomicU64 = AtomicU64::new(0);
        struct Lease;
        impl Drop for Lease {
            fn drop(&mut self) {
                DROPPED.fetch_add(1, Ordering::SeqCst);
            }
        }
        let h: Arc<Handoff<Lease>> = Arc::new(Handoff::new());
        let first = h.post(Lease);
        let second = h.post(Lease);
        // The app thread takes and acts on the first, then ends.
        let app = {
            let h = h.clone();
            thread::spawn(move || {
                let _closer = h.closer();
                let taken = h.take().unwrap();
                assert_eq!(taken.ticket(), first);
            })
        };
        app.join().unwrap();
        h.wait(second);
        assert_eq!(DROPPED.load(Ordering::SeqCst), 2);
        let third = h.post(Lease);
        h.wait(third);
        assert_eq!(DROPPED.load(Ordering::SeqCst), 3);
        assert!(h.take().is_none());
    }

    /// Law: a wait for a command taken but not taken out still returns, the command dropped first.
    #[test]
    fn taken_and_dropped_is_acknowledged() {
        let h: Handoff<u8> = Handoff::new();
        let t = h.post(1);
        drop(h.take());
        h.wait(t);
    }

    #[test]
    fn a_change_reaches_the_second_thread_after_the_first_is_gone() {
        let wakers = Wakers::new();
        let woken = Mutex::new(Vec::new());
        let changes = Changes::new();
        let first = wakers.add("first");
        let mut first_seen = Seen::now(&changes);
        let _second = wakers.add("second");
        let mut second_seen = Seen::now(&changes);
        // A change while both live reaches both, and one looking does not take it from the other.
        changes.say();
        wakers.each(|w| woken.lock().unwrap().push(*w));
        assert!(first_seen.news(&changes));
        assert!(!first_seen.news(&changes));
        assert!(second_seen.news(&changes));
        assert_eq!(*woken.lock().unwrap(), ["first", "second"]);
        // The first ends: it takes away its own waker only.
        wakers.remove(first);
        woken.lock().unwrap().clear();
        changes.say();
        wakers.each(|w| woken.lock().unwrap().push(*w));
        assert_eq!(*woken.lock().unwrap(), ["second"]);
        assert!(second_seen.news(&changes));
    }

    #[test]
    fn a_thread_made_after_a_change_starts_with_it_seen() {
        let changes = Changes::new();
        changes.say();
        let mut seen = Seen::now(&changes);
        assert!(!seen.news(&changes));
        changes.say();
        changes.say();
        assert!(seen.news(&changes));
        assert!(!seen.news(&changes));
    }

    #[test]
    fn removing_twice_or_an_unknown_number_takes_nothing() {
        let wakers = Wakers::new();
        let a = wakers.add(1);
        let b = wakers.add(2);
        assert_ne!(a, b);
        wakers.remove(a);
        wakers.remove(a);
        wakers.remove(99);
        let mut left = Vec::new();
        wakers.each(|w| left.push(*w));
        assert_eq!(left, [2]);
    }
}
