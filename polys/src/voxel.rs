use std::fmt::Debug;
#[cfg(feature = "rayon")]
use std::sync::LazyLock;

use ethel::{Cell, FxSpatialHash, SpatialHash, SpatialResolution};
#[cfg(feature = "rayon")]
use janus::jobs::buffered::BufferedRoutine;
use rayon::iter::ParallelIterator;

use crate::{Line, Plane, Poly, Quad, Triangle};

pub const fn grid(
    width: f32,
    height: f32,
    depth: f32,
    cell_size: f32,
    anchor: GridAnchor,
) -> GridSpace {
    GridSpace::new(width, height, depth, anchor, cell_size)
}

pub fn voxels<T: Clone + Copy + Debug>(grid_size: glam::Vec3, detail: f32) -> VoxelMap<T> {
    VoxelMap::<T>::with_size(grid_size, detail)
}

pub fn voxels_at_anchor<T: Clone + Copy + Debug>(
    grid_size: glam::Vec3,
    detail: f32,
    anchor: impl Into<GridAnchor>,
) -> VoxelMap<T> {
    VoxelMap::<T>::with_size_and_anchor(grid_size, detail, anchor.into())
}

#[derive(Clone, Copy, Debug, Default, PartialEq, PartialOrd)]
pub enum GridAnchor {
    #[default]
    Center,
    AabbMin,
    AabbMax,
    /// An offset of `0,0,0` would equal to [`GridAnchor::Center`]
    Offset(f32, f32, f32),
}
impl From<glam::Vec3> for GridAnchor {
    fn from(glam::Vec3 { x, y, z }: glam::Vec3) -> Self {
        Self::Offset(x, y, z)
    }
}
impl From<(f32, f32, f32)> for GridAnchor {
    fn from((x, y, z): (f32, f32, f32)) -> Self {
        Self::Offset(x, y, z)
    }
}
impl From<[f32; 3]> for GridAnchor {
    fn from([x, y, z]: [f32; 3]) -> Self {
        Self::Offset(x, y, z)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
pub struct GridSpace {
    pub width: f32,
    pub height: f32,
    pub depth: f32,
    pub anchor: GridAnchor,
    pub cell_size: f32,
}
impl Default for GridSpace {
    fn default() -> Self {
        Self::new(1f32, 1f32, 1f32, GridAnchor::default(), 1f32)
    }
}
impl GridSpace {
    pub const fn new(
        width: f32,
        height: f32,
        depth: f32,
        anchor: GridAnchor,
        cell_size: f32,
    ) -> Self {
        Self {
            width,
            height,
            depth,
            anchor,
            cell_size,
        }
    }

    pub const fn with_width(self, width: f32) -> Self {
        Self { width, ..self }
    }

    pub const fn with_height(self, height: f32) -> Self {
        Self { height, ..self }
    }

    pub const fn with_depth(self, depth: f32) -> Self {
        Self { depth, ..self }
    }

    pub const fn with_anchor(self, anchor: GridAnchor) -> Self {
        Self { anchor, ..self }
    }

    pub const fn with_cell_size(self, cell_size: f32) -> Self {
        Self { cell_size, ..self }
    }

    pub const fn resolution(&self) -> SpatialResolution {
        SpatialResolution::new(self.cell_size)
    }

    pub const fn cell_count_per_axis(&self) -> Cell {
        self.cell_at_impl(glam::vec3(self.width, self.height, self.depth))
    }

    pub const fn world_grid_center(&self) -> glam::Vec3 {
        match self.anchor {
            GridAnchor::Center => glam::Vec3::ZERO,
            GridAnchor::AabbMin => {
                glam::vec3(self.width * 0.5, self.height * 0.5, self.depth * 0.5)
            }
            GridAnchor::AabbMax => {
                glam::vec3(self.width * -0.5, self.height * -0.5, self.depth * -0.5)
            }
            GridAnchor::Offset(x, y, z) => glam::vec3(-x, -y, -z),
        }
    }

    pub const fn translate_anchor(&mut self, translation: glam::Vec3) {
        let current = self.world_grid_center();
        self.anchor = GridAnchor::Offset(
            current.x + translation.x,
            current.y + translation.y,
            current.z + translation.z,
        );
    }

    /// Returns the `(min, max)` points of an AABB.
    pub const fn as_aabb(&self) -> (glam::Vec3, glam::Vec3) {
        match self.anchor {
            GridAnchor::Center => (
                glam::vec3(self.width * -0.5, self.height * -0.5, self.depth * -0.5),
                glam::vec3(self.width * 0.5, self.height * 0.5, self.depth * 0.5),
            ),
            GridAnchor::AabbMin => (
                glam::Vec3::ZERO,
                glam::vec3(self.width, self.height, self.depth),
            ),
            GridAnchor::AabbMax => (
                glam::vec3(-self.width, -self.height, -self.depth),
                glam::Vec3::ZERO,
            ),
            GridAnchor::Offset(x, y, z) => (
                glam::vec3(
                    self.width * -0.5 + x,
                    self.height * -0.5 + y,
                    self.depth * -0.5 + z,
                ),
                glam::vec3(
                    self.width * 0.5 + x,
                    self.height * 0.5 + y,
                    self.depth * 0.5 + z,
                ),
            ),
        }
    }

    pub const fn cell_grid_center(&self) -> Cell {
        self.cell_at(self.world_grid_center())
    }

    pub const fn cell_center(&self, cell: Cell) -> glam::Vec3 {
        if cell.x == 0 && cell.y == 0 && cell.z == 0 {
            glam::Vec3::ZERO
        } else {
            let h = self.cell_size * 0.5;
            glam::vec3(
                cell.x as f32 * self.cell_size + h,
                cell.y as f32 * self.cell_size + h,
                cell.z as f32 * self.cell_size + h,
            )
        }
    }

    const fn cell_at_impl(&self, point: glam::Vec3) -> Cell {
        let h = self.cell_size * 0.5;
        let center = self.world_grid_center();
        Cell {
            x: ((point.x + h * point.x.signum() - center.x) / self.cell_size) as i32,
            y: ((point.y + h * point.y.signum() - center.y) / self.cell_size) as i32,
            z: ((point.z + h * point.z.signum() - center.z) / self.cell_size) as i32,
        }
    }

    pub const fn cell_at_wrapped(&self, point: glam::Vec3) -> Cell {
        let u = point.x / self.width;
        let v = point.y / self.height;
        let w = point.z / self.depth;
        let x = point.x - u * self.width;
        let y = point.y - v * self.height;
        let z = point.z - w * self.depth;
        self.cell_at_impl(glam::vec3(x, y, z))
    }

    /// Will panic if `point` is not within the bounds of the grid
    pub const fn cell_at(&self, point: glam::Vec3) -> Cell {
        self.cell_at_checked(point)
            .expect("point is not within bounds")
    }

    /// Will return `None` if `point` is not within the bounds of the grid
    pub const fn cell_at_checked(&self, point: glam::Vec3) -> Option<Cell> {
        let (min, max) = self.as_aabb();
        if point.x >= min.x
            && point.x <= max.x
            && point.y >= min.y
            && point.y <= max.y
            && point.z >= min.z
            && point.z <= max.x
        {
            Some(self.cell_at_impl(point))
        } else {
            None
        }
    }
}

pub trait ToCell {
    fn to_cell(self, space: GridSpace) -> Cell
    where
        Self: Sized,
    {
        self.try_to_cell(space).expect("failed grid conversion")
    }

    fn try_to_cell(self, space: GridSpace) -> Option<Cell>;
}
impl ToCell for glam::Vec3 {
    fn try_to_cell(self, space: GridSpace) -> Option<Cell> {
        space.cell_at_checked(self)
    }
}
impl ToCell for Cell {
    fn try_to_cell(self, _: GridSpace) -> Option<Cell> {
        Some(self)
    }
}

#[derive(Clone, Debug, Default)]
pub struct VoxelMap<T: Clone + Copy + Debug> {
    bounds: GridSpace,
    hash: FxSpatialHash<T>,
}
impl<T: Clone + Copy + Debug> VoxelMap<T> {
    pub fn new(dims: glam::Vec3) -> Self {
        Self::with_size(dims, 1.0)
    }

    pub fn with_size(dims: glam::Vec3, cell_size: f32) -> Self {
        Self::with_size_and_anchor(dims, cell_size, GridAnchor::Center)
    }

    pub fn with_anchor(dims: glam::Vec3, anchor: GridAnchor) -> Self {
        Self::with_size_and_anchor(dims, 1.0, anchor)
    }

    pub fn with_size_and_anchor(dims: glam::Vec3, cell_size: f32, anchor: GridAnchor) -> Self {
        Self::from_bounds(GridSpace::new(dims.x, dims.y, dims.z, anchor, cell_size))
    }

    pub fn from_bounds(bounds: GridSpace) -> Self {
        Self {
            bounds,
            hash: FxSpatialHash::new(bounds.resolution()),
        }
    }

    pub fn transform<S: Clone + Copy + Debug, F: FnMut(Cell, T) -> S>(
        mut self,
        mut transform: F,
    ) -> VoxelMap<S> {
        let mut voxels = VoxelMap {
            bounds: self.bounds,
            hash: FxSpatialHash::with_capacity(self.resolution, self.len()),
        };
        self.inner_map_mut().drain().for_each(|(cell, data)| {
            voxels.put(cell, transform(cell, data));
        });
        voxels
    }

    /// Add an element to the voxel grid
    ///
    /// # Panics
    /// If `cell` is not within the bounds of this voxel grid
    pub fn put(&mut self, cell: impl ToCell, data: T) {
        let cell = cell.to_cell(self.bounds);
        self.hash.put(cell, data);
    }

    pub fn get(&self, cell: impl ToCell) -> Option<&T> {
        self.hash.get(cell.to_cell(self.bounds))
    }

    pub fn get_mut(&mut self, cell: impl ToCell) -> Option<&mut T> {
        self.hash.get_mut(cell.to_cell(self.bounds))
    }

    pub fn update_entry(&mut self, cell: impl ToCell, op: impl FnOnce(&mut T)) {
        if let Some(entry) = self.get_mut(cell) {
            op(entry)
        }
    }

    pub fn clear(&mut self) {
        self.hash.clear();
    }

    pub fn translate(&mut self, translation: glam::Vec3) {
        self.bounds.translate_anchor(translation);
        let translate_cells = self.bounds.resolution().encode_point(translation);
        if translate_cells == Cell::ZERO {
            return;
        }
        let map = self.hash_mut().inner_map_mut();
        let mut to_move = Vec::with_capacity(map.len());
        map.drain().for_each(|(cell, data)| {
            let translated = cell + translate_cells;
            to_move.push((translated, data));
        });
        to_move.drain(..).for_each(|(cell, data)| {
            map.insert(cell, data);
        });
    }

    pub fn iter(&self) -> impl Iterator<Item = (Cell, &T)> {
        self.hash.cells().copied().zip(self.hash.elements())
    }

    pub fn iter_mut(&mut self) -> impl Iterator<Item = (Cell, &mut T)> {
        self.hash.inner_map_mut().iter_mut().map(|(&k, v)| (k, v))
    }

    pub fn iter_cells(&self) -> impl Iterator<Item = Cell> {
        self.hash.cells().copied()
    }

    pub const fn bounds(&self) -> GridSpace {
        self.bounds
    }

    pub const fn hash(&self) -> &FxSpatialHash<T> {
        &self.hash
    }

    pub const fn hash_mut(&mut self) -> &mut FxSpatialHash<T> {
        &mut self.hash
    }
}
impl<T: Clone + Copy + Debug> std::ops::DerefMut for VoxelMap<T> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.hash
    }
}
impl<T: Clone + Copy + Debug> std::ops::Deref for VoxelMap<T> {
    type Target = FxSpatialHash<T>;

