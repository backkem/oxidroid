//! The app on Android: what its activity is told, passed to the thread that paints.

use std::sync::{Arc, mpsc};
use std::thread;

use oxidroid_activity::handoff::Handoff;
use oxidroid_activity::input::Touch;
use oxidroid_activity::{Born, InputQueue, Life, Looper, Priority, Waker, Window, log};

use crate::paint::paint;

/// What the main thread tells the app's.
enum Told {
    Window(Option<Window>),
    Input(Option<InputQueue>),
    Paint,
    End,
}

/// An activity, on the main thread.
struct Hello {
    told: Arc<Handoff<Told>>,
    waker: Waker,
}

/// Makes the activity's life: starts the app's thread.
pub fn begin(_: Born<'_>) -> Box<dyn Life> {
    let told = Arc::new(Handoff::new());
    let (send, waker) = mpsc::channel();
    let its = told.clone();
    thread::spawn(move || {
        let looper = Looper::prepare().expect("every thread can have a looper");
        let _ = send.send(looper.waker());
        run(&its, &looper);
    });
    let waker = waker.recv().expect("the thread has just begun");
    Box::new(Hello { told, waker })
}

impl Hello {
    /// Tells the app's thread, and comes back once it has acted.
    fn tell(&self, what: Told) {
        let ticket = self.told.post(what);
        self.waker.wake();
        self.told.wait(ticket);
    }
}

impl Life for Hello {
    fn window_created(&self, window: Window) {
        self.tell(Told::Window(Some(window)));
    }
    fn window_destroyed(&self) {
        self.tell(Told::Window(None));
    }
    fn window_resized(&self) {
        self.tell(Told::Paint);
    }
    fn redraw_needed(&self) {
        self.tell(Told::Paint);
    }
    fn input_queue_created(&self, queue: InputQueue) {
        self.tell(Told::Input(Some(queue)));
    }
    fn input_queue_destroyed(&self) {
        self.tell(Told::Input(None));
    }
    fn destroy(self: Box<Self>) {
        self.tell(Told::End);
    }
}

/// The app's thread: sleeps until there is something to do.
fn run(told: &Handoff<Told>, looper: &Looper) {
    let _closer = told.closer();
    let mut window: Option<Window> = None;
    let mut input: Option<InputQueue> = None;
    let mut finger = None;
    loop {
        looper.poll(-1);
        if let Some(input) = &mut input {
            input.drain(|event| {
                match event.touch() {
                    Some(Touch::Down(x, y) | Touch::Move(x, y)) => finger = Some((x, y)),
                    Some(Touch::Up(..) | Touch::Cancel) => finger = None,
                    None => {}
                }
                event.handled()
            });
            show(window.as_mut(), finger);
        }
        while let Some(mut taken) = told.take() {
            match taken.command() {
                Some(Told::Window(now)) => window = now,
                Some(Told::Input(now)) => {
                    input = now;
                    if let Some(input) = &mut input {
                        input.attach(looper, 1);
                    }
                }
                Some(Told::Paint) => show(window.as_mut(), finger),
                Some(Told::End) => return,
                None => {}
            }
        }
    }
}

fn show(window: Option<&mut Window>, finger: Option<(f64, f64)>) {
    let Some(window) = window else { return };
    match window.lock() {
        Ok(mut frame) => {
            let (width, _, stride, _) = frame.layout();
            paint(frame.pixels(), width, stride, finger);
            let _ = frame.post();
        }
        Err(why) => log(Priority::Warn, &format!("no frame: {why}")),
    }
}
