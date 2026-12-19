---
name: playtest
description: Playtest, Vorschau, visual verification and in-game testing for Pinball-Defense. Use when testing gameplay, VFX, tower upgrades, enemy visuals or UI in the running Bevy game; create reproducible savegame scenes, inspect GPU logs and capture screenshots.
---

# Playtest

Test the feature in the actual game with a small, reproducible scene. Prefer the existing save/load path over adding a preview mode, debug plugin or test framework.

## 1. Choose a scene

- Run from the worktree containing the changes, following the `worktree-slot` skill. Reuse the current task's slot.
- State what should be observable before launching: source, target, range, timing or UI state.
- Reuse a scene in `scenes/` or create a temporary `.ron` save under `/tmp/opencode`. Preserve the user's save slots.
- Inspect a current save and the relevant logical components before constructing new scenes. Query graphify first for codebase questions; load `bsn` if adding spawning code.
- Keep only the entities and resources needed for the test. The game's restoration systems must build their usual visuals and physics.
- Include contrasting cases: affected/unaffected enemies, minimum/maximum upgrade levels, active/inactive states, or overlapping towers where relevant.
- Set both `speed` and `current_speed` to `0` for stationary enemy comparisons. Suppress automatic waves through the inspected wave state. This demonstrates appearance, not movement or entry/exit behavior; use a live scene for those checks.

The default Microwave fixture contains level-1 and level-10 towers, stationary enemies and a deliberately out-of-range enemy. Adapt the fixture if the save schema changes.

## 2. Run headlessly

From the worktree root on Linux, choose one command.

```bash
scripts/test-game
scripts/test-game /absolute/path/to/scene.ron
scripts/test-game --menu
```

- See README.md for dependencies. Allow 612000 ms for Cargo. The runtime limit starts after the build.
- The runner creates a private Xvfb display, redirects audio and isolates relative save paths. Never use desktop control, a visible fallback, plain cargo run or screenshot tools outside the private display.
- Inspect game.log in the printed directory for state changes, the GPU adapter, load failures, missing assets and shader errors. Gameplay runs check pause and resume through Escape. Menu runs stop after the initial capture.
- For other interactions, supply a trusted Bash file as the second argument after the scene or `--menu`. The runner sources it inside Xvfb after the initial capture in place of the default Escape sequence. See README.md for an example. Ensure the expected state is reached before capturing.

## 3. Inspect the captured PNG files

- Use a camera angle that exposes the feature. If the overview is too distant, use the existing camera controls for a close-up, then check readability at normal gameplay distance.
- Open the captured image with an image-capable tool. Saving an image without inspecting it is not visual verification.
- Check origin/attachment, aim, scale, actual affected targets, range boundaries, upgrade differences and visual clutter. Physics debug lines are not VFX; identify which objects belong to the feature before changing anything.
- For animation, inspect several frames or a recording. A single still cannot establish direction, cadence or the absence of flicker.
- If the result is wrong, make the smallest fix and repeat the same scene and camera comparison.

## 4. Finish

- Check restoration through loading and fresh spawning when adding child visuals. Use relevant unit tests for targeting and state transitions; a screenshot does not prove logical correctness.
- Run the checks appropriate to the changed code, normally `cargo clippy` and targeted tests. Update the code graph after source changes.
- Stop only the game process you started. Preserve screenshots, logs and the launch command until the user can review them; leave save slots untouched.
- Report the worktree, scene command, observed result and checks passed. Distinguish screenshot observations, live behavior, GPU validation and unit-test results. If a display or GPU is unavailable, report the blocker and which checks ran instead.
- Keep a new scene in `scenes/` only when it provides a reusable regression case; otherwise keep it temporary. Follow the worktree-slot commit and finish rules.
