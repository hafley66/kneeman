//! Per-character `CharSpec` rows (plans/mod-api.md Tier 1: "character-as-file"; mirrors
//! `items/`'s "one file per kind" shape). `tune.rs` keeps the `CharSpec`/`Tune` TYPES and
//! the runtime resolve (`Tune::for_char`, `Tune::resolve`); this module owns each roster
//! row's DATA (`spec()`), plus the `roster()` builder `Tune::default` calls.
//!
//! Adding a character (plans/swordsman-lucas.md row 7): one new file here (a `spec()`
//! returning `CharSpec`) plus a row appended to `roster()` and a bump to `ROSTER_N`
//! (tune.rs) -- never an inline literal at the call site.

pub(crate) mod falcon;
pub(crate) mod kneeman;
pub(crate) mod lucas;

use crate::{CharSpec, ROSTER_N};

/// The built-in roster, row order fixed (`char_id` indexes it): row 0 Knee Man, row 1
/// Falcon, row 2 Lucas (plans/swordsman-lucas.md row 7, "fast-Lucas" pass). `Tune::default`
/// reads this to seed both the flat view (row 0) and the full `roster` array.
pub fn roster() -> [CharSpec; ROSTER_N] {
    [kneeman::spec(), falcon::spec(), lucas::spec()]
}
