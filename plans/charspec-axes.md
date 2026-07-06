# CharSpec axes: the orthogonal type math for expressing Smash archetypes as data

Analysis (2026-07-05). Question: as the roster grows, what is the minimal set of
orthogonal axes CharSpec needs so that each archetype is a POINT in the product space
(numbers picked per axis), with code growth confined to the priced vocabularies (verb
enum rows, item kinds, per-box effect rows). Companion: `plans/swordsman-lucas.md`
(the first two consumers), `plans/mod-api.md` (tier ladder; tier 2 move scripts are
the escape hatch this analysis tries to delay).

The test applied per archetype: can it be expressed as picks along existing axes; if
one thing is missing, is that thing reusable by at least two other archetypes
(otherwise it is a character gimmick, priced individually, and probably tier-2 bait).

> PARTLY SUPERSEDED (2026-07-06): the "special verbs" axis (§1 row `SpecialKind`) is
> reconsidered by `plans/move-language.md` — the "distinct code path" test shows
> Punch/Lunge/Fall are numeric points of one Displace verb, Thunder ⊇ Missile, and
> ChargeHold is an input predicate, so the verb enum is inflated. The axes B (per-box
> HitEffect), C (Guard), D (ProjResponse) still stand — they become the box `Role`/`on`
> vocabulary in move-language.md. The RPS overlap-graph contact model there is the new
> piece this analysis did not have. Read move-language.md alongside this.

## 1. Existing primitives (the axes already live)

| axis | shape | home |
|---|---|---|
| physics scalars | ~30 fields | `CharData` (tune.rs:26) |
| windowed circles | up to 4 `Hitbox` per move, per-box damage/angle/bkb/kbg/set_kb/transcendent/refresh | `AttackData` x 15 rows (moves/mod.rs:84) |
| move-long flags | startup/recovery/`land_cancel` | `AttackData` |
| special verbs | `SpecialKind` (5 -> 8 with swordsman-lucas) + per-slot numbers (`move_x/y`, `no_gravity`, `hang_vel`) | `SpecialMove` x 4 slots |
| throws | `ThrowData` x 4 | CharSpec |
| spawnable world bodies | `ItemKind` (14) + behavior file + `ItemSpec`/`ItemConfig` rows | items/ |
| attachments with wear | badges (`Badge` bits, `badge_gas`, wear) | items/wear.rs |
| locks/mounts | `Fighter.station` + anchors | station.rs |
| drawn surfaces | ink strokes (`StrokeId`, stroke registry, ink bodies) | stage/ |
| identity | `char_id` -> roster row, resolved per tick (`for_char`) | tune.rs:819 |

## 2. Archetype survey

"data" = expressible now as numbers. "axis X" = needs a new axis from section 3.
"file" = needs a new item-kind/verb file within existing vocabularies (bounded cost).

| archetype | exemplars | expresses as | missing |
|---|---|---|---|
| all-rounder / rushdown | Mario, Fox, Falcon | data (CharData + move rows) | nothing (Falcon shipped) |
| sword tipper / disjoint | Marth, Roy | data (2 boxes per swing, per-box kb; inverted tipper = swapped rows) | nothing |
| counter | Marth, Lucario | data (axis C: a boxless special with a `Convert` guard window) | axis C |
| projectile zoner | Link, Samus, Ness | verb `Missile` + item files per projectile | axis F for charge shot |
| steered projectile | Ness PKT, Snake Nikita | verb `Thunder` + `steer_owned` pass | nothing new |
| command grab | Falcon dive, Bowser side-B | verb `DiveGrab` (shipped) | nothing |
| reflector / absorber | Fox, Ness, G&W bucket | one combat/items arm | axis D (generalize absorb -> response enum) |
| windbox / status hits | FLUDD, ZSS paralyzer, K. Rool bury | -- | axis B (per-box effect kind) |
| armored moves / tough guy | Yoshi dj, Bowser, Little Mac | -- | axis C (windowed kb threshold) |
| meter spender | Cloud limit, Joker, Little Mac KO | -- | axis A (generic meter) |
| stored charge | Samus, Mewtwo, DK punch | -- | axis A + F (charge stance feeds the meter) |
| resource-costed moves | Inkling ink, Robin durability | -- | axis A (per-move cost field) |
| stance / art overlay | Shulk | -- | axis E (timed stat overlay; AC overlay is the precedent) |
| full transform | Zelda/Sheik, PT | -- | axis E-morph (a verb writing `char_id`; machinery exists, `for_char` is per-tick already) |
| float / hover | Peach | data-adjacent (`no_gravity`/`hang_vel` precedents; a float stance flag + frames on CharData) | minor CharData rows |
| multi-jump / glide | Kirby, Jiggly | data (jump count + air physics) | nothing |
| trap / stage control | Snake C4, Pac-Man, Villager | item files (placed kinds; despawn rules in behavior) | nothing structural |
| builder | Steve | ink strokes: TetrisDropper IS this archetype, shipped | nothing |
| tether / ranged grab | Samus zair, Joker | item on_touch initiating grab; ledges are already ink command grabs | one items/grab arm (file-priced) |
| satellite / swarm | Rosalina Luma, Olimar | items with follow-owner behavior; item_strikes already lets items hit | file-priced; mirroring owner's moves = axis G residue |
| true puppet / clone | Ice Climbers | -- | THE WALL: a second Fighter with synthesized inputs; out of scope, see section 4 |
| self-damage / recoil | Pichu | one `AttackData` field (`damage_self`) | trivial append |

