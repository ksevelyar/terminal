use std::io;
use std::path::Path;
use std::process::Command;

const LEVELS: [&str; 3] = [
    "assets/levels/intro/intro-tower.blend",
    "assets/levels/intro/2-corridors.blend",
    "assets/levels/test-room.blend",
];

const EXPORT_LEVEL: &str = r"
import bpy
from pathlib import Path

source = Path(bpy.data.filepath)
scene = bpy.context.scene

collections = {collection.name: collection for collection in scene.collection.children}
if 'dev' in collections:
    collections['dev'].hide_render = True
if 'static' in collections:
    objects = set(collections['static'].all_objects)
    root = bpy.data.objects.new('Static geometry', None)
    scene.collection.objects.link(root)
    for obj in objects:
        if obj.parent not in objects:
            transform = obj.matrix_world.copy()
            obj.parent = root
            obj.matrix_world = transform

bpy.ops.export_scene.gltf(
    filepath=str(source.with_suffix('.glb')),
    export_format='GLB',
    use_active_scene=True,
    use_renderable=True,
    export_apply=True,
    export_lights=True,
)
";

fn export_level(root: &Path, source: &str) -> io::Result<()> {
    let source_path = root.join(source);
    let mut command = Command::new("blender");

    command.current_dir(root).arg("--background").arg(&source_path).args([
        "--python-exit-code",
        "1",
        "--python-expr",
        EXPORT_LEVEL,
    ]);

    println!("Exporting {}", source_path.display());

    let status = command.status()?;
    if !status.success() {
        return Err(io::Error::other(format!(
            "Blender failed to export {}: {status}",
            source_path.display()
        )));
    }

    Ok(())
}

fn main() -> io::Result<()> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));

    for source in LEVELS {
        export_level(root, source)?;
    }

    Ok(())
}