    fn deref(&self) -> &Self::Target {
        &self.hash
    }
}

pub const BOUNDED_MAX_PER_AXIS: usize = 2usize.pow(FVoxel::BITS_COORD_EACH);
pub const BOUNDED_MAX_TOTAL: usize = BOUNDED_MAX_PER_AXIS.pow(3);

pub const BOUNDED_MAX_PILES_PER_AXIS: usize = BOUNDED_MAX_PER_AXIS / 8;
pub const BOUNDED_MAX_PILES_TOTAL: usize = BOUNDED_MAX_TOTAL / 8;

/// Compact voxel representation in a 32 bits integer, for full scale.
///
/// Layout (from LSB to MSB):
/// - `11 bits` for x coordinate
/// - `11 bits` for y coordinate
/// - `11 bits` for z coordinate
/// - `1  bit ` unused
///
/// Each coordinate
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct FVoxel(u32);
impl FVoxel {
    pub const BITS_COORD_EACH: u32 = 11;
    pub const SHIFT_COORD_X: u32 = 0;
    pub const SHIFT_COORD_Y: u32 = Self::BITS_COORD_EACH;
    pub const SHIFT_COORD_Z: u32 = Self::BITS_COORD_EACH * 2;
    /// mask for the [`BITS_COORD_EACH`] amount of least significant bits.
    pub const MASK_COORD_LS: u32 = 0b11111111111;

