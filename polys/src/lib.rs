pub mod clip;
pub mod convex;
pub mod mapped;
pub mod post_process;
pub mod voxel;

use std::num::NonZeroU32;

pub use mapped::*;
pub use post_process::{compute_normals, compute_uv_cubic, compute_vertex_normals};

use crate::convex::Convex;

pub trait Line {
    fn length(&self) -> glam::Vec3;
    fn end_point(&self) -> glam::Vec3;
    fn origin(&self) -> glam::Vec3;
    fn middle(&self) -> glam::Vec3;
}

pub trait LineSub {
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
    fn length(&self) -> glam::Vec3 {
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
}
impl Line for LineSegment {
    fn length(&self) -> glam::Vec3 {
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

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub struct TriFace {
    pub a: u32,
    pub b: u32,
    pub c: u32,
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

pub trait Face: std::ops::Index<usize, Output = u32> + Clone {
    fn len(&self) -> usize;

    fn into_alloc(self) -> Vec<u32>;

    fn iter_indices(&self) -> impl std::iter::Iterator<Item = u32>;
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
    let mut faces = Vec::new(); // dummy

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
