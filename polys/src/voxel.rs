use std::fmt::Debug;

use ethel::{Cell, FxSpatialHash, SpatialHash, SpatialResolution};

use crate::Line;

pub const fn grid(
    width: f32,
    height: f32,
    depth: f32,
    cell_size: f32,
    anchor: GridAnchor,
) -> GridSpace {
    GridSpace::new(width, height, depth, anchor, cell_size)
}

pub fn voxels<T: Clone + Copy + Debug>(grid_size: glam::Vec3, detail: f32) -> Voxels<T> {
    Voxels::<T>::with_size(grid_size, detail)
}

pub fn voxels_at_anchor<T: Clone + Copy + Debug>(
    grid_size: glam::Vec3,
    detail: f32,
    anchor: impl Into<GridAnchor>,
) -> Voxels<T> {
    Voxels::<T>::with_size_and_anchor(grid_size, detail, anchor.into())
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
pub struct Voxels<T: Clone + Copy + Debug> {
    bounds: GridSpace,
    hash: FxSpatialHash<T>,
}
impl<T: Clone + Copy + Debug> Voxels<T> {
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
    ) -> Voxels<S> {
        let mut voxels = Voxels {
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
impl<T: Clone + Copy + Debug> std::ops::DerefMut for Voxels<T> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.hash
    }
}
impl<T: Clone + Copy + Debug> std::ops::Deref for Voxels<T> {
    type Target = FxSpatialHash<T>;

    fn deref(&self) -> &Self::Target {
        &self.hash
    }
}

pub const BOUNDED_MAX_PER_AXIS: usize = 2usize.pow(CompactVoxel::BITS_COORD_EACH);
pub const BOUNDED_MAX_TOTAL: usize = BOUNDED_MAX_PER_AXIS.pow(3);

pub const BOUNDED_MAX_PILES_PER_AXIS: usize = BOUNDED_MAX_PER_AXIS / 8;
pub const BOUNDED_MAX_PILES_TOTAL: usize = BOUNDED_MAX_TOTAL / 8;

/// Compact voxel representation in a 32 bits integer.
///
/// Layout (from LSB to MSB):
/// - `11 bits` for x coordinate
/// - `11 bits` for y coordinate
/// - `11 bits` for z coordinate
/// - `1  bit ` unused
///
/// Each coordinate
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CompactVoxel(u32);
impl CompactVoxel {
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
impl From<Cell> for CompactVoxel {
    fn from(value: Cell) -> Self {
        Self::new(value.x as u32, value.y as u32, value.z as u32)
    }
}

pub trait AsClusterQuadrant: Clone + Copy {
    fn try_as_quadrant(&self) -> Option<usize>;
    fn as_quadrant(&self) -> usize {
        self.try_as_quadrant().expect("invalid pile quadrant index")
    }
}
impl AsClusterQuadrant for usize {
    fn try_as_quadrant(&self) -> Option<usize> {
        if *self > 7 { None } else { Some(*self) }
    }
}
impl AsClusterQuadrant for (u32, u32, u32) {
    fn try_as_quadrant(&self) -> Option<usize> {
        match *self {
            (0, 0, 0) => Some(0),
            (1, 0, 0) => Some(1),
            (1, 0, 1) => Some(2),
            (0, 0, 1) => Some(3),
            (0, 1, 0) => Some(4),
            (1, 1, 0) => Some(5),
            (1, 1, 1) => Some(6),
            (0, 1, 1) => Some(7),
            _ => None,
        }
    }
}
impl AsClusterQuadrant for (usize, usize, usize) {
    fn try_as_quadrant(&self) -> Option<usize> {
        (self.0 as u32, self.1 as u32, self.2 as u32).try_as_quadrant()
    }
}
impl AsClusterQuadrant for (isize, isize, isize) {
    fn try_as_quadrant(&self) -> Option<usize> {
        (self.0 as u32, self.1 as u32, self.2 as u32).try_as_quadrant()
    }
}
impl AsClusterQuadrant for (u16, u16, u16) {
    fn try_as_quadrant(&self) -> Option<usize> {
        (self.0 as u32, self.1 as u32, self.2 as u32).try_as_quadrant()
    }
}
impl AsClusterQuadrant for (i16, i16, i16) {
    fn try_as_quadrant(&self) -> Option<usize> {
        (self.0 as u32, self.1 as u32, self.2 as u32).try_as_quadrant()
    }
}
impl AsClusterQuadrant for (u8, u8, u8) {
    fn try_as_quadrant(&self) -> Option<usize> {
        (self.0 as u32, self.1 as u32, self.2 as u32).try_as_quadrant()
    }
}
impl AsClusterQuadrant for (i8, i8, i8) {
    fn try_as_quadrant(&self) -> Option<usize> {
        (self.0 as u32, self.1 as u32, self.2 as u32).try_as_quadrant()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct VoxelOctCluster(u8);
impl VoxelOctCluster {
    pub const COUNT: u32 = u8::BITS;

    pub fn get(self, quadrant: impl AsClusterQuadrant) -> bool {
        self.0 >> quadrant.as_quadrant() & 0b1 > 0
    }

    pub fn set(&mut self, quadrant: impl AsClusterQuadrant, present: bool) {
        self.0 |= (present as u8) << quadrant.as_quadrant();
    }

    pub fn toggle(&mut self, quadrant: impl AsClusterQuadrant) {
        self.set(quadrant, self.get(quadrant));
    }

    pub const fn clear(&mut self) {
        self.0 = 0;
    }

    pub const fn exhausted(self) -> bool {
        self.0 == 0b11111111
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
struct VoxelCoordinate {
    cluster: u32,
    quadrant: (u8, u8, u8),
}

#[derive(Clone, Debug)]
pub struct VoxelBuffer {
    inner: Box<[VoxelOctCluster]>,
    grid: GridSpace,
}
impl VoxelBuffer {
    pub const CLUSTERS_PER_AXIS: u32 = 32;
    pub const CLUSTERS_TOTAL: u32 = Self::CLUSTERS_PER_AXIS.pow(3);

    pub fn new(resolution: SpatialResolution, anchor: GridAnchor) -> Self {
        Self {
            inner: unsafe { Box::new_zeroed_slice(Self::CLUSTERS_TOTAL as usize).assume_init() },
            grid: grid(32.0, 32.0, 32.0, resolution.get(), anchor),
        }
    }

    pub const fn grid(&self) -> GridSpace {
        self.grid
    }

    const fn cluster_at(cell: Cell) -> u32 {
        let (x, y, z) = (
            (cell.x / 2) as u32,
            (cell.y / 2) as u32,
            (cell.z / 2) as u32,
        );
        let per_axis = Self::CLUSTERS_PER_AXIS;
        x + y * per_axis + z * per_axis * per_axis
    }

    const fn coordinate(cell: Cell) -> VoxelCoordinate {
        let quadrant = ((cell.x % 2) as u8, (cell.y % 2) as u8, (cell.z % 2) as u8);
        VoxelCoordinate {
            cluster: Self::cluster_at(cell),
            quadrant,
        }
    }

    pub fn try_set(&mut self, cell: impl ToCell + Copy, present: bool) -> Result<(), ()> {
        let coord = Self::coordinate(cell.to_cell(self.grid));
        if let Some(cluster) = self.get_cluster_mut(cell) {
            cluster.set(coord.quadrant, present);
            Ok(())
        } else {
            Err(())
        }
    }

    pub fn set(&mut self, cell: impl ToCell + Copy, present: bool) {
        self.try_set(cell, present)
            .expect("voxel cell is out of bounds of stage ([0; 31] for each axis)")
    }

    pub fn try_get(&self, cell: impl ToCell + Copy) -> Option<bool> {
        let coord = Self::coordinate(cell.to_cell(self.grid));
        self.get_cluster(cell)
            .map(|cluster| cluster.get(coord.quadrant))
    }

    pub fn get(&self, cell: impl ToCell + Copy) -> bool {
        self.try_get(cell)
            .expect("voxel cell is out of bounds of stage ([0; 31] for each axis)")
    }

    pub fn get_cluster(&self, cell: impl ToCell) -> Option<&VoxelOctCluster> {
        let coord = Self::coordinate(cell.to_cell(self.grid));
        self.inner.get(coord.cluster as usize)
    }

    pub fn get_cluster_mut(&mut self, cell: impl ToCell) -> Option<&mut VoxelOctCluster> {
        let coord = Self::coordinate(cell.to_cell(self.grid));
        self.inner.get_mut(coord.cluster as usize)
    }

    pub fn cluster(&self, cell: impl ToCell) -> &VoxelOctCluster {
        self.get_cluster(cell)
            .expect("voxel cell is out of bounds of stage ([0; 31] for each axis)")
    }

    pub fn cluster_mut(&mut self, cell: impl ToCell) -> &mut VoxelOctCluster {
        self.get_cluster_mut(cell)
            .expect("voxel cell is out of bounds of stage ([0; 31] for each axis)")
    }

    pub const fn voxeliser(&'_ mut self) -> Voxeliser<'_> {
        Voxeliser {
            restore_grid: self.grid,
            buffer: self,
        }
    }
}

#[derive(Debug)]
pub struct Voxeliser<'buffer> {
    buffer: &'buffer mut VoxelBuffer,
    restore_grid: GridSpace,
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
    pub const fn resolution(&self) -> SpatialResolution {
        self.restore_grid.resolution()
    }

    pub fn line(&mut self, line: &impl Line) {
        let origin = line.origin();
        {
            let mut grid = self.restore_grid;
            grid.translate_anchor(origin);
            self.buffer.grid = grid;
        }
        let length = line.axis_lengths().length();
        let step = self.resolution().get() / length;
        let mut t = 0.0;
        while t <= 1.0 {
            let sample = line.at(t) - origin;
            self.buffer.set(sample, true);
            t += step;
        }
    }
}
impl<'buffer> Drop for Voxeliser<'buffer> {
    fn drop(&mut self) {
        self.buffer.grid = self.restore_grid;
    }
}

#[cfg(test)]
mod tests {
    use crate::LineRay;

    use super::*;

    #[test]
    fn voxelise_line() {
        let mut buf = VoxelBuffer::new(SpatialResolution::new(1.0), GridAnchor::Center);

        const LINE_LEN: u32 = 12;
        // ((0,0,0), (12,0,0))
        let line = LineRay::new(glam::Vec3::ZERO, glam::Vec3::X * LINE_LEN as f32);
        buf.voxeliser().line(&line);
        for i in 0..LINE_LEN {
            assert!(buf.get(Cell::new(i as i32, 0, 0)));
        }

        const LINE_ORIGIN: u32 = 8;
        // ((8,0,0), (20,0,0))
        let line = LineRay::new(
            glam::Vec3::X * LINE_ORIGIN as f32,
            glam::Vec3::X * (LINE_LEN + LINE_ORIGIN) as f32,
        );
        buf.voxeliser().line(&line);
        for i in LINE_ORIGIN..(LINE_ORIGIN + LINE_LEN) {
            assert!(buf.get(Cell::new(i as i32, 0, 0)));
        }
    }
}