Count: of 22 archetypes, 12 are data/file-only today or after swordsman-lucas; 8 more
fall out of five new axes; 2 are walls (puppet, and anything frame-scripted like
multi-stage Dancing Blade, which is tier-2 territory by prior ruling).

## 3. The new axes (each: shape, consumers, why it is the orthogonal cut)

### A. Meter (the biggest one)

One generic per-fighter resource with data-driven gain and spend. Subsumes: limit
gauges, KO punch, stored charge banks, ink/ammo costs, Arsene-style full-meter modes
(with axis E). Passes the Fighter ruling because it is one field every character
interprets through its own spec, like `station` or `charge`.

```rust
// Fighter append (generic): pub meter: f32
// CharSpec append:
pub struct MeterSpec {
    pub cap: f32,
    pub gain_dealt: f32,     // per point of damage dealt
    pub gain_taken: f32,     // per point taken
    pub gain_frame: f32,     // passive trickle (DK punch's "hold B" uses stance gain, axis F)
    pub decay: f32,          // per frame, for meters that bleed
}
// consumers, all data:
//   SpecialMove.meter_cost: f32   (refuse the move under cost; Inkling/Robin)
//   SpecialMove.meter_scale: f32  (damage/kb multiplier per banked point; charge shot)
//   OverlaySpec.at_full: bool     (axis E hook; Little Mac KO, Arsene)
```

Consumer sites: strike ritual (gain_dealt/taken), the per-fighter scan (trickle/decay),
run_special gate (cost/scale). All single arms.

### B. Per-box hit effect

The per-box axis the tipper already proved, extended from "how hard" to "what kind".

```rust
// Hitbox append: pub effect: HitEffect
pub enum HitEffect {
    Launch,        // today's behavior, default
    Push,          // windbox: velocity, no hitstun, no damage requirement
    Trip, Bury, Freeze, Paralyze,   // each variant is PRICED: needs a victim state/timer arm
}
```

Ship `Launch` + `Push` first (FLUDD-class, zero new victim states: Push is the
booster_blast write shape, ship.rs:70-74, generalized to a hitbox). Trip/Bury/Freeze
land one at a time, each with its victim-state arm, when a character needs them. The
enum existing is the point: the 100th windbox is free, the first Bury is a design
conversation.

### C. Guard windows (armor AND counter: one incoming-response axis)

Armor and counter are the same shape: a windowed response to being struck during a
move. They differ only in what the response does, so they share one field on the
move-long any-attack shelf (beside `land_cancel`):

```rust
// AttackData append:
pub guard: Guard,
pub struct Guard { pub start: i64, pub len: i64, pub response: GuardResponse }
pub enum GuardResponse {
    None,
    Armor(f32),    // take the damage, ignore launch below the kb threshold
    Convert(f32),  // cancel the strike, bank incoming damage into `charge`,
                   // flip facing to the attacker, jump `frame` to the swing window
}
```

One gate in `combat::strike` (mirrored in items/hurt.rs) reads the VICTIM's current
move row via `attack_for(t, victim.state)` -- hitboxes here are pure functions of
fighter state, so the window is stored nowhere.

Payoff: **counter needs no verb.** A counter is a special whose `AttackData` has a
`Convert` guard window followed by a swing window; Convert jumps `frame` to the
swing, and the swing's boxes gate on `charge > 0` so a whiffed stance never swings
(the charge_mult leak-guard pattern, moves/mod.rs:678). Armor-on-move (Yoshi double
jump, heavy smashes) is the same field with `Armor(threshold)`; tough-guy passives
are a `CharData` variant (`passive_armor: f32`) consumed by the same gate.

### D. Projectile response

Generalize swordsman-lucas's `absorb: bool` before it lands:

```rust
// SpecialMove: pub on_proj: ProjResponse
pub enum ProjResponse { None, Absorb, Reflect }   // one items/hurt.rs arm, three-way
```

