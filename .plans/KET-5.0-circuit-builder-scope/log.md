# KET-5.0 log

## 2026-12-24: KET-5.7 angle-drag latency (R10)

Dragging an Rx/Ry angle with 5 qubits and 48 gates (5 H, then Rx and Ry, so every basis state is occupied), from the input event to the end of the next frame's rendering work:

| Gate dragged | Samples | Median | 95th percentile | Maximum |
|---|---|---|---|---|
| 6th | 89 | 18.9 ms | 21.5 ms | 24.9 ms |
| 48th | 89 | 19.8 ms | 21.7 ms | 27.2 ms |

The 50 ms target is met, so the fallback in the spec's risks is not needed. Measured on the production build in headless Chromium 161 with a 1280x900 window, on an AMD Ryzen 5 7600X under WSL2.

## 2026-12-24: KET-5.7 test harness

The clipboard scenario failed with a working Copy button: headless Chromium denies clipboard writes until they are granted. `web/e2e/steps/world.ts` now grants clipboard access when it opens the page.
