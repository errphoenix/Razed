pub mod damage;
pub mod presets;

pub use damage::*;
use ethel::{FxSpatialHash, SpatialResolution};
use physics::xpbd::RawXpbdLattice;

use crate::procedural::{Voxels, lattice::VoxMeshVertices};

/// A voxelised representation of lattice nodes for a structure.
///
/// This is sparsely populated, every populated cell represents a node.
///
/// Every populated cell corresponds to a `f32` value representing the
/// relative density of that node.
pub type VoxLattice = Voxels<f32>;

pub struct VoxStructure {
    lattice: VoxLattice,
}

#[derive(Clone, Debug, Default)]
pub struct StructureMaster {
    voxel_cache: FxSpatialHash<glam::Vec3>,
    voxel_cache_scale: SpatialResolution,
}

pub type MeshVoxStructure<'vox> = VoxStructure<'vox, VoxelFnNever>;
pub type GridVoxStructure<F> = VoxStructure<'static, F>;

#[derive(Clone, Copy, Debug, Default)]
pub enum VoxStructure<'vox> {
    Mesh(&'vox VoxMeshVertices),
    #[default]
    Empty,
}

#[derive(Clone, Copy, Debug, Default)]
pub enum VoxStructure<'vox, F: VoxelFn> {
    Mesh(&'vox VoxMeshVertices),
    Grid(VoxelGrid<F>),
    #[default]
    Empty,
}
impl<'vox, F: VoxelFn> VoxStructure<'vox, F> {
    pub fn to_grid<'buf, G: VoxelFn>(
        &self,
        buffers: &'buf mut FxSpatialHash<glam::Vec3>,
    ) -> VoxelGridBuf<'vox, G> {
        match self {
            VoxStructure::Mesh(vox_mesh) => todo!(),
            VoxStructure::Grid(voxel_grid) => todo!(),
            VoxStructure::Empty => VoxelGrid::new(|_| false, VoxelGridOptions::default()),
        }
        .buffer(buffers)
    }
}

pub type GridStructureData<F> = StructureData<'static, F>;
pub type MeshStructureData<'vox> = StructureData<'static, VoxelFnNever>;

#[derive(Clone, Debug, Default)]
pub struct StructureData<'vox, F: VoxelFn> {
    pub lattice: RawXpbdLattice,
    pub voxelised: VoxStructure<'vox, F>,
    //todo: mesh selector fn?
}
impl<'vox, F: VoxelFn> StructureData<'vox, F> {
    pub const fn with_function(lattice: RawXpbdLattice, voxelised: VoxelGrid<F>) -> Self {
        Self {
            lattice,
            voxelised: VoxStructure::Grid(voxelised),
        }
    }

    pub const fn with_mesh(lattice: RawXpbdLattice, voxelised: &'vox VoxMeshVertices) -> Self {
        Self {
            lattice,
            voxelised: VoxStructure::Mesh(voxelised),
        }
    }

    pub const fn new(lattice: RawXpbdLattice) -> Self {
        Self {
            lattice,
            voxelised: VoxStructure::Empty,
        }
    }
}

//fixme
pub fn generate_structure<'vox, F: VoxelFn>(
    &mut self,
    origin: glam::Vec3,
    grid: &mut VoxelGridBuf<'vox, F>,
    lattice: RawXpbdLattice,
) {
    let l0 = self.lattice.nodes().handles().len();
    self.lattice.import_lattice(lattice);
    if l0 == self.lattice.nodes().handles().len() {
        return;
    }

    let lattice = self.lattice.nodes();
    let positions = &lattice.current_pos[l0..];
    let handles = &lattice.handles[l0..];
    let mut lattice_hash = FxSpatialHash::new(SpatialResolution::new(1.0));
    lattice_hash.dump_soa(positions, handles);

    // handle degenerate
    if self.frag_map.is_empty() {
        self.frag_map.push(0);
    }

    // load current node positions as reference bind poses
    {
        if self.lattice_bind_pose.is_empty() {
            self.lattice_bind_pose.push(Default::default());
        }
        // cut off length to leave l0..l1 range to blank state
        self.lattice_bind_pose.resize(l0, Default::default());

        let new_positions = &self.lattice.nodes().current_pos_slice()[l0..];
        self.lattice_bind_pose.extend(new_positions);
    }

    grid.make_abs();
    let frag_meshmap = &self.frag_meshmap;
    self.fragments.generate(origin, grid, &frag_meshmap);

    self.fragments.bind_lattice(&lattice_hash, &lattice);
    self.fragments.bind_volumes(&self.frag_volumes);
    self.fragments
        .create_deformation_cages(&lattice_hash, &lattice, &mut self.cage);
}
