//! `AmountKind`: the kind of object "amount".
//!
//! Pattern: Template method with a sealed call - the kind brings its check, only the contract (`Object::make`) calls it.

use fs_core_objects::{AiCeiling, CheckToken, Declared, Kind, Marking, Sight};

use crate::{Amount, AmountProblem};

/// The kind of object "amount". Make one with `Object::<AmountKind>::make(id, "250")`.
#[derive(Clone, Copy, Debug)]
pub struct AmountKind;

impl Declared for AmountKind {
    const NAME: &'static str = "amount";
    const VERSION: u32 = 1;
    const MARKING: Marking = Marking::Open;
    const SIGHT: Sight = Sight::Owner;
    const AI_CEILING: AiCeiling = AiCeiling::Read;
}

impl Kind for AmountKind {
    type Value = Amount;
    type Problem = AmountProblem;

    fn check(_token: &CheckToken, raw: &str) -> Result<Amount, AmountProblem> {
        Amount::parse(raw)
    }

    fn text(value: &Amount) -> String {
        value.to_string()
    }
}
