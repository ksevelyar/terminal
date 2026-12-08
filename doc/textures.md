# Textures

## Intro tower material budget

* Use one reusable 2048 × 2048 tileable PBR material set for sand and one for concrete, shared across applicable surfaces.
* Each set should provide base color, normal, and packed surface data (roughness and optional ambient occlusion); metallic is zero for sand and concrete. Consider a 1024 × 1024 packed map if it holds up visually.
* Target mipmaps and a GPU-compressed format appropriate to the target platform. Budget approximately 27 MiB of GPU memory for both full 2K sets combined as a starting estimate; actual use depends on compression and platform support. Validate the Bevy asset-loading and compression path before relying on the estimate.

## Blender moonlight preview

The `Moonlight preview (Blender only)` scene is for material inspection; Bevy creates its own moonlight. When exporting the tower GLB, switch to the original `Scene` and enable glTF **Active Scene** (`use_active_scene=True`). Blender's default can export multiple scenes, so switching scenes alone is not sufficient. Preserve the existing game lights when exporting.
