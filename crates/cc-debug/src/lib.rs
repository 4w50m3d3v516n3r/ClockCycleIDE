//! The debugger, for the IDE and other editors: breakpoints, stepping, variables, memory.
//!
//! [`Session`] is the handle that everybody uses. The work is done by a [`Core`] on a thread of
//! its own, on top of a [`Target`].

pub mod chips;
mod core;
pub mod expression;
mod inspect;
mod step;
mod target;
pub mod types;
mod ultimate;
mod vice;
mod views;

use std::sync::mpsc::{Sender, channel};
use std::thread::JoinHandle;

pub use cc_dwarf::Program;

pub use crate::core::{Core, Pieces};
pub use target::{Abilities, Access, Bank, Done, Error, Event, Register, Registers, Result, Screen, Stop, Target, When};
pub use types::*;
pub use ultimate::Ultimate;
pub use vice::Vice;

use crate::core::{Input, State};

/// One debugged program. When it goes away, the C64 runs on without the debugger.
pub struct Session {
    send: Sender<Input>,
    thread: Option<JoinHandle<()>>,
}

impl Session {
    /// `connect` gets a way to report events. `tell` hears everything that happens, on the
    /// debugger's thread: it must not wait for the debugger.
    pub fn start<T: Target + 'static>(
        program: Program,
        connect: impl FnOnce(Box<dyn Fn(Event) + Send>) -> Result<T>,
        tell: impl Fn(Notice) + Send + 'static,
    ) -> Result<Session> {
        let (send, inputs) = channel();
        let events = send.clone();
        let target = connect(Box::new(move |e| _ = events.send(Input::Event(e))))?;
        let thread = std::thread::spawn(move || Core::new(program, Box::new(target), inputs, Box::new(tell)).run());
        Ok(Session { send, thread: Some(thread) })
    }

    /// Does something with the debugger and waits for the result.
    pub fn call<T: Send + 'static>(&self, f: impl FnOnce(&mut Core) -> Result<T> + Send + 'static) -> Result<T> {
        let (answer, wait) = channel();
        let call = move |c: &mut Core| _ = answer.send(if c.state == State::Ended { Err(Error::Ended) } else { f(c) });
        self.send.send(Input::Call(Box::new(call))).map_err(|_| Error::Ended)?;
        wait.recv().unwrap_or(Err(Error::Ended))
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        let _ = self.send.send(Input::End);
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}
