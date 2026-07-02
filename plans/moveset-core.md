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

## Later: move-stealing loadouts

Players mix moves across characters arbitrarily. Seam already exists: every
`AttackData`/`SpecialMove` is plain data in `Tune`. Step: per-fighter loadout (a moves
table per slot) instead of the single shared `Tune`; charss picks it, netcode ships it
with the roster indices.
