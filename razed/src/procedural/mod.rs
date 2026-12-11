pub mod lattice;
pub mod voronoi;
pub mod voxel;

use std::fmt::Debug;

use ethel::{Cell, SpatialResolution, mesh::MeshStaging};
use physics::Aabb;
pub use voronoi::{CubeVoronoi, CubeVoronoiGenerator};
pub use voxel::{VoxeliseExt, Voxels};

#[allow(unused)]
pub fn cubic_voronoi_alloc(
    seeds: &[glam::Vec3],
    volume: glam::Vec3,
    unit: glam::Vec3,
    max_shift: f32,
    seek_range: f32,
) -> CubeVoronoi {
    let mut generator = CubeVoronoiGenerator::new(rand::rng(), max_shift);
    generator.generate(seeds, volume, unit, seek_range);
    generator.consolidate_alloc()
}

/// Minimal allocation alternative for [`cubic_voronoi_alloc`].
///
/// The given `out_stage_buffer` is owned by the generator during mesh
/// generation, and then returned back in [`CubeVoronoi`].
///
/// Note: while this does not allocate a new [`MeshStaging`] buffer, this
/// still allocated a new collection for `seeds`.
/// See [`CubeVoronoiGenerator::generate`].
pub fn cubic_voronoi(
    seeds: &[glam::Vec3],
    volume: glam::Vec3,
    unit: glam::Vec3,
    max_shift: f32,
    seek_range: f32,
    out_stage_buffer: MeshStaging,
) -> CubeVoronoi {
    let mut generator = CubeVoronoiGenerator::new(rand::rng(), max_shift);
    generator.generate(seeds, volume, unit, seek_range);
    generator.consolidate(out_stage_buffer)
}
