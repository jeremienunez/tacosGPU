//! The kernels that a card compiled, and the calls that it holds ready.
use super::buffers::{number, Buffers};
use super::driver::{refused, Driver};
use tacosgpu_gpu::{Access, CardFault, ListId, Order, Pipeline, Slot};
use wgpu::{
    BindGroup, BindGroupDescriptor, BindGroupEntry, BindGroupLayoutDescriptor,
    BindGroupLayoutEntry, BindingResource, BindingType, BufferBindingType, CommandEncoder,
    ComputePassDescriptor, ComputePipeline, ComputePipelineDescriptor, Device, ErrorFilter,
    PipelineCompilationOptions, PipelineLayoutDescriptor, ShaderModuleDescriptor, ShaderSource,
    ShaderStages,
};

/// A call held ready.
struct Ready {
    kernel: ComputePipeline,
    given: BindGroup,
    groups: [u32; 2],
}

/// The kernels by their places in the plan, and the lists of calls by their numbers.
#[derive(Default)]
pub struct Programs {
    kernels: Vec<ComputePipeline>,
    lists: Vec<Vec<Ready>>,
}

impl Programs {
    /// Compile every kernel of a plan. One that the card refuses is named.
    pub fn compile(&mut self, driver: &Driver, kernels: &[Pipeline]) -> Result<(), CardFault> {
        for kernel in kernels {
            let made = driver.make(ErrorFilter::Validation, |device| compiled(device, kernel));
            let named = |error| refused(format_args!("{}: {error}", kernel.name));
            self.kernels.push(made.map_err(named)?);
        }
        driver.wait(None)
    }

    /// Hold these calls ready.
    pub fn ready(
        &mut self,
        driver: &Driver,
        buffers: &Buffers,
        calls: &[Order],
    ) -> Result<ListId, CardFault> {
        let list = calls.iter().map(|call| self.held(driver, buffers, call));
        let list = list.collect::<Result<_, _>>()?;
        self.lists.push(list);
        number(self.lists.len() - 1).map(ListId)
    }

    fn held(&self, driver: &Driver, buffers: &Buffers, call: &Order) -> Result<Ready, CardFault> {
        let unknown = || refused(format_args!("the card has no kernel {}", call.kernel));
        let kernel = self.kernels.get(call.kernel).ok_or_else(unknown)?;
        let given = call.given.iter().map(|given| {
            let resource = BindingResource::Buffer(buffers.part(given.span)?);
            Ok(BindGroupEntry { binding: given.binding, resource })
        });
        let entries = given.collect::<Result<Vec<_>, _>>()?;
        let layout = kernel.get_bind_group_layout(0);
        let asked = BindGroupDescriptor { label: None, layout: &layout, entries: &entries };
        let made = driver.make(ErrorFilter::Validation, |device| device.create_bind_group(&asked));
        Ok(Ready { kernel: kernel.clone(), given: made.map_err(refused)?, groups: call.groups })
    }

    /// Let go of every list.
    pub fn forget(&mut self) {
        self.lists.clear();
    }

    /// Write the calls of these lists, one list after the other.
    pub fn record(&self, encoder: &mut CommandEncoder, lists: &[ListId]) -> Result<(), CardFault> {
        let mut pass = encoder.begin_compute_pass(&ComputePassDescriptor::default());
        for list in lists {
            let held = usize::try_from(list.0).ok().and_then(|place| self.lists.get(place));
            let unknown = || refused(format_args!("the card holds no list {}", list.0));
            for call in held.ok_or_else(unknown)? {
                let [across, down] = call.groups;
                pass.set_pipeline(&call.kernel);
                pass.set_bind_group(0, &call.given, &[]);
                pass.dispatch_workgroups(across, down, 1);
            }
        }
        Ok(())
    }
}

fn compiled(device: &Device, kernel: &Pipeline) -> ComputePipeline {
    let label = Some(kernel.name.as_str());
    let source = ShaderSource::Wgsl(kernel.source().into());
    let module = device.create_shader_module(ShaderModuleDescriptor { label, source });
    let entries: Vec<_> = kernel.slots.iter().map(bound).collect();
    let bound =
        device.create_bind_group_layout(&BindGroupLayoutDescriptor { label, entries: &entries });
    let layout = device.create_pipeline_layout(&PipelineLayoutDescriptor {
        label,
        bind_group_layouts: &[Some(&bound)],
        ..PipelineLayoutDescriptor::default()
    });
    let constants = kernel.constants.iter().map(|(name, value)| (*name, value.value()));
    let constants: Vec<_> = constants.collect();
    device.create_compute_pipeline(&ComputePipelineDescriptor {
        label,
        layout: Some(&layout),
        module: &module,
        entry_point: Some(kernel.entry.name),
        compilation_options: PipelineCompilationOptions {
            constants: &constants,
            ..PipelineCompilationOptions::default()
        },
        cache: None,
    })
}

/// What a kernel says of one of its bindings.
fn bound(slot: &Slot) -> BindGroupLayoutEntry {
    let ty = BufferBindingType::Storage { read_only: slot.access == Access::Read };
    BindGroupLayoutEntry {
        binding: slot.binding,
        visibility: ShaderStages::COMPUTE,
        ty: BindingType::Buffer { ty, has_dynamic_offset: false, min_binding_size: None },
        count: None,
    }
}
