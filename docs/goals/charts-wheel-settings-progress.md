# Charts, Wheel, and Settings implementation

Target: `/home/emmy/worktrees/mirabile-live-workflow-evals`, branch
`goal/mirabile-live-workflow-evals`, existing draft PR #4. Preserve main; do not merge.

## Foundation checkpoint

Implemented:

- Additive serde-defaulted workspace working charts, separate from editor buffers.
- Calculation and read-model support for captured working charts in single and biwheel views.
- Typed time-step, captured Now, reset-to-source, atomic swap, and composition-mode actions.
- Eleven intervals; exact second/day durations, independent civil month/year clamps, fixed offsets.
- Saved sources remain unchanged when stepping; working snapshots round-trip with the workspace.
- Working chart save uses the existing atomic chart-resource creation path.
- Single mode retains outer selection; changing calculation paths invalidates prior pending publication.
- Explicit `DevelopmentPair` startup policy and a removable personal fixture, initialized through
  normal atomic repository creation. Existing identities and tombstones are preserved.
- Typed repository preferences store favorites, the ten most recent distinct chart selections,
  and the last saved/opened workspace. Startup restores a remembered workspace when present.
  IndexedDB upgrades add a preferences store without resetting existing stores.
- Inner ownership follows the wheel's primary role rather than a hardcoded slot-name sort.

Not yet delivered:

- Product page shell, slot-bound chart editor, picker, default browser policy.
- Wheel controls, Settings consolidation, per-slot aspect membership and calculation editing.
- Native product browser journeys, fixed-clock browser injection, responsive screenshots.
- Final exact-commit full verification and PR completion evidence.

This is an implementation checkpoint, not completion of phase 1 or the product milestone.
The legacy browser shell and default startup remain in use until the product pages are connected.

## Verification

- `scripts/check.sh` passed for the foundation, including strict Clippy and existing contracts.
- `cargo check -p mirabile-web --target wasm32-unknown-unknown` passed.
- Native regressions cover repeated stepping, exact persistence, source preservation, reset,
  unchanged inner calculation keys, development-pair XALEN calculation, single-mode retention,
  preference recovery, recent selection ordering, and seed deletion/idempotence.
- Full browser verification from the previous milestone remains an unresolved historical gate;
  it must be rerun for the completed product on the final commit.

### Browser gate follow-up

The first foundation `verify.sh` run passed native checks, WASM builds, the IndexedDB/Worker
browser contract, smoke (both modes), new-chart (both modes), saved-chart-control, and
workspace-lifecycle-control. Chromium then aborted in its font-data service with ENOSPC:
`/tmp` was 99% full while `/dev/shm` had more than 7 GB free. No unrelated temporary files
were removed. Redirecting `TMPDIR` did not resolve the Snap browser failure.

The browser scripts now accept `MIRABILE_CHROMIUM_USE_DEV_SHM=1` to retain Chromium's normal
shared-memory behavior instead of redirecting it to `/tmp`. This changes browser memory
placement, not application assertions. The composition scenario then exposed an obsolete
post-reload discard-dialog expectation. It now asserts remembered workspace identity,
revision, clean state, and no pending switch; its initial dirty-switch coverage is retained.
The updated composition journey passed.

Reproduce the full gate on this host with:

```sh
mkdir -p target/browser-tmp
TMPDIR="$PWD/target/browser-tmp" MIRABILE_CHROMIUM_USE_DEV_SHM=1 ./scripts/verify.sh
```

Generated logs are under `target/charts-wheel-settings-verification/`. The PR verification
record carries the final exact-commit outcome; no full-gate success is asserted here.

The shared-memory rerun passed professional-wheel control at 1366x768, 1920x1080, and
800x900, plus the 1920x1080 live workflow. `/tmp` then reached 100% and Chromium could not
open its profile quota database. Placing the isolated profile on the repository filesystem
with `TMPDIR` as well as using shared memory resolved the 1366x768 live-workflow retry.
The live-workflow reload scenario now also asserts clean remembered recovery instead of
issuing a discard action when there is no pending switch.

Browser cleanup now terminates the dedicated Chromium process group and briefly retries
removal of its own isolated profile to avoid racing helper writes. The updated 1366x768
live-workflow scenario and cleanup completed with exit status zero.
