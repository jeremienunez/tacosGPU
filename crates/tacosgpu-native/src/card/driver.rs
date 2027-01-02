//! An open card: what is sent to it, what is waited for, and the first thing that went wrong.
use super::quiet::quietly;
use super::waiting::wait;
use std::sync::{Arc, Mutex, PoisonError};
use tacosgpu_gpu::CardFault;
use wgpu::{
    Buffer, CommandEncoder, Device, DeviceDescriptor, ErrorFilter, Features, Limits, MemoryHints,
    PollType, Queue, SubmissionIndex,
};

/// The first fault of a card, until a demand that waits tells it. Its driver writes it from a
/// thread of its own.
#[derive(Clone, Default)]
struct Fault(Arc<Mutex<Option<CardFault>>>);

impl Fault {
    /// A card that is lost says so whatever came before: it answers nothing any more.
    fn keep(&self, fault: CardFault) {
        let mut kept = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        if kept.is_none() || fault == CardFault::Lost {
            *kept = Some(fault);
        }
    }

    fn told(&self) -> Result<(), CardFault> {
        let kept = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        kept.clone().map_or(Ok(()), Err)
    }
}

/// An open card. Once dropped, its memory is given back.
pub struct Driver {
    device: Device,
    queue: Queue,
    fault: Fault,
}

impl Driver {
    /// Open a card with these limits and these functions, and nothing more.
    pub fn open(
        adapter: &wgpu::Adapter,
        required_limits: Limits,
        required_features: Features,
    ) -> Result<Self, CardFault> {
        // A text asks for its memory as it goes on: blocks taken ahead would not follow it.
        let memory_hints = MemoryHints::MemoryUsage;
        let asked = DeviceDescriptor {
            required_limits,
            required_features,
            memory_hints,
            ..DeviceDescriptor::default()
        };
        let (device, queue) = wait(adapter.request_device(&asked)).map_err(refused)?;
        let fault = Fault::default();
        let (lost, failed) = (fault.clone(), fault.clone());
        device.set_device_lost_callback(move |_, _| lost.keep(CardFault::Lost));
        device.on_uncaptured_error(Arc::new(move |error| failed.keep(refused(error))));
        Ok(Self { device, queue, fault })
    }

    /// Make something on the card. An error of this kind is the answer, and not a fault.
    pub fn make<T>(
        &self,
        errors: ErrorFilter,
        make: impl FnOnce(&Device) -> T,
    ) -> Result<T, wgpu::Error> {
        let scope = self.device.push_error_scope(errors);
        let made = make(&self.device);
        wait(scope.pop()).map_or(Ok(made), Err)
    }

    /// Write in a buffer. The bytes go with the next submission.
    pub fn write(&self, buffer: &Buffer, start: u64, bytes: &[u8]) {
        self.queue.write_buffer(buffer, start, bytes);
    }

    /// Send commands. Does not wait.
    pub fn send(&self, write: impl FnOnce(&mut CommandEncoder)) -> Option<SubmissionIndex> {
        let mut encoder =
            self.device.create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
        write(&mut encoder);
        self.queue.submit([encoder.finish()])
    }

    /// Wait for a submission, or for all of them, and tell what went wrong until then.
    pub fn wait(&self, after: Option<SubmissionIndex>) -> Result<(), CardFault> {
        let asked = PollType::Wait { submission_index: after, timeout: None };
        // On a card that its driver loses, this `poll` panics. The loss is told before that.
        let done = quietly(|| self.device.poll(asked));
        self.fault.told()?;
        done.ok_or(CardFault::Lost)?.map(|_| ()).map_err(refused)
    }

    /// Why an answer did not come: what the card did wrong, when it did, and not what follows.
    pub fn cause(&self, seen: CardFault) -> CardFault {
        self.wait(None).err().unwrap_or(seen)
    }

    /// Close the card under who uses it: it answers nothing any more.
    pub fn lose(&self) {
        self.device.destroy();
    }

    /// Keep a fault for the next demand that waits.
    pub fn blame(&self, fault: CardFault) {
        self.fault.keep(fault);
    }
}

impl Drop for Driver {
    fn drop(&mut self) {
        self.lose();
    }
}

/// What the driver says of a demand that it refused.
pub fn refused(why: impl ToString) -> CardFault {
    CardFault::Refused(why.to_string())
}
