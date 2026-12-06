use ethel::{
    FxLsSpatialHash, Table,
    state::data::{Column, IndirectIndex},
};
use janus::context::DeltaTime;
use physics::{
    force::{ForceTarget, ForcesRegistry},
    xpbd::{Constraints, HasConstraints, HasNodes, Nodes, RawXpbdLattice, XpbdSolver},
};
use rustc_hash::FxHashMap;

use crate::simulation::fragment::FragmentTable;

#[derive(Clone, Copy, Debug, Default, Table)]
pub struct LatticeNode {
    pub predicted_pos: glam::Vec3,
    pub current_pos: glam::Vec3,

    pub mass: f32,
    pub inv_mass: f32,
    pub forces: glam::Vec3,
    pub velocity: glam::Vec3,

    pub constraint_count: u32,
}
impl HasNodes for LatticeNodeTable {
    fn nodes(&mut self) -> Nodes<'_> {
        Nodes {
            proj_pos: &mut self.predicted_pos,
            live_pos: &mut self.current_pos,
            inv_masses: &self.inv_mass,
            forces: &mut self.forces,
            velocities: &mut self.velocity,
            handles: &self.handles,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, Table)]
pub struct LatticeConstraint {
    pub relation: [IndirectIndex; 2],

    pub compliance: f32,
    pub rest_length: f32,
    pub lambda: f32,

