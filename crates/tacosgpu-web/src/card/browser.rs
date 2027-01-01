//! The card of a browser, as an executor asks for it.
use super::{demand, host};
use tacosgpu_gpu::{
    Adapter, Back, BufferId, CardFault, Feature, Kernels, LanguageFeature, Limit, ListId, Memory,
    Offer, Order, Pipeline, Queue, Wanted,
};

/// The card that the page found. It is not open yet.
#[derive(Debug, Default)]
pub struct Found;

impl Adapter for Found {
    type Card = Browser;

    fn offer(&self) -> Offer {
        let features = Feature::ALL.into_iter().filter(|feature| host::offers(feature.name()));
        let features: Vec<_> = features.collect();
        let spoken = LanguageFeature::ALL.into_iter().filter(|one| host::spoken(one.name()));
        let spoken: Vec<_> = spoken.collect();
        Offer::new(|limit| host::offered(limit.name()), &features).with_language(&spoken)
    }

    fn open(self, limits: &[(Limit, u64)], features: &[Feature]) -> Result<Browser, CardFault> {
        host::open_card(&demand::opening(limits, features))?;
        Ok(Browser { taken: 0 })
    }
}

/// The card of the page, open. The module drives one at most.
#[derive(Debug)]
pub struct Browser {
    /// The buffers that were taken so far: the number of the next one.
    taken: u32,
}

impl Drop for Browser {
    fn drop(&mut self) {
        host::close_card();
    }
}

impl Memory for Browser {
    fn take(&mut self, wanted: &[Wanted]) -> Result<Vec<BufferId>, CardFault> {
        host::take_buffers(&demand::buffers(wanted))?;
        let first = self.taken;
        self.taken += wanted.len() as u32;
        Ok((first..self.taken).map(BufferId).collect())
    }

    fn write(&mut self, buffer: BufferId, start: u64, bytes: &[u8]) {
        host::write_bytes(buffer.0, start, bytes);
    }

    fn clear(&mut self, buffers: &[BufferId]) {
        host::clear_buffers(&buffers.iter().map(|buffer| buffer.0).collect::<Vec<_>>());
    }

    fn copy(&mut self, from: BufferId, into: BufferId, bytes: u64) {
        host::copy_start(from.0, into.0, bytes);
    }

    fn give_back(&mut self, buffer: BufferId) {
        host::return_buffer(buffer.0);
    }

    fn settle(&mut self) -> Result<(), CardFault> {
        host::settled()
    }
}

impl Kernels for Browser {
    fn compile(&mut self, kernels: &[Pipeline]) -> Result<(), CardFault> {
        host::compile_all(&demand::kernels(kernels))
    }

    fn ready(&mut self, calls: &[Order]) -> ListId {
        ListId(host::hold_ready(&demand::calls(calls)))
    }

    fn forget(&mut self) {
        host::forget_lists();
    }
}

impl Queue for Browser {
    fn submit(&mut self, lists: &[ListId], back: Option<Back<'_>>) {
        let lists: Vec<_> = lists.iter().map(|list| list.0).collect();
        let parts = back.iter().flat_map(|back| back.parts);
        let parts = parts.flat_map(|part| [part.buffer.0.into(), part.start, part.bytes]);
        // Without a part nothing is brought back, and no buffer is named.
        let into = back.map_or(0, |back| back.into.0);
        host::submit_lists(&lists, &parts.collect::<Vec<u64>>(), into);
    }

    fn read(&mut self, from: BufferId, words: &mut [u32]) -> Result<(), CardFault> {
        host::read_words(from.0, words)
    }
}
