//! A graphics card of this machine, driven through wgpu.
//!
//! - `found` looks for a card, says what it offers and opens it.
//! - `limits` gives the limits, the functions and the shader language of a card the names that
//!   wgpu has for them.
//! - `driver` is the open card: what is sent to it, what is waited for, and its first fault.
//! - `buffers` holds the buffers that it gave, by their numbers.
//! - `programs` holds the kernels that it compiled, and the calls that are ready.
//! - `flights` holds what was sent and is not read back yet.
//! - `waiting` runs to its end what wgpu gives as a future.
//! - `quiet` catches a panic of wgpu without a word.
//!
//! Each of them knows one thing. This file joins them, to answer the port of the executor.
mod buffers;
mod driver;
mod flights;
mod found;
mod limits;
mod programs;
mod quiet;
mod waiting;

pub use found::Found;

use buffers::Buffers;
use driver::Driver;
use flights::Flights;
use programs::Programs;
use tacosgpu_gpu::{
    Back, BufferId, CardFault, Kernels, ListId, Memory, Order, Pipeline, Queue, Wanted,
};

/// An open card.
pub struct Native {
    buffers: Buffers,
    programs: Programs,
    flights: Flights,
    driver: Driver,
}

impl Native {
    fn new(driver: Driver) -> Self {
        let (buffers, programs, flights) = Default::default();
        Self { buffers, programs, flights, driver }
    }

    /// Close this card, which then answers as a lost one. A loss that the driver reports is not
    /// reproduced by it. It is for the tests: the product never does.
    #[doc(hidden)]
    pub fn lose(&self) {
        self.driver.lose();
    }

    /// A demand that waits for nothing has no answer: what it lacks is told by the next that does.
    fn or_blame<T>(&self, done: Result<T, CardFault>) -> Option<T> {
        done.map_err(|fault| self.driver.blame(fault)).ok()
    }
}

impl Memory for Native {
    fn take(&mut self, wanted: &[Wanted]) -> Result<Vec<BufferId>, CardFault> {
        self.buffers.take(&self.driver, wanted)
    }

    fn write(&mut self, buffer: BufferId, start: u64, bytes: &[u8]) {
        if let Some(buffer) = self.or_blame(self.buffers.of(buffer)) {
            self.driver.write(buffer, start, bytes);
        }
    }

    fn clear(&mut self, buffers: &[BufferId]) {
        let found: Result<Vec<_>, _> = buffers.iter().map(|id| self.buffers.of(*id)).collect();
        if let Some(found) = self.or_blame(found) {
            self.driver.send(|encoder| {
                found.iter().for_each(|buffer| encoder.clear_buffer(buffer, 0, None));
            });
        }
    }

    fn copy(&mut self, from: BufferId, into: BufferId, bytes: u64) {
        let found = self.buffers.of(from).and_then(|from| Ok((from, self.buffers.of(into)?)));
        if let Some((from, into)) = self.or_blame(found) {
            self.driver.send(|encoder| encoder.copy_buffer_to_buffer(from, 0, into, 0, bytes));
        }
    }

    fn give_back(&mut self, buffer: BufferId) {
        let given = self.buffers.give_back(buffer);
        self.or_blame(given);
    }

    fn settle(&mut self) -> Result<(), CardFault> {
        // What was written since the last submission goes with this one.
        self.driver.send(|_| ());
        self.driver.wait(None)
    }
}

impl Kernels for Native {
    fn compile(&mut self, kernels: &[Pipeline]) -> Result<(), CardFault> {
        self.programs.compile(&self.driver, kernels)
    }

    fn ready(&mut self, calls: &[Order]) -> ListId {
        let held = self.programs.ready(&self.driver, &self.buffers, calls);
        // Nothing submits the list of a card that broke.
        self.or_blame(held).unwrap_or(ListId(0))
    }

    fn forget(&mut self) {
        self.programs.forget();
    }
}

impl Queue for Native {
    fn submit(&mut self, lists: &[ListId], back: Option<Back<'_>>) {
        let sent = self.flights.send(&self.driver, &self.buffers, back, |encoder| {
            self.programs.record(encoder, lists)
        });
        self.or_blame(sent);
    }

    fn read(&mut self, from: BufferId, words: &mut [u32]) -> Result<(), CardFault> {
        let buffer = self.buffers.of(from);
        let landed = buffer.and_then(|buffer| self.flights.land(&self.driver, from, buffer, words));
        landed.map_err(|fault| self.driver.cause(fault))
    }
}