    pub stable_state: f32,
    pub effective_mass: f32,
    pub integrity: f32,
}
impl HasConstraints for LatticeConstraintTable {
    fn constraints(&mut self) -> Constraints<'_> {
        Constraints {
            relations: &self.relation,
            compliances: &self.compliance,
            rest_lengths: &self.rest_length,
            effective_masses: &self.effective_mass,
            integrities: &self.integrity,
            lambdas: &mut self.lambda,
            handles: &self.handles,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct DamagedNode {
    pub id: IndirectIndex,
    pub constraints_left: u32,
}

#[derive(Debug, Default)]
pub struct LatticeSystem {
    // temporary mapping for lattice import
    node_id_buffer: Vec<IndirectIndex>,

    pub nodes: LatticeNodeTable,
    pub links: LatticeConstraintTable,
    pub solver: XpbdSolver,

    pub hashed: FxLsSpatialHash<IndirectIndex>,

    /// transient frame data for damaged nodes that lost
    /// any constraint
    damaged_nodes_data: Vec<DamagedNode>,
    // transient frame data for damaged nodes, also holds
    // the index into damages_nodes_data and tracks constraints
    // count for the node
    damaged_nodes_hash: FxHashMap<IndirectIndex, u32>,
}
impl LatticeSystem {
    pub fn new(solver: XpbdSolver) -> Self {
        Self {
            solver,
            ..Default::default()
        }
    }

    #[allow(unused)]
    pub fn with_capacity(solver: XpbdSolver, capacity: usize) -> Self {
        Self {
            solver,
            nodes: LatticeNodeTable::with_capacity(capacity),
            links: LatticeConstraintTable::with_capacity(capacity),
            ..Default::default()
        }
    }

    /// Returns a slice of disabled node IDs during this frame.
    ///
    /// No duplicates are present. All entries are unique for **this** frame.
    ///
    /// Requires a prior call to [`Self::register_dead_nodes`] during the
    /// same frame.
    pub fn unique_damaged_nodes_frame(&self) -> &[DamagedNode] {
        &self.damaged_nodes_data
    }

    pub fn clear_damage_buffers(&mut self) {
        self.damaged_nodes_data.clear();
        self.damaged_nodes_hash.clear();
    }

    fn register_node_damage(
        vec: &mut Vec<DamagedNode>,
        hash: &mut FxHashMap<IndirectIndex, u32>,
        id: IndirectIndex,
        constraints_count: u32,
    ) {
        let i = *hash.entry(id).or_insert_with(|| {
            let i = vec.len();
            vec.push(DamagedNode {
                id,
                constraints_left: 0,
            });
            i as u32
        });
        vec[i as usize].constraints_left = constraints_count;
    }

    pub fn register_dead_nodes(&mut self) {
        for id in self.solver.broken_links() {
            if let Some(index) = self.links().try_solve(*id) {
                let [node_a, node_b] = *unsafe {
                    self.links()
                        .relation_slice()
                        .get_unchecked(index.as_index())
                };

                let (n_a, n_b) = {
                    let da = self.nodes.solve(node_a);
                    let db = self.nodes.solve(node_b);

                    let n_a = &mut self.nodes.constraint_count[da.as_index()];
                    *n_a -= 1;
                    let n_a = *n_a;
                    let n_b = &mut self.nodes.constraint_count[db.as_index()];
                    *n_b -= 1;
                    let n_b = *n_b;

                    (n_a, n_b)
                };

                let vec = &mut self.damaged_nodes_data;
                let hash = &mut self.damaged_nodes_hash;
                Self::register_node_damage(vec, hash, node_a, n_a);
                Self::register_node_damage(vec, hash, node_b, n_b);
            }
        }
    }

    pub fn pull_integrity_mass(&mut self, fragments: &FragmentTable) {
        self.nodes.mass.fill(0.0);

        let parents = &fragments.parents;
        let weights = &fragments.parents_weights;
        let integrity = &fragments.integrity;
        let mass_coeff = &fragments.health_coeff;

        for ((ids, weights), (hp, coeff)) in parents
            .iter()
            .zip(weights)
            .zip(integrity.iter().zip(mass_coeff))
            .skip(1)
        {
            let hp_mass_coeff = hp * coeff;
            for (id, w) in ids.iter().zip(weights) {
                if id.as_int() == 0 {
                    continue;
                }

                if let Some(index) = self.nodes.try_solve(*id) {
                    let weighted_mass = w * hp_mass_coeff;
                    self.nodes.mass[index.as_index()] += weighted_mass;
                }
            }
        }

        let handles = &self.nodes.handles;
        let phys_masses = &self.nodes.mass;
        let constraints_count = &self.nodes.constraint_count;
        let inv_masses = &mut self.nodes.inv_mass;

        phys_masses
            .iter()
            .zip(inv_masses.iter_mut())
            .zip(handles)
            .zip(constraints_count)
            .skip(1)
            .for_each(|(((m, m_inv), &id), &c_count)| {
                // this is an anchor node that must not have mass
                if *m_inv == 0.0 {
                    return;
                }

                if *m < f32::EPSILON {
                    let vec = &mut self.damaged_nodes_data;
                    let hash = &mut self.damaged_nodes_hash;
                    Self::register_node_damage(vec, hash, id, c_count);
                    return;
                }
                *m_inv = 1.0 / *m
            });
    }

    pub fn sync_constraint_attributes(&mut self) {
        let node_inv_masses = &self.nodes.inv_mass;
        let node_masses = &self.nodes.mass;

        let nodes = &self.links.relation;
        let eff_masses = &mut self.links.effective_mass;
        let integrities = &mut self.links.integrity;
        let stables = &mut self.links.stable_state;

        for ([a, b], ((eff_mass, integrity), stable)) in nodes
            .iter()
            .zip(eff_masses.iter_mut().zip(integrities).zip(stables))
            .skip(1)
        {
            let i_a = self.nodes.solve(*a);
            let i_b = self.nodes.solve(*b);
            let m_a = node_inv_masses[i_a.as_index()];
            let m_b = node_inv_masses[i_b.as_index()];
            let pm_a = node_masses[i_a.as_index()];
            let pm_b = node_masses[i_b.as_index()];

            *eff_mass = m_a + m_b;

            let res = (pm_a + pm_b) * 0.5;
            if *stable == 0.0 {
                *stable = res;
                *integrity = 1.0;
            } else {
                *integrity = res / *stable;
            }
        }
    }

    pub fn update(&mut self, delta: DeltaTime) {
        self.solver.set_step_time(delta);
        self.solver.step(&mut self.nodes, &mut self.links);
    }

    /// Break a `constraint` by its handle.
    pub fn break_constraint(&mut self, constraint: IndirectIndex) {
        if self.links.try_solve(constraint).is_some() {
            self.solver.break_link(constraint);
        }
    }

    pub fn apply_impulse(&mut self, index: IndirectIndex, impulse: glam::Vec3) {
        if let Some(node) = self.nodes.try_solve(index) {
            let mass = *unsafe { self.nodes.mass_slice().get_unchecked(node.as_index()) };
            let out_vel = unsafe {
                self.nodes
                    .velocity_mut_slice()
                    .get_unchecked_mut(node.as_index())
            };
            *out_vel += impulse * mass;
        }
    }

    pub fn apply_impulse_multi(&mut self, indices: &[IndirectIndex], impulse: glam::Vec3) {
        for &index in indices {
            self.apply_impulse(index, impulse);
        }
    }

    pub fn apply_impulse_batched(&mut self, impulse: glam::Vec3) {
        let mass = &self.nodes.mass;
        let velocity = &mut self.nodes.velocity;
        for (vel, &w) in velocity.iter_mut().zip(mass).skip(1) {
            *vel += impulse * w;
        }
    }

    #[inline]
    pub fn apply_forces(&mut self, index: IndirectIndex, force: glam::Vec3) {
        if let Some(node) = self.nodes.try_solve(index) {
            let mass = *unsafe { self.nodes.mass_slice().get_unchecked(node.as_index()) };
            let f = unsafe {
                self.nodes
                    .forces_mut_slice()
                    .get_unchecked_mut(node.as_index())
            };
            *f += force * mass;
        }
    }

    #[inline]
    pub fn apply_forces_multi(&mut self, indices: &[IndirectIndex], force: glam::Vec3) {
        for &index in indices {
            self.apply_forces(index, force);
        }
    }

    #[inline]
    pub fn apply_forces_batched(&mut self, force: glam::Vec3) {
        let (_, _, m, _, f, _, _) = self.nodes_mut().split_mut();
        for (f, m) in f.join(m) {
            *f += force * *m;
        }
    }

    pub fn integrate_global_forces(&mut self, forces: &ForcesRegistry) {
        forces
            .targets_body()
            .iter()
            .for_each(|&ForceTarget { force, entity }| {
                if let Some(fdid) = forces.forces_column().try_solve(force)
                    && let Some(edid) = self.nodes.try_solve(entity)
                {
                    let force = forces.forces()[fdid.as_index()].get();
                    let out_forces = &mut self.nodes.forces[edid.as_index()];
                    let mass = self.nodes.inv_mass[edid.as_index()];
                    *out_forces += force * mass;
                }
            });
    }

    #[inline]
    pub const fn nodes(&self) -> &LatticeNodeTable {
        &self.nodes
    }

    #[inline]
    pub const fn links(&self) -> &LatticeConstraintTable {
        &self.links
    }

    #[inline]
    pub const fn nodes_mut(&mut self) -> &mut LatticeNodeTable {
        &mut self.nodes
    }

    #[inline]
    #[allow(unused)]
    pub const fn links_mut(&mut self) -> &mut LatticeConstraintTable {
        &mut self.links
    }

    #[inline]
    #[allow(unused)]
    pub const fn nodes_links_mut(
        &mut self,
    ) -> (&mut LatticeNodeTable, &mut LatticeConstraintTable) {
        (&mut self.nodes, &mut self.links)
    }

    /// See [`physics::xpbd::XpbdSolver::broken_links`].
    #[inline]
    #[allow(unused)]
    pub fn frame_broken_links(&self) -> &[IndirectIndex] {
        self.solver.broken_links()
    }

    /// See [`physics::xpbd::XpbdSolver::degenerate_nodes`].
    #[inline]
    #[allow(unused)]
    pub fn frame_degenerate_nodes(&self) -> &[IndirectIndex] {
        self.solver.degenerate_nodes()
    }

    #[inline]
    pub fn import_lattice(&mut self, lattice: RawXpbdLattice) {
        let node_count = lattice.nodes.len();
        let cd = node_count.saturating_sub(self.node_id_buffer.capacity());
        if cd > 0 {
            self.node_id_buffer.reserve(cd);
        }

        lattice.nodes.iter().for_each(|(&pos, (&mass, &inv_mass))| {
            let handle = self.nodes.insert((
                pos,
                pos,
                mass,
                inv_mass,
                glam::Vec3::ZERO,
                glam::Vec3::ZERO,
                0,
            ));
            self.node_id_buffer.push(handle);
        });
        lattice
            .constraints
            .iter()
            .for_each(|(&[a, b], (&compliance, &rest_length))| {
                let a = self.node_id_buffer[a as usize];
                let b = self.node_id_buffer[b as usize];

                let da = self.nodes.solve(a);
                let db = self.nodes.solve(b);
                self.nodes.constraint_count[da.as_index()] += 1;
                self.nodes.constraint_count[db.as_index()] += 1;

                self.links
                    .insert(([a, b], compliance, rest_length, 0f32, 0f32, 0f32, 0f32));
            });

        self.node_id_buffer.clear();
    }
}
