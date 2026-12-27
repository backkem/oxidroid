//! A speaker or a microphone, open for as long as it is held: a thread of its own opens it, waits, and opens it again
//! when what it was on has gone.

use std::fmt;
use std::sync::mpsc::{Receiver, Sender, channel, sync_channel};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use crate::ffi::{Moment, Side, Stream};
use crate::{Error, Form};

/// How often one that ends at once, again and again, is opened again.
const TRIES: u32 = 5;
/// One that lasted so long did not end at once.
const LASTS: Duration = Duration::from_secs(1);

/// An open speaker. Dropped, it is closed: its closure has returned for the last time and is gone.
pub struct Speaker(Held);

/// An open microphone; as a [`Speaker`].
pub struct Microphone(Held);

impl Speaker {
    /// Opens the phone's speaker, or the headphones in its place. `fills` gives every sample of the slice it is handed.
    ///
    /// # Errors
    /// There is none, or it cannot be had.
    pub fn open(
        form: Form,
        fills: impl FnMut(&mut [f32], &Moment) + Send + 'static,
    ) -> Result<Self, Error> {
        Held::open(Side::Plays(Box::new(fills)), form).map(Self)
    }

    /// What Android gave, in words for a log.
    pub fn says(&self) -> &str {
        &self.0.says
    }
}

impl Microphone {
    /// Opens the phone's microphone, or that of the headphones; `hears` is given every sample. `voice`: somebody speaks,
    /// so what the phone itself plays, noise and unequal loudness are taken out.
    ///
    /// # Errors
    /// The app may not, there is none, or it cannot be had.
    pub fn open(
        form: Form,
        voice: bool,
        hears: impl FnMut(&[f32]) + Send + 'static,
    ) -> Result<Self, Error> {
        Held::open(Side::Hears(Box::new(hears), voice), form).map(Self)
    }

    /// As [`Speaker::says`].
    pub fn says(&self) -> &str {
        &self.0.says
    }
}

impl fmt::Debug for Speaker {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("Speaker").field(&self.0.says).finish()
    }
}

impl fmt::Debug for Microphone {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("Microphone").field(&self.0.says).finish()
    }
}

/// What the thread of a stream is told.
enum Word {
    /// What it was on has gone.
    Gone,
    Close,
}

struct Held {
    tell: Sender<Word>,
    thread: Option<JoinHandle<()>>,
    says: String,
}

impl Held {
    fn open(side: Side, form: Form) -> Result<Self, Error> {
        let (tell, words) = channel();
        let (first, opened) = sync_channel(1);
        let tells = tell.clone();
        let holds = move || {
            let opens = |side| {
                let tells = tells.clone();
                Stream::open(side, form, move || drop(tells.send(Word::Gone)))
            };
            match opens(side) {
                Ok(stream) => {
                    let _ = first.send(Ok(stream.says()));
                    holds(stream, &words, opens);
                }
                Err(error) => drop(first.send(Err(error))),
            }
        };
        let thread = thread::Builder::new().name("sound".into()).spawn(holds);
        let thread = thread.map_err(|error| Error::Refused(error.to_string()))?;
        let ended = |_| Err(Error::Refused("its thread ended".into()));
        let says = opened.recv().unwrap_or_else(ended)?;
        Ok(Self {
            tell,
            thread: Some(thread),
            says,
        })
    }
}

/// Holds a stream until it is told to close it, or there is none any more: then its closure is let go.
fn holds(
    mut stream: Stream,
    words: &Receiver<Word>,
    opens: impl Fn(Side) -> Result<Stream, Error>,
) {
    let (mut since, mut tries) = (Instant::now(), 0);
    while let Ok(Word::Gone) = words.recv() {
        tries = if since.elapsed() > LASTS {
            0
        } else {
            tries + 1
        };
        since = Instant::now();
        let side = stream.close();
        let again = (tries < TRIES).then(|| opens(side));
        let Some(Ok(again)) = again else { return };
        stream = again;
    }
    stream.close();
}

impl Drop for Held {
    fn drop(&mut self) {
        let _ = self.tell.send(Word::Close);
        let _ = self.thread.take().map(JoinHandle::join);
    }
}
