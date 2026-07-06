//! The reducer trait (plans/step-slices.md): one shape for every phase/screen/system.
//! `(state, event, context) -> output`, effects escaping only as inert descriptors
//! through the sink. Every impl is a ZST; compositions are types, so a whole pipeline
//! monomorphizes to straight-line code and `size_of` proves nothing snuck in.

use core::marker::PhantomData;

/// One reducer / one phase. All state lives in `State`, all config in `Context` tables;
/// the impl itself is a ZST. `Output` is the same-tick value handed to the NEXT slice
/// (pure plumbing, exactly one); `Effect` is a buffered descriptor for the shell runner
/// (zero-or-more, rollback-dropped before execution).
pub trait Slice {
    type Context<'a>: Copy;
    type State;
    type Event;
    type Output;
    type Effect;
    fn reduce(
        st: &mut Self::State,
        ev: Self::Event,
        cx: Self::Context<'_>,
        fx: &mut impl FnMut(Self::Effect),
    ) -> Self::Output;
}

/// Uninhabited effect: `Effect = Never` is a compile-time proof the slice is pure.
/// The sink can never be called; `Vec<Never>` cannot allocate; the channel codegens away.
pub enum Never {}

/// Chaining: A then B, `A::Output` feeds `B::Event`. Shared State/Context/Effect.
pub struct Then<A, B>(PhantomData<(A, B)>);

impl<A, B> Slice for Then<A, B>
where
    A: Slice,
    B: for<'a> Slice<
        State = A::State,
        Context<'a> = A::Context<'a>,
        Event = A::Output,
        Effect = A::Effect,
    >,
{
    type Context<'a> = A::Context<'a>;
    type State = A::State;
    type Event = A::Event;
    type Output = B::Output;
    type Effect = A::Effect;
    #[inline(always)]
    fn reduce(
        st: &mut Self::State,
        ev: Self::Event,
        cx: Self::Context<'_>,
        fx: &mut impl FnMut(Self::Effect),
    ) -> Self::Output {
        let mid = A::reduce(st, ev, cx, fx);
        B::reduce(st, mid, cx, fx)
    }
}

/// Effect-union adapter (Elm's `Cmd.map` tax): lift a slice's Effect into a wider enum
/// so slices with different effect vocabularies compose into one pipeline.
pub struct MapEffect<A, F>(PhantomData<(A, F)>);

impl<A, F> Slice for MapEffect<A, F>
where
    A: Slice,
    F: From<A::Effect>,
{
    type Context<'a> = A::Context<'a>;
    type State = A::State;
    type Event = A::Event;
    type Output = A::Output;
    type Effect = F;
    #[inline(always)]
    fn reduce(
        st: &mut Self::State,
        ev: Self::Event,
        cx: Self::Context<'_>,
        fx: &mut impl FnMut(Self::Effect),
    ) -> Self::Output {
        A::reduce(st, ev, cx, &mut |e| fx(F::from(e)))
    }
}

/// Structural focus: a static lens from `Outer` onto one of its fields. Struct-field paths are
/// ZST lenses (`Self: Copy` with no payload); rust-signals-kit.md S4's collection paths relax
/// this to a Copy lens carrying an index, so the bound stays `Copy`, not `size_of == 0`.
pub trait Lens<Outer, Inner>: Copy {
    fn get(outer: &Outer) -> &Inner;
    fn get_mut(outer: &mut Outer) -> &mut Inner;
}

/// Run `Inner` against a sub-state of a larger `Outer`, focused by a static `Lens`: a reducer
/// written against `Inner::State` composes into a pipeline over `Outer` without the reducer ever
/// knowing where its state lives. `Zoom` itself carries no data -- the lens is the only thing
/// that does -- so it stays a ZST regardless of how deep `Outer` is. Convergence point named in
/// plans/core-rx-refactor.md section 6: the generated `tune_paths::lens::*` ZSTs (kit S4's
/// dl-codegen track) and this combinator are two consumers of the same `Lens` shape.
///
/// `Outer` is a third type parameter (not the plan sketch's two) -- `Lens<Outer, Inner::State>`
/// alone leaves `Outer` unconstrained by the impl (E0207: nothing else in `Zoom<LensZ, Inner>`
/// mentions it), the same reason `Each` already carries three (`Inner, Provider, const N`).
pub struct Zoom<LensZ, Inner, Outer>(PhantomData<(LensZ, Inner, Outer)>);