    const COORD_RANGE: u32 = 2u32.pow(Self::BITS_COORD_EACH);

    pub const fn try_new(x: u32, y: u32, z: u32) -> Option<Self> {
        if x < Self::COORD_RANGE && y < Self::COORD_RANGE && z < Self::COORD_RANGE {
            Some(Self(
                (x << Self::SHIFT_COORD_X)
                    | (y << Self::SHIFT_COORD_Y)
                    | (z << Self::SHIFT_COORD_Z),
            ))
        } else {
            None
        }
    }

    pub const fn new(x: u32, y: u32, z: u32) -> Self {
        Self::try_new(x, y, z).expect("voxel coordinate(s) out of range")
    }

    pub const fn x(self) -> u16 {
        (self.0 >> Self::SHIFT_COORD_X & Self::MASK_COORD_LS) as u16
    }

    pub const fn y(self) -> u16 {
        (self.0 >> Self::SHIFT_COORD_Y & Self::MASK_COORD_LS) as u16
    }

    pub const fn z(self) -> u16 {
        (self.0 >> Self::SHIFT_COORD_Z & Self::MASK_COORD_LS) as u16
    }
}
impl From<Cell> for FVoxel {
    fn from(value: Cell) -> Self {
        Self::new(value.x as u32, value.y as u32, value.z as u32)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct IndexedVoxelCluster {
    index: u16,
    cluster: VoxelCluster,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct VoxelIndex {
    cluster_index: u16,
    quadrant: VoxelClusterQuadrant,
}
impl Default for VoxelIndex {
    fn default() -> Self {
        Self {
            cluster_index: 0,
            quadrant: VoxelClusterQuadrant::LowerLeftFront,
        }
    }
}
impl VoxelIndex {
    pub fn try_from_point(point: glam::Vec3, grid: GridSpace) -> Option<Self> {
        grid.cell_at_checked(point).map(Self::from_cell)
    }

    /// Will panic if `point` is not within `grid`
    pub const fn from_point(point: glam::Vec3, grid: GridSpace) -> Self {
        Self::from_cell(grid.cell_at(point))
    }

    pub const fn from_cell(cell: Cell) -> Self {
        let coords = [
            (cell.x % 2) as u32,
            (cell.y % 2) as u32,
            (cell.z % 2) as u32,
        ];
        VoxelIndex {
            cluster_index: VoxelBuffer::cluster_index_at(cell),
            quadrant: VoxelClusterQuadrant::from_coords(coords),
        }
    }

    pub const fn as_cell(self) -> Cell {
        let per_axis = VoxelBuffer::CLUSTERS_PER_AXIS;
        let cx = self.cluster_index % per_axis;
        let cy = (self.cluster_index / per_axis) % per_axis;
        let cz = self.cluster_index / (per_axis * per_axis);
        let voxel_offset = self.quadrant.as_cell();
        Cell::new(
            cx as i32 * 2 + voxel_offset.x,
            cy as i32 * 2 + voxel_offset.y,
            cz as i32 * 2 + voxel_offset.z,
        )
    }
}

pub type OctClusterPath = [VoxelClusterQuadrant; VoxelTree::SUBS];
pub type OctVoxelPath = [VoxelClusterQuadrant; VoxelTree::levels()];

/// Full scale voxel buffer, at 32x32x32 clusters (64x64x64 voxels).
#[derive(Clone, Debug)]
pub struct VoxelBuffer(Box<[VoxelCluster]>);
impl VoxelBuffer {
    pub const CLUSTERS_PER_AXIS: u16 = 32;
    pub const CLUSTERS_TOTAL: u16 = Self::CLUSTERS_PER_AXIS.pow(3);

    pub fn new() -> Self {
        Self(unsafe { Box::new_zeroed_slice(Self::CLUSTERS_TOTAL as usize).assume_init() })
    }

    pub const fn grid() -> GridSpace {
        const AXIS_SIZE: f32 = VoxelBuffer::CLUSTERS_PER_AXIS as f32;
        GridSpace::new(AXIS_SIZE, AXIS_SIZE, AXIS_SIZE, GridAnchor::Center, 1.0)
    }

    pub const fn cluster_index_at(cell: Cell) -> u16 {
        let (x, y, z) = (
            (cell.x / 2) as u16,
            (cell.y / 2) as u16,
            (cell.z / 2) as u16,
        );
        let per_axis = Self::CLUSTERS_PER_AXIS;
        x + y * per_axis + z * per_axis * per_axis
    }

    pub const fn cell_at(index: VoxelIndex) -> Cell {
        VoxelIndex::as_cell(index)
    }

    pub const fn voxel_index(cell: Cell) -> VoxelIndex {
        VoxelIndex::from_cell(cell)
    }

    pub fn try_add(&mut self, voxel: VoxelIndex) -> Result<(), ()> {
        if let Some(cluster) = self.0.get_mut(voxel.cluster_index as usize) {
            cluster.add(voxel.quadrant);
            Ok(())
        } else {
            Err(())
        }
    }

    pub fn add(&mut self, voxel: VoxelIndex) {
        self.try_add(voxel)
            .expect("voxel cell is out of bounds of stage ([0; 31] for each axis)")
    }

    pub fn try_get(&self, voxel: VoxelIndex) -> Option<bool> {
        self.get_cluster(voxel)
            .map(|cluster| cluster.has(voxel.quadrant))
    }

    pub fn get(&self, voxel: VoxelIndex) -> bool {
        self.try_get(voxel)
            .expect("voxel cell is out of bounds of stage ([0; 31] for each axis)")
    }

    pub fn get_cluster(&self, voxel: VoxelIndex) -> Option<&VoxelCluster> {
        self.0.get(voxel.cluster_index as usize)
    }

    pub fn get_cluster_mut(&mut self, voxel: VoxelIndex) -> Option<&mut VoxelCluster> {
        self.0.get_mut(voxel.cluster_index as usize)
    }

    pub fn cluster(&self, voxel: VoxelIndex) -> &VoxelCluster {
        self.get_cluster(voxel)
            .expect("voxel cluster index is out of bounds ([0; 31] for each axis)")
    }

    pub fn cluster_mut(&mut self, voxel: VoxelIndex) -> &mut VoxelCluster {
        self.get_cluster_mut(voxel)
            .expect("voxel cluster index is out of bounds ([0; 31] for each axis)")
    }

    pub const fn voxeliser(&'_ mut self) -> Voxeliser<'_> {
        Voxeliser::new(self)
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Aabb(pub glam::Vec3, pub glam::Vec3);
impl Aabb {
    pub const fn new() -> Self {
        Self(glam::Vec3::ZERO, glam::Vec3::ZERO)
    }

    pub const fn translate(self, translation: glam::Vec3) -> Self {
        Self(
            glam::vec3(
                self.0.x + translation.x,
                self.0.y + translation.y,
                self.0.z + translation.z,
            ),
            glam::vec3(
                self.1.x + translation.x,
                self.1.y + translation.y,
                self.1.z + translation.z,
            ),
        )
    }

    pub const fn of_quadrant(quadrant: VoxelClusterQuadrant, center: glam::Vec3) -> Self {
        const EDGE: f32 = VoxelBuffer::CLUSTERS_PER_AXIS as f32;
        const HALF_EDGE: f32 = EDGE * 0.5;
        match quadrant {
            VoxelClusterQuadrant::LowerLeftFront => Self(
                glam::vec3(
                    center.x - HALF_EDGE,
                    center.y - HALF_EDGE,
                    center.z - HALF_EDGE,
                ),
                center,
            ),
            VoxelClusterQuadrant::LowerRightFront => Self(
                glam::vec3(center.x, center.y - HALF_EDGE, center.z - HALF_EDGE),
                glam::vec3(center.x + HALF_EDGE, center.y, center.z),
            ),
            VoxelClusterQuadrant::UpperLeftFront => Self(
                glam::vec3(center.x - HALF_EDGE, center.y, center.z - HALF_EDGE),
                glam::vec3(center.x, center.y + HALF_EDGE, center.z),
            ),
            VoxelClusterQuadrant::UpperRightFront => Self(
                glam::vec3(center.x, center.y, center.z - HALF_EDGE),
                glam::vec3(center.x + HALF_EDGE, center.y + HALF_EDGE, center.z),
            ),
            VoxelClusterQuadrant::LowerLeftBack => Self(
                glam::vec3(center.x - HALF_EDGE, center.y - HALF_EDGE, center.z),
                glam::vec3(center.x, center.y, center.z + HALF_EDGE),
            ),
            VoxelClusterQuadrant::LowerRightBack => Self(
                glam::vec3(center.x, center.y - HALF_EDGE, center.z),
                glam::vec3(center.x + HALF_EDGE, center.y, center.z + HALF_EDGE),
            ),
            VoxelClusterQuadrant::UpperLeftBack => Self(
                glam::vec3(center.x - HALF_EDGE, center.y, center.z),
                glam::vec3(center.x, center.y + HALF_EDGE, center.z + HALF_EDGE),
            ),
            VoxelClusterQuadrant::UpperRightBack => Self(
                center,
                glam::vec3(
                    center.x + HALF_EDGE,
                    center.y + HALF_EDGE,
                    center.z + HALF_EDGE,
                ),
            ),
        }
    }

    /// Returns the 8 quadrants of the AABB.
    ///
    /// In the specified order:
    /// 1. [`Quadrant::LowerLeftFront`]
    /// 2. [`Quadrant::LowerRightFront`]
    /// 3. [`Quadrant::UpperLeftFront`]
    /// 4. [`Quadrant::UpperRightFront`]
    /// 5. [`Quadrant::LowerLeftBack`]
    /// 6. [`Quadrant::LowerRightBack`]
    /// 7. [`Quadrant::UpperLeftBack`]
    /// 8. [`Quadrant::UpperRightBack`]
    pub const fn children(&self) -> [Self; 8] {
        let glam::Vec3 {
            x: x0,
            y: y0,
            z: z0,
        } = self.0;
        let glam::Vec3 {
            x: x2,
            y: y2,
            z: z2,
        } = self.1;
        let (x1, y1, z1) = (
            (x2 - x0) * 0.5 + x0,
            (y2 - y0) * 0.5 + y0,
            (z2 - z0) * 0.5 + z0,
        );

        let p000 = self.0;
        let p222 = self.1;
        let p100 = glam::vec3(x1, y0, z0);
        let p110 = glam::vec3(x1, y1, z0);
        let p101 = glam::vec3(x1, y0, z1);
        let p010 = glam::vec3(x0, y1, z0);
        let p011 = glam::vec3(x0, y1, z1);
        let p001 = glam::vec3(x0, y0, z1);
        let p111 = glam::vec3(x1, y1, z1);
        let p211 = glam::vec3(x2, y1, z1);
        let p221 = glam::vec3(x2, y2, z1);
        let p212 = glam::vec3(x2, y1, z2);
        let p121 = glam::vec3(x1, y2, z1);
        let p122 = glam::vec3(x1, y2, z2);
        let p112 = glam::vec3(x1, y1, z2);

        [
            Self(p000, p111), // lower left front
            Self(p100, p211), // lower right front
            Self(p010, p121), // upper left front
            Self(p110, p221), // upper right front
            Self(p001, p112), // lower left back
            Self(p101, p212), // lower right back
            Self(p011, p122), // upper left back
            Self(p111, p222), // upper right back
        ]
    }

    pub const fn center(&self) -> glam::Vec3 {
        glam::vec3(
            (self.1.x - self.0.x) * 0.5 + self.0.x,
            (self.1.y - self.0.y) * 0.5 + self.0.y,
            (self.1.z - self.0.z) * 0.5 + self.0.z,
        )
    }

    pub const fn intersect_aabb(&self, other: Self) -> bool {
        self.intersects(other.0) || self.intersects(other.1)
    }

    pub const fn intersects(&self, point: glam::Vec3) -> bool {
        self.1.x >= point.x
            && self.1.y >= point.y
            && self.1.z >= point.z
            && self.0.x <= point.x
            && self.0.y <= point.y
            && self.0.z <= point.z
    }

    pub fn intersects_plane(&self, plane: Plane) -> bool {
        let c = (self.1 + self.0) * 0.5;
        let h = (self.1 - self.0) * 0.5;

        let glam::Vec3 {
            x: nx,
            y: ny,
            z: nz,
        } = plane.normal;

        let e = h.x * nx.abs() + h.y * ny.abs() + h.z * nz.abs();
        let s = c.dot(plane.normal) + plane.d;

        if s - e > 0.0 {
            false
        } else {
            // either intersecting or fully inside (s + e < 0)
            true
        }
    }

    /// Returns `true` only if all triangle points intersect the AABB.
    ///
    /// Significantly cheaper than [`Self::intersects_tri`].
    pub const fn intersects_tri_whole(&self, tri: &Triangle) -> bool {
        self.intersects(tri.a()) && self.intersects(tri.b()) && self.intersects(tri.c())
    }

    pub fn intersects_tri(&self, tri: &Triangle) -> bool {
        // test 1-3 (aabb)
        if !self.intersect_aabb(tri.aabb()) {
            return false;
        }
        // test 4 (plane)
        {
            let plane = Plane::new(tri.normal(), tri.centroid().length());
            if !self.intersects_plane(plane) {
                return false;
            }
        }
        // test 5-13 (edges)
        {
            let c = self.center();
            let v0 = tri.a() - c;
            let v2 = tri.c() - c;
            for i in 0..3 {
                let e = {
                    let mut axis = glam::Vec3::ZERO;
                    axis[i] = 1.0;
                    axis
                };
                for j in 0..3 {
                    let f = match j {
                        0 => tri.a_to_b(),
                        1 => tri.b_to_c(),
                        _ => tri.c_to_a(),
                    };
                    let a = e.cross(f);
                    let p0 = a.dot(v0); // a · v₀ = a · v₁ ⇒ p₀ = p₁
                    let p2 = a.dot(v2);
                    let h = (self.1 - self.0) * 0.5;
                    let r = h.y * a.y.abs() + h.z * a.z.abs();
                    if p0.min(p2) > r {
                        return false;
                    }
                }
            }
        }
        true
    }
}

#[repr(u8)]
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Clone, Copy)]
pub enum VoxelClusterQuadrant {
    /// -X. -Y, -Z,
    LowerLeftFront = 0b00000001,
    /// +X. -Y, -Z,
    LowerRightFront = 0b00000010,
    /// -X. +Y, -Z,
    UpperLeftFront = 0b00000100,
    /// +X. +Y, -Z,
    UpperRightFront = 0b00001000,
    /// -X. -Y, +Z,
    LowerLeftBack = 0b00010000,
    /// +X. -Y, +Z,
    LowerRightBack = 0b00100000,
    /// -X. +Y, +Z,
    UpperLeftBack = 0b01000000,
    /// +X. +Y, +Z,
    UpperRightBack = 0b10000000,
}
impl VoxelClusterQuadrant {
    pub const fn try_from_coords(coords: [u32; 3]) -> Option<Self> {
        if coords[0] > 1 || coords[1] > 1 || coords[2] > 1 {
            return None;
        }
        Some(Self::from_coords(coords))
    }

    pub const fn from_coords(coords: [u32; 3]) -> Self {
        let index = coords[0] + (coords[1] << 1) + (coords[2] << 2);
        Self::from_byte(1u8 << index)
    }

    pub const fn as_coords(self) -> [u32; 3] {
        let b = self as u8;
        [
            ((b >> 1) & 1) as u32,
            ((b >> 2) & 1) as u32,
            ((b >> 4) & 1) as u32,
        ]
    }

    pub const fn as_cell(self) -> Cell {
        let coords = self.as_coords();
        Cell::new(coords[0] as i32, coords[1] as i32, coords[2] as i32)
    }

    pub const fn from_byte(byte: u8) -> Self {
        match byte {
            0b00000001 => Self::LowerLeftFront,
            0b00000010 => Self::LowerRightFront,
            0b00000100 => Self::UpperLeftFront,
            0b00001000 => Self::UpperRightFront,
            0b00010000 => Self::LowerLeftBack,
            0b00100000 => Self::LowerRightBack,
            0b01000000 => Self::UpperLeftBack,
            0b10000000 => Self::UpperRightBack,
            _ => panic!(),
        }
    }

    pub const fn index(&self) -> usize {
        match self {
            VoxelClusterQuadrant::LowerLeftFront => 0,
            VoxelClusterQuadrant::LowerRightFront => 1,
            VoxelClusterQuadrant::UpperLeftFront => 2,
            VoxelClusterQuadrant::UpperRightFront => 3,
            VoxelClusterQuadrant::LowerLeftBack => 4,
            VoxelClusterQuadrant::LowerRightBack => 5,
            VoxelClusterQuadrant::UpperLeftBack => 6,
            VoxelClusterQuadrant::UpperRightBack => 7,
        }
    }

    pub const fn from_index(index: usize) -> Self {
        match index {
            0 => Self::LowerLeftFront,
            1 => Self::LowerRightFront,
            2 => Self::UpperLeftFront,
            3 => Self::UpperRightFront,
            4 => Self::LowerLeftBack,
            5 => Self::LowerRightBack,
            6 => Self::UpperLeftBack,
            7 => Self::UpperRightBack,
            _ => panic!("no quadrant matching given index"),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct VoxelCluster(u8);
impl VoxelCluster {
    pub const fn new() -> Self {
        Self(0u8)
    }

    pub const fn add(&mut self, quadrant: VoxelClusterQuadrant) {
        self.0 |= quadrant as u8
    }
    pub const fn remove(&mut self, quadrant: VoxelClusterQuadrant) {
        self.0 &= !(quadrant as u8)
    }

    pub const fn is_filled(self) -> bool {
        self.0 == 0xff
    }
    pub const fn is_empty(self) -> bool {
        self.0 == 0
    }
    pub const fn is_any(self) -> bool {
        self.0 > 0
    }

    pub const fn any(self) -> Option<Self> {
        if self.is_any() { Some(self) } else { None }
    }

    pub const fn has(self, quadrant: VoxelClusterQuadrant) -> bool {
        (self.0 | quadrant as u8) == self.0
    }

    /// Array has no gaps, if `N` quadrants are filled then the array is
    /// populated for `0..N`
    const fn array(&self) -> [Option<VoxelClusterQuadrant>; 8] {
        let mut quads = [None; 8];
        let mut i = 0;
        let mut j = 0;
        while i < 8 {
            let b = self.0 >> i & 1;
            if b > 0 {
                quads[j] = Some(VoxelClusterQuadrant::from_byte(b));
                j += 1;
            }
            i += 1;
        }
        quads
    }

    #[cfg(feature = "rayon")]
    pub fn par_iter(self) -> impl ParallelIterator<Item = VoxelClusterQuadrant> + use<> {
        use rayon::iter::IntoParallelIterator;
        self.array().into_par_iter().filter_map(|opt| opt)
    }

    /// Note: `enumerate()` indices may not be ordered
    #[cfg(feature = "rayon")]
    pub fn par_iter_enumerate(
        self,
    ) -> impl ParallelIterator<Item = (usize, VoxelClusterQuadrant)> + use<> {
        use rayon::iter::{IndexedParallelIterator, IntoParallelIterator};
        self.array()
            .into_par_iter()
            .enumerate()
            .filter_map(|(i, opt)| opt.map(|c| (i, c)))
    }

    #[cfg(feature = "rayon")]
    pub fn par_iter_with<T: Clone + Copy + Send + Sync>(
        self,
        item: T,
    ) -> impl ParallelIterator<Item = (T, VoxelClusterQuadrant)> {
        use rayon::iter::IntoParallelIterator;
        self.array()
            .into_par_iter()
            .filter_map(move |opt| opt.map(|vox| (item, vox)))
    }

    pub fn iter(self) -> impl Iterator<Item = VoxelClusterQuadrant> {
        self.array().into_iter().filter_map(|opt| opt)
    }
}

#[derive(Debug, Default, Clone, Copy)]
pub struct VoxelTree {
    pub l0: Aabb,
}
impl VoxelTree {
    /// Oct tree subdivision levels (clusters)
    ///
    /// Each level `Li` is **1** AABB, and had `8` children:
    ///
    /// Assuming you were to test **all** AABBs at every level, there would
    /// be 262,144 tests.
    ///
    /// L0 is the base 32x32x32 AABB, the "whole" thing.
    ///
    /// - L1: 16x16x16
    /// - L2: 8x8x8 (512 clusters, 4096 voxels)
    /// - L3: 4x4x4 (64 clusters, 512 voxels)
    /// - L4: 2x2x2 (8 clusters, 64 voxels)
    /// - L5: 1x1x1 (8 voxels)
    /// - L6: individual voxels (2x2x2)
    pub const SUBS: usize = 6;
    // each cluster is 2x2x2, so the number of clusters per axis is the
    // half edge; unit = 1, so no scaling
    // scaling would require the GridSpace; we just assume its scale is
    // always 1, fixme?
    const HALF_EDGE: f32 = VoxelBuffer::CLUSTERS_PER_AXIS as f32;

    /// Only traverses up to [`VoxelTree::SUBS`], excluding individual voxels.
    pub const fn traverse_cluster(path: OctClusterPath) -> u16 {
        const PER_CLUSTER: u16 = 8;
        let mut cluster = 0u16;
        let mut i = 0;
        while i < VoxelTree::SUBS {
            let j = path.len() - 1 - i;
            let quadrant = path[j];
            cluster += quadrant.index() as u16 * PER_CLUSTER * i as u16;
            i += 1;
        }
        cluster
    }

    /// Traverses an oct-tree path to retrieve a voxel index.
    pub const fn traverse_voxel(path: OctVoxelPath) -> VoxelIndex {
        let cluster_path = {
            let mut c_path = [VoxelClusterQuadrant::LowerLeftBack; VoxelTree::SUBS];
            let mut i = 0;
            while i < VoxelTree::SUBS {
                c_path[i] = path[i];
                i += 1;
            }
            c_path
        };
        let cluster_index = Self::traverse_cluster(cluster_path);
        VoxelIndex {
            cluster_index,
            quadrant: path.last().copied().unwrap(),
        }
    }

    pub const fn levels() -> usize {
        Self::SUBS + 1
    }

    /// the L0 AABB, aka the "whole" space
    pub const fn l0(&self) -> Aabb {
        self.l0
    }

    pub const fn l1(&self) -> [Aabb; 8] {
        self.l0.children()
    }

    /// Get the subdivided AABBs of the oct-tree at the given position.
    ///
    /// The `path` is traversed in the oct-tree, and the 8 quadrant AABBs are
    /// returned.
    ///
    /// Panics if the length of `path` is greater than [`Self::SUBS`].
    ///
    /// See also [`Self::sub`].
    pub const fn subs(&self, path: &[VoxelClusterQuadrant]) -> [Aabb; 8] {
        debug_assert!(path.len() < Self::SUBS);
        self.sub(path).children()
    }

    /// Get the subdivided AABB of the oct-tree at the given position.
    ///
    /// The `path` is traversed in the oct-tree, and the single current
    /// quadrant AABB is returned.
    ///
    /// Panics if the length of `path` is greater than [`Self::SUBS`] `+ 1`.
    ///
    /// See also [`Self::subs`].
    pub const fn sub(&self, path: &[VoxelClusterQuadrant]) -> Aabb {
        debug_assert!(path.len() < Self::levels());
        let mut top = self.l0;
        let mut i = 0;
        while i < path.len() {
            let quadrant = path[i];
            top = top.children()[quadrant.index()];
            i += 1;
        }
        top
    }

    /// Voxel oct-tree centered around (0, 0, 0)
    pub const fn new() -> Self {
        Self::new_at(glam::Vec3::ZERO)
    }

    /// Voxel oct-tree centered around `center`
    pub const fn new_at(center: glam::Vec3) -> Self {
        Self {
            l0: {
                let min = glam::Vec3::splat(-Self::HALF_EDGE);
                let max = glam::Vec3::splat(Self::HALF_EDGE);
                Aabb(min, max).translate(center)
            },
        }
    }

    pub const fn translate(self, translate: glam::Vec3) -> Self {
        Self {
            l0: self.l0().translate(translate),
        }
    }

    /// tests L0 and L1 aabb bounds
    ///
    /// this is a total of 9 aabb intersection tests: one being a trivial
    /// 3x `Point-AABB` test, the remaining 8 being standard `triangle-AABB`.
    ///
    /// Returns the L0 [`cluster`](VoxelCluster), where each quadrant is L1.
    pub fn coarse(&self, tri: &Triangle) -> VoxelCluster {
        let mut quadrants = VoxelCluster::new();
        if !self.l0.intersects_tri_whole(tri) {
            // tri is completely out of bounds
            return quadrants;
        }
        let l1 = self.l1();
        let mut i = 0;
        while i < 8 {
            let aabb = l1[i];
            if aabb.intersects_tri(tri) {
                quadrants.add(VoxelClusterQuadrant::from_index(i));
            }
            i += 1;
        }
        quadrants
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct BufferedVoxelEntry {
    pub reference: glam::Vec3,
    pub voxel: VoxelIndex,
}

#[cfg(feature = "rayon")]
pub type BufferedVoxeliserJob = BufferedRoutine<VoxelTree, BufferedVoxelEntry>;

#[derive(Debug)]
pub struct Voxeliser<'buffer> {
    buffer: &'buffer mut VoxelBuffer,
    oct_tree: VoxelTree,
    #[cfg(feature = "rayon")]
    par_job: LazyLock<BufferedVoxeliserJob>,
}
impl<'buffer> std::ops::DerefMut for Voxeliser<'buffer> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.buffer
    }
}
impl<'buffer> std::ops::Deref for Voxeliser<'buffer> {
    type Target = VoxelBuffer;

    fn deref(&self) -> &Self::Target {
        self.buffer
    }
}
impl<'buffer> Voxeliser<'buffer> {
    pub const fn new(buffer: &'buffer mut VoxelBuffer) -> Self {
        Self {
            buffer,
            oct_tree: VoxelTree::new(),
            par_job: LazyLock::new(|| BufferedRoutine::new(rayon::current_num_threads())),
        }
    }

    /// Voxelise a line by raymarching.
    pub fn line(&mut self, line: &impl Line) {
        const GRID: GridSpace = VoxelBuffer::grid();

        let origin = line.origin();
        let length = line.axis_lengths().length();
        let step = 1.0 / length; // resolution always 1

        let mut t = 0.0;
        while t <= 1.0 {
            let sample = line.at(t) - origin;
            self.buffer.add(VoxelIndex::from_point(sample, GRID));
            t += step;
        }
    }

    fn test_level_impl(
        reference: glam::Vec3,
        tree: &VoxelTree,
        tri: &Triangle,
        index: usize,
        mut path: OctVoxelPath,
        buffer: &mut VoxelBuffer,
    ) {
        let subs = tree.subs(&path[..index]);
        for (j, &aabb) in subs.iter().enumerate() {
            if aabb.intersects_tri(&tri) {
                let jq = VoxelClusterQuadrant::from_index(j);
                if index == VoxelTree::SUBS {
                    let voxel = VoxelTree::traverse_voxel(path);
                    buffer.add(voxel);
                } else {
                    path[index + 1] = jq;
                    Self::test_level_impl(reference, tree, tri, index, path, buffer);
                }
            }
        }
    }

    const fn path_l1(l1: VoxelClusterQuadrant) -> OctVoxelPath {
        let mut path = [VoxelClusterQuadrant::LowerLeftBack; VoxelTree::levels()];
        path[0] = l1;
        path
    }

    /// Voxelise a triangle by standard AABB intersection tests.
    pub fn triangle(&mut self, tri: &Triangle) {
        self.oct_tree.coarse(tri).iter().for_each(|quadrant| {
            let path = Self::path_l1(quadrant);
            Self::test_level_impl(tri.centroid(), &self.oct_tree, tri, 1, path, self.buffer);
        });
    }

    #[cfg(feature = "rayon")]
    /// Voxelise a triangle by parallelized AABB intersection tests.
    pub fn triangles_par(&mut self, tris: &[Triangle]) {
        use janus::jobs::buffered::WorkBuffers;
        use rayon::iter::IntoParallelRefIterator;

        // L0, L1 AABB tests
        // returns touched L1 quadrants (up to 8)
        // for a triangle, assuming:
        // - one L1 quadrant intersects, worst-case is ~32k tests
        // - all L1 quadrants intersect, worst-case is ~262k tests
        let iter = tris
            .par_iter()
            .map(|tri| (*tri, self.oct_tree.coarse(tri)))
            .filter_map(|(tri, vox)| vox.any().map(|vox| vox.par_iter_with(tri)))
            .flatten();

        let tree = self.oct_tree;
        self.par_job
            .dispatch_jobs(iter, |WorkBuffers { result, .. }, (tri, l1)| {
                // L1 is alrady tested, tests begin from L2
                let path = Self::path_l1(l1);
                Self::test_level_impl_par(tri.centroid(), &tree, tri, 1, path, result);
            });

        self.par_job
            .thread_buffers()
            .buffers_mut()
            .for_each(|buffer| {
                buffer
                    .result
                    .drain(..)
                    .for_each(|BufferedVoxelEntry { reference, voxel }| {})
            });
    }

    #[cfg(feature = "rayon")]
    fn test_level_impl_par(
        reference: glam::Vec3,
        tree: &VoxelTree,
        tri: Triangle,
        index: usize,
        mut path: OctVoxelPath,
        out: &mut Vec<BufferedVoxelEntry>,
    ) {
        let subs = tree.subs(&path[..index]);
        for (j, &aabb) in subs.iter().enumerate() {
            if aabb.intersects_tri(&tri) {
                let jq = VoxelClusterQuadrant::from_index(j);
                if index == VoxelTree::SUBS {
                    let voxel = VoxelTree::traverse_voxel(path);
                    out.push(BufferedVoxelEntry { reference, voxel });
                } else {
                    path[index + 1] = jq;
                    Self::test_level_impl_par(reference, tree, tri, index + 1, path, out);
                }
            }
        }
    }

    pub fn quad(&mut self, quad: &Quad) {
        self.triangle(&quad.tri_a());
        self.triangle(&quad.tri_b());
    }

    /// todo
    pub fn face(&mut self, _poly: &impl Poly) {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use crate::LineRay;

    use super::*;

    #[test]
    fn voxelise_line() {
        let mut buf = VoxelBuffer::new();

        const LINE_LEN: u32 = 12;
        // ((0,0,0), (12,0,0))
        let line = LineRay::new(glam::Vec3::ZERO, glam::Vec3::X * LINE_LEN as f32);
        buf.voxeliser().line(&line);
        for i in 0..LINE_LEN {
            let cell = Cell::new(i as i32, 0, 0);
            assert!(buf.get(VoxelIndex::from_cell(cell)));
        }

        const LINE_ORIGIN: u32 = 8;
        // ((8,0,0), (20,0,0))
        let line = LineRay::new(
            glam::Vec3::X * LINE_ORIGIN as f32,
            glam::Vec3::X * (LINE_LEN + LINE_ORIGIN) as f32,
        );
        buf.voxeliser().line(&line);
        for i in LINE_ORIGIN..(LINE_ORIGIN + LINE_LEN) {
            let cell = Cell::new(i as i32, 0, 0);
            assert!(buf.get(VoxelIndex::from_cell(cell)));
        }
    }
}
