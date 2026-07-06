# Mod API: the tier ladder (characters, items, and one day wasm)

Captured 2026-07-02. Goal: outside authors (and our own parallel agents) extend the game
through bounded surfaces, never by editing hot-loop bodies. Companion:
plans/turnkey-extension.md (the delegation plan that builds tiers 0-1).

Grounding facts:
- ~95% of a character is ALREADY data: CharData (30+ physics fields), 13 AttackData
  move tables, `[SpecialMove; 4]` (a 4-verb enum + numbers). The only code hole is a
  special-move behavior the verb set can't express.
- The lobby handshake already carries a build hash on Offer/Answer (net/src/lobby.rs).
  Mod bytes ride the same slot: both peers verify identical mods or refuse the match.
- The "WASM wall" (docs/game-architecture) is about wasm-bindgen crates inside the
  emscripten Godot export. HOSTING modules is unaffected; a wasm interpreter crate
  (wasmi) runs fine inside the export. JIT hosts (wasmtime) do not.

## Tier 0: sealed ItemBehavior trait (internal authorship isolation)

The finite interaction surface between an item and the world. Solves agent collision:
a new item = one new file + one append-only registry line; hot loops become verb-only.

```rust
// core/src/items/behavior.rs — sealed, crate-internal, statically dispatched
pub(crate) trait ItemBehavior {
    fn spec(&self) -> ItemSpec;  // the data row: flight shape, hit row, attach mode,
                                 // card (name/blurb/how), spawn weight. Classifiers
                                 // (is_gun/is_projectile/badge) DERIVE from this.
    // hooks with default no-op impls; a spec-only item writes none of them:
    fn on_tick(&self, it: &mut Item, cx: &ItemCx) -> ItemFx;
    fn on_touch(&self, it: &Item, who: &Fighter) -> ItemFx;
    fn on_land(&self, it: &mut Item) -> ItemFx;
    fn on_struck(&self, it: &mut Item, swing: &Swing) -> ItemFx;
}
/// Hooks return descriptors; update_items is the ONE applier (the Act discipline).
pub(crate) enum ItemFx { None, Despawn, Explode, Hit(Swing), Attach(Badge), Spawn(Item) }
```

Rollback constraints (what "sized" means): impls are ZSTs — all state stays in the
shared Copy `Item` struct (a kind needing more gets a fixed-size field, never heap);
dispatch is one generated `match ItemKind` (no dyn, no vtable in state, codegen equals
today's match); damage still routes through the one strike ritual.

Doctrine reconciliation: reducer-trait.md bans traits as LIBRARY seams (external
inversion of control). This trait is sealed and internal, exists to partition file
ownership, and monomorphizes away. The ban stands at the crate boundary; tier 3 is the
only sanctioned external code seam, and it is an ABI, not a trait.

Layout: one file per kind under core/src/items/ (laser_gun.rs, bomb.rs, rocket.rs,
plasma.rs, pen.rs, ink_gun.rs, tetris_gun.rs, wings.rs, ac_core.rs). Registry: the
ItemKind enum + one dispatch match (or a macro list) — the only shared merge point.

## Tier 1: character-as-file (CharSpec, no FFI)

`CharSpec` = CharData + moveset AttackData tables + specials loadout + sprite refs, one
serde file (.char.ron or similar). Built-in characters are const presets of the same
type (KNEEMAN = row 0). Loadable at runtime; file hash rides the handshake hash slot.
Deterministic by construction — it is only numbers the shared FSM consumes.
This is turnkey-extension.md task C1/C2 and settles "where per-char data lives":
MatchTune (panel-owned match config) splits from CharSpec (the mod unit).

## Tier 2: move scripts (when data runs out)

Melee precedent: the decomp's moves ARE subaction bytecode run by an interpreter. Ours:
a tiny fixed-instruction VM (set velocity, open hitbox window, gate on frame, flip
facing, spawn item, transition state), instructions serialized inside CharSpec.
Deterministic (fixed instruction set, no host calls), no FFI, every new instruction
serves all mods. Trigger: the first character a CharSpec cannot express. Do not build
speculatively.

SUCCESSOR (2026-07-06): `plans/move-language.md` promotes this tier from escape-hatch to
the base move language and adds the RPS overlap-graph contact model + the three-tier
rollback split (static content / derived / world / Effect sink). Read it before building
tier 2; the `timeline!` notation below is its authoring surface.

Notation (captured 2026-07-05): when this tier triggers, the authoring surface for
built-in characters is an rsx-shaped `timeline!` macro -- a move is a declarative
tree (`0..14 windup; 14..18 { hitbox tip; hitbox hilt; armor 40 }; 18..44 recovery`),
which is exactly the shape jsx notation is good at. Two hard rules: (1) the ARTIFACT
is the serialized instruction array (it rides `.charb` and the handshake; code cannot),
the macro is only compile-time sugar that constructs it for const presets; (2) the
notation stops at move timelines. The FSM core stays plain match arms: rsx over
`reduce_next_state` was considered and rejected -- transition math is control flow
(exhaustive `CharState` matches, borrow checker, breakpoints), macro-generated
control flow is invisible to the `.dl` rails, and rollback debugging needs real
lines. The React analogy already holds at the layer above (step-slices.md Rosetta
stone: SimState IS the jsx; the shell reconciles it), so the reducer needs no
notation of its own. The view side is already shipped (egui-rsx menu port, f0e516b).

## Tier 3: WASM character modules (the real plugin wall)

For fully custom FSMs. Paper design now; build when tier 2 runs out.

- Host: `wasmi` (interpreter, no_std, runs inside the emscripten export).
- ABI: `char_reduce(fighter_blob: &[u8], reads: &ReadsWire) -> (fighter_blob, acts)` —
  the same verb surface as tier 0's hooks and step-slices' Reads. Design the verb set
  once; it serves internal agents, scripts, and wasm alike.
- Custom mod state: a fixed `[u8; N]` blob field on Fighter — Copy, rolls back,
  checksums opaquely, serde as bytes. Reserve the field early; it costs nothing.
- Module hash: into Tune + the handshake hash slot. Mismatch = refuse the match.
- Determinism: wasm semantics are deterministic except NaN payloads — canonicalize
  floats at the ABI boundary. Perf risk: interpreter speed × rollback resim frames;
  character logic is small, but MEASURE before committing (a synctest with a wasm char
  is the gate).

## Rejected: native dylib FFI

No web export path, no sandbox, no determinism story.

## Sequencing

1. Tier 0 = turnkey R1 (wave 1).
2. Tier 1 = turnkey C1/C2 (waves 2-3), plus the docs task S2.
3. Reserve the Fighter blob field + ABI verb-set doc when C1 lands (cheap insurance).
4. Tiers 2-3 demand-driven; each gets a plan amendment before code.
