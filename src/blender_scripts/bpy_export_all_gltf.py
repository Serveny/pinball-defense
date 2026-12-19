import bpy
import os
from pathlib import Path

default_path = Path(__file__).resolve().parents[2] / "assets/models/world.glb"
result = bpy.ops.export_scene.gltf(
    filepath=os.environ.get("PINBALL_WORLD_GLB", str(default_path)),
    use_active_scene=True,
    export_materials="EXPORT",
    export_format="GLB",
    export_yup=False,
    export_apply=True,
)
if "FINISHED" not in result:
    raise RuntimeError("World export failed")
