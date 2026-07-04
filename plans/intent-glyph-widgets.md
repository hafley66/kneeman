# Intent-glyph widgets: items declare their input remap as data (2026-07-04)

Directed: "an item should describe its mapping using widgets that are able to say
'intent' and auto show the correct glyph when possible."

## The idea

An item that intercepts input lanes (helm station: c-stick -> aim, A -> boost; aiming
guns: c-stick -> sight) currently encodes that remap implicitly in FSM gates. Instead the
item's config row DECLARES the remap, and UI widgets render it with the right glyph for
the player's actual device. One declaration feeds three consumers:

1. sim gating (which lanes the item intercepts while held/occupied),
2. the pickup tooltip / station popover ("c-stick steers, A boosts") with live glyphs,
3. any future controls screen or HUD hint.

## Type sketch (signatures first)

```rust
// core: pure data, per item kind (a row next to ItemConfig, closed enums only)
pub enum IntentLane { Stick, CStick, Attack, Special, Grab, Shield, Jump }
pub struct Remap { pub lane: IntentLane, pub label: &'static str } // "steer", "boost"
pub struct ItemRemaps(pub &'static [Remap]);                       // empty = no intercept

// shell: glyph resolution is presentation, stays out of core
fn glyph(lane: IntentLane, device: DeviceKind) -> GlyphId
// pseudo:
//   device comes from the intent registry's last-seen source per player
//   (keyboard vs gamepad already distinguished there -- the same seam the
//   stuck-shield focus-release fix touched);
//   gamepad -> button/stick icon atlas, keyboard -> keycap label;
//   no glyph asset -> fall back to text ("C-stick").
```

## Lifetimes / storage

- `ItemRemaps`: `'static` const rows, one per `ItemKind` (like `MENU_ITEMS` /
  `ItemConfig`). Nothing serialized; SimState untouched.
- Device kind per player: shell-side, read from the intent registry at render time.
  Never in the sim (rollback must not depend on which physical device produced a frame).

## Consumers / order

- Sim: the FSM's intercept gates read the row (does this held/occupied item claim
  CStick? Attack?) instead of hardcoding per-kind matches — one source of truth.
- Shell tooltip: pickup/station popover lists `remaps` rows as `glyph + label` chips.
- Uniqueness: a fighter has at most one held item + one station; if both claim a lane,
  station wins (it claimed the whole body).

## First customer

The ship helm station (plans/lovers-ship.md v3): `[(CStick, "steer"), (Attack, "boost")]`.
Second: aiming guns (`aims` flag) become `[(CStick, "aim")]` and the flag retires.
