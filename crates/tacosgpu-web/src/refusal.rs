//! Why a model is not opened, or why a request has no answer.
use super::Stop;
use core::fmt;
use tacosgpu_core::{Error, GgufError, SettingRefusal};
use tacosgpu_gpu::{PlanRefusal, Trouble};

/// The kinds of refusal. The page acts on them: it knows each by its name. None shares its word
/// with the end of a text, `Stop`: one export answers with both.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum Failure {
    InvalidModel = 2,
    InvalidPrompt,
    InsufficientMemory,
    GenerationFailed,
    /// The context is not from 1 to the length that the file declares.
    InvalidContext,
    /// The backend holds another context, and only that one.
    UnsupportedContext,
    /// The file ended before its last byte, or could not be read any more.
    ModelCut = Stop::Context as u32 + 1,
    /// A position in the file passes what this machine counts.
    ModelTooLarge,
    /// A setting has a value that the model or its kernels do not take.
    InvalidSetting,
    /// The card offers less than the model asks of it.
    DeviceLimits,
    /// The card is lost.
    DeviceLost,
    /// The card refused a demand or failed in it.
    GpuError,
    /// The page wants no more of it.
    Cancelled,
}

impl Failure {
    /// Its name in the page.
    pub fn name(self) -> &'static str {
        match self {
            Self::InvalidModel => "InvalidModel",
            Self::InvalidPrompt => "InvalidPrompt",
            Self::InsufficientMemory => "InsufficientMemory",
            Self::GenerationFailed => "GenerationFailed",
            Self::InvalidContext => "InvalidContext",
            Self::UnsupportedContext => "UnsupportedContext",
            Self::ModelCut => "ModelCut",
            Self::ModelTooLarge => "ModelTooLarge",
            Self::InvalidSetting => "InvalidSetting",
            Self::DeviceLimits => "DeviceLimits",
            Self::DeviceLost => "DeviceLost",
            Self::GpuError => "GPUError",
            Self::Cancelled => "Cancelled",
        }
    }
}

/// A refusal with what there is to say of it. It quotes nothing of what the page gave.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Refusal {
    /// Its kind.
    pub code: Failure,
    /// The setting to change, by its name, when one is the cause.
    pub setting: Option<&'static str>,
    /// The reason, with its figures.
    pub says: String,
}

impl Refusal {
    /// A refusal that another value of `setting` lifts.
    pub fn about(setting: &'static str, code: Failure) -> Self {
        Self { setting: Some(setting), ..code.into() }
    }
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.says)
    }
}

impl std::error::Error for Refusal {}

impl From<Failure> for Refusal {
    fn from(code: Failure) -> Self {
        let says = match code {
            Failure::InvalidModel => "this is not a published file that the module takes",
            Failure::InvalidPrompt => "the request cannot be read",
            Failure::InsufficientMemory => "the machine has no room for it",
            Failure::GenerationFailed => "the computation failed",
            Failure::InvalidContext => "the context is outside what the file declares",
            Failure::UnsupportedContext => "the kernels hold another context",
            Failure::ModelCut => "the file ended, or changed, while it was read",
            Failure::ModelTooLarge => "the file is larger than what this machine addresses",
            Failure::InvalidSetting => "a setting has a value that is not taken",
            Failure::DeviceLimits => "the card offers less than the model asks of it",
            Failure::DeviceLost => "the card is lost",
            Failure::GpuError => "the card failed",
            Failure::Cancelled => "the page asked to stop",
        };
        Self { code, setting: None, says: says.to_owned() }
    }
}

/// The kind alone, for who has no use of the reason.
impl From<Refusal> for Failure {
    fn from(refusal: Refusal) -> Self {
        refusal.code
    }
}

/// What the reader of a file refuses in its directory.
impl From<GgufError> for Failure {
    fn from(error: GgufError) -> Self {
        match error {
            GgufError::Truncated | GgufError::DataOutOfBounds => Self::ModelCut,
            GgufError::SizeOverflow => Self::ModelTooLarge,
            _ => Self::InvalidModel,
        }
    }
}

/// What the table of the engine refuses. It writes the options of the command line: a page has none.
impl From<SettingRefusal> for Refusal {
    fn from(refusal: SettingRefusal) -> Self {
        use SettingRefusal::*;
        let setting = match refusal {
            Unknown => None,
            Repeated { name }
            | NoValue { name }
            | NotOfKind { name }
            | NotOffered { name, .. }
            | Missing { name }
            | OutOfBounds { name, .. }
            | Contradiction { first: name, .. }
            | Requires { name, .. } => Some(name),
        };
        let code = match refusal {
            OutOfBounds { name: "context", .. } => Failure::InvalidContext,
            _ => Failure::InvalidSetting,
        };
        Self { code, setting, says: refusal.to_string().replace("--", "") }
    }
}

impl From<Trouble> for Refusal {
    fn from(trouble: Trouble) -> Self {
        let code = match &trouble {
            Trouble::Plan(refusal) => planned(refusal),
            Trouble::Memory { .. } => Failure::InsufficientMemory,
            Trouble::Lost => Failure::DeviceLost,
            Trouble::Refused(_) => Failure::GpuError,
            Trouble::Tensor(_) => Failure::InvalidModel,
            Trouble::Cut { .. } => Failure::ModelCut,
            Trouble::Request(Error::Cancelled) => Failure::Cancelled,
            Trouble::Request(
                Error::InvalidLength | Error::ContextFull { .. } | Error::RowOutOfRange,
            ) => Failure::InvalidPrompt,
            Trouble::Request(_) | Trouble::NotFinite | Trouble::Answer => Failure::GenerationFailed,
        };
        let setting = trouble.setting().map(|setting| setting.name);
        Self { code, setting, says: trouble.to_string() }
    }
}

/// The kind of a refusal that comes before anything is created on the card.
fn planned(refusal: &PlanRefusal) -> Failure {
    match refusal {
        PlanRefusal::Context { .. } => Failure::InvalidContext,
        PlanRefusal::Budget { .. } | PlanRefusal::SizeOverflow { .. } => {
            Failure::InsufficientMemory
        }
        PlanRefusal::Limit { .. } => Failure::DeviceLimits,
        PlanRefusal::Shape(_) => Failure::InvalidModel,
        PlanRefusal::Value { .. }
        | PlanRefusal::Feature { .. }
        | PlanRefusal::Homes { .. }
        | PlanRefusal::Mixed { .. } => Failure::InvalidSetting,
    }
}
