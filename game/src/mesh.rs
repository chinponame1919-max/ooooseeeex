use crate::math::{Vec3, trs};

/// Interleaved vertex: pos(3) normal(3) color(3) seed(1) = 40 bytes.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct Vertex {
    pub pos: [f32; 3],
    pub nrm: [f32; 3],
    pub col: [f32; 3],
    pub seed: f32,
}

/// Per-instance data: model matrix (column-major, flat) + tint(rgb) + param(w) = 80 bytes.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct Instance {
    pub model: [f32; 16],
    pub tint: [f32; 4],
}

pub const VERTEX_SIZE: u64 = 40;
pub const INSTANCE_SIZE: u64 = 80;

#[derive(Default)]
pub struct Mesh {
    pub verts: Vec<Vertex>,
    pub idx: Vec<u32>,
}

impl Mesh {
    pub fn new() -> Self {
        Mesh::default()
    }

    pub fn push_box(&mut self, center: Vec3, size: Vec3, col: Vec3, yaw: f32, seed: f32) {
        let (s, c) = yaw.sin_cos();
        let rot = |p: Vec3| -> Vec3 {
            Vec3::new(c * p.x + s * p.z, p.y, -s * p.x + c * p.z)
        };
        let h = size * 0.5;
        let base = self.verts.len() as u32;
        let face_defs: [(&[f32], Vec3); 6] = [
            (
                &[1.0, -1.0, -1.0, 1.0, 1.0, -1.0, 1.0, 1.0, 1.0, 1.0, -1.0, 1.0],
                Vec3::new(1.0, 0.0, 0.0),
            ),
            (
                &[-1.0, -1.0, 1.0, -1.0, 1.0, 1.0, -1.0, 1.0, -1.0, -1.0, -1.0, -1.0],
                Vec3::new(-1.0, 0.0, 0.0),
            ),
            (
                &[-1.0, 1.0, -1.0, -1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, -1.0],
                Vec3::new(0.0, 1.0, 0.0),
            ),
            (
                &[-1.0, -1.0, -1.0, 1.0, -1.0, -1.0, 1.0, -1.0, 1.0, -1.0, -1.0, 1.0],
                Vec3::new(0.0, -1.0, 0.0),
            ),
            (
                &[-1.0, -1.0, 1.0, 1.0, -1.0, 1.0, 1.0, 1.0, 1.0, -1.0, 1.0, 1.0],
                Vec3::new(0.0, 0.0, 1.0),
            ),
            (
                &[1.0, -1.0, -1.0, -1.0, -1.0, -1.0, -1.0, 1.0, -1.0, 1.0, 1.0, -1.0],
                Vec3::new(0.0, 0.0, -1.0),
            ),
        ];
        for (pts, n) in face_defs.iter() {
            let nrm = rot(*n);
            for i in 0..4 {
                let p = Vec3::new(pts[i * 3], pts[i * 3 + 1], pts[i * 3 + 2]);
                let wp = center + rot(p * h);
                self.verts.push(Vertex {
                    pos: [wp.x, wp.y, wp.z],
                    nrm: [nrm.x, nrm.y, nrm.z],
                    col: [col.x, col.y, col.z],
                    seed,
                });
            }
            for i in [0u32, 1, 2, 0, 2, 3] {
                self.idx.push(base + i);
            }
        }
    }

    pub fn push_quad_y(&mut self, min_x: f32, min_z: f32, max_x: f32, max_z: f32, y: f32, col: Vec3) {
        let base = self.verts.len() as u32;
        let pts = [
            [min_x, y, min_z],
            [min_x, y, max_z],
            [max_x, y, max_z],
            [max_x, y, min_z],
        ];
        for p in pts {
            self.verts.push(Vertex {
                pos: p,
                nrm: [0.0, 1.0, 0.0],
                col: [col.x, col.y, col.z],
                seed: 0.0,
            });
        }
        for i in [0u32, 1, 2, 0, 2, 3] {
            self.idx.push(base + i);
        }
    }

    pub fn as_bytes(&self) -> &[u8] {
        unsafe {
            std::slice::from_raw_parts(
                self.verts.as_ptr() as *const u8,
                self.verts.len() * VERTEX_SIZE as usize,
            )
        }
    }
}

pub fn instances_bytes(instances: &[Instance]) -> &[u8] {
    unsafe {
        std::slice::from_raw_parts(
            instances.as_ptr() as *const u8,
            instances.len() * INSTANCE_SIZE as usize,
        )
    }
}

pub fn identity_instance() -> Instance {
    Instance {
        model: trs(Vec3::ZERO, 0.0, Vec3::ONE).c,
        tint: [1.0, 1.0, 1.0, 0.0],
    }
}

