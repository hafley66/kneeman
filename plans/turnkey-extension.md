# Turnkey extension: items, characters, physics (delegation plan)

Captured 2026-07-02 from a structuring discussion. Goal: adding an item / character /
stage is a bounded, file-scoped act that parallel agents can do WITHOUT colliding in the
hot loops. Companion: plans/mod-api.md (the external-mod tier ladder this feeds).

## Acceptance criteria ("turnkey" defined)

| axis | today's cost | target |
|---|---|---|
| item | ~8 touch points across shared bodies (ItemKind, classifiers, item_logic, fresh_gas, spawn table, MENU_ITEMS, update_items arm, shell arm) | 1 new file + 1 registry line (+1 optional shell sprite arm) |
| character | impossible (everyone is CharData::KNEEMAN; attack_for reads flat Tune) | 1 CharSpec const/file + 1 roster row; a test asserts two chars differ |
| physics | constants scattered (FLOOR_*/GROUND_Y/PLATFORMS); movement gates as open-scope locals | stage-as-data; gates in Reads/slice structure; determinism contract documented. NOT a plugin trait (open-source-extraction.md rule stands) |

## Delegation rules (learned 2026-07-02, three concurrent agents)

1. One file-set per task; concurrent tasks share ZERO files. Registry lines are the only
   sanctioned merge point (append-only).
2. Every task ends green: `cargo test` (workspace) + `cargo fmt` + `dl --check` from the
   repo root. Agents never commit; the orchestrator reviews and commits slices.
3. Refactor-before-feature: rows/traits land before new kinds; Reads lands before new
   lane claimants.
4. The prompt carries the test list. Tests are the contract, not prose.
5. Behavior-preserving refactors cite the determinism gates (net SyncTest + replay
   tests) as their acceptance.
6. Sonnet for mechanical work with a crisp spec; Opus where design judgment happens
   mid-task (C1 is the only one so far).
7. Agents must not touch .dl/, PLANS.md, or plans/ (orchestrator-owned).

## Fork resolutions

1. Per-char data home: **option B** — split MatchTune (items, spawn rates, global
   knobs, panel-owned) from CharSpec (physics + moveset + specials + sprite refs).
   CharSpec is the MOD UNIT (mod-api.md tier 1); consts become presets of the same type.
2. Classifiers (is_gun/is_projectile/badge): **derived from the spec row** (one source
   of truth). Settled by R1's ItemBehavior::spec().
3. Slice-list migration timing (R3): **default = trigger on the first station** (the
   next new lane claimant proves the abstraction). Do earlier only if instructed.

## Task table

| id | task | files | model | depends | wave |
|---|---|---|---|---|---|
| R1 | ItemBehavior sealed trait + per-kind files (see mod-api.md §ItemBehavior): ZST impls, ItemFx descriptors, one dispatch match, update_items becomes the verb loop, classifiers derive from spec() | core/src/items/* (new dir), core/src/item.rs, core/src/ac.rs | sonnet | — | 1 |
| R2 | Reads props struct: reify reduce_next_state's open-scope locals (c_deflected, aims_held, at_helm, ac_armed, sgn/mag/aim...), zero behavior change (step-slices.md §intent-lanes) | core/src/za_warudo.rs | sonnet | — | 1 |
| R4 | Shell draw() decomposition: fx loop, tooltip, booster, ink pass into methods beside draw_mech (draw() is 729 lines) | shell/src/kneeman/mod.rs | sonnet | — | 1 |
| R3 | Lane claimants as ordered slice lists (c-stick: held-item/helm/AC/macro; jump: walljump/coyote/QB/djump) | core/src/za_warudo.rs, core/src/slice.rs | sonnet | R2 | on first station |
| C1 | CharSpec extraction + threading: fighters resolve physics/moveset via char_id; MatchTune keeps panel live-edit; KNEEMAN becomes preset row 0 | core/src/tune.rs, core/src/lib.rs, core/src/moves/ | **opus** | R1 | 2 |
| S1 | Stage-as-data: StageSpec replaces FLOOR_LEFT/RIGHT/GROUND_Y/STAGE_BOTTOM/PLATFORMS consts (feeds ship stations, home rooms) | core/src/stage/, callers | sonnet | — | 2 |
| C2 | Second real character: distinct CharSpec for the zombie (weight/jumps/moveset numbers), roster wiring, difference test | core/src/tune.rs presets, shell roster | sonnet | C1 | 3 |
| S2 | EXTENDING.md + DETERMINISM.md: three recipes (item file, CharSpec, StageSpec) + rollback contract | docs/ | sonnet | R1,C1,S1 | 3 |

Waves: 1 = R1+R2+R4 concurrent (disjoint files). 2 = C1 (opus) + S1. 3 = C2 + S2.

## Standing refactor ledger (pre-existing, folds into the waves)

- update_items projectile-arm duplication (LaserBolt/PlasmaBall, Bomb/Rocket pairs,
  double attach path) — absorbed by R1.
- reduce_next_state floating locals — absorbed by R2.
- shell draw() 729 lines — absorbed by R4.
