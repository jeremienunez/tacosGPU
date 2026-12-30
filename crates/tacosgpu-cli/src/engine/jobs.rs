//! Capacity-one queues transfer ownership of each helper's two scratch rows.
//! A job borrows only a checked stripe of the model, never a request buffer.
use crate::{row, Result};
use std::sync::mpsc::{sync_channel, Receiver, SyncSender};
use tacosgpu_core::{Error, Ptq1Matrix, Q1Matrix};

type Product = std::result::Result<(), Error>;

/// Rows of a table of a model, which a helper multiplies by one row of values.
pub(super) trait Stripe: Copy + Send {
    fn rows(&self) -> usize;
    fn cols(&self) -> usize;
    fn multiply(&self, x: &[f32], y: &mut [f32]) -> Product;
}

impl Stripe for Q1Matrix<'_> {
    fn rows(&self) -> usize {
        Q1Matrix::rows(self)
    }

    fn cols(&self) -> usize {
        Q1Matrix::cols(self)
    }

    fn multiply(&self, x: &[f32], y: &mut [f32]) -> Product {
        self.gemv_f32_panel4(x, y)
    }
}

/// The reference product of a ternary table: a row gives the same bits
/// whichever thread computes it.
impl Stripe for Ptq1Matrix<'_> {
    fn rows(&self) -> usize {
        Ptq1Matrix::rows(self)
    }

    fn cols(&self) -> usize {
        Ptq1Matrix::cols(self)
    }

    fn multiply(&self, x: &[f32], y: &mut [f32]) -> Product {
        self.gemv_f32(x, y)
    }
}

pub(crate) struct Rows {
    x: Vec<f32>,
    y: Vec<f32>,
}

impl Rows {
    pub(crate) fn new(columns: usize, rows: usize) -> Result<Self> {
        Ok(Self { x: row(columns)?, y: row(rows)? })
    }
}

struct Job<M> {
    matrix: M,
    rows: Rows,
}

pub(super) struct Port<M> {
    requests: SyncSender<Job<M>>,
    replies: Receiver<(Job<M>, Product)>,
    spare: Option<Rows>,
}

impl<M: Stripe> Port<M> {
    pub(super) fn new<'a>(rows: Rows) -> (Self, impl FnOnce() + Send + 'a)
    where
        M: 'a,
    {
        let (requests, jobs) = sync_channel::<Job<M>>(1);
        let (reply, replies) = sync_channel(1);
        let port = Self { requests, replies, spare: Some(rows) };
        let worker = move || {
            while let Ok(mut job) = jobs.recv() {
                let x = &job.rows.x[..job.matrix.cols()];
                let y = &mut job.rows.y[..job.matrix.rows()];
                let result = job.matrix.multiply(x, y);
                if reply.send((job, result)).is_err() {
                    break;
                }
            }
        };
        (port, worker)
    }

    /// The most rows that the helper gives back for one job.
    pub(super) fn capacity(&self) -> usize {
        self.spare.as_ref().map_or(0, |rows| rows.y.len())
    }

    /// A job that the rows of the helper cannot hold is refused before they
    /// leave the port: the helper stays ready for the next one.
    pub(super) fn send(&mut self, matrix: M, x: &[f32]) -> Product {
        let held = self.spare.as_ref().ok_or(Error::InvalidCode)?;
        if matrix.cols() > held.x.len() || matrix.rows() > held.y.len() {
            return Err(Error::InvalidShape);
        }
        let mut rows = self.spare.take().ok_or(Error::InvalidCode)?;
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
