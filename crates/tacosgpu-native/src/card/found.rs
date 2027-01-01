//! A card that was found on this machine, and that is not open yet.
use super::driver::Driver;
use super::waiting::wait;
use super::{limits, Native};
use tacosgpu_gpu::{Adapter, CardFault, Feature, Limit, Offer};
use wgpu::{
    Backends, DeviceType, Instance, InstanceDescriptor, MemoryBudgetThresholds,
    WgslLanguageFeatures,
};

/// What computes as a graphics card, the one with its own memory first.
const GRAPHICS: [DeviceType; 3] =
    [DeviceType::DiscreteGpu, DeviceType::IntegratedGpu, DeviceType::VirtualGpu];

/// A card of this machine. It may be opened again once the one before is dropped.
#[derive(Clone)]
pub struct Found {
    adapter: wgpu::Adapter,
    /// What the compiler of wgpu takes of the language of the shaders: the same for every card.
    language: WgslLanguageFeatures,
}

impl Found {
    /// The graphics card of this machine, if it has one that Vulkan drives.
    pub fn graphics() -> Option<Self> {
        Self::first(&GRAPHICS, MemoryBudgetThresholds::default())
    }

    /// The card that Vulkan makes in software, if it is installed: the processor computes. It is
    /// for the tests, and never stands in for a graphics card.
    pub fn software() -> Option<Self> {
        Self::first(&[DeviceType::Cpu], MemoryBudgetThresholds::default())
    }

    /// The same card, whose driver says that it is full past so many hundredths of its memory. It
    /// is for the tests: none of them fills the card of a desk.
    #[doc(hidden)]
    pub fn crowded(&self, hundredths: u8) -> Option<Self> {
        let for_resource_creation = Some(hundredths);
        let full = MemoryBudgetThresholds { for_resource_creation, for_device_loss: None };
        Self::first(&[self.adapter.get_info().device_type], full)
    }

    /// The first card of the first of these kinds that the machine has. The product sets no
    /// threshold of memory: the card alone says what it holds.
    fn first(kinds: &[DeviceType], full: MemoryBudgetThresholds) -> Option<Self> {
        let mut asked = InstanceDescriptor::new_without_display_handle();
        asked.backends = Backends::VULKAN;
        asked.memory_budget_thresholds = full;
        let instance = Instance::new(asked);
        let language = instance.wgsl_language_features();
        let mut all = wait(instance.enumerate_adapters(Backends::VULKAN));
        let of = |kind: &DeviceType| all.iter().position(|one| one.get_info().device_type == *kind);
        let place = kinds.iter().find_map(of)?;
        Some(Self { adapter: all.swap_remove(place), language })
    }

    /// Its name, as its driver gives it.
    pub fn name(&self) -> String {
        self.adapter.get_info().name
    }
}

impl Adapter for Found {
    type Card = Native;

    fn offer(&self) -> Offer {
        limits::offer(&self.adapter.limits(), self.adapter.features(), self.language.clone())
    }

    fn open(self, asked: &[(Limit, u64)], functions: &[Feature]) -> Result<Native, CardFault> {
        let limits = limits::limits(asked)?;
        Driver::open(&self.adapter, limits, limits::functions(functions)).map(Native::new)
    }
}
