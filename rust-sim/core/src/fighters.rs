//! The character as a pluggable `Slice` (plans/core-rx-refactor.md section 3). One fighter, one
//! input frame, emits one `Act`. The body is `reduce_next_state` (za_warudo.rs) verbatim; the free
//! fn stays put, only its call site moves behind this ZST. This is the seam a per-character folder
//! (`fighters/`) grows from later; for now the FSM logic stays in za_warudo.rs.

use crate::slice::{Never, Slice};
use crate::za_warudo::reduce_next_state;
use crate::{Act, Fighter, InkPath, InputFrame, Item, Tune, Vector2, ZoneRect, MAX_DRAWN, MAX_ITEMS, MAX_PLAYERS};

/// One fighter's frame-start view of everything cross-entity: the item array, the ink snapshot,
/// the hurtbox foes (self slot already `None`), this fighter's tune row, and the blast rect. Built
/// per slot by the `Fsm` phase; every reference is a frame-start snapshot, so slot iteration order
/// cannot leak into an FSM result. `foes` is held BY VALUE (not `&'a [..]` as first sketched): the
/// self-slot-`None` is a per-slot edit, so each slot owns its own small Copy array.
#[derive(Copy, Clone)]
pub struct FighterCx<'a> {
    pub items: &'a [Item; MAX_ITEMS],
    pub paths: &'a [InkPath; MAX_DRAWN],
    pub foes: [Option<(Vector2, f32)>; MAX_PLAYERS], // self slot already None
    pub tune: &'a Tune,                              // per-port row from tunes
    pub zone: Option<ZoneRect>,
}

/// The fighter FSM as a `Slice`. `reduce_next_state` stays a free fn; this only relocates the call.
pub struct FighterSlice;
impl Slice for FighterSlice {
    type Context<'a> = FighterCx<'a>;
    type State = Fighter;
    type Event = InputFrame;
    type Output = Act;
    type Effect = Never;
    #[inline(always)]
    fn reduce(
        st: &mut Fighter,
        ev: InputFrame,
        cx: FighterCx<'_>,
        _fx: &mut impl FnMut(Never),
    ) -> Act {
        reduce_next_state(st, cx.items, cx.paths, &cx.foes, &ev, cx.tune, cx.zone)
    }
}
const _: () = assert!(core::mem::size_of::<FighterSlice>() == 0);
