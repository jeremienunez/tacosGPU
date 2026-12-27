//! Capacity-one queues transfer ownership of each helper's two scratch rows.
//! A job borrows only a checked stripe of the model, never a request buffer.
use crate::{row, Result};
use std::sync::mpsc::{sync_channel, Receiver, SyncSender};
use tacosgpu_core::{Error, Q1Matrix};

type Product = std::result::Result<(), Error>;

pub(crate) struct Rows {
    x: Vec<f32>,
    y: Vec<f32>,
}

impl Rows {
    pub(crate) fn new(columns: usize, rows: usize) -> Result<Self> {
        Ok(Self { x: row(columns)?, y: row(rows)? })
    }
}

struct Job<'a> {
    matrix: Q1Matrix<'a>,
    rows: Rows,
}

pub(super) struct Port<'a> {
    requests: SyncSender<Job<'a>>,
    replies: Receiver<(Job<'a>, Product)>,
    spare: Option<Rows>,
}

impl<'a> Port<'a> {
    pub(super) fn new(rows: Rows) -> (Self, impl FnOnce() + Send + 'a) {
        let (requests, jobs) = sync_channel::<Job<'a>>(1);
        let (reply, replies) = sync_channel(1);
        let port = Self { requests, replies, spare: Some(rows) };
        let worker = move || {
            while let Ok(mut job) = jobs.recv() {
                let x = &job.rows.x[..job.matrix.cols()];
                let y = &mut job.rows.y[..job.matrix.rows()];
                let result = job.matrix.gemv_f32_panel4(x, y);
                if reply.send((job, result)).is_err() {
                    break;
                }
            }
        };
        (port, worker)
    }

    pub(super) fn send(&mut self, matrix: Q1Matrix<'a>, x: &[f32]) -> Product {
        let mut rows = self.spare.take().ok_or(Error::InvalidCode)?;
        if matrix.cols() > rows.x.len() || matrix.rows() > rows.y.len() {
            return Err(Error::InvalidShape);
        }
        rows.x[..matrix.cols()].copy_from_slice(x);
        self.requests.send(Job { matrix, rows }).map_err(|_| Error::InvalidCode)
    }

    pub(super) fn receive(&mut self, dst: &mut [f32], cursor: &mut usize) -> Product {
        let (job, result) = self.replies.recv().map_err(|_| Error::InvalidCode)?;
        let n = job.matrix.rows();
        if result.is_ok() {
            dst[*cursor..*cursor + n].copy_from_slice(&job.rows.y[..n]);
        }
        *cursor += n;
        self.spare = Some(job.rows);
        result
    }
}
