# Effect/condition pipe DSL (JSON, rxjs-shaped) -- far future

Chris 2026-07-03: "as we make tons of effects/common enough code or conditions etc.
we can make an rxjs pipe language in json for describing conditions, muuuuch further
down the road."

## The idea

Once enough effects/conditions exist as hand-written Rust arms, the recurring shapes
get factored into a small combinator vocabulary, serialized as JSON: an effect is a
pipe of condition/transform stages over sim events, interpreted deterministically
inside `step()`.

```json
{ "on": "pickup", "badge": "Wings",
  "pipe": [ {"timeout_frames": 600}, {"clear_badge": "Wings"} ] }
```

## Why wait (extract-from-N, not invent-first)

Same rule as the abstraction-layering discussion: the vocabulary must be extracted
from real duplicated arms, not designed up front. Current count of "common enough"
condition shapes is small (badge wear timer x2 once queue item 6 lands, despawn
conditions in ItemSpec, hit-connect gates). Revisit when the same stage shape has
been hand-written ~4-5 times.

## Constraints it must respect when it happens

- Interpreter runs inside `step()`: fixed iteration, no allocation surprises,
  deterministic across peers -- pipe state must live in SimState (fixed-size,
  Copy, append-at-END).
- JSON is the AUTHORING format; compiled at load into a fixed table (like the
  StrokeRegistry cascade), never parsed per tick.
- Rides existing seams: ItemSpec (Tier 0 per-kind files), StrokeProps registry
  rows, the per-badge wear table (queue item 6's general version is the first
  proto-stage: `timeout_frames` as data).

## Status
Idea capture only. Prerequisite drift: queue-2026-07-03 item 6 (per-badge wear
table) is the first data-driven condition knob; each new one should be logged
here as vocabulary evidence.
