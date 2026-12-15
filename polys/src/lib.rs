pub mod clip;
pub mod convex;
pub mod mapped;
pub mod post_process;

#[cfg(feature = "ethel")]
pub mod voxel;

use std::num::NonZeroU32;

pub use mapped::*;
pub use post_process::{compute_normals, compute_uv_cubic, compute_vertex_normals};

use crate::{convex::Convex, voxel::Aabb};

pub trait Line {
    fn axis_lengths(&self) -> glam::Vec3;
    fn end_point(&self) -> glam::Vec3;
    fn origin(&self) -> glam::Vec3;
    fn middle(&self) -> glam::Vec3;

    fn at(&self, t: f32) -> glam::Vec3 {
        self.origin() + self.axis_lengths() * t
    }
}

pub trait LineSub {
    /// Equivalent to [`Line::at`]
    fn sub_start(self, scale: f32) -> Self;
    fn sub_end(self, scale: f32) -> Self;
    fn sub_center(self, scale: f32) -> Self;
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LineRay {
    pub origin: glam::Vec3,
    pub length: glam::Vec3,
}
impl LineRay {
    pub const fn new(origin: glam::Vec3, length: glam::Vec3) -> Self {
        Self { origin, length }
    }

    pub const fn end_point(&self) -> glam::Vec3 {
        glam::vec3(
            self.origin.x + self.length.x,
            self.origin.y + self.length.y,
            self.origin.z + self.length.z,
        )
    }

    pub const fn origin(&self) -> glam::Vec3 {
        self.origin
    }

    pub const fn middle(&self) -> glam::Vec3 {
        impl_line_ray_to_segment(*self).middle()
    }

    pub const fn sub_start(self, scale: f32) -> Self {
        impl_line_segment_to_ray(impl_line_ray_to_segment(self).sub_start(scale))
    }

    pub const fn sub_end(self, scale: f32) -> Self {
        impl_line_segment_to_ray(impl_line_ray_to_segment(self).sub_end(scale))
    }

    pub const fn sub_center(self, scale: f32) -> Self {
        impl_line_segment_to_ray(impl_line_ray_to_segment(self).sub_center(scale))
    }
}
impl Line for LineRay {
    fn axis_lengths(&self) -> glam::Vec3 {
        self.length
    }

    fn end_point(&self) -> glam::Vec3 {
        self.end_point()
    }

    fn origin(&self) -> glam::Vec3 {
        self.origin
    }

    fn middle(&self) -> glam::Vec3 {
        self.middle()
    }
}
impl LineSub for LineRay {
    fn sub_start(self, scale: f32) -> Self {
        self.sub_start(scale)
    }

    fn sub_end(self, scale: f32) -> Self {
        self.sub_end(scale)
    }

