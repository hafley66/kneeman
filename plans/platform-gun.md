# Platform gun: an item that shoots strong horizontal platforms

Asked 2026-07-02: "an item that creates ground on the top layer so it is 2.5D on top of
other inks, but they dont drop, they are strong platforms, u get 2 shots, its an
impassable or passable straight horizontal line."

Motivation (Chris, same day): normal ink platforms get "hit out of existence and fall" --
the billiards layer (`strike_ink` -> `resolve_hit_ink`) launches any player stroke with
mass > 0, and knocked ink dies where it settles outside the zone (`prune_outside`). Built
ground is too fragile to stand on mid-fight. The platform gun's whole point is terrain
that combat CANNOT remove.

## Feasibility: every requirement maps to an existing seam

| Requirement | Existing seam | Note |
|---|---|---|
| gun item, 2 shots | `Item.gas` use-meter + `fresh_gas` (item.rs:438) | add a `t.plat.ammo = 2` tune row like `t.tetris.ammo` |
| fires a stroke | TetrisGun proves gun->stroke (`tetromino_path`, stage/mod.rs ~1160) | new `platform_path`: open 2-point horizontal segment, const length, `finalize_path` |
| straight horizontal line | constructor emits exactly `[a, b]` at the same y | no trig, rollback-safe literals |
| passable OR impassable | `StrokeProps.solid` (stage/mod.rs:294): true = blocks all sides, false = soft land-from-above / drop-through | per-shot choice, mechanism open (below) |
| strong / don't drop / can't be knocked | finalize with `mass = 0.0` (InkPath.mass, stage/mod.rs:476: "0.0 = not a body") | `strike_ink` skips `mass <= 0` (stage/mod.rs:1325) and `prune_outside` skips `mass <= 0` (stage/mod.rs:1210) -- both exemptions for free, same semantics as baked stage. Keep `owner = player` for attribution. |
| 2.5D top layer over other inks | shell draw order only; sim has no layers, the Soup treats all strokes alike | shell draws platform-material strokes after the rest (key on props or a StrokeId material row) |
| new item kind | Tier 0 (plans/mod-api.md): `ItemKind::PlatGun` appended at enum END (bincode), `ItemSpec` row, `items/plat_gun.rs` behavior file | this is the first real exercise of R1's turnkey story |

## Not derivable from existing code (decide before dispatch)

1. **Passable/impassable pick mechanism**: candidates -- aim up vs aim down at fire;
   tap vs hold; shot 1 passable / shot 2 solid; crouch-fire modifier. One input, one bit.
2. **Placement**: instant at `pos + aim * PLAT_RANGE` (clamped), or a short projectile
   that locks into the line where it lands (TetrisGun-style lob). Instant is simpler and
   deterministic; lob reuses more code.
3. **Line length + max live platforms** (do old ones expire / get overwritten at slot
   exhaustion? MAX_DRAWN pressure).
4. **Does the solid variant block thrown items/projectiles** or only bodies? (Projectiles
   are transcendent vs fighters but sweep the Soup for landing.)

## Test contract sketch (finalize at dispatch)

1. firing spawns a still, horizontal, player-owned stroke with `mass == 0.0` at the aimed
   spot; two endpoint ys equal.
2. gas: two shots then the gun is spent (despawn_when_spent parity with other guns).
3. passable variant: land from above, drop through with down (existing drop_through path).
4. impassable variant: blocks upward and sideways body sweeps.
5. strike immunity: a max-knockback hit on the platform moves it zero px (contrast with a
   normal ink stroke in the same test).
6. prune immunity: platform placed outside the ink blast zone survives `prune_outside`.
7. shell (untested surface): top-layer draw order, manual check.

## Status
Plan only. Not dispatched -- queued behind the R5 decomposition landing and the open
questions above.
