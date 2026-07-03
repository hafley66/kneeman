# Expanding-circle gun (grenade-style ink bomb)

Asked 2026-07-03: "a gun that, like the grenade gun, its shot path/knockback on the
projectile is a grenade that when its proximal to a surface it would collide with,
it turns into an expanding ink circle that pushes and gets pushed back on in the
air, basically u shoot an ever expanding circle."

## Shape

1. **Flight**: grenade-arc projectile on the normal item slots (gravity lob, can be
   struck/knocked like other projectiles -- "knockback on the projectile" is free,
   items already ride the billiards layer).
2. **Proximity fuse**: each tick, sweep the shot's next step against the Soup; when
   within FUSE_DIST of any surface it would collide with, convert.
3. **Conversion**: the item despawns into a CLOSED circular InkPath stroke (same
   ring construction as `bake_ship`), mass > 0, owner = shooter.
4. **Expansion**: the circle is a KINEMATIC-STYLE driven stroke like the mover
   fixture (stage/fixtures.rs `drive_mover` pattern): each `step()` re-derives its
   pts from an age counter -- radius = r0 + growth * age, capped at R_MAX -- then
   re-`classify`s. Pure function of state, rollback-safe.
5. **Pushes and gets pushed**: mass > 0 keeps it in the billiards layer both ways
   (strike_ink launches it, its surface displaces bodies as it grows). Growth +
   traveling at once: the pts change per tick while pos integrates normally.

## Open questions
- Does growth continue while traveling (knocked circles keep inflating?) or only
  while still?
- What pushes fighters: the growing FACE displacing an overlapping ECB (needs a
  depenetration step vs closed strokes -- does one exist for the ship interior?),
  or only normal standing/wall collision against the current ring?
- Cap + lifetime: R_MAX, then normal decay? Instant pop at max?
- Ammo count / gas per shot (grenade-gun parity).
- MAX_DRAWN pressure: circles are big occupancy; overwrite-oldest like other
  player strokes.

## Seams (all existing)
| need | seam |
|---|---|
| new gun + shot | ItemKind append at END, ItemSpec row, items/ behavior file (Tier 0 turnkey) |
| ring stroke | `bake_ship`'s circle constructor generalized to (center, r, N pts) |
| per-tick growth | `drive_mover` pattern: re-derive body from state each step, never integrate |
| push/pushed | mass > 0 in the billiards layer (`strike_ink`, `resolve_hit_ink`) |
| fuse | Soup sweep at FUSE_DIST |

## Status
Idea capture only, not designed, not dispatched. Cousin of plans/platform-gun.md
(same Tier-0 item lane, opposite material philosophy: platform gun is unstrikeable
mass 0, this is maximally physical mass > 0).
