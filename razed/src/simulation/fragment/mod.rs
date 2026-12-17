pub mod mesh;

use ethel::{
    Cell, Column, DirectIndex, FxLsSpatialHash, FxSpatialHash, IndirectIndex, SpatialHash, Table,
};
use glam::Vec4Swizzles;
use physics::Sphere;
use rustc_hash::FxHashSet;

use crate::{
    FragmentMeshVolumes,
    procedural::VoxelGrid,
    simulation::{
        FragmentsSpatialHash,
        cage::CageSystem,
        lattice::{DamagedNode, LatticeNodeTable},
    },
};

const MIN_CLUSTER_SIZE: u32 = 3;

pub const PARENTS_COUNT: usize = 4;
pub const ANCHORS_COUNT: usize = 8;

#[derive(Clone, Copy, Debug, Default, Table)]
pub struct Fragment {
    pub parents: [IndirectIndex; PARENTS_COUNT],
    pub parents_weights: [f32; PARENTS_COUNT],

    pub deformation_cage: IndirectIndex,

    // bind position at fragment creation
    // vec4 due to SSBO alignment requirements
    pub bind_position: glam::Vec4,
    pub real_position: glam::Vec3,
    pub sync_rotation: glam::Quat, // from cage

    // lattice contribution coefficient
    pub health_coeff: f32,
    // debris rigid body mass coefficient
    pub mass_coeff: f32,
    // normalised integrity of fragment [0; 1]
    pub integrity: f32,

    pub mesh_id: ethel::mesh::Id,