/// Car mesh: forward is +Z. Body vertices are white so the instance tint colors the car.
pub fn car_mesh() -> Mesh {
    let mut m = Mesh::new();
    let body = Vec3::ONE;
    m.push_box(Vec3::new(0.0, 0.55, 0.0), Vec3::new(1.9, 0.5, 4.2), body, 0.0, 0.0);
    m.push_box(Vec3::new(0.0, 1.05, -0.25), Vec3::new(1.6, 0.45, 2.0), body, 0.0, 0.0);
    m.push_box(Vec3::new(0.0, 0.28, 0.0), Vec3::new(1.95, 0.12, 4.3), Vec3::new(0.05, 0.05, 0.06), 0.0, 0.0);
    let wheel = Vec3::new(0.05, 0.05, 0.05);
    for (wx, wz) in [(0.95, 1.35), (-0.95, 1.35), (0.95, -1.35), (-0.95, -1.35)] {
        m.push_box(Vec3::new(wx, 0.3, wz), Vec3::new(0.25, 0.6, 0.6), wheel, 0.0, 0.0);
    }
    let head = Vec3::new(1.0, 0.95, 0.6);
    for sx in [-0.6, 0.6] {
        m.push_box(Vec3::new(sx, 0.62, 2.12), Vec3::new(0.35, 0.16, 0.06), head, 0.0, 0.0);
    }
    let tail = Vec3::new(0.9, 0.12, 0.12);
    for sx in [-0.6, 0.6] {
        m.push_box(Vec3::new(sx, 0.62, -2.12), Vec3::new(0.35, 0.16, 0.06), tail, 0.0, 0.0);
    }
    m
}

pub fn person_mesh() -> Mesh {
    let mut m = Mesh::new();
    let skin = Vec3::ONE;
    let jeans = Vec3::new(0.22, 0.25, 0.4);
    m.push_box(Vec3::new(0.0, 0.4, 0.0), Vec3::new(0.34, 0.8, 0.24), jeans, 0.0, 0.0);
    m.push_box(Vec3::new(0.0, 1.1, 0.0), Vec3::new(0.46, 0.62, 0.28), skin, 0.0, 0.0);
    m.push_box(Vec3::new(0.0, 1.58, 0.0), Vec3::new(0.28, 0.3, 0.26), skin, 0.0, 0.0);
    for sx in [-0.32, 0.32] {
        m.push_box(Vec3::new(sx, 1.05, 0.0), Vec3::new(0.12, 0.55, 0.14), skin, 0.0, 0.0);
    }
    m
}

pub fn pickup_mesh() -> Mesh {
    let mut m = Mesh::new();
    let gold = Vec3::new(1.0, 0.85, 0.1);
    let h = 0.55;
    for (dx, dz, sx, sz) in [
        (0.0, h, 2.0 * h, 0.12),
        (0.0, -h, 2.0 * h, 0.12),
        (h, 0.0, 0.12, 2.0 * h),
        (-h, 0.0, 0.12, 2.0 * h),
    ] {
        m.push_box(Vec3::new(dx, 0.0, dz), Vec3::new(sx, 1.6, sz), gold, 0.0, 0.0);
    }
    m.push_box(Vec3::new(0.0, -0.75, 0.0), Vec3::new(1.4, 0.1, 1.4), gold, 0.0, 0.0);
    m
}

pub fn tree_mesh() -> Mesh {
    let mut m = Mesh::new();
    m.push_box(Vec3::new(0.0, 1.2, 0.0), Vec3::new(0.5, 2.4, 0.5), Vec3::new(0.35, 0.25, 0.16), 0.0, 0.0);
    m.push_box(Vec3::new(0.0, 3.1, 0.0), Vec3::new(2.8, 1.6, 2.8), Vec3::new(0.16, 0.42, 0.18), 0.4, 0.0);
    m.push_box(Vec3::new(0.0, 4.2, 0.0), Vec3::new(1.8, 1.2, 1.8), Vec3::new(0.2, 0.5, 0.2), 0.9, 0.0);
    m
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn box_topology() {
        let mut m = Mesh::new();
        m.push_box(Vec3::ZERO, Vec3::ONE, Vec3::ONE, 0.0, 0.0);
        assert_eq!(m.verts.len(), 24);
        assert_eq!(m.idx.len(), 36);
        for i in m.verts.iter() {
            assert!(i.pos.iter().all(|v| v.is_finite()));
        }
    }

    #[test]
    fn box_yaw_rotation() {
        let mut m = Mesh::new();
        m.push_box(Vec3::ZERO, Vec3::new(2.0, 1.0, 1.0), Vec3::ONE, std::f32::consts::FRAC_PI_2, 0.0);
        let max_x = m.verts.iter().map(|v| v.pos[0]).fold(f32::MIN, f32::max);
        let max_z = m.verts.iter().map(|v| v.pos[2]).fold(f32::MIN, f32::max);
        assert!(max_x < 0.51, "max_x {}", max_x);
        assert!(max_z > 0.99, "max_z {}", max_z);
    }

    #[test]
    fn car_mesh_topology() {
        let m = car_mesh();
        assert!(m.verts.len() > 100);
        let max_idx = m.idx.iter().copied().max().unwrap() as usize;
        assert!(max_idx < m.verts.len());
    }
}
