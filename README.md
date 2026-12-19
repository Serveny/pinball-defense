:warning: **Work in progress**

# Pinball Defense

<p align="center">
  <img src="assets/demo-animation.gif"/>
</p>

A tower denfense game, but you can only interact with the world by hitting things with the pinball
Story: You want to steal resources on lava planet, but native monsters come in waves to stop you.

## Development

- Run `git lfs checkout` once, before you can use `cargo run` (Otherwise missing assets)
- **Export world collider**: Open blender and select `world_1_frame_collider` object, then run `bpy_export_mesh_as_polyline.py`
- **Export 3D models**: Open blender and run `bpy_export_all_gltf.py`

## Headless agent tests (Linux)

Run from the worktree root after Git LFS checkout. Each run prints a private directory under `/tmp` for artifacts and returns a nonzero status on failure. No desktop session or Blender add-on is required.

| Command | Check |
| --- | --- |
| `scripts/test-game` | Load the Microwave scene, capture gameplay, pause with Escape, resume and verify the state changes |
| `scripts/test-game path/to/scene.ron` | Repeat with another save |
| `scripts/test-game --menu` | Load and capture the main menu |
| `scripts/test-blender` | Export the project world to a temporary GLB and reimport it into an empty Blender scene to check for mesh geometry |
| `scripts/test-blender path/to/generator.py` | Run trusted Python scripts in order on the project scene before the export check |

The game needs Bash, Cargo, Xvfb with xvfb-run, xauth, xdotool, ImageMagick and a Bevy-compatible graphics driver. On Arch Linux install `xorg-server-xvfb xorg-xauth xdotool imagemagick`. The real renderer runs on a private virtual X display. Inspect the PNGs and game.log for visual correctness. The runner uses a temporary working directory for saves and a silent ALSA device.

Blender runs in background mode. Inspect blender.log and world.glb. Generator scripts should modify the scene in memory and use the directory of `os.environ["PINBALL_WORLD_GLB"]` for additional outputs. Scripts run with normal filesystem access.

To test a Blender export in the game, use `PINBALL_WORLD_GLB=/absolute/path/to/world.glb scripts/test-game`. The runner links assets into its temporary directory and substitutes the test model there.

For custom input, pass a trusted Bash file as the second argument, for example `scripts/test-game .agents/skills/playtest/scenes/microwave.ron /tmp/actions.sh`. The runner sources it on the virtual display after the first capture in place of the default Escape sequence. This example verifies the pause shortcut and waits for the second occurrence of the running state.

```bash
xdotool key p
wait_for_state "Game Pause"
xdotool key p
wait_for_state "Game Ingame" 2
capture after_keys
```
