# P11 — consolidated opening playtest

Technical CI [48823685079](https://github.com/sguzman/platformer-lab/actions/runs/48823685079) passed deterministic and actual keyboard/mouse end-to-end routes. See [seven actual captures](evidence/p11/README.md). Final strict formatting and regression [CI 48824272612](https://github.com/sguzman/platformer-lab/actions/runs/48824272612) passed on c3e2740.

From updated repository:

```sh
bash scripts/playtest.sh --opening
```

A/D or arrows move, Space jumps, E/Enter or controller X interacts near a site, or click the contextual panel. Esc pauses, R restarts the opening; falling resets the traversal segment. Follow prompts: speak twice with left worker, then hearth worker, then depart at right gate. In violet room jump first gap, recover gold tool near middle, interact at console to deploy bridge, walk across and reach cyan part at far door. Back home walk left to hearth and interact to repair pump. The original default mode remains available.

One consolidated review:
- Does movement and interaction feel intuitive? Any failures or confusing prompts?
- Does the warm village contrast with the monumental exterior on your large monitor? Any readability or performance issues?
- Listen to refuge/brooding music and transition, including a workspace switch; does the mood work and audio stay clean?
- Does the labor conflict, reluctance and practical repair convey the desired direction? What feels forced or missing?
- If convenient, test physical controller movement, jump, X interaction and pause; optional, report if skipped.

The water pump, dialogue, bridge, art and geography are replaceable fixtures, not canon. Return is abstracted via the far doorway. This is not a polished game or a release. Stop at owner review; no further campaign authorized.
