//! What a graphics card offers, under the names of the WebGPU standard.

/// A limit of a card that a plan depends on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Limit {
    /// The bytes of one buffer.
    BufferSize,
    /// The bytes that a kernel sees through one binding.
    BindingSize,
    /// The bindings of one kernel.
    Bindings,
    /// The bytes that the lanes of one group share.
    GroupMemory,
    /// The lanes of one group.
    GroupLanes,
    /// The lanes of one group along its first axis: the kernels use no other.
    LanesOnAxis,
    /// The groups of one call along one axis.
    GroupsOnAxis,
    /// Where a zone of a shared buffer may start: a multiple of this. No plan asks for it: its
    /// zones start where every card lets one start.
    OffsetAlignment,
}

/// Each limit in the order of `Limit::ALL`: its name, and what every card offers at least.
const STANDARD: [(&str, u64); Limit::ALL.len()] = [
    ("maxBufferSize", 268_435_456),
    ("maxStorageBufferBindingSize", 134_217_728),
    ("maxStorageBuffersPerShaderStage", 8),
    ("maxComputeWorkgroupStorageSize", 16_384),
    ("maxComputeInvocationsPerWorkgroup", 256),
    ("maxComputeWorkgroupSizeX", 256),
    ("maxComputeWorkgroupsPerDimension", 65_535),
    ("minStorageBufferOffsetAlignment", 256),
];

impl Limit {
    /// Every limit, in the order that a plan checks them.
    pub const ALL: [Self; 8] = [
        Self::BufferSize,
        Self::BindingSize,
        Self::Bindings,
        Self::GroupMemory,
        Self::GroupLanes,
        Self::LanesOnAxis,
        Self::GroupsOnAxis,
        Self::OffsetAlignment,
    ];

    /// Its name in WebGPU.
    pub const fn name(self) -> &'static str {
        STANDARD[self as usize].0
    }

    /// What the standard promises on every card, without asking.
    pub const fn guaranteed(self) -> u64 {
        STANDARD[self as usize].1
    }

    /// What follows one of its values in a sentence: bytes, or nothing for a count.
    pub const fn unit(self) -> &'static str {
        match self {
            Self::BufferSize | Self::BindingSize | Self::GroupMemory | Self::OffsetAlignment => {
                " bytes"
            }
            Self::Bindings | Self::GroupLanes | Self::LanesOnAxis | Self::GroupsOnAxis => "",
        }
    }
}

/// What some cards do and others do not. No kernel needs one of these.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Feature {
    /// The time at the start and at the end of a pass.
    Timestamps,
    /// Lanes that exchange values without the memory of their group.
    Subgroups,
    /// Floats of 16 bits in a shader.
    ShortFloats,
}

impl Feature {
    /// Every function that a plan may ask for.
    pub const ALL: [Self; 3] = [Self::Timestamps, Self::Subgroups, Self::ShortFloats];

    /// Its name in WebGPU.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Timestamps => "timestamp-query",
            Self::Subgroups => "subgroups",
            Self::ShortFloats => "shader-f16",
        }
    }
}

/// What the language of the shaders may have beyond the standard. It is no function of the card:
/// nothing is asked of the card at its opening, and a shader that needs one of these cannot be
/// written without it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LanguageFeature {
    /// The sum of the products of four signed bytes of two words: `dot4I8Packed`.
    PackedDotProduct,
}

impl LanguageFeature {
    /// Every one that a plan may need.
    pub const ALL: [Self; 1] = [Self::PackedDotProduct];

    /// Its name in WebGPU, as the language features of a card list it.
    pub const fn name(self) -> &'static str {
        match self {
            Self::PackedDotProduct => "packed_4x8_integer_dot_product",
        }
    }
}

/// What one card offers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Offer {
    limits: [Option<u64>; Limit::ALL.len()],
    features: Vec<Feature>,
    language: Vec<LanguageFeature>,
}

impl Offer {
    /// `limit` gives each limit, or nothing for one that the card does not tell.
    pub fn new(limit: impl Fn(Limit) -> Option<u64>, features: &[Feature]) -> Self {
        Self { limits: Limit::ALL.map(limit), features: features.to_vec(), language: Vec::new() }
    }

    /// The same card, whose shaders may use these. An offer that says nothing has none.
    pub fn with_language(self, language: &[LanguageFeature]) -> Self {
        Self { language: language.to_vec(), ..self }
    }

    /// The limit that the card offers.
    pub fn limit(&self, limit: Limit) -> Option<u64> {
        self.limits[limit as usize]
    }

    /// Whether the card has this feature.
    pub fn has(&self, feature: Feature) -> bool {
        self.features.contains(&feature)
    }

    /// Whether the language of its shaders has this.
    pub fn speaks(&self, feature: LanguageFeature) -> bool {
        self.language.contains(&feature)
    }
}
