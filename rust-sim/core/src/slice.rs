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
}
