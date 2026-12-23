//! A camera opened: the steps from Android's list of cameras to frames, and back.

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use crate::ffi::{self, Device, Manager, Reader, Repeating};
use crate::{Error, Event, Facing, Lost, Want, choose};

/// Frames the reader holds at most: one with the closure, one newer, one on its way.
const FRAMES: i32 = 3;

type Sink = Box<dyn FnMut(Event<'_>) + Send>;

/// The closures of the open cameras, each by the number Android's callbacks are given in place of a
/// pointer: a callback that comes late finds none and does nothing.
static SINKS: Mutex<BTreeMap<usize, Arc<Mutex<Option<Sink>>>>> = Mutex::new(BTreeMap::new());

fn lock<T: ?Sized>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Runs `f` with the closure of the camera `key`, if that is still open; it stays open until then.
fn with_sink(key: usize, f: impl FnOnce(&mut Sink)) {
    let sink = lock(&SINKS).get(&key).cloned();
    if let Some(sink) = sink
        && let Some(sink) = lock(&sink).as_mut()
    {
        f(sink);
    }
}

/// A frame waits in the camera's reader (on the reader's thread).
pub(crate) fn frame_waits(key: usize, reader: &ffi::Waiting<'_>) {
    with_sink(key, |sink| {
        reader.newest(|grey| sink(Event::Frame(grey)));
    });
}

/// The camera is gone (on the camera service's callback thread).
pub(crate) fn lost(key: usize, why: Lost) {
    with_sink(key, |sink| sink(Event::Lost(why)));
}

/// A closure's place among [`SINKS`]: taken out when dropped, once the closure has returned.
struct Place(usize);

impl Place {
    fn new(sink: Sink) -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(1);
        let key = NEXT.fetch_add(1, Ordering::Relaxed);
        lock(&SINKS).insert(key, Arc::new(Mutex::new(Some(sink))));
        Self(key)
    }
}

impl Drop for Place {
    fn drop(&mut self) {
        let sink = lock(&SINKS).remove(&self.0);
        if let Some(sink) = sink {
            let ended = lock(&sink).take();
            drop(ended);
        }
    }
}

/// An open camera. Dropping it closes it; no call of its closure is running or comes after. Not to
/// be dropped by the closure itself, which would wait for its own end.
pub struct Camera {
    size: (u32, u32),
    turn: u32,
    // In the order they end: the closure, the frames, the camera, where the frames went.
    _place: Place,
    _repeating: Repeating,
    _device: Device,
    _reader: Reader,
}

impl Camera {
    /// Opens the camera `want` describes and has it take frames, each handed to `sink` on a thread
    /// of Android's. Waits for the camera service.
    pub fn open(want: Want, sink: impl FnMut(Event<'_>) + Send + 'static) -> Result<Self, Error> {
        let manager = Manager::new()?;
        let mut cameras = Vec::new();
        for id in manager.ids()? {
            let about = manager.about(&id)?;
            if let Some(size) = choose(&about.sizes, want.size) {
                cameras.push((id, about, size));
            }
        }
        let i = cameras
            .iter()
            .position(|(_, about, _)| about.facing == want.facing)
            .unwrap_or(0);
        if cameras.is_empty() {
            return Err(Error::None);
        }
        let (id, about, size) = cameras.swap_remove(i);
        let place = Place::new(Box::new(sink));
        let reader = Reader::new(size, FRAMES, place.0)?;
        let device = manager.open(&id, place.0)?;
        let repeating = Repeating::start(&device, &reader)?;
        Ok(Self {
            size: (size.0.unsigned_abs(), size.1.unsigned_abs()),
            turn: about.turn,
            _place: place,
            _repeating: repeating,
            _device: device,
            _reader: reader,
        })
    }

    /// A frame's width and height.
    pub fn size(&self) -> (u32, u32) {
        self.size
    }

    /// The degrees (0, 90, 180 or 270) a frame is turned clockwise to stand upright while the phone is
    /// held in its natural way.
    pub fn turn(&self) -> u32 {
        self.turn
    }
}

/// What Android says of a camera, as far as it matters here.
pub(crate) struct About {
    pub(crate) facing: Facing,
    pub(crate) turn: u32,
    /// The sizes of the frames a program can read.
    pub(crate) sizes: Vec<(i32, i32)>,
}
