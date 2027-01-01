//! What a card refuses, as the page hears it: a code that it acts on, the setting to change, and
//! the reason with its figures.
use tacosgpu_core::Error;
use tacosgpu_gpu::{Feature, LanguageFeature, Limit, PlanRefusal, Setting, Trouble};
use tacosgpu_web::{Failure, Refusal};

/// The setting that makes a buffer smaller.
const CONTEXT: Option<Setting> = Some(Setting::CONTEXT);

/// What a card says of a plan that was not made.
fn plans() -> [(PlanRefusal, Failure, Option<&'static str>); 10] {
    let (setting, feature) = (Setting::TIMED, Feature::Timestamps);
    let limit = |setting| {
        let (by, offered) = ("the turns".to_owned(), Some(1 << 27));
        PlanRefusal::Limit { limit: Limit::BindingSize, by, setting, needed: 1 << 33, offered }
    };
    [
        (
            PlanRefusal::Context { requested: 9_000, declared: 8_192 },
            Failure::InvalidContext,
            Some("context"),
        ),
        (PlanRefusal::value(Setting::LANES, "64"), Failure::InvalidSetting, Some("lanes")),
        (PlanRefusal::Homes { given: 3, blocks: 4 }, Failure::InvalidSetting, Some("placement")),
        (PlanRefusal::Mixed { block: 2 }, Failure::InvalidSetting, Some("placement")),
        (PlanRefusal::Feature { setting, feature }, Failure::InvalidSetting, Some("timed")),
        (
            PlanRefusal::BatchLanguage { feature: LanguageFeature::PackedDotProduct },
            Failure::InvalidSetting,
            Some("batch"),
        ),
        (limit(CONTEXT), Failure::DeviceLimits, Some("context")),
        (limit(None), Failure::DeviceLimits, None),
        (
            PlanRefusal::Budget { needed: 1 << 33, given: 1 << 32 },
            Failure::InsufficientMemory,
            Some("gpu-budget-bytes"),
        ),
        (
            PlanRefusal::SizeOverflow { by: "the turns".to_owned(), setting: CONTEXT },
            Failure::InsufficientMemory,
            Some("context"),
        ),
    ]
}

/// What it says once there is a plan.
fn troubles() -> [(Trouble, Failure, Option<&'static str>); 11] {
    let memory = |setting| {
        let by = "the turns".to_owned();
        Trouble::Memory { by, bytes: 1 << 32, whole: 1 << 33, setting }
    };
    [
        (memory(CONTEXT), Failure::InsufficientMemory, Some("context")),
        (memory(None), Failure::InsufficientMemory, None),
        (Trouble::Lost, Failure::DeviceLost, None),
        (Trouble::Refused("out of order".into()), Failure::GpuError, None),
        (Trouble::Tensor("output_norm.weight".into()), Failure::InvalidModel, None),
        (Trouble::Cut { needed: 7, given: 9 }, Failure::ModelCut, None),
        (Error::ContextFull { context: 512 }.into(), Failure::InvalidPrompt, Some("context")),
        (Error::RowOutOfRange.into(), Failure::InvalidPrompt, None),
        (Error::Cancelled.into(), Failure::Cancelled, None),
        (Trouble::NotFinite, Failure::GenerationFailed, None),
        (Trouble::Answer, Failure::GenerationFailed, None),
    ]
}

#[test]
fn every_refusal_of_a_card_has_its_code_its_setting_and_its_reason() {
    let plans = plans().map(|(refusal, code, setting)| (Trouble::from(refusal), code, setting));
    for (trouble, code, setting) in plans.into_iter().chain(troubles()) {
        let says = trouble.to_string();
        let refusal = Refusal::from(trouble);
        assert_eq!((refusal.code, refusal.setting), (code, setting), "{says}");
        assert_eq!(refusal.to_string(), says);
        assert!(says.contains(setting.unwrap_or_default()), "{says}");
    }
}
