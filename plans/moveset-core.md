# moveset-core — full normal moveset + PM input minutiae

Status (2026-07-02): landed in worktree `worktree-moveset-core` (based on
`refactor/split-large-files`). Tests green across core/net/web; shell checks.

## Landed

- States: `Fair` `Bair` `Uair` `Ftilt` `Utilt` `Fsmash` `Usmash` `Dsmash` + AttackData
  for each (PM-flavored bkb/kbg, ad-libbed numbers — tune in the panel).
- 5-way aerial pick `aerial_for(aim, facing, t)`: cardinal gate (vertical needs
  steeper-than-horizontal), fair/bair split by stick vs facing, bair never flips facing.
- Smash input: fresh hard-flick + attack = smash, held direction + attack = tilt.
  Flick freshness lives on the Fighter (`flick_x_age`/`flick_y_age`, `Tune.smash_window`),
  so digital keyboards get smashes from taps.
- C-stick: `InputFrame.cx/cy`, two new i8 axes in `NetInput`, right stick on both pads,
  `Lane::Strong` for grounded flicks; airborne c-stick queues the aerial without eating
  main-stick drift. Dash + c-stick-forward = dash attack (PM); c-stick-up from run = the
  sliding usmash.
- JC usmash: attack + up during jumpsquat converts to Usmash carrying run momentum.
- Skid turnaround: reverse-hold brakes through an actual zero-velocity point, THEN
  dashes out the other way (no more instant pivot out of dashstop).
- B-reverse / wavebounce: one back-flick inside `Tune.b_rev_window` of any non-up-B
  special flips facing and mirrors vel.x (`Fighter.b_reversed`).
- Clips: every state maps to its Rivals rip name in `sprite.rs` (`fstrong/ustrong/
  dstrong`, `dattack`, `dashstart/dashturn`, `landinglag`, `pratfall`, `tech`, specials,
  all aerials/tilts) with fallback chains to the placeholder art. Falcon's `kick` strip
  renamed `ftilt` in the live `assets/roster.json` (assets/ is gitignored — main checkout
  only) and in `fetch_packs.py` ALIAS.

## PM minutiae backlog

- Smash charge (hold at charge frame, dmg/kb scale, c-stick charge release).
- Angled ftilt (up/down variants).
- Per-aerial landing lag (`landingair{n,f,b,hi,lw}_lag` in the decomp attrs); decide the
  L-cancel question.
- RAR (reverse aerial rush) / turnaround-bair entry.
- Traction/impulse table from the decomp: `ftCo_DatAttrs` in `.ext/melee` +
  `libmelee/characterdata.csv` (dash/jump velocities are binary-only; community tables
  fill gaps). The melee-decomp-movement notes map every field.
- Missing motion states vs Melee enum: `TurnRun`, `RunDirect`, `Squat/SquatWait/SquatRv`,
  JumpF/JumpB facing split.

## Feel target: PM + Ultimate hybrid (directed 2026-07-06)

The doctrine: PM movement, air dodge, speed, and tech; Ultimate's quality-of-life on
landing and shield. Not Melee (numbers come from the melee decomp; the RULES are this
hybrid). Reference skill: melee-decomp-movement (source of authentic base physics).

| ergonomic | side | status | home |
|---|---|---|---|
| PM directional air dodge (into ground = wavedash) | PM | DONE | state.rs `AirDodge` ("directional air dodge; into ground = wavedash") |
| universal jumpsquat (3f) | Ultimate | DONE | state.rs `JumpSquat` ("universal 3f, shorthop decided here") |
| PM b-reverse / wavebounce | PM | DONE | Fighter.b_reversed + Tune.b_rev_window (moveset-core landed) |
| PM skid turnaround (brake through zero, then dash out) | PM | DONE | moveset-core landed |
| PM speed / feel / air mobility | PM | DONE | Tune physics rows, K=5 px/unit |
| **no L-cancel** (resolves the standing "L-cancel question") | Ultimate | OPEN: commit to no L-cancel; delete the question | per-aerial `landingair*_lag` become fixed, no cancel input |
| **faster aerial landing all around** | PM/Ult | OPEN: lower the per-aerial landing-lag Tune rows globally | Tune landing-lag rows + `normal_landing_lag` |
| **shield-drop 6-frame parry** | Ultimate | OPEN: new mechanic | Shield state: a 6f drop-on-block window negates + gives advantage |

Two genuinely new items (everything else above already shipped): (1) resolve the
L-cancel question as NO L-cancel plus globally reduced aerial landing lag (pure Tune
lowering + deleting the cancel seam if any exists), and (2) the 6-frame shield-drop
parry, a new `Shield` arm: releasing shield within 6f of blocking a hit parries
(no shield lag, attacker in disadvantage). Parry is the shield-side sibling of the
ledge/counter "windowed incoming response" family (charspec-axes axis C) -- same window
shape, different response, so it can ride a `guard`-like row on the shield rather than a
bespoke gate.

## Later: move-stealing loadouts

Players mix moves across characters arbitrarily. Seam already exists: every
`AttackData`/`SpecialMove` is plain data in `Tune`. Step: per-fighter loadout (a moves
table per slot) instead of the single shared `Tune`; charss picks it, netcode ships it
with the roster indices.
