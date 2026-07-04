# Item Strikeable: the falsifying slice (2026-07-04)

Items become punchable: attacks connect, deal damage + knockback, hp runs out, item
dies. This is the FIRST generic solver over the capability matrix (plans/trait-math.md)
and exists to falsify or validate the whole trait-math bet with one row. Scope is
deliberately one capability: Strikeable. No Grabbable-beyond-pickup, no items-grabbing,
no GuardSet, no fracture.

## 1. Type signatures

```rust
// item.rs -- Item grows exactly one field, APPENDED AT THE END (bincode is positional):
pub struct Item { /* ...existing through mount... */ pub hp: f32 }
// Item::EMPTY gains hp: 0.0. Spawn sites set hp from the kind row (below).

// a per-kind const row (new small module, e.g. core/src/items/hurt.rs -- new file so no
// line-ratchet fight with item.rs, which sits AT its 1120 cap):
pub(crate) fn item_hp(kind: ItemKind) -> f32;      // 0.0 = unstrikeable kind (None, Station rows)
pub(crate) fn item_hurt_r(kind: ItemKind) -> f32;  // hurt circle radius; reuse pickup-ish dims

// combat.rs ALREADY has the trait seam (the trait with `fn guard(&self) -> Guard` +
// `fn absorb(&mut self, ...)`, implemented by Fighter, consumed by `strike`). REUSE IT.
// Do not invent a parallel trait. Add the second impl:
impl <that trait> for Item {
    fn guard(&self) -> Guard { Guard::Open }                 // items never shield (v1)
    fn absorb(&mut self, l: Launch, _contact: Vector2, _t: &Tune) {
        // hp -= l.dmg; vel = l.vel (items are knockbackable: launch IS the vel write);
        // no hitstun/tumble concepts on items -- ignore those Launch fields.
    }
}
```

## 2. Pseudo-code (resolution pass)

```rust
// za_warudo.rs (or a helper in items/hurt.rs called from there -- za_warudo.rs is AT its
// 1670 ratchet cap; prefer the helper): after fighter-vs-fighter combat, in fighter
// handle order, for each attacker with live hitboxes:
//   for each item slot (index order):
//     if !it.active() || it.mount >= 0 { continue }            // stations are fixtures
//     if it.owner == attacker_idx && held-ish { continue }      // don't punch your own held tool
//     if item_hp(it.kind) == 0.0 { continue }                   // kind opted out
//     circle = (it.pos, item_hurt_r(it.kind))
//     if any live hitbox overlaps circle -> strike(attacker_swing, &mut item_as_strikeable)
//   after: if it.hp <= 0 -> despawn (DeathFx v1 = Despawn only: clear the slot the same
//   way the existing quiet-despawn sites do). Explode-on-death for Bomb is OUT of scope;
//   leave a one-line comment pointing at DeathFx in plans/trait-math.md.
```

## 3. Instance lifetimes

- `Item.hp`: born at spawn from `item_hp(kind)` (every spawn site: field spawns,
  fire_gun projectiles, spawn_station -- station rows get 0.0 = immune), dies with the
  slot. Rolled back by the SimState memcpy like every field.
- The trait impl holds NO state; it is a view over Item's own fields.
- Kind rows are `'static` fns/consts, never serialized.

## 4. Storage / order / uniqueness

- SimState layout change: +4 bytes x MAX_ITEMS serialized. `net/src/tests.rs
  item_cap_raise_size_report` asserts exact byte figures (9730/14914/48 B-per-item) --
  UPDATE its numbers and its comment arithmetic; the test exists to document size, so
  keep it exact, do not loosen it.
- Read/write order: item strikes resolve AFTER fighter-vs-fighter combat, attackers in
  fighter handle order, items in slot order. Deterministic, no intent dam needed (items
  have no cross-actuation this frame).
- Uniqueness: one strike per item per attacker per swing (respect the existing swing
  hit-once bookkeeping the way fighter targets do; if that bookkeeping is per-victim
  indexed, extend it for item targets the simplest deterministic way and say so).

## Divine-autism constraints (each one has bitten before)

1. bincode is positional: the new field goes LAST in Item; never reorder existing.
2. `Item::EMPTY` spread (`..Item::EMPTY`) is how tests build items -- update EMPTY and
   the compiler finds the rest.
3. Line ratchets (.dl/lint-file-budget.dl): item.rs 1120, za_warudo.rs 1670, both AT
   cap. New code goes in a NEW module file; call-site lines in capped files must be
   offset by tightening. `dl --check --root <repo-root>` (NOT from rust-sim/) must exit 0.
4. Run the FULL suite from rust-sim/: `cargo test --workspace`. The net determinism/
   checksum tests will catch schema mistakes; the size test needs its numbers updated
   deliberately, with the same style of arithmetic comment it has now.
5. Do not touch shell/ rendering (a dying item just stops being drawn), labs/, vendor/.
6. Leave everything UNCOMMITTED; report what changed and why.

## Acceptance

- New tests (items/hurt tests or a new zone_tests-style file): punch a ground item ->
  hp drops AND vel changes (knockbackable); hp to 0 -> slot inactive; mounted station
  immune; own held tool immune; a kind with item_hp 0 immune.
- All existing tests green, dl --check exit 0, workspace build clean.
- Report: does the existing combat trait seam actually fit Item (guard/absorb signature
  mismatches, hitlag assumptions)? If the seam fought back, describe exactly where --
  that answer IS the experiment.
