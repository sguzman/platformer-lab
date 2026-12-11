# P17 — targeted second production playtest

Launch from updated checkout:

```sh
git pull --ff-only
bash scripts/playtest.sh --extended-opening
```

Use **extended-opening**, not the old opening. A/D or arrows move; Space jumps; E or controller X interacts; click the contextual prompt as an alternative. Escape pauses. R restarts the entire opening.

| Step | Trigger | What to observe |
|---|---|---|
| 1. Village | Select Play; stand still briefly, then walk and jump | New character poses, warm windows, chimney wisps, planters; basket carrier on right and seated resident by shelter |
| 2. Conversation | Approach left worker and press E twice; walk to central hearth worker and press E | Dialogue below the ground and compact objective above; can you tell who to approach? |
| 3. First transition | Walk to the far-right village gate and press E | Warm village becomes violet ruins; refuge music changes to brooding music |
| 4. Recover tool | Jump first gap while moving right; stop near gold instrument on middle platform and press E | Instrument disappears, gold carried accent appears, high confirmation tone |
| 5. Deploy | Move a little right to gold console and press E | Console changes color, bridge appears across second gap, lower mechanical tone; walk across without jumping |
| 6. Second transition | Walk into far-right doorway in violet room | Cobalt high terraces appear, brooding music changes to ambient |
| 7. New traversal | Jump near edge of each of three gaps while moving right | Two ascending jumps and one descending jump; land on highest terrace and look at vista |
| 8. Return | Walk into cyan-marked far-right doorway | Village returns and refuge music resumes |
| 9. Repair | Walk left to central hearth and press E | Water visibly flows from pump and worker acknowledges repair |

Optional: deliberately fall in cobalt room; expect local restart, not village restart. Switch workspace during music to assess audio continuity. Physical controller optional. Report skipped items as untested. No need to repeat old standalone modes. Feedback: clarity, control feel, atmosphere/scale, music contrast and audio continuity, tool feedback, dialogue and any bugs. Art, story and devices remain provisional. No further features after gate without authorization.

Final [CI 48895634077](https://github.com/sguzman/platformer-lab/actions/runs/48895634077) passed strict formatting and full live extended keyboard/mouse route through repair without reset. Existing P12–P16 technical evidence is in docs/evidence. Desktop and subjective review remain required; stop here.
