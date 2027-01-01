//! What was sent to a card, and is not read back yet.
use super::buffers::Buffers;
use super::driver::{refused, Driver};
use std::collections::HashMap;
use std::sync::mpsc::{channel, Receiver};
use tacosgpu_gpu::{Back, BufferId, CardFault};
use wgpu::{Buffer, BufferAsyncError, CommandEncoder, MapMode, SubmissionIndex};

/// A submission that brings words back.
struct Flight {
    after: SubmissionIndex,
    /// The bytes that it brings back, from the start of the buffer.
    bytes: u64,
    /// Told once the host may read the buffer.
    open: Receiver<Result<(), BufferAsyncError>>,
}

/// The submissions to read, by the buffer that each one brings its words to.
#[derive(Default)]
pub struct Flights {
    sent: HashMap<BufferId, Flight>,
}

impl Flights {
    /// Send the calls that `record` writes, then the copies that bring back what `back` says.
    pub fn send(
        &mut self,
        driver: &Driver,
        buffers: &Buffers,
        back: Option<Back<'_>>,
        record: impl FnOnce(&mut CommandEncoder) -> Result<(), CardFault>,
    ) -> Result<(), CardFault> {
        let mut written = Ok(0);
        let after = driver.send(|encoder| {
            written = record(encoder).and_then(|()| copies(encoder, buffers, back));
        });
        let (bytes, Some(Back { into, .. })) = (written?, back) else { return Ok(()) };
        let after = after.ok_or_else(|| refused("the card did not start the work"))?;
        let (told, open) = channel();
        buffers.of(into)?.slice(..bytes).map_async(MapMode::Read, move |done| {
            // Nobody waits any more once the card is dropped.
            let _ = told.send(done);
        });
        self.sent.insert(into, Flight { after, bytes, open });
        Ok(())
    }

    /// Wait for the words of a submission, and read the first of them.
    pub fn land(
        &mut self,
        driver: &Driver,
        from: BufferId,
        buffer: &Buffer,
        words: &mut [u32],
    ) -> Result<(), CardFault> {
        let nothing = || refused(format_args!("nothing was sent to buffer {}", from.0));
        let Flight { after, bytes, open } = self.sent.remove(&from).ok_or_else(nothing)?;
        driver.wait(Some(after))?;
        open.recv().map_err(|_| CardFault::Lost)?.map_err(refused)?;
        {
            let seen = buffer.slice(..bytes).get_mapped_range().map_err(refused)?;
            for (word, bytes) in words.iter_mut().zip(seen.chunks_exact(size_of::<u32>())) {
                *word = u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]);
            }
        }
        buffer.unmap();
        Ok(())
    }
}

/// Copy each part after the one before, and count their bytes.
fn copies(
    encoder: &mut CommandEncoder,
    buffers: &Buffers,
    back: Option<Back<'_>>,
) -> Result<u64, CardFault> {
    let Some(Back { parts, into }) = back else { return Ok(0) };
    let (into, mut at) = (buffers.of(into)?, 0);
    for part in parts {
        encoder.copy_buffer_to_buffer(buffers.of(part.buffer)?, part.start, into, at, part.bytes);
        at += part.bytes;
    }
    Ok(at)
}
