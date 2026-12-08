use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, Mesh, PrimitiveTopology};
use bevy::prelude::*;

pub(super) fn build_cuboid_mesh(size: Vec3, tile_size: f32) -> Mesh {
    let half = size * 0.5;
    let mut positions = Vec::new();
    let mut normals = Vec::new();
    let mut uvs = Vec::new();
    let mut indices = Vec::new();
    for (normal, tangent, bitangent) in build_cuboid_faces() {
        let face_center = normal * half.dot(normal.abs());
        let half_extent_along_tangent = size.dot(tangent.abs()) * 0.5;
        let half_extent_along_bitangent = size.dot(bitangent.abs()) * 0.5;
        let extent_along_tangent = half_extent_along_tangent * 2.0 / tile_size;
        let extent_along_bitangent = half_extent_along_bitangent * 2.0 / tile_size;
        let first_vertex = u32::try_from(positions.len()).expect("cuboid mesh vertex count exceeds u32 index capacity");
        for (tangent_sign, bitangent_sign) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
            positions.push(
                (face_center
                    + tangent * half_extent_along_tangent * tangent_sign
                    + bitangent * half_extent_along_bitangent * bitangent_sign)
                    .into(),
            );
            normals.push(normal.into());
            uvs.push([
                extent_along_tangent * (tangent_sign * 0.5 + 0.5),
                extent_along_bitangent * (bitangent_sign * 0.5 + 0.5),
            ]);
        }
        indices.extend([
            first_vertex,
            first_vertex + 1,
            first_vertex + 2,
            first_vertex,
            first_vertex + 2,
            first_vertex + 3,
        ]);
    }
    build_triangle_list_mesh(positions, normals, uvs, indices)
}

fn build_cuboid_faces() -> [(Vec3, Vec3, Vec3); 6] {
    [
        (Vec3::X, -Vec3::Z, Vec3::Y),
        (-Vec3::X, Vec3::Z, Vec3::Y),
        (Vec3::Y, Vec3::X, -Vec3::Z),
        (-Vec3::Y, Vec3::X, Vec3::Z),
        (Vec3::Z, Vec3::X, Vec3::Y),
        (-Vec3::Z, -Vec3::X, Vec3::Y),
    ]
}

fn build_triangle_list_mesh(
    positions: Vec<[f32; 3]>,
    normals: Vec<[f32; 3]>,
    uvs: Vec<[f32; 2]>,
    indices: Vec<u32>,
) -> Mesh {
    let mut mesh = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default());
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_indices(Indices::U32(indices));
    mesh
}