impl<LensZ, Inner, Outer> Slice for Zoom<LensZ, Inner, Outer>
where
    Inner: Slice,
    LensZ: Lens<Outer, Inner::State>,
{
    type Context<'a> = Inner::Context<'a>;
    type State = Outer;
    type Event = Inner::Event;
    type Output = Inner::Output;
    type Effect = Inner::Effect;
    #[inline(always)]
    fn reduce(
        st: &mut Self::State,
        ev: Self::Event,
        cx: Self::Context<'_>,
        fx: &mut impl FnMut(Self::Effect),
    ) -> Self::Output {
        Inner::reduce(LensZ::get_mut(st), ev, cx, fx)
    }
}

/// createSlice-equivalent: declare a ZST phase plus its `impl Slice` and the size assert
/// in one block. `effect` omitted defaults to `Never` (a pure slice). Mirrors the trait's
/// GAT `Context<'a>`, so a context type carries its own lifetime, e.g. `context: StepCx<'a>`.
///
/// ```ignore
/// slice! {
///     /// Fsm: run every fighter's FSM against frame-start snapshots.
///     pub Fsm for SimState {
///         context: StepCx<'a>, event: (), output: Acts,   // effect omitted = Never
///         reduce(state, _ev, cx, _fx) { /* body */ }
///     }
/// }
/// ```
#[macro_export]
macro_rules! slice {
    // full form: effect specified
    (
        $(#[$meta:meta])*
        $vis:vis $name:ident for $state:ty {
            context: $cx:ty, event: $ev:ty, output: $out:ty, effect: $eff:ty,
            reduce($state_id:ident, $ev_id:ident, $cx_id:ident, $fx_id:ident) $body:block
        }
    ) => {
        $(#[$meta])*
        $vis struct $name;
        impl $crate::slice::Slice for $name {
            type Context<'a> = $cx;
            type State = $state;
            type Event = $ev;
            type Output = $out;
            type Effect = $eff;
            #[inline(always)]
            fn reduce(
                $state_id: &mut Self::State,
                $ev_id: Self::Event,
                $cx_id: Self::Context<'_>,
                $fx_id: &mut impl ::core::ops::FnMut(Self::Effect),
            ) -> Self::Output $body
        }
        const _: () = ::core::assert!(::core::mem::size_of::<$name>() == 0);
    };
    // short form: effect omitted -> Never
    (
        $(#[$meta:meta])*
        $vis:vis $name:ident for $state:ty {
            context: $cx:ty, event: $ev:ty, output: $out:ty,
            reduce($state_id:ident, $ev_id:ident, $cx_id:ident, $fx_id:ident) $body:block
        }
    ) => {
        $crate::slice! {
            $(#[$meta])*
            $vis $name for $state {
                context: $cx, event: $ev, output: $out, effect: $crate::slice::Never,
                reduce($state_id, $ev_id, $cx_id, $fx_id) $body
            }
        }
    };
}

/// Right-fold a comma list of slice types into a nested `Then` chain (type position).
/// `then_chain!(A, B, C)` = `Then<A, Then<B, C>>`. Kept local to this module; the tuple
/// impls it feeds are generated here once.
macro_rules! then_chain {
    ($only:ty $(,)?) => { $only };
    ($head:ty, $($tail:ty),+ $(,)?) => {
        $crate::slice::Then<$head, then_chain!($($tail),+)>
    };
}

/// Emit one `impl Slice for (A, B, ...)` that delegates to the right-folded `Then` chain.
/// The `where then_chain!(..): Slice` bound carries every adjacent `Output = Event`
/// constraint, so a misordered tuple pipeline fails to compile at use.
macro_rules! slice_tuple_impl {
    ($($ty:ident),+ $(,)?) => {
        impl<$($ty),+> $crate::slice::Slice for ($($ty,)+)
        where
            then_chain!($($ty),+): $crate::slice::Slice,
        {
            type Context<'a> = <then_chain!($($ty),+) as $crate::slice::Slice>::Context<'a>;
            type State = <then_chain!($($ty),+) as $crate::slice::Slice>::State;
            type Event = <then_chain!($($ty),+) as $crate::slice::Slice>::Event;
            type Output = <then_chain!($($ty),+) as $crate::slice::Slice>::Output;
            type Effect = <then_chain!($($ty),+) as $crate::slice::Slice>::Effect;
            #[inline(always)]
            fn reduce(
                st: &mut Self::State,
                ev: Self::Event,
                cx: Self::Context<'_>,
                fx: &mut impl FnMut(Self::Effect),
            ) -> Self::Output {
                <then_chain!($($ty),+) as $crate::slice::Slice>::reduce(st, ev, cx, fx)
            }
        }
    };
}

/// `slice_tuple_impls!(2..=8)`: impl `Slice` for every tuple arity in 2..=8 by folding
/// `Then`. The range is spelled for intent; the arities generated are fixed.
macro_rules! slice_tuple_impls {
    ($lo:literal ..= $hi:literal) => {
        slice_tuple_impl!(A, B);
        slice_tuple_impl!(A, B, C);
        slice_tuple_impl!(A, B, C, D);
        slice_tuple_impl!(A, B, C, D, E);
        slice_tuple_impl!(A, B, C, D, E, F);
        slice_tuple_impl!(A, B, C, D, E, F, G);
        slice_tuple_impl!(A, B, C, D, E, F, G, H);
    };
}

slice_tuple_impls!(2..=8);

/// Per-slot context provider for `Each`: given a slot, yield the inner slice's event and context.
/// `slot_cx` returns `Inner::Context<'_>` borrowing from `&self`, so the provider owns/holds the
/// frame-start snapshots and hands out per-slot views without a separate lifetime parameter (this
/// is what lets `Each` thread the GAT `Context` the 2-param sketch could not). `idle` fills the
/// fixed output array's dormant slots (`slot >= live`), which no downstream phase reads.
pub trait EachCx<Inner: Slice, const N: usize>: Copy {
    fn live(&self) -> usize;
    fn idle(&self) -> Inner::Output;
    fn event(&self, slot: usize) -> Inner::Event;
    fn slot_cx(&self, slot: usize) -> Inner::Context<'_>;
}

/// Indexed zoom over a fixed entity array: run `Inner` once per live slot against a per-slot event
/// and context (from the `Provider`), collecting `Inner::Output` into a fixed array. Snapshot vs
/// live is decided by what the provider carries: a Copy snapshot array = simultaneous (Fsm);
/// re-derived per slot = port priority. `Event = ()` -- per-slot events come through the provider,
/// so `Each` stays Then-compatible.
pub struct Each<Inner, Provider, const N: usize>(PhantomData<(Inner, Provider)>);

impl<Inner, Provider, const N: usize> Slice for Each<Inner, Provider, N>
where
    Inner: Slice,
    Inner::Output: Copy,
    Provider: EachCx<Inner, N>,
{
    type Context<'a> = Provider;
    type State = [Inner::State; N];
    type Event = ();
    type Output = [Inner::Output; N];
    type Effect = Inner::Effect;
    #[inline(always)]
    fn reduce(
        st: &mut Self::State,
        _ev: Self::Event,
        cx: Self::Context<'_>,
        fx: &mut impl FnMut(Self::Effect),
    ) -> Self::Output {
        let live = cx.live();
        let mut out = [cx.idle(); N];
        for slot in 0..live {
            out[slot] = Inner::reduce(&mut st[slot], cx.event(slot), cx.slot_cx(slot), fx);
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct AddOne; // pure: Effect = Never
    impl Slice for AddOne {
        type Context<'a> = ();
        type State = i32;
        type Event = i32;
        type Output = i32;
        type Effect = Never;
        fn reduce(st: &mut i32, ev: i32, _cx: (), _fx: &mut impl FnMut(Never)) -> i32 {
            *st += ev;
            *st + 1
        }
    }

    struct Double;
    impl Slice for Double {
        type Context<'a> = ();
        type State = i32;
        type Event = i32;
        type Output = i32;
        type Effect = Never;
        fn reduce(st: &mut i32, ev: i32, _cx: (), _fx: &mut impl FnMut(Never)) -> i32 {
            *st *= 2;
            ev * 2
        }
    }

    #[test]
    fn then_feeds_output_to_event_and_is_zero_sized() {
        assert_eq!(core::mem::size_of::<Then<AddOne, Double>>(), 0);
        let mut st = 10;
        let out = <Then<AddOne, Double>>::reduce(&mut st, 5, (), &mut |e: Never| match e {});
        assert_eq!(st, 30); // (10+5)*2
        assert_eq!(out, 32); // (15+1)*2
    }

    // Tuple-Then macro: a (A, B, ...) tuple reduces exactly like the nested Then chain.
    struct PlusThree;
    impl Slice for PlusThree {
        type Context<'a> = ();
        type State = i32;
        type Event = i32;
        type Output = i32;
        type Effect = Never;
        fn reduce(st: &mut i32, ev: i32, _cx: (), _fx: &mut impl FnMut(Never)) -> i32 {
            *st += 3;
            ev + 3
        }
    }

    #[test]
    fn tuple_chain_matches_nested_then_and_is_zero_sized() {
        assert_eq!(core::mem::size_of::<(AddOne, Double, PlusThree)>(), 0);
        let mut via_tuple = 10;
        let out_tuple = <(AddOne, Double, PlusThree)>::reduce(
            &mut via_tuple,
            5,
            (),
            &mut |e: Never| match e {},
        );
        let mut via_then = 10;
        let out_then = <Then<AddOne, Then<Double, PlusThree>>>::reduce(
            &mut via_then,
            5,
            (),
            &mut |e: Never| match e {},
        );
        assert_eq!(via_tuple, via_then);
        assert_eq!(out_tuple, out_then);
    }

    // `slice!` macro: a lifetime-carrying context exercises the GAT `Context<'a>` expansion.
    #[derive(Copy, Clone)]
    struct BiasCx<'a> {
        bias: &'a i32,
    }

    slice! {
        /// Add the frame's bias plus the incoming event to state.
        AddBias for i32 {
            context: BiasCx<'a>, event: i32, output: i32,   // effect omitted -> Never
            reduce(state, ev, cx, _fx) {
                *state += *cx.bias + ev;
                *state
            }
        }
    }

    slice! {
        MulBias for i32 {
            context: BiasCx<'a>, event: i32, output: i32,
            reduce(state, ev, cx, _fx) {
                *state *= *cx.bias;
                ev * *cx.bias
            }
        }
    }

    // Each: run Inner over live slots, idle-fill the rest, collect into a fixed array.
    #[derive(Copy, Clone)]
    struct SumProvider<'a> {
        addends: &'a [i32; 3],
        live: usize,
    }
    impl<'a> EachCx<AddOne, 3> for SumProvider<'a> {
        fn live(&self) -> usize {
            self.live
        }
        fn idle(&self) -> i32 {
            0
        }
        fn event(&self, slot: usize) -> i32 {
            self.addends[slot]
        }
        fn slot_cx(&self, _slot: usize) {}
    }

    #[test]
    fn each_runs_live_slots_idles_the_rest_and_is_zero_sized() {
        assert_eq!(core::mem::size_of::<Each<AddOne, SumProvider, 3>>(), 0);
        let addends = [1, 2, 3];
        let mut st = [10, 20, 30];
        let cx = SumProvider {
            addends: &addends,
            live: 2,
        };
        let out =
            <Each<AddOne, SumProvider, 3>>::reduce(&mut st, (), cx, &mut |e: Never| match e {});
        assert_eq!(st, [11, 22, 30]); // slot 2 (dormant) untouched
        assert_eq!(out, [12, 23, 0]); // slot 2 gets idle()
    }

    #[test]
    fn slice_macro_builds_zst_impl_with_lifetime_context() {
        assert_eq!(core::mem::size_of::<AddBias>(), 0);
        assert_eq!(core::mem::size_of::<(AddBias, MulBias)>(), 0);
        let bias = 2;
        let cx = BiasCx { bias: &bias };
        let mut st = 10;
        let out = <(AddBias, MulBias)>::reduce(&mut st, 5, cx, &mut |e: Never| match e {});
        assert_eq!(st, 34); // (10 + (2+5)) * 2
        assert_eq!(out, 34); // 17 * 2
    }

    // Zoom: a reducer written against a leaf field (AddOne, State = i32) composes into a
    // pipeline over a struct that HOLDS that field, via a static Lens. The sibling field
    // (`b`) must stay untouched -- proof the lens actually confines the write.
    #[derive(Copy, Clone, Debug, PartialEq)]
    struct Pair {
        a: i32,
        b: i32,
    }

    #[derive(Copy, Clone)]
    struct FieldA;
    impl Lens<Pair, i32> for FieldA {
        fn get(outer: &Pair) -> &i32 {
            &outer.a
        }
        fn get_mut(outer: &mut Pair) -> &mut i32 {
            &mut outer.a
        }
    }

    #[test]
    fn zoom_reduces_over_the_focused_field_and_is_zero_sized() {
        assert_eq!(core::mem::size_of::<Zoom<FieldA, AddOne, Pair>>(), 0);
        assert_eq!(FieldA::get(&Pair { a: 10, b: 99 }), &10);
        let mut st = Pair { a: 10, b: 99 };
        let out = <Zoom<FieldA, AddOne, Pair>>::reduce(&mut st, 5, (), &mut |e: Never| match e {});
        assert_eq!(st, Pair { a: 15, b: 99 }); // AddOne's state is st+ev; `b` untouched
        assert_eq!(out, 16); // AddOne's output is (st+ev)+1
    }
}
