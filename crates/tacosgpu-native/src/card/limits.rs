//! The limits and the functions of a card, under the names that wgpu has for them.
use tacosgpu_gpu::{CardFault, Feature, Limit, Offer};
use wgpu::{Features, Limits};

const FUNCTIONS: [(Feature, Features); 3] = [
    (Feature::Timestamps, Features::TIMESTAMP_QUERY),
    (Feature::Subgroups, Features::SUBGROUP),
    (Feature::ShortFloats, Features::SHADER_F16),
];

/// What a card offers to a plan.
pub fn offer(limits: &Limits, has: Features) -> Offer {
    let known = FUNCTIONS.iter().filter(|(_, one)| has.contains(*one));
    let known: Vec<Feature> = known.map(|(function, _)| *function).collect();
    Offer::new(|limit| Some(read(limits, limit)), &known)
}

/// The limits that a plan asks for, and for the rest the least that every card has.
pub fn limits(asked: &[(Limit, u64)]) -> Result<Limits, CardFault> {
    asked.iter().try_fold(Limits::default(), |limits, &(limit, value)| write(limits, limit, value))
}

/// The functions that a plan asks for.
pub fn functions(asked: &[Feature]) -> Features {
    let wanted = FUNCTIONS.iter().filter(|(function, _)| asked.contains(function));
    wanted.fold(Features::empty(), |all, (_, one)| all | *one)
}

fn read(limits: &Limits, limit: Limit) -> u64 {
    match limit {
        Limit::BufferSize => limits.max_buffer_size,
        Limit::BindingSize => limits.max_storage_buffer_binding_size,
        Limit::Bindings => limits.max_storage_buffers_per_shader_stage.into(),
        Limit::GroupMemory => limits.max_compute_workgroup_storage_size.into(),
        Limit::GroupLanes => limits.max_compute_invocations_per_workgroup.into(),
        Limit::LanesOnAxis => limits.max_compute_workgroup_size_x.into(),
        Limit::GroupsOnAxis => limits.max_compute_workgroups_per_dimension.into(),
        Limit::OffsetAlignment => limits.min_storage_buffer_offset_alignment.into(),
    }
}

fn write(mut limits: Limits, limit: Limit, value: u64) -> Result<Limits, CardFault> {
    let short = || {
        let refused = |_| CardFault::Refused(format!("{} cannot be {value}", limit.name()));
        u32::try_from(value).map_err(refused)
    };
    match limit {
        Limit::BufferSize => limits.max_buffer_size = value,
        Limit::BindingSize => limits.max_storage_buffer_binding_size = value,
        Limit::Bindings => limits.max_storage_buffers_per_shader_stage = short()?,
        Limit::GroupMemory => limits.max_compute_workgroup_storage_size = short()?,
        Limit::GroupLanes => limits.max_compute_invocations_per_workgroup = short()?,
        Limit::LanesOnAxis => limits.max_compute_workgroup_size_x = short()?,
        Limit::GroupsOnAxis => limits.max_compute_workgroups_per_dimension = short()?,
        Limit::OffsetAlignment => limits.min_storage_buffer_offset_alignment = short()?,
    }
    Ok(limits)
}
