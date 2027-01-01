//! The buffers that a card gave, by their numbers.
use super::driver::{refused, Driver};
use tacosgpu_gpu::{BufferId, CardFault, Span, User, Wanted};
use wgpu::{Buffer, BufferBinding, BufferDescriptor, BufferSize, BufferUsages, ErrorFilter};

/// Each buffer at the place of its number. One that is given back leaves its number to nobody.
#[derive(Default)]
pub struct Buffers {
    held: Vec<Option<Buffer>>,
}

impl Buffers {
    /// Take all of them, or none. One after the other: a card that is full is asked nothing more.
    pub fn take(&mut self, driver: &Driver, wanted: &[Wanted]) -> Result<Vec<BufferId>, CardFault> {
        let first = self.held.len();
        for (place, wanted) in wanted.iter().enumerate() {
            let made = driver
                .make(ErrorFilter::OutOfMemory, |device| device.create_buffer(&described(*wanted)));
            if let Ok(buffer) = made {
                self.held.push(Some(buffer));
                continue;
            }
            self.held.drain(first..).flatten().for_each(|buffer| buffer.destroy());
            driver.wait(None)?;
            return Err(CardFault::Memory(place));
        }
        driver.wait(None)?;
        (first..self.held.len()).map(|place| number(place).map(BufferId)).collect()
    }

    /// The buffer of this number.
    pub fn of(&self, id: BufferId) -> Result<&Buffer, CardFault> {
        let held = usize::try_from(id.0).ok().and_then(|place| self.held.get(place)?.as_ref());
        held.ok_or_else(|| unknown(id))
    }

    /// A part of a buffer, as a call sees it.
    pub fn part(&self, span: Span) -> Result<BufferBinding<'_>, CardFault> {
        let (buffer, size) = (self.of(span.buffer)?, BufferSize::new(span.bytes));
        Ok(BufferBinding { buffer, offset: span.start, size })
    }

    /// Let go of a buffer. The card keeps its memory until what it was asked before is done.
    pub fn give_back(&mut self, id: BufferId) -> Result<(), CardFault> {
        let held = usize::try_from(id.0).ok().and_then(|place| self.held.get_mut(place)?.take());
        held.map(|buffer| buffer.destroy()).ok_or_else(|| unknown(id))
    }
}

fn described(wanted: Wanted) -> BufferDescriptor<'static> {
    let usage = match wanted.user {
        User::Kernels => BufferUsages::STORAGE | BufferUsages::COPY_SRC | BufferUsages::COPY_DST,
        User::Host => BufferUsages::MAP_READ | BufferUsages::COPY_DST,
    };
    BufferDescriptor { label: None, size: wanted.bytes, usage, mapped_at_creation: false }
}

fn unknown(id: BufferId) -> CardFault {
    refused(format_args!("the card holds no buffer {}", id.0))
}

/// The number of what stands at this place.
pub fn number(place: usize) -> Result<u32, CardFault> {
    u32::try_from(place).map_err(|_| refused("more than a card can number"))
}
