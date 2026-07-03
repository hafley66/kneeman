# Hit affiliation: owner/team exemptions across every damage lane (2026-07-03)

Chris: "we need sided exemptions of ink, our collisions are a bit off, or we need
a way for certain attacks to not affect a character id (or enemy ai id of like a
spaceship), so that way ur not hit by ur own attack or item swing. idk how does
smash handle this."

## Current state (inconsistent by lane)

| lane | exemption today |
|---|---|
| fighter melee | `a == b` skip only (lib.rs:252 pair loop) |
| grabs | same skip (lib.rs:262) |
| thrown items | `Item.owner` skips thrower while armed; owner -1 on settle |
| projectile ricochet | deliberately none ("eat your own lob", combat.rs:353) |
| ink strikes | `InkPath.owner: i8` exists but is decay bookkeeping, not a hit filter |
| ship booster | none (riders in the flame arc get launched, ship.rs:36) |

`SurfOwner` (body.rs) is the collision-side tag; combat never reads it.

## Smash prior art

Owner ID + team affiliation on every hitbox/projectile/article. (1) owner never
hits self with direct hitboxes; (2) team attack is a match setting checked once
at resolution, summons inherit the summoner's team; (3) items/projectiles keep
an owner but can hit the owner after a bounce, and REFLECTORS TRANSFER OWNERSHIP
(our stage/mod.rs:788 TODO "flip owner to the hitter" is this exact rule).

## Design shape

One pure predicate, every lane calls it:

```rust
fn hits(src_owner: i8, src_team: i8, victim: i8, victim_team: i8, ff: bool) -> bool
// pseudo: victim == src_owner -> false (except ricochet lane passes owner -1
//         after transfer);  !ff && src_team == victim_team && teams on -> false
```

- `Fighter.team: i8` append-at-END (goldens regen); future AI entities (enemy
  ships etc.) get the same byte. -1 = no team (FFA, everything hits).
- Sources already carry `owner: i8` (Item, bolts, InkPath); add team at the
  source or derive from owner at resolution.
- Ship booster carries the pilot's (or the ship's) affiliation -> riders on the
  same side stop eating the exhaust; solves the "fall off wherever the engine
  points" report.
- Ricochet keeps its high-stakes rule by CHOICE per lane (pass owner -1 /
  transferred owner into the predicate), not by skipping the predicate.
- "Sided exemptions of ink": strikes on your own strokes / strokes not hitting
  their drawer -- same predicate off InkPath.owner.

## Status
Captured, not dispatched. Core fence (combat.rs, lib.rs, item.rs, ship.rs,
stage/mod.rs). Natural neighbor of queue-2026-07-03 item 4 (Falcon command
grab touches the same resolve paths); consider one slice or adjacent slices.
