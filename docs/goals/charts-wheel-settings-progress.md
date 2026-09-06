# Charts, Wheel, and Settings

Implementation worktree: `/home/emmy/worktrees/mirabile-live-workflow-evals`, branch
`goal/mirabile-live-workflow-evals`, draft PR #4. The primary checkout is preserved; do not merge.

## Product implementation

- The browser opens on Charts with the saved development natal chart and a captured Washington,
  DC outer chart, or restores the remembered workspace. Page changes preserve the editor, selected
  interval, and current view. The old cockpit, resource tools, and diagnostics are in closed
  Developer Tools.
- Chart cards show exact civil times, UTC/fixed offsets, locations, and saved/working status.
  Slot-bound New/Edit previews use the real application calculation path. Cancel recovers the
  original assignment; Save creates library resources or commits the existing editor transaction.
  Searchable Favorites, Recent, and All Charts selections use resource IDs. New saves and selections
  update the typed ten-entry recent list.
- Single/Biwheel and atomic Swap retain ring roles. A remembered single-chart wheel can acquire a
  captured outer chart without replacing its inner chart. Dormant outer selections do not calculate.
- Wheel controls target one slot and offer all eleven intervals, backward/forward, and captured Now.
  Stepping saved charts produces independent working variations. Month/year steps clamp independently;
  exact durations and Now preserve the asserted UTC/fixed offset. Both slot results publish atomically.
- Settings separate per-slot drawing from aspect membership and expose aspect enablement/orbs/layers,
  ring and wheel markings, rotation, themes, and targeted calculation basics with capability reasons.
  Display patches normalize legacy global and temporary visibility into effective per-slot values.
  Combined biwheel labels avoid each other and angle/zodiac/house labels without moving astronomical anchors.
- Workspace snapshots embed assigned working chart facts and calculation settings. Unfinished editor
  buffers remain separate and block workspace Save. Reload does not advance captured times. Preferences
  use the typed repository and additive IndexedDB upgrade; no database reset is used.
- The removable development fixture remains in `crates/mirabile-app/src/development_fixture.rs`.
  Initialization preserves existing resources and tombstones. Provider expansion, new calculation
  families, and new product CLI/workflow commands remain deferred.

## Verification

`scripts/check.sh` covers native application/store/engine/web tests, strict Clippy, formatting,
Python verification helpers, and diff checks. Added regressions exercise slot editor recovery,
working and saved saves, duplicate assignment rejection, aspect membership reload, old single-wheel
expansion, deleted favorites, atomic Worker failure, accumulated steps, and stale-result rejection.
Existing conflict, invalid-input, professional-wheel, macro, and contract tests remain in the gates.

`product-pages-control` uses an isolated IndexedDB database, injected fixed clock, WASM
`RealApplication`, real calculation Worker, and pinned XALEN. It exercises the default pair, all
intervals in both directions, month-end/leap-year clamping, favorites, native editor Save/Cancel,
visibility and aspect effects, actual theme rendering, keyboard focus, swap/single/biwheel, and exact
post-reload product/scene/semantic equality. It runs at 1920x1080, 1366x768, and 800x900. Viewport sizes
are set through CDP device metrics rather than inferred from Chromium window decorations.
Screenshots and manifests are retained under `target/charts-wheel-settings-verification/`.

The independent JPL J2000 reference values in `crates/mirabile-engine/tests/xalen_backend.rs` are now
also asserted against the live browser's owned radix output. The comparison browser output is checked
against `scripts/workflow-fixtures/comparison-oracle.json`, generated independently with pyswisseph
2.10.3.2 / Swiss Ephemeris 2.10.03, Moshier apparent geocentric tropical positions at
1985-07-04 13:30 UTC. Its tolerance is 0.01 degree (Moon: 0.02); reference generation does not add a
runtime dependency. Circular assertions are connected to browser evidence. Identity normalization
preserves aliases, relationships, source/revision provenance, and list ordering.

The final commit gate is `scripts/verify.sh`, including the three product viewports and preserved
legacy browser suites. PR #4 records the exact verified head and final gate outcome. Full-gate logs
are retained in `target/charts-wheel-settings-verification/`.

## Browser infrastructure

The host's `/tmp` tmpfs is full. Browser runs use this worktree's `target/browser-tmp` for isolated
profiles and opt into the available `/dev/shm`:

```sh
TMPDIR="$PWD/target/browser-tmp" MIRABILE_CHROMIUM_USE_DEV_SHM=1 ./scripts/verify.sh
```

Product-only focused runs additionally set `MIRABILE_PRODUCT_STARTUP=1`; legacy fixtures explicitly
select their previous startup policy. Cleanup terminates each dedicated Chromium process group and
removes only its own profile. Check root-disk and shared-memory headroom before the full gate.