    pub held_force: glam::Vec3,
    pub volume: Sphere,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
pub enum UninitFragmentStage {
    #[default]
    Unregistered,
    Unfinished {
        indirect: IndirectIndex,
    },
}

#[derive(Debug, Clone, Copy, Default)]
pub struct UninitFragment {
    pub stage: UninitFragmentStage,
    pub position: glam::Vec3,
    pub mesh_id: ethel::mesh::Id,
    //todo:  structure id?
}
impl UninitFragment {
    fn new(position: glam::Vec3, mesh_id: ethel::mesh::Id) -> Self {
        Self {
            position,
            mesh_id,
            ..Default::default()
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct FragmentBiIndex(pub IndirectIndex, pub DirectIndex);
impl FragmentBiIndex {
    pub const fn indirect(self) -> IndirectIndex {
        self.0
    }
    pub const fn direct(self) -> DirectIndex {
        self.1
    }
}

#[derive(Debug)]
pub struct FragmentSystem {
    pub(crate) data: FragmentTable,
    pub(crate) hashed: FragmentsSpatialHash,

    uninitialised: Vec<UninitFragment>,

    /// sparse map of node ID to sequence of fragment IDs
    node_map: Vec<Vec<IndirectIndex>>,

    /// per-frame list of damaged fragments from nodes
    /// these are the fragments' direct indices (unstable)
    frame_damaged: Vec<(FragmentBiIndex, DamagedNode)>,
    frame_dead: FxHashSet<FragmentBiIndex>,
}
impl Default for FragmentSystem {
    fn default() -> Self {
        Self::new()
    }
}
impl FragmentSystem {
    pub fn new() -> Self {
        Self {
            data: FragmentTable::new(),
            hashed: FxLsSpatialHash::new(super::HASH_RESOLUTION),
            uninitialised: Vec::new(),
            frame_damaged: Vec::new(),
            frame_dead: FxHashSet::default(),
            // account for degenerate
            node_map: vec![Vec::new()],
        }
    }

    /// Get a slice to the fragments IDs associated to `node` ID.
    ///
    /// # Panics
    /// Will panic if `node` is out-of-bounds; i.e. the node has not been
    /// registered with [`FragmentSystem::bind_lattice`].
    ///
    /// This will not panic if the `node` has no associated fragments: an empty
    /// slice will be returned instead.
    #[allow(unused)]
    pub fn fragments_of_node(&self, node: IndirectIndex) -> &[IndirectIndex] {
        &self.node_map[node.as_index()]
    }

    /// Get a mutable slice to the fragments IDs associated to `node` ID.
    ///
    /// See [`FragmentSystem::fragments_of_node`] for details on panics.
    #[allow(unused)]
    pub fn fragments_of_node_mut(&mut self, node: IndirectIndex) -> &mut [IndirectIndex] {
        &mut self.node_map[node.as_index()]
    }

    pub const fn data(&self) -> &FragmentTable {
        &self.data
    }

    pub const fn data_mut(&mut self) -> &mut FragmentTable {
        &mut self.data
    }

    #[allow(unused)]
    pub fn reset(&mut self) {
        self.node_map.clear();
    }

    /// Synchronise stable indirect indices `broken_ids` of constraints and
    /// degenerate nodes with fragments state.
    pub fn sync_lattice_damage(&mut self, broken_nodes: &[DamagedNode]) {
        for &node in broken_nodes {
            for &frag_id in &self.node_map[node.id.as_index()] {
                if frag_id.as_int() == 0 {
                    continue;
                }

                if let Some(direct) = self.data.try_solve(frag_id) {
                    let bii = FragmentBiIndex(frag_id, direct);
                    self.frame_damaged.push((bii, node));
                }
            }
        }

        // validate disabled fragments and invalidate relations
        let parents = &mut self.data.parents;
        let weights = &mut self.data.parents_weights;

        self.frame_damaged.drain(..).for_each(
            |(
                bii,
                DamagedNode {
                    id: node_id,
                    constraints_left,
                },
            )| {
                if constraints_left == 0 {
                    self.frame_dead.insert(bii);
                    return;
                }

                let parents = &mut parents[bii.direct().as_index()];
                let weights = &mut weights[bii.direct().as_index()];
                let mut empty_weight = 0.0;

                parents
                    .iter_mut()
                    .zip(weights.iter_mut())
                    .for_each(|(id, weight)| {
                        if *id == node_id {
                            *id = IndirectIndex::default();
                            empty_weight = *weight;
                            *weight = 0.0;
                        }
                    });

                // redistribute lost weight
                weights.iter_mut().for_each(|w| *w += empty_weight * *w);

                let active_count = parents.iter().filter(|id| id.as_int() != 0).count();
                if active_count < MIN_CLUSTER_SIZE as usize {
                    self.frame_dead.insert(bii);
                }
            },
        );
    }

    pub fn sync_cage_feedback(&mut self, cage: &CageSystem) {
        let count = self.data.len();
        for i in 1..count {
            let cage_id = self.data.deformation_cage[i];
            let cage_did = cage.gpu_index_of(cage_id).unwrap();

            let feedback = cage.deformation_feedback()[cage_did as usize];
            let offset = feedback.offset;
            let c_rot = feedback.rotation;

            let b_pos = self.data.bind_position[i];
            let r_pos = glam::vec3(b_pos.x + offset.x, b_pos.y + offset.y, b_pos.z + offset.z);

            self.data.real_position[i] = r_pos;
            self.data.sync_rotation[i] = c_rot;
        }
    }

    pub fn hash(&mut self) {
        self.hashed.clear_buckets();
        let pos = self.data.real_position_view();
        let handles = self.data.handles_view();
        for (&pos, &handle) in pos.join(handles) {
            let cell = self.hashed.cell_at(pos);
            self.hashed.put_element(cell, handle);
        }
    }

    pub const fn hashed(&self) -> &FragmentsSpatialHash {
        &self.hashed
    }

    pub const fn hashed_mut(&mut self) -> &mut FragmentsSpatialHash {
        &mut self.hashed
    }

    /// Return a slice containing the indirect **and** direct indices  of all
    /// fragments damaged in the last frame.
    ///
    /// The direct index part of [`FragmentBiIndex`] was retrieved at the time
    /// the damage was registered, so may no lonegr be valid by now unless you
    /// are using it in the same frame as the damage was registered and no
    /// `free` operations occurred in the [`Fragment`] table since then.
    pub fn frame_damaged_fragments(&self) -> &[(FragmentBiIndex, DamagedNode)] {
        &self.frame_damaged
    }

    /// Drains the current list of disabled fragments during the last frame.
    ///
    /// Returns a [`Drain`](std::collections::hash_set::Drain) iterator over
    /// [`FragmentBiIndex`], which containts both the indirect **and** direct
    /// index of each dead fragment.
    ///
    /// See [`frame_damaged_fragments`](Self::frame_damaged_fragments) for
    /// additional info.
    ///
    /// Note that **all dead fragments still live in the [`Fragments`] table**,
    /// this function drains the dead fragments buffer specifically because
    /// they are meant to be `free`'d and forgotten.
    pub fn frame_dead_fragments(
        &'_ mut self,
    ) -> std::collections::hash_set::Drain<'_, FragmentBiIndex> {
        self.frame_dead.drain()
    }

    const VOXEL_NEIGHBOR_QUERY_RADIUS: u32 = 12;

    pub fn create_deformation_cages(
        &mut self,
        lattice_hash: &FxSpatialHash<IndirectIndex>,
        lattice: &LatticeNodeTable,
        cage: &mut CageSystem,
    ) {
        self.uninitialised.retain(|frag| {
            if let UninitFragmentStage::Unfinished { indirect } = frag.stage {
                let fragment_world = frag.position;
                let cage_id = cage.generate_cage(fragment_world, lattice_hash, lattice);
                let direct = self.data.solve(indirect);
                self.data.deformation_cage[direct.as_index()] = cage_id;
                false
            } else {
                true
            }
        });
    }

    pub fn bind_volumes(&mut self, volumes: &FragmentMeshVolumes) {
        self.uninitialised.iter().for_each(|uninit| {
            if let UninitFragmentStage::Unfinished { indirect: id } = uninit.stage {
                let mesh = uninit.mesh_id;
                let did = self.data.solve(id);
                self.data.volume[did.as_index()] = volumes.get(mesh).unwrap_or_default();
            }
        });
    }

    /// Binds all currently uninitialised fragments to `lattice` through
    /// `lattice_hash` spatial info.
    ///
    /// The given `lattice` and `lattice_hash` must be in world-space.
    pub fn bind_lattice(
        &mut self,
        lattice_hash: &FxSpatialHash<IndirectIndex>,
        lattice: &LatticeNodeTable,
    ) {
        self.node_map.resize_with(lattice.size(), || Vec::new());
        let mut near_buf = Vec::with_capacity(PARENTS_COUNT);

        let height = {
            let mut cye = lattice_hash.axis_extents().y;
            if cye > 9999 {
                cye = 10;
            }
            cye as f32 * lattice_hash.resolution.get()
        };
        const MASS_BASE: f32 = 100.0;
        let mass_curve = |y: f32| (-(y + 0.1).ln() + 1f32) * MASS_BASE;

        self.uninitialised.iter_mut().for_each(|frag| {
            let fragment_world = frag.position;
            let fragment_mesh = frag.mesh_id;
            let fragment_cell = lattice_hash.cell_at(fragment_world);

            if let Err(rem) = lattice_hash.nearest_cells(
                fragment_cell,
                PARENTS_COUNT as u32,
                Self::VOXEL_NEIGHBOR_QUERY_RADIUS,
                &mut near_buf,
                false,
            ) {
                tracing::event!(
                    name: "fragment.bind_lattice.near_query.miss",
                    tracing::Level::ERROR,
                    "Query for nearby nodes to {fragment_cell:?}: miss {rem} nodes within range.",
                )
            }

            let near_count = near_buf.len().min(PARENTS_COUNT);
            let (parents, weights) = {
                let mut parents = [IndirectIndex::default(); PARENTS_COUNT];
                let mut weights = [0f32; PARENTS_COUNT];

                near_buf
                    .drain(..)
                    .take(near_count)
                    .zip(&mut parents.iter_mut().zip(&mut weights))
                    .for_each(|(cell, (id, weight))| {
                        *id = lattice_hash
                            .get(cell)
                            .copied()
                            .expect("lattice hash neighbors are populated");
                        let point = lattice.current_pos(*id);
                        let ds = fragment_world.distance_squared(point);
                        *weight = 1.0 / (ds + f32::EPSILON);
                    });

                let w_t = weights.iter().fold(0f32, |t, &v| t + v);
                weights.iter_mut().for_each(|v| *v /= w_t);

                (parents, weights)
            };

            let position = glam::vec4(fragment_world.x, fragment_world.y, fragment_world.z, 1.0);

            let yt = position.y / height;
            let mass_contrib = mass_curve(yt);

            let handle = self.data.insert((
                parents,
                weights,
                IndirectIndex::default(),
                position,
                position.xyz(),
                glam::Quat::IDENTITY,
                mass_contrib,
                // 100f32,
                1.0, // todo: debris rigid body
                1.0, // todo: damage and integrity
                fragment_mesh,
                glam::Vec3::ZERO,
                Sphere::default(),
            ));
            frag.stage = UninitFragmentStage::Unfinished { indirect: handle };

            for node in parents {
                self.node_map[node.as_index()].push(handle);
            }
        });
    }

    /// Create new uninitialised fragments from a `voxels` describing
    /// their positions in space.
    ///
    /// The given voxel `grid` should be in
    /// [`absolute-space`](VoxelGrid::to_abs_space).
    ///
    /// The `voxels` [`VoxelGrid`] is expected to have been built previously
    /// with [`VoxelGrid::build`].
    pub fn generate<'vox, F: VoxelFn>(
        &mut self,
        origin: glam::Vec3,
        grid: &mut VoxelGridBuf<'vox, F>,
        mesh_mapping: &FxSpatialHash<ethel::mesh::Id>,
    ) {
        let offset = {
            let opt = grid.options();
            let size = glam::vec3(opt.width, opt.height, opt.depth);
            (opt.cell_size - size) * 0.5
        };
        for &cell in grid.voxels().cells() {
            let point = grid.point_at_or_approx(cell) + origin + offset;

            // temporary: always force the only existing 3x3x3 mesh group
            let cell = Cell {
                x: cell.x % 3,
                y: cell.y % 3,
                z: cell.z % 3,
            };

            if let Some(&mesh_id) = mesh_mapping.get(cell) {
                self.uninitialised.push(UninitFragment::new(point, mesh_id));
            }
        }
    }
}