Reflect = flip `owner` + mirror `vel` + damage multiplier; Absorb = heal + despawn.
Same window logic, same arm, two archetypes for one field.

### E. Overlays and morphs (modes)

Two mechanisms, both riding existing machinery:

- **Morph** (full transform): `SpecialKind::Morph` + `Act::Morph { row: u8 }`;
  apply_act writes `char_id`. `for_char` already resolves per tick (lib.rs:197), so
  the swap is one write. Zelda/Sheik = two roster rows + this verb. Interacts cleanly
  with sharing: rows ride the roster, the pair ships as two `.charb`s.
- **Overlay** (Shulk arts, monado-style timed multipliers, full-meter modes):

```rust
// CharSpec: pub overlays: [OverlaySpec; MAX_OVERLAYS]  (small, 2-4)
pub struct OverlaySpec {
    pub mult: CharMult,      // sparse multiplier row over CharData (speed, damage, weight, ...)
    pub frames: i64,
    pub at_full: bool,       // auto-engage at meter cap (axis A)
}
// Fighter appends (generic): pub mode: i8, pub mode_timer: i64
```

The AC overlay fields already in CharSpec (tune.rs:134-171) are the precedent; this
generalizes them from one hardcoded overlay to indexed rows. `for_char` applies the
active row's multipliers at resolve time, so every downstream system sees overlaid
numbers with zero per-system arms.

### F. Charge stance

A holdable special that banks into the meter, release routes to another verb's
payload (Missile, usually). One verb (`ChargeHold`), zero new state: gain rides
axis A's `gain_frame` scoped to the stance, release scales via `meter_scale`. DK
punch, Samus/Mewtwo charge, Monado-free. Reuses everything; exists as its own row
only because the input pattern (hold/store/resume) is a verb, and verbs are enum rows.

### G. Satellite residue (named, deferred)

Follow-owner items cover Luma/pikmin PRESENCE (spawn, follow, strike with their own
`ItemConfig` rows, die). What stays unexpressed: mirroring the owner's move choice
(Luma jabs when Rosalina jabs). That is an item behavior reading the owner's
`CharState` + frame, which `update_items` can already see; it costs a per-kind file,
no new axis. Declared residue rather than axis: only one archetype wants it.

## 4. The walls (deliberately not axes)

- **True puppets** (Ice Climbers): a second Fighter needs an input stream. Everything
  in the sim assumes `inputs[port]` maps 1:1 to fighters; a synthesized-input follower
  breaks the rollback input contract (ggrs input is the fixed-size event stream, per
  the kit's Gated rule). Cost lands in net code, wholly unlike every axis above. If
  ever wanted: the follower is a FighterSlice driven by a derived `InputFrame`
  computed in the Fsm phase, and its slot costs a roster seat. Own plan, own netplay
  soak; do not approach it through CharSpec.
- **Frame-scripted sequences** (Dancing Blade, multi-hit command chains): this is
  bytecode-shaped (per-frame verbs with branching on input). Prior ruling stands:
  tier 2 move scripts (mod-api.md), triggered by the first character that data
  cannot express. Axes A-F push that trigger further out on purpose.

## 5. The composition law (what "orthogonal" buys)

A character is one point in:

```
CharData x AttackData^15 x SpecialMove^4 x ThrowData^4
  x MeterSpec x OverlaySpec^k x (ItemKind files referenced by proj/spawn fields)
```

Priced vocabularies (growing one costs a design conversation; picking from one is
free): `SpecialKind` (7 after swordsman-lucas -- Counter dissolves into axis C data --
then ~9 with Morph/ChargeHold), `HitEffect` (2 shipping, 4 named), `GuardResponse` (3),
`ProjResponse` (3), `ItemKind` (content-priced, file per kind), `Badge`. Everything else is numbers, serializes through the existing
canon path, shares through the same `.charb`/handshake slot, and edits through the
same `#[derive(Paths)]` surface the moveset editor gets for free.

Fighter's total growth across ALL axes: `meter: f32`, `mode: i8`, `mode_timer: i64`.
Three generic fields for twenty archetypes; every one interpreted through spec data.

## 6. Ordering (when a character forces it, in this order of likelihood)

1. Axes C and D land WITH swordsman-lucas: the swordsman's counter IS axis C data
   (no Counter verb ever ships), and the `absorb` bool ships as `ProjResponse`
   (free now, an append+deprecation later).
2. Axis A (meter) next: it unblocks the widest archetype band (5 rows of section 2)
   and axis F rides it.
3. Axis B ships Launch+Push when the first windbox character lands.
4. Axis E when its first character lands; E-morph is nearly free any time.
5. Axis G and the walls: on demand, own plans.

Nothing above gets built speculatively; the order exists so the FIRST character that
wants an axis pays the axis, and the second character gets it as numbers.
