# Swordsman + Lucas: two characters as the factoring stress test

Plan (2026-07-05), grounded in a same-day inventory of the moveset surface. Goal: two
new playable characters authored purely in Rust data + registry files, editable live,
persistable and shareable across sessions. Godot-side editing arrives later through the
paths derive with zero extra core work. This pair is chosen to stress the factorings:
the swordsman proves the data surface is enough, Lucas proves the Act/Output channel
and the items registry absorb a character whose specials leave the fighter's body.

Companions: `plans/mod-api.md` (tier 1 = CharSpec as the mod unit),
`plans/turnkey-extension.md` (C1 landed, this is C2 grown to two),
`plans/core-rx-refactor.md` (the factorings under test).

> STATUS (2026-07-06, late): **READY TO EXECUTE — measurement done, sprawl cleared.** The row-3
> measurement ran this session (Lucas sprawl, commit b8c64c8): the SpecialKind-verb model HELD, the
> item→fighter write wall HELD. The sprawl it found was NOT in the verbs — it was (a) ItemSpec-as-
> literal-struct [NOW FIXED: converted to a trait-with-defaults, e6de477], (b) the file-budget ratchet
> [known friction, budget an extraction per row], (c) the FSM can't observe item liveness [NOW DECIDED:
> it's the `meter` `reader: another-entity` axis, move-language.md — Thunder's stance exit is a
> cross-entity meter read, not a timeout]. So the two design blockers are gone; execute the rows.
>
> LUCAS SPECIFICS (directed 2026-07-06): Lucas uses `GuardResponse::Armor` (super-armor), NOT `Convert`
> (Convert is the swordsman's counter — Lucas has no counter). His "tether" grab is just a `Grab`-role
> `Hitbox` with large reach (`off`/`r`), pure row-7 data, no new mechanic. OPEN: his down-B pairs Absorb
> (row 6) with a gravity/fall effect not yet in the plan — pin that when authoring his down-B (likely a
> per-move gravity override = the `mode` scalar, move-language.md). His up-B bolt also interacts with
> stage/ink surfaces — that's the collision `mask`/`gate` (bolt vs ink), authored filter data.
>
> STALE REFS (2026-07-06, post rows 8-10): three assumptions here are now outdated.
> (1) §2/§3 reference `ItemFx` for Lucas's PKT2 bolt-touch — the `ItemAct` channel has
> LANDED (core-rx-refactor row 6), so use `ItemAct`, not `ItemFx`. (2) §4/§8 reference
> `#[derive(Paths)]` for the CharSpec editor — superseded by dl-codegen (row 10 landed
> the Tune path surface via `// sprefa:paths` marker, not a derive; a CharSpec surface
> is the same pattern). (3) the `SpecialKind`-verb model this plan builds on is under
> active reconsideration — `plans/move-language.md` argues Missile/Thunder/ChargeHold
> collapse and moves should be timeline scripts. Per charspec-axes §8, this plan is the
> EMPIRICAL TRIGGER for that: build Lucas, MEASURE where the enum model sprawls, let the
> sprawl drive move-language.md. Do not silently re-architect mid-plan; build, then measure.

## 0. Ground truth (inventoried 2026-07-05)

| fact | where |
|---|---|
| `CharSpec` = `phys: CharData` + 15 `AttackData` moves + `specials: [SpecialMove; 4]` + `throws: [ThrowData; 4]` + weight/grab/shield/AC kit | tune.rs:113-172 |
| `Tune.roster: [CharSpec; ROSTER_N]`, `ROSTER_N = 2` | tune.rs:418, 595 |
| Row 0 KNEEMAN (tune.rs:176), row 1 `falcon()` = KNEEMAN with slot-2 special swapped to `DiveGrab` | tune.rs:254-258 |
| Fighters carry only `char_id: u8`; `step` resolves `t.for_char(char_id)` per player | fighter.rs:76, lib.rs:197, tune.rs:819-827 |
| `attack_for(t, st)` keys moves by `CharState` off the flat resolved Tune; zero char branches | moves/mod.rs:642-661 |
| `Hitbox`: `off`, `r`, `start/len`, `damage/angle/bkb/kbg/set_kb`, `transcendent`, `refresh`; `MAX_HB = 4` per move | moves/mod.rs:29-42 |
| Special dispatch: `run_special` matches `t.specials[slot].kind` (`SpecialKind`: Punch/Lunge/Rise/Fall/DiveGrab) | moves/special.rs:238, 42-53 |
| `run_special(n: &mut Fighter, slot, i, t)` returns `()`: specials cannot reach SimState | moves/special.rs:238 |
| Projectiles spawn only via `fire_gun` (held gun) or `ac_fire`; both are `apply_act` arms | item.rs:487, acts.rs:12,20 |
| `ItemKind` = 14 variants; per-kind behavior = one file in `items/` + `spec_for`/`dispatch_tick` arms | item.rs:164-182, items/behavior.rs:184,206 |
| Everything serde-derives; `canon`/`decanon` (bincode fixint, positional, append-only) cover Tune/CharSpec via `Seed` | world/mod.rs:198-206, 88 |
| charspec_tests.rs pins: split reproduces flat constants, distinct row -> distinct physics through `step` | charspec_tests.rs:12,76,107 |

## 1. Gap analysis: what each character needs

Pseudo-rxjs of a character, for orientation:

```ts
const fighter$ = input$.pipe(scan(fighterSlice(spec)))   // spec = CharSpec row: pure data
// swordsman: only `spec` changes.
// lucas: some special emits an Act that spawns into the item array -> the Output channel.
```

### Swordsman (Marth-shaped): data-only, one new verb

| need | covered today? |
|---|---|
| tipper (tip/hilt hit differently) | yes: two `Hitbox` rows in one `AttackData`, per-box damage/angle/bkb/kbg; `nbox=2` |
| disjoint blade (no hurtbox on sword) | yes: hitbox `off`/`r` reach beyond the hurtbox circle; `transcendent` for clank behavior |
| range/speed identity | yes: `CharData` + per-move startup/recovery numbers |
| up-B recovery | yes: `SpecialKind::Rise` |
| counter (down-B) | NO, but no verb either: a `Convert` guard window on the move row (charspec-axes axis C) + one combat gate |
| side-B multi-stage (dancing-blade) | defer: v1 uses `Lunge`; multi-stage is tier-2 move-script territory (mod-api.md), do not build speculatively |

### Lucas (PK-shaped): the Output-channel stress

| need | covered today? |
|---|---|
| PK fire (neutral-B spawns a ballistic projectile) | NO: `run_special` cannot spawn items. Needs specials on the Act channel + a `Missile` verb |
| PK fire interrupted by landing; Falcon Punch continues | YES, already data: `land_transition` (moves/mod.rs:668) keeps the state iff `land_cancel == Continue`, and `attack_for` reads `specials[slot].hit` -- so it is one `AttackData.land_cancel` field per special. Punch authors `Continue`, PK fire authors `ResetToLanding` |
| projectile kind with its own flight/burst | yes, mechanically: one new `ItemKind` + one `items/pk_fire.rs` + registry arms (the turnkey path, 1 file + arms) |
| absorb (down-B eats projectiles, heals) | NO: needs an absorb flag + one arm where projectiles strike fighters (items/hurt.rs) |
| PK thunder up-B (steer a bolt, hit yourself, launch) | NO: needs the `Thunder` verb, two-phase (section 3b). The item side is unblocked: `update_items` already reads fighters, so the bolt steers off a fighter-owned field; owner input never enters the item phase |
| tether/zair | out of scope v1 |

### Property levels (the "move-long vs per-box" question)

Both levels already exist; new properties pick a shelf instead of inventing one:

| level | lives on | existing precedents | new in this plan |
|---|---|---|---|
| move-long, special-only | `SpecialMove` | `no_gravity`, `hang_vel` (special.rs:55+) | `proj`, `on_proj` |
| move-long, any attack | `AttackData` | `startup`, `recovery`, `land_cancel` (moves/mod.rs:84) | `guard` (armor/counter incoming response, charspec-axes axis C) |
| per-box | `Hitbox` | `damage/angle/bkb/kbg/set_kb/transcendent/refresh` per box, `MAX_HB = 4` | none needed (tipper = 2 authored boxes) |

Verdict the pair exists to prove: the swordsman costs one AttackData field (guard) +
one combat gate + data; Lucas costs one Act variant + two verbs + two item files. If
either costs more, the factoring failed and the plan stops for a design conversation.

## 2. Type signatures

```rust
// moves/special.rs -- the one structural change: specials join the Output channel.
// Today: pub(crate) fn run_special(n: &mut Fighter, slot: usize, i: &InputFrame, t: &Tune)
pub(crate) fn run_special(
    fighter: &mut Fighter,
    slot: usize,
    input: &InputFrame,
    tune: &Tune,
) -> Act                                  // Act::None for every existing verb

// SpecialKind grows TWO verbs (down from three: counter dissolved into guard data,
// ruling 2026-07-05). The enum is the SERIALIZED KEY (rides SpecialMove -> CharSpec ->
// canon -> .charb/handshake; code cannot ride the wire, names can). Verbs stay
// character-agnostic (PkThunder-shaped, never NessUpB): loadout slots mix verbs across
// characters (moveset-core.md move-stealing), the CharSpec rows pick the numbers.
// Bodies stay in the moves/special.rs match; the file-per-verb SpecialBehavior trait
// was considered and REJECTED at this scale (8 verbs x ~1 hook; re-evaluate past ~12
// verbs or a second consumer for any hook -- the items/ R1 refactor applies then).
pub enum SpecialKind { Punch, Lunge, Rise, Fall, DiveGrab,
    Missile,   // spawn t.specials[slot].proj as a projectile along aim (PK fire)
    Thunder,   // spawn a steered bolt + enter control stance; self-hit = launch (PKT2)
}

// SpecialMove grows data fields (bincode positional: APPEND ONLY, defaults = off)
pub struct SpecialMove {
    // ...existing fields (kind, hit, move_x, move_y, no_gravity, hang_vel)...
    pub proj: ItemKind,          // Missile/Thunder payload; ItemKind::None for others
    pub on_proj: ProjResponse,   // active frames vs incoming projectiles
}
pub enum ProjResponse { None, Absorb, Reflect }   // one items/hurt.rs arm, three-way

// AttackData grows the guard window (charspec-axes axis C: armor AND counter, one
// incoming-response axis on the move-long shelf beside land_cancel). Counter = a
// special whose AttackData has a Convert window, then a swing window; no verb:
pub struct Guard { pub start: i64, pub len: i64, pub response: GuardResponse }
pub enum GuardResponse { None, Armor(f32), Convert(f32) }

// NO Fighter appends. Ruling 2026-07-05: character-specific fields do not go on Fighter.
// Thunder steering follows the SHIP PRECEDENT instead: `steer_from_riders` (ship.rs:15)
// already maps rider -> raw input -> steered world object in a pre-FSM pass, keyed only
// by the generic `Fighter.station` lock. Thunder gets the same shape, generic over any
// steered projectile kind:
pub(crate) fn steer_owned(n: &mut SimState, np: usize, inputs: &[&InputFrame])
// pre-FSM, beside steer_from_riders: for each item whose spec().steered, if its owner
// is in the control stance, turn item.vel toward inputs[owner]'s stick at cfg.turn_rate.
// ItemSpec grows `steered: bool` (a spec-row flag, so ANY kind can be a steerable).

// Counter's damage latch reuses the existing generic per-state bank: `Fighter.charge`.
// charge_mult (moves/mod.rs:678) already guards the bank by state, so a stale value
// cannot leak across moves; Counter banks the incoming damage there on convert and the
// reflected swing reads it. `charge` is redocumented as "the per-state scratch bank".

// state.rs -- one new Act variant (priced surface, same shape as ArmFire)
pub enum Act { /* existing */, SpecialFire { slot: i8, aim: Vector2 } }

// acts.rs -- the one applier arm
// Act::SpecialFire { slot, aim } => item::special_fire(n, idx, slot as usize, aim, t)

// item.rs -- spawn path beside fire_gun, reading the loadout row instead of a held gun
pub(crate) fn special_fire(n: &mut SimState, idx: usize, slot: usize, aim: Vector2, t: &Tune)

// core/src/chars/ (new folder, mirrors items/): one file per character, data only
// chars/kneeman.rs   pub const fn spec() -> CharSpec   (moved from tune.rs:176)
// chars/falcon.rs    pub const fn spec() -> CharSpec   (moved from tune.rs:254)
// chars/swordsman.rs pub const fn spec() -> CharSpec
// chars/lucas.rs     pub const fn spec() -> CharSpec
// chars/mod.rs       pub const ROSTER_N: usize = 4;
//                    pub fn roster() -> [CharSpec; ROSTER_N]   // the registry (dl-generated later)
```

## 3. Pseudo-code (per new piece)

```rust
// run_special: existing verbs return Act::None; the new arms:
//   Missile => if frame == m.active_start { return Act::SpecialFire { slot, aim: aim_or_facing } }
//   (no Counter arm: counter is guard data, below -- the stance is just a special
//    whose AttackData carries a Convert window and whose boxes sit after it)

// the guard gate (one site in combat::strike, mirrored in items/hurt.rs), the
// DiveGrab precedent -- the struck-side system owns the mechanic, keyed on data:
//   let move_row = attack_for(t_victim, victim.state);
//   if victim.frame inside move_row.guard window {
//     match move_row.guard.response {
//       Armor(threshold) if kb < threshold => take damage, skip launch/hitstun,
//       Convert(mult) => cancel the strike, bank incoming * mult into victim.charge,
//         flip facing toward attacker, victim.frame = first swing-box start,
//       _ => fall through to the normal strike,
//     }
//   }
//   swing boxes of a Convert-guarded move go live only while victim.charge > 0,
//   so a whiffed stance never swings (the charge_mult leak-guard pattern)
//   Thunder => on entry: Act::SpecialFire { slot, .. } spawns the bolt; then a frozen
//     control stance (stationed_step-shaped early return: unactionable, hang in place);
//     exits: bolt gone -> Helpless; bolt touches owner -> the PKT2 launch below

// steer_owned (pre-FSM, beside steer_from_riders at lib.rs:204):
//   for each active item with spec().steered and owner in control stance:
//     turn item.vel toward inputs[owner] main stick at cfg.turn_rate (c-stick stays free,
//     and the helm keeps its c-stick claim: a SEATED pilot cannot also be in Thunder)
// PKT2: bolt on_touch(owner) => descriptor (ItemFx today, ItemAct post-Phase-C):
//     owner.vel = contact_dir * cfg.launch_speed, body-as-hitbox via the slot's hit row,
//     ends in Helpless on timeout/landing (land_cancel decides, like every special)

// special_fire: (mirror of fire_gun minus the held-gun read)
//   let m = t.specials[slot]; find free item slot;
//   items[k] = Item { kind: m.proj, pos: muzzle(fighter, aim), vel: aim * cfg.speed,
//                     owner: idx, timer: cfg.range, .. };
//   push_fx(n, FxKind::Muzzle, muzzle);

// absorb: in items/hurt.rs::item_strikes, before the strike:
//   if victim is in SpecialD, specials[3].absorb, and active window:
//     victim.hp heal by projectile damage; despawn item; skip strike.

// chars/mod.rs registry:
//   pub fn roster() -> [CharSpec; ROSTER_N] {
//       [kneeman::spec(), falcon::spec(), swordsman::spec(), lucas::spec()]
//   }
//   Default for Tune pulls roster() (replaces tune.rs:854-858 inline rows).
```

Swordsman and Lucas bodies are then pure data authoring: `CharSpec` literals built with
the existing `AttackData::new/one` constructors, tipper moves as two-box arrays.

## 4. Editing, persistence, sharing (the ladder)

All three rungs ride surfaces that already exist or are already planned; nothing here
adds core machinery beyond section 2.

| rung | mechanism | status |
|---|---|---|
| live tweak now | debug panel edits `Tune`; `for_char` re-resolves rows against `match_tune()` (tune.rs:824), so roster-row edits propagate to standing fighters | works today for MatchTune; roster fields need panel rows (or wait one rung) |
| generated editor | `#[derive(Paths)]` on `CharSpec` (kit S1): every leaf gets a lens + `PathId`. The moveset editor becomes rsx rows over handles: `<Slider path={S.tune.roster[2].fsmash.boxes[0].damage} />`. Hitbox gizmos read the same paths (anim-editor.md converges here) | after kit S1/S2; the reason "editable in Godot" costs zero extra core work |
| godot surface | the kit S6 dirty-path drain pokes Godot nodes from the same meta stream; a Godot-side editor writes routed `Act::Set(PathId, value)` like any other client | kit S6 |

Persistence and sharing (Rust-only, available immediately after section 2):

- `canon(&spec)` -> bytes -> file (`user://chars/<name>.charb`); `decanon` loads into a
  roster row at charss time. `canon`/`decanon` already cover `CharSpec` (world/mod.rs:198).
- Determinism is by construction: the roster rides `Tune`, `Tune` rides `Seed`
  (world/mod.rs:88), so a loaded spec folds into the same checksum path as every knob.
- Netplay sharing: the lobby handshake already carries a build hash on Offer/Answer
  (mod-api.md). The spec hash rides the same slot; peers verify or exchange spec bytes
  at lobby time. Path-writes to roster rows while a session is mounted fall under the
  kit's `Gated` policy automatically.
- bincode is positional: `SpecialMove`/`CharSpec` grow by APPEND with inert defaults,
  same discipline the structs already document (item.rs:270, special.rs:51).

## 5. Instance lifetimes

- `CharSpec` values: consts in `chars/*.rs`; one copy per roster row inside `Tune`;
  resolved per-fighter per-tick into the `tunes` array (lib.rs:197). No new lifetime.
- Loaded specs (from file/peer): decoded once at charss/lobby, written into a roster
  row, then indistinguishable from a const row.
- `Act::SpecialFire`: born in `run_special`, rides the Acts array one tick, dies in
  `apply_act`. Same life as every Act.
- Spawned projectiles: `Item` slots, owned by SimState, rollback-managed like all items.
- Counter/absorb windows: `Fighter.frame` against spec numbers. The one surviving
  number (banked counter damage) rides the existing `charge` per-state bank; Fighter
  gains zero fields for this plan.

## 6. Storage layout, reads/writes, uniqueness

- SimState: unchanged unless Counter needs a latch field (append, schema note).
- `Tune` layout: `ROSTER_N` 2 -> 4 grows the roster array inside Tune; Seed/canon
  absorb it (append-only rule holds since the array is sized by a const the same
  commit updates everywhere; the S8 serde snapshot test is the tripwire).
- Reads: specials read `t.specials[slot]` as today; combat reads the counter/absorb
  flags off the victim's resolved tune row.
- Writes: `special_fire` writes one item slot (the unique projectile-spawn site count
  goes from 2 to 3: fire_gun, ac_fire, special_fire -- all `apply_act` arms).
- Uniqueness: one registry (`chars/mod.rs::roster()`); one verb enum (`SpecialKind`)
  matched in one file; `char_id` remains the only identity and stays branch-free
  outside `for_char`.

## 7. Sequencing (each row: gates green, one commit)

| # | commit | gate |
|---|---|---|
| 1 | `chars/` folder: move KNEEMAN + falcon() out of tune.rs, registry fn, `ROSTER_N=2` unchanged | charspec suite byte-identical checksums |
| 2 | `run_special -> Act` (all existing verbs return `Act::None`), za_warudo folds it | full suite + SyncTest, zero behavior change |
| 3 | `Missile` verb + `Act::SpecialFire` + `special_fire` + `SpecialMove.proj` append | new pinned test: special press spawns the item, gas untouched, rollback-stable |
| 4 | PK-fire item file: `ItemKind` row + `items/pk_fire.rs` + registry arms | item suite + spawn/burst test |
| 5 | `Guard` append on AttackData + the one combat gate (+ items/hurt mirror); counter = boxless-window special with `Convert`, charge-gated swing | pinned tests: convert reflects, whiff never swings, `Armor` takes damage without launch |
| 6 | `on_proj: ProjResponse` append + items/hurt.rs arm (Absorb heals+despawns, Reflect flips owner+vel) | pinned test per response; striker unharmed on absorb |
| 7 | `chars/swordsman.rs` + `chars/lucas.rs`, `ROSTER_N=4`, charss wiring (verify charsel -> `char_id` path; spawn seed `p%2` at lib.rs:131 becomes charss-driven) | difference tests per char (charspec_tests pattern); tipper two-box test |
| 8 | persist: `.charb` save/load at charss; roster-row hash into the handshake slot | canon roundtrip test; lobby refuse-on-mismatch test |
| 9 | spawn invincibility flash: initial spawn gets `t.spawn_iframes` too (`Fighter::spawn`; respawn already sets it, fighter.rs:331) + shell blink derived from `invuln > 0` in kneeman/render.rs (derive-from-state, zero sim schema) | run + visual; combat/footstool/booster already respect `invuln` |
| 10 | `.dl` rails: `chars-registry-staleness` (every `chars/*.rs` in `roster()`), `specials-verb-confine` (`SpecialKind` matched only in moves/special.rs + combat arm allowlist) | `dl --check` |

Rows 1-2 are refactors and go first (refactor-before-feature, turnkey rule 3). Rows
3-6 are one-file-set tasks fit for delegation under the turnkey rules; each prompt
carries its pinned-test list. Row 7 is data authoring and can run two agents in
parallel (disjoint files, registry line is the merge point).

## 8. What each row proves about the factorings

| stress | factoring under test | plan |
|---|---|---|
| specials emit Acts | Output channel / FighterSlice purity (`Effect = Never` holds; cross-entity writes stay descriptors) | core-rx-refactor Phases B/D |
| PK-fire item file | items/ registry turnkey cost (1 file + arms) + registry codegen/staleness rail | core-rx-refactor section 8 |
| tipper/disjoint data | `AttackData`/`Hitbox` expressiveness with zero code | moveset-core |
| roster growth + charss | char_id-stays-data discipline; per-fighter tune resolve | turnkey C1 (landed) |
| .charb sharing | canon/Seed determinism + handshake hash slot | mod-api tier 1 |
| CharSpec paths editor | `#[derive(Paths)]` serving read tree, write routing, AND an editor from one derive | rust-signals-kit S1/S2 |

If row 3 (the one structural change) stays a ~4-file diff (special.rs, state.rs,
acts.rs, item.rs), the Output-channel factoring is validated. If it sprawls, that
sprawl is the finding: bring it back to the design table before continuing.
