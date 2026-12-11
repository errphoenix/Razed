use std::fmt::Debug;

use ethel::{Cell, FxSpatialHash, SpatialHash};

use crate::procedural::GridSpace;

use super::GridAnchor;

// #[derive(Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
// pub struct MeshCell {
//     pub vertex: u32,
//     pub triangle: u32,
// }

// #[derive(Debug)]
// pub struct MeshVolumeHash {
//     mesh_hash: FxLsSpatialHash<MeshCell>,
//     voxels: FxSpatialHash<glam::Vec3>,
//     size: glam::Vec3,
// }
// impl MeshVolumeHash {
//     const SHASH: SpatialResolution = SpatialResolution::new(1.0);

//     pub fn new(mesh: &Convex<TriFace>) -> Self {
//         let mut mesh_hash = FxLsSpatialHash::new(Self::SHASH);
//         Self::hash_coarse(mesh, &mut mesh_hash);
//         let size = {
//             let min = mesh_hash.min();
//             let max = mesh_hash.max();
//             let dx = (max.x - min.x) as f32;
//             let dy = (max.y - min.y) as f32;
//             let dz = (max.z - min.z) as f32;
//             glam::vec3(dx, dy, dz)
//         };
//         let voxels = {
//             let options = VoxelGridOptions::new(size.x, size.y, size.z, 1.0);
//             let grid = VoxelGrid::new(|cell| Self::voxel_generator(cell, &mesh_hash), options);
//             let mut voxels = FxSpatialHash::new(Self::SHASH);
//             grid.buffer(&mut voxels).repopulate_defaults();
//             voxels
//         };
//         Self {
//             mesh_hash,
//             voxels,
//             size,
//         }
//     }

//     fn voxel_generator(cell: Cell, hash: &FxLsSpatialHash<MeshCell>) -> bool {
//         hash.get(cell).is_some()
//     }

//     fn hash_coarse(mesh: &Convex<TriFace>, hash: &mut FxLsSpatialHash<MeshCell>) {
//         for (i, tri) in mesh.faces().iter().enumerate() {
//             let triangle = i as u32;
//             for j in 0..3 {
//                 let vertex = tri[j];
//                 let pos = mesh.vertices()[vertex as usize];
//                 let cell = Self::SHASH.encode_point(pos);
//                 hash.put_element(cell, MeshCell { vertex, triangle });
//             }
//         }
//     }

//     pub fn get_extents_on_axis(&self, axis: glam::Vec3) -> glam::Vec3 {
//         let unit = axis.normalize();
//         let max_extent = self.size.max_element();
//         let max_cells = max_extent as u32;
//         let mut last = glam::Vec3::ZERO;
//         for i in 0..max_cells {
//             let lookup = Self::SHASH.encode_point(unit * i as f32);
//             if let Some(&point) = self.voxels.get(lookup) {
//                 last = point;
//             }
//         }
//         last
//     }

//     pub const fn coarse_extents(&self) -> glam::Vec3 {
//         self.size
//     }

//     pub const fn voxels(&self) -> &FxSpatialHash<glam::Vec3> {
//         &self.voxels
//     }

//     pub const fn voxels_mut(&mut self) -> &mut FxSpatialHash<glam::Vec3> {
//         &mut self.voxels
//     }

//     pub const fn hash_mesh(&self) -> &FxLsSpatialHash<MeshCell> {
//         &self.mesh_hash
//     }

//     pub const fn hash_mesh_mut(&mut self) -> &mut FxLsSpatialHash<MeshCell> {
//         &mut self.mesh_hash
//     }
// }
