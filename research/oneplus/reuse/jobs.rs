//! Capacity-one queues move one reusable pair of rows per helper.
//! The GGUF stays borrowed throughout the scope. Only checked offsets travel.
use super::std::{
    sync::mpsc::{sync_channel, Receiver, SyncSender},
    vec::Vec,
};
use super::{Error, Q1Matrix, HELPERS};

const MAX_INPUT: usize = 6144;
const MAX_OUTPUT: usize = 151_669;

struct Job {
    start: usize,
    x: Vec<f32>,
    y: Vec<f32>,
}

impl Job {
    fn run(&mut self, file: &[u8]) -> Result<(), Error> {
        let rows = self.y.len();
        let cols = self.x.len();
        let len = Q1Matrix::byte_len(rows, cols)?;
        let end = self.start.checked_add(len).ok_or(Error::SizeOverflow)?;
        let bytes = file.get(self.start..end).ok_or(Error::InvalidLength)?;
        let matrix = Q1Matrix { rows, cols, stride: len / rows, bytes };
        matrix.gemv_f32_panel4(&self.x, &mut self.y)
    }
}

struct Port {
    send: SyncSender<Job>,
    receive: Receiver<(Job, Result<(), Error>)>,
    spare: Option<Job>,
}

pub(super) struct Pool {
    base: usize,
    size: usize,
    ports: Vec<Port>,
}

impl Pool {
    pub(super) fn new(file: &[u8]) -> Self {
        Self { base: file.as_ptr() as usize, size: file.len(), ports: Vec::with_capacity(HELPERS) }
    }

    pub(super) fn add_helper(&mut self) -> impl FnOnce(&[u8]) + Send + 'static {
        let (send, jobs) = sync_channel::<Job>(1);
        let (reply, receive) = sync_channel(1);
        let spare = Some(Job {
            start: 0,
            x: Vec::with_capacity(MAX_INPUT),
            y: Vec::with_capacity(MAX_OUTPUT.div_ceil(HELPERS + 1)),
        });
        self.ports.push(Port { send, receive, spare });
        move |file| {
            while let Ok(mut job) = jobs.recv() {
                let done = job.run(file);
                if reply.send((job, done)).is_err() {
                    break;
                }
            }
        }
    }

    pub(super) fn project(
        &mut self,
        matrix: &Q1Matrix<'_>,
        x: &[f32],
        y: &mut [f32],
    ) -> Result<(), Error> {
        if x.len() > MAX_INPUT || y.len() > MAX_OUTPUT {
            return Err(Error::InvalidShape);
        }
        // Addresses are used only to identify an offset. No pointer is
        // reconstructed or dereferenced. Helpers use ordinary slice bounds.
        let start =
            (matrix.bytes.as_ptr() as usize).checked_sub(self.base).ok_or(Error::InvalidLength)?;
        if start.checked_add(matrix.bytes.len()).ok_or(Error::SizeOverflow)? > self.size {
            return Err(Error::InvalidLength);
        }
        let mut offset = 0;
        for (i, port) in self.ports.iter_mut().enumerate() {
            let count = (y.len() - offset) / (HELPERS + 1 - i);
            let mut job = port.spare.take().ok_or(Error::InvalidCode)?;
            job.start = start + offset * matrix.stride;
            job.x.clear();
            job.x.extend_from_slice(x);
            job.y.resize(count, 0.);
            port.send.send(job).map_err(|_| Error::InvalidCode)?;
            offset += count;
        }
        let mut done = matrix.stripe(offset, y.len() - offset).gemv_f32_panel4(x, &mut y[offset..]);
        let mut left = &mut y[..offset];
        for port in &mut self.ports {
            let (job, result) = port.receive.recv().map_err(|_| Error::InvalidCode)?;
            done = done.and(result);
            let (out, rest) = left.split_at_mut(job.y.len());
            out.copy_from_slice(&job.y);
            left = rest;
            port.spare = Some(job);
        }
        done
    }
}