    fn sub_center(self, scale: f32) -> Self {
        self.sub_center(scale)
    }
}
impl From<LineSegment> for LineRay {
    fn from(value: LineSegment) -> Self {
        impl_line_segment_to_ray(value)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LineSegment {
    pub a: glam::Vec3,
    pub b: glam::Vec3,
}
impl LineSegment {
    pub const fn new(a: glam::Vec3, b: glam::Vec3) -> Self {
        Self { a, b }
    }

    pub const fn length(&self) -> glam::Vec3 {
        glam::vec3(
            self.b.x - self.a.x,
            self.b.y - self.a.y,
            self.b.z - self.a.z,
        )
    }

    pub const fn origin(&self) -> glam::Vec3 {
        self.a
    }

    pub const fn end_point(&self) -> glam::Vec3 {
        self.b
    }

    pub const fn sub_start(self, scale: f32) -> Self {
        assert!(scale >= 0.0, "scale cannot be negative");
        let length = self.length();
        Self::new(
            self.a,
            glam::vec3(
                self.a.x + length.x * scale,
                self.a.y + length.y * scale,
                self.a.z + length.z * scale,
            ),
        )
    }

    pub const fn sub_end(self, scale: f32) -> Self {
        assert!(scale >= 0.0, "scale cannot be negative");
        let length = self.length();
        Self::new(
            glam::vec3(
                self.b.x - length.x * scale,
                self.b.y - length.y * scale,
                self.b.z - length.z * scale,
            ),
            self.b,
        )
    }

    pub const fn middle(&self) -> glam::Vec3 {
        let length = self.length();
        let half_length = glam::vec3(length.x * 0.5, length.y * 0.5, length.z * 0.5);
        glam::vec3(
            self.a.x + half_length.x,
            self.a.y + half_length.y,
            self.a.z + half_length.z,
        )
    }

    pub const fn sub_center(self, scale: f32) -> Self {
        let line_a = self.sub_start(0.5 - scale * 0.5);
        let line_b = self.sub_end(0.5 - scale * 0.5);
        Self::new(line_a.b, line_b.a)
    }

    pub const fn into_ray(self) -> LineRay {
        LineRay::new(
            self.a,
            glam::vec3(
                self.b.x - self.a.x,
                self.b.y - self.a.y,
                self.b.z - self.a.z,
            ),
        )
    }
}
impl Line for LineSegment {
    fn axis_lengths(&self) -> glam::Vec3 {
        self.length()
    }

    fn end_point(&self) -> glam::Vec3 {
        self.b
    }

    fn origin(&self) -> glam::Vec3 {
        self.a
    }

    fn middle(&self) -> glam::Vec3 {
        self.middle()
    }
}
impl LineSub for LineSegment {
    fn sub_start(self, scale: f32) -> Self {
        self.sub_start(scale)
    }

    fn sub_end(self, scale: f32) -> Self {
        self.sub_end(scale)
    }

    fn sub_center(self, scale: f32) -> Self {
        self.sub_center(scale)
    }
}
impl From<LineRay> for LineSegment {
    fn from(value: LineRay) -> Self {
        impl_line_ray_to_segment(value)
    }
}

const fn impl_line_ray_to_segment(ray: LineRay) -> LineSegment {
    LineSegment::new(ray.origin, ray.end_point())
}
const fn impl_line_segment_to_ray(segment: LineSegment) -> LineRay {
    LineRay::new(segment.a, segment.length())
}

pub trait ConstFace<const SIZE: usize>: Face {
    fn to_poly(&self, vertices: &[glam::Vec3]) -> Polyn<SIZE> {
        Polyn::new(std::array::from_fn(|index| vertices[index]))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub struct QuadFace {
    pub a: u32,
    pub b: u32,
    pub c: u32,
    pub d: u32,
}
impl From<[u32; 4]> for QuadFace {
    fn from(value: [u32; 4]) -> Self {
        Self {
            a: value[0],
            b: value[1],
            c: value[2],
            d: value[3],
        }
    }
}
impl QuadFace {
    pub const fn triangulate(self) -> (TriFace, TriFace) {
        (
            TriFace {
                a: self.a,
                b: self.b,
                c: self.c,
            },
            TriFace {
                a: self.c,
                b: self.b,
                c: self.d,
            },
        )
    }
}
impl std::ops::Index<usize> for QuadFace {
    type Output = u32;

    fn index(&self, index: usize) -> &Self::Output {
        match index {
            0 => &self.a,
            1 => &self.b,
            2 => &self.c,
            3 => &self.d,
            _ => panic!("cannot index above 3 in quadrilateral face"),
        }
    }
}
impl IntoIterator for QuadFace {
    type Item = u32;

    type IntoIter = std::array::IntoIter<u32, 4>;

    fn into_iter(self) -> Self::IntoIter {
        [self.a, self.b, self.c, self.d].into_iter()
    }
}
impl Face for QuadFace {
    fn len(&self) -> usize {
        4
    }

    fn into_alloc(self) -> Vec<u32> {
        vec![self.a, self.b, self.c, self.d]
    }

    fn iter_indices(&self) -> impl std::iter::Iterator<Item = u32> {
        self.into_iter()
    }
}
impl ConstFace<4> for QuadFace {}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub struct TriFace {
    pub a: u32,
    pub b: u32,
    pub c: u32,
}
impl TriFace {
    pub const fn as_poly(&self, vertices: &[glam::Vec3]) -> Triangle {
        Triangle::new([
            vertices[self.a as usize],
            vertices[self.b as usize],
            vertices[self.c as usize],
        ])
    }

    pub fn as_poly_alloc(&self, vertices: &[glam::Vec3]) -> PolyDyn {
        self.as_poly(vertices).to_alloc()
    }
}
impl From<[u32; 3]> for TriFace {
    fn from(value: [u32; 3]) -> Self {
        Self {
            a: value[0],
            b: value[1],
            c: value[2],
        }
    }
}
impl std::ops::Index<usize> for TriFace {
    type Output = u32;

    fn index(&self, index: usize) -> &Self::Output {
        match index {
            0 => &self.a,
            1 => &self.b,
            2 => &self.c,
            _ => panic!("cannot index above 2 in triangular face"),
        }
    }
}
impl IntoIterator for TriFace {
    type Item = u32;

    type IntoIter = std::array::IntoIter<u32, 3>;

    fn into_iter(self) -> Self::IntoIter {
        [self.a, self.b, self.c].into_iter()
    }
}
impl Face for TriFace {
    fn len(&self) -> usize {
        3
    }

    fn into_alloc(self) -> Vec<u32> {
        vec![self.a, self.b, self.c]
    }

    fn iter_indices(&self) -> impl std::iter::Iterator<Item = u32> {
        self.into_iter()
    }
}
impl ConstFace<3> for QuadFace {}

pub trait Face: std::ops::Index<usize, Output = u32> + Clone {
    fn len(&self) -> usize;

    fn into_alloc(self) -> Vec<u32>;

    fn iter_indices(&self) -> impl std::iter::Iterator<Item = u32>;

    fn to_poly_alloc(&self, vertices: &[glam::Vec3]) -> PolyDyn {
        PolyDyn::from_alloc(
            self.iter_indices()
                .map(|index| vertices[index as usize])
                .collect::<Box<_>>(),
        )
    }
}
impl<const N: usize> Face for [u32; N] {
    fn len(&self) -> usize {
        N
    }

    fn into_alloc(self) -> Vec<u32> {
        let mut vec = Vec::with_capacity(N);
        for e in self {
            vec.push(e);
        }
        vec
    }

    fn iter_indices(&self) -> impl std::iter::Iterator<Item = u32> {
        self.iter().copied()
    }
}
impl Face for Vec<u32> {
    fn len(&self) -> usize {
        self.len()
    }

    fn into_alloc(self) -> Vec<u32> {
        self
    }

    fn iter_indices(&self) -> impl std::iter::Iterator<Item = u32> {
        self.iter().copied()
    }
}

pub type DynFace = Box<dyn Face>;

#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Facen<F: Face> {
    pub indexed: F,
    pub normal: glam::Vec3,
}
impl<F: Face> std::ops::Index<usize> for Facen<F> {
    type Output = u32;

    fn index(&self, index: usize) -> &Self::Output {
        &self.indexed[index]
    }
}
impl<F: Face> Face for Facen<F> {
    fn len(&self) -> usize {
        self.indexed.len()
    }

    fn into_alloc(self) -> Vec<u32> {
        self.indexed.into_alloc()
    }

    fn iter_indices(&self) -> impl std::iter::Iterator<Item = u32> {
        self.indexed.iter_indices()
    }
}
impl<F: Face> Facen<F> {
    pub fn new(face: impl Into<F>, normal: glam::Vec3) -> Self {
        Self {
            indexed: face.into(),
            normal,
        }
    }

    pub fn into_alloc_n(self) -> Facen<Vec<u32>> {
        Facen {
            indexed: self.indexed.into_alloc(),
            normal: self.normal,
        }
    }
}
impl<const SIZE: usize, F: Face> ConstFace<SIZE> for Facen<F> where F: ConstFace<SIZE> {}

pub trait Poly {
    fn iter_vertices(&self) -> impl Iterator<Item = glam::Vec3>;

    fn centroid(&self) -> glam::Vec3 {
        let (accum, count) = self
            .iter_vertices()
            .fold((glam::Vec3::ZERO, 0u32), |(acc, count), vertex| {
                (acc + vertex, count + 1)
            });
        accum / count as f32
    }

    fn aabb(&self) -> Aabb {
        self.iter_vertices().fold(
            Aabb(glam::Vec3::MAX, glam::Vec3::MIN),
            |Aabb(min, max), vertex| Aabb(min.min(vertex), max.max(vertex)),
        )
    }

    fn sphere_bounds(&self) -> (glam::Vec3, f32) {
        let centroid = self.centroid();
        let max_dist = self.iter_vertices().fold(0f32, |dist, vertex| {
            dist.max(vertex.distance_squared(centroid))
        });
        (centroid, max_dist.sqrt())
    }
}
impl Poly for PolyDyn {
    fn iter_vertices(&self) -> impl Iterator<Item = glam::Vec3> {
        self.0.iter().copied()
    }
}
impl<const SIZE: usize> Poly for Polyn<SIZE> {
    fn iter_vertices(&self) -> impl Iterator<Item = glam::Vec3> {
        self.0.iter().copied()
    }
}

#[derive(Clone, Debug, Default)]
pub struct PolyDyn(Vec<glam::Vec3>);
impl PolyDyn {
    pub fn from_alloc(alloc: Box<[glam::Vec3]>) -> Self {
        Self(alloc.to_vec())
    }

    pub fn new(points: &[glam::Vec3]) -> Self {
        Self(points.to_vec())
    }

    pub const fn is_edge(&self) -> bool {
        self.0.len() == 2
    }

    pub const fn is_triangle(&self) -> bool {
        self.0.len() == 3
    }

    pub const fn is_quad(&self) -> bool {
        self.0.len() == 4
    }

    pub const fn is_ngon(&self) -> bool {
        self.0.len() > 4
    }
}
impl std::ops::DerefMut for PolyDyn {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}
impl std::ops::Deref for PolyDyn {
    type Target = Vec<glam::Vec3>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Polyn<const SIZE: usize>([glam::Vec3; SIZE]);
impl<const SIZE: usize> Default for Polyn<SIZE> {
    fn default() -> Self {
        Self([glam::Vec3::ZERO; SIZE])
    }
}
impl<const SIZE: usize> Polyn<SIZE> {
    pub const fn new(points: [glam::Vec3; SIZE]) -> Self {
        Self(points)
    }

    pub fn to_alloc(&self) -> PolyDyn {
        PolyDyn::new(&self.0)
    }
}
impl<const SIZE: usize> std::ops::DerefMut for Polyn<SIZE> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}
impl<const SIZE: usize> std::ops::Deref for Polyn<SIZE> {
    type Target = [glam::Vec3; SIZE];

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

pub type Edge = Polyn<2>;
pub type Triangle = Polyn<3>;
pub type Quad = Polyn<4>;
pub type Ngon<const SIZE: usize> = Polyn<SIZE>;

impl Edge {
    pub const fn as_segment(&self) -> LineSegment {
        LineSegment::new(self.0[0], self.0[1])
    }

    pub const fn as_ray(&self) -> LineRay {
        self.as_segment().into_ray()
    }

    pub const fn a(&self) -> glam::Vec3 {
        self.0[0]
    }

    pub const fn b(&self) -> glam::Vec3 {
        self.0[1]
    }

    pub const fn permute(&self) -> Self {
        let [a, b] = self.0;
        Self::new([b, a])
    }

    pub const fn into_segment(&self) -> LineSegment {
        LineSegment::new(self.a(), self.b())
    }

    pub const fn into_ray(&self) -> LineRay {
        self.into_segment().into_ray()
    }
}
impl Line for Edge {
    fn axis_lengths(&self) -> glam::Vec3 {
        self.b() - self.a()
    }

    fn end_point(&self) -> glam::Vec3 {
        self.b()
    }

    fn origin(&self) -> glam::Vec3 {
        self.a()
    }

    fn middle(&self) -> glam::Vec3 {
        self.a().midpoint(self.b())
    }
}

impl Triangle {
    pub const fn edge_ab(&self) -> Edge {
        let [a, b, _c] = self.0;
        Edge::new([a, b])
    }

    pub const fn edge_bc(&self) -> Edge {
        let [_a, b, c] = self.0;
        Edge::new([b, c])
    }

    pub const fn edge_ca(&self) -> Edge {
        let [a, _b, c] = self.0;
        Edge::new([c, a])
    }

    pub const fn a_to_b(&self) -> glam::Vec3 {
        let [a, b, _c] = self.0;
        glam::vec3(b.x - a.x, b.y - a.y, b.z - a.z)
    }

    pub const fn b_to_c(&self) -> glam::Vec3 {
        let [_a, b, c] = self.0;
        glam::vec3(c.x - b.x, c.y - b.y, c.z - b.z)
    }

    pub const fn c_to_a(&self) -> glam::Vec3 {
        let [a, _b, c] = self.0;
        glam::vec3(a.x - c.x, a.y - c.y, a.z - c.z)
    }

    pub const fn a(&self) -> glam::Vec3 {
        self.0[0]
    }

    pub const fn b(&self) -> glam::Vec3 {
        self.0[1]
    }

    pub const fn c(&self) -> glam::Vec3 {
        self.0[2]
    }

    pub const fn reverse(&self) -> Self {
        let [a, b, c] = self.0;
        Self::new([c, b, a])
    }

    pub fn normal(&self) -> glam::Vec3 {
        let ab = self.b() - self.a();
        let ac = self.c() - self.a();
        ab.cross(ac).normalize()
    }
}

impl Quad {
    pub const fn a(&self) -> glam::Vec3 {
        self.0[0]
    }

    pub const fn b(&self) -> glam::Vec3 {
        self.0[1]
    }

    pub const fn c(&self) -> glam::Vec3 {
        self.0[2]
    }

    pub const fn d(&self) -> glam::Vec3 {
        self.0[3]
    }

    pub const fn edge_ab(&self) -> Edge {
        let [a, b, _c, _d] = self.0;
        Edge::new([a, b])
    }

    pub const fn edge_bc(&self) -> Edge {
        let [_a, b, c, _d] = self.0;
        Edge::new([b, c])
    }

    pub const fn edge_ac(&self) -> Edge {
        let [a, _b, c, _d] = self.0;
        Edge::new([a, c])
    }

    pub const fn edge_cd(&self) -> Edge {
        let [_a, _b, c, d] = self.0;
        Edge::new([c, d])
    }

    pub const fn edge_da(&self) -> Edge {
        let [a, _b, _c, d] = self.0;
        Edge::new([d, a])
    }

    pub const fn edge_db(&self) -> Edge {
        let [_a, b, _c, d] = self.0;
        Edge::new([d, b])
    }

    pub const fn reverse(&self) -> Self {
        let [a, b, c, d] = self.0;
        Self::new([d, c, b, a])
    }

    // assumes ordered points
    pub const fn tri_a(&self) -> Triangle {
        let [a, b, c, _d] = self.0;
        Triangle::new([a, b, c])
    }

    // assumes the points are ordered
    pub const fn tri_b(&self) -> Triangle {
        let [_a, b, c, d] = self.0;
        Triangle::new([b, c, d])
    }

    pub fn normal(&self) -> glam::Vec3 {
        let ab = self.b() - self.a();
        let ac = self.c() - self.a();
        ab.cross(ac).normalize()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Plane {
    pub normal: glam::Vec3,
    pub d: f32,
}
impl Plane {
    pub const fn new(normal: glam::Vec3, d: f32) -> Self {
        Self { normal, d }
    }
}

pub fn generate_sphere(radius: f32, subdiv: NonZeroU32) -> Convex<TriFace> {
    let subdiv = subdiv.get();
    let mut vertices = Vec::with_capacity((subdiv * subdiv) as usize);
    let mut faces = Vec::new();

    let lat_increment = std::f32::consts::PI * 2.0 / subdiv as f32;
    let lon_increment = std::f32::consts::PI / subdiv as f32;

    for i in 0..=subdiv {
        let lon_angle = std::f32::consts::PI / 2.0 - i as f32 * lon_increment;
        let xy = lon_angle.cos();
        let z = lon_angle.sin();
        for j in 0..=subdiv {
            let lat_angle = lat_increment * j as f32;
            let x = xy * lat_angle.cos();
            let y = xy * lat_angle.sin();
            vertices.push(glam::vec3(x, y, z) * radius);
        }
    }

    let stride = subdiv + 1;
    for i in 0..subdiv {
        let k1 = i * stride;
        let k2 = k1 + stride;
        for j in 0..subdiv {
            if i != 0 {
                faces.push(Facen::new([k1 + j, k2 + j, k1 + j + 1], glam::Vec3::Y));
            }
            if i != (subdiv - 1) {
                faces.push(Facen::new([k1 + j + 1, k2 + j, k2 + j + 1], glam::Vec3::Y));
            }
        }
    }

    Convex::new(vertices, faces)
}
