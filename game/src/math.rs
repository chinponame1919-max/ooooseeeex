#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec2 {
    pub x: f32,
    pub y: f32,
}

impl Vec2 {
    pub const fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }
    pub fn splat(v: f32) -> Self {
        Self { x: v, y: v }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl Vec3 {
    pub const ZERO: Vec3 = Vec3 { x: 0.0, y: 0.0, z: 0.0 };
    pub const ONE: Vec3 = Vec3 { x: 1.0, y: 1.0, z: 1.0 };
    pub const UP: Vec3 = Vec3 { x: 0.0, y: 1.0, z: 0.0 };

    pub const fn new(x: f32, y: f32, z: f32) -> Self {
        Self { x, y, z }
    }
    pub fn splat(v: f32) -> Self {
        Self { x: v, y: v, z: v }
    }
    pub fn dot(self, o: Vec3) -> f32 {
        self.x * o.x + self.y * o.y + self.z * o.z
    }
    pub fn cross(self, o: Vec3) -> Vec3 {
        Vec3 {
            x: self.y * o.z - self.z * o.y,
            y: self.z * o.x - self.x * o.z,
            z: self.x * o.y - self.y * o.x,
        }
    }
    pub fn length(self) -> f32 {
        self.dot(self).sqrt()
    }
    pub fn normalize(self) -> Vec3 {
        let l = self.length();
        if l > 1e-8 {
            self / l
        } else {
            Vec3::ZERO
        }
    }
    pub fn distance(self, o: Vec3) -> f32 {
        (self - o).length()
    }
    pub fn lerp(self, o: Vec3, t: f32) -> Vec3 {
        self * (1.0 - t) + o * t
    }
    pub fn clamp_length(self, max: f32) -> Vec3 {
        let l = self.length();
        if l > max && l > 1e-8 {
            self / l * max
        } else {
            self
        }
    }
    pub fn horizontal(self) -> Vec3 {
        Vec3::new(self.x, 0.0, self.z)
    }
}

impl std::ops::Add for Vec3 {
    type Output = Vec3;
    fn add(self, o: Vec3) -> Vec3 {
        Vec3::new(self.x + o.x, self.y + o.y, self.z + o.z)
    }
}
impl std::ops::AddAssign for Vec3 {
    fn add_assign(&mut self, o: Vec3) {
        *self = *self + o;
    }
}
impl std::ops::Sub for Vec3 {
    type Output = Vec3;
    fn sub(self, o: Vec3) -> Vec3 {
        Vec3::new(self.x - o.x, self.y - o.y, self.z - o.z)
    }
}
impl std::ops::SubAssign for Vec3 {
    fn sub_assign(&mut self, o: Vec3) {
        *self = *self - o;
    }
}
impl std::ops::Mul<Vec3> for Vec3 {
    type Output = Vec3;
    fn mul(self, o: Vec3) -> Vec3 {
        Vec3::new(self.x * o.x, self.y * o.y, self.z * o.z)
    }
}
impl std::ops::Mul<f32> for Vec3 {
    type Output = Vec3;
    fn mul(self, s: f32) -> Vec3 {
        Vec3::new(self.x * s, self.y * s, self.z * s)
    }
}
impl std::ops::Div<f32> for Vec3 {
    type Output = Vec3;
    fn div(self, s: f32) -> Vec3 {
        self * (1.0 / s)
    }
}
impl std::ops::Neg for Vec3 {
    type Output = Vec3;
    fn neg(self) -> Vec3 {
        Vec3::new(-self.x, -self.y, -self.z)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec4 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub w: f32,
}

impl Vec4 {
    pub const fn new(x: f32, y: f32, z: f32, w: f32) -> Self {
        Self { x, y, z, w }
    }
}

/// Column-major 4x4 matrix (c[col * 4 + row]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mat4 {
    pub c: [f32; 16],
}

impl Mat4 {
    pub fn identity() -> Self {
        let mut m = Self { c: [0.0; 16] };
        m.c[0] = 1.0;
        m.c[5] = 1.0;
        m.c[10] = 1.0;
        m.c[15] = 1.0;
        m
    }

    /// WebGPU-style right-handed perspective with depth range [0, 1].
    pub fn perspective(fov_y: f32, aspect: f32, near: f32, far: f32) -> Self {
        let f = 1.0 / (fov_y * 0.5).tan();
        let mut m = Self { c: [0.0; 16] };
        m.c[0] = f / aspect;
        m.c[5] = f;
        m.c[10] = far / (near - far);
        m.c[11] = -1.0;
        m.c[14] = near * far / (near - far);
        m
    }

    pub fn look_at(eye: Vec3, center: Vec3, up: Vec3) -> Self {
        let f = (center - eye).normalize();
        let s = f.cross(up).normalize();
        let u = s.cross(f);
        let mut m = Self { c: [0.0; 16] };
        m.c[0] = s.x;
        m.c[4] = s.y;
        m.c[8] = s.z;
        m.c[1] = u.x;
        m.c[5] = u.y;
        m.c[9] = u.z;
        m.c[2] = -f.x;
        m.c[6] = -f.y;
        m.c[10] = -f.z;
        m.c[12] = -s.dot(eye);
        m.c[13] = -u.dot(eye);
        m.c[14] = f.dot(eye);
        m.c[15] = 1.0;
        m
    }

    pub fn mul(self, o: &Mat4) -> Mat4 {
        let mut out = [0.0f32; 16];
        for col in 0..4 {
            for row in 0..4 {
                let mut sum = 0.0;
                for k in 0..4 {
                    sum += self.c[k * 4 + row] * o.c[col * 4 + k];
                }
                out[col * 4 + row] = sum;
            }
        }
        Mat4 { c: out }
    }

    pub fn transform_point(self, p: Vec3) -> Vec3 {
        Vec3::new(
            self.c[0] * p.x + self.c[4] * p.y + self.c[8] * p.z + self.c[12],
            self.c[1] * p.x + self.c[5] * p.y + self.c[9] * p.z + self.c[13],
            self.c[2] * p.x + self.c[6] * p.y + self.c[10] * p.z + self.c[14],
        )
    }

    pub fn transform_dir(self, p: Vec3) -> Vec3 {
        Vec3::new(
            self.c[0] * p.x + self.c[4] * p.y + self.c[8] * p.z,
            self.c[1] * p.x + self.c[5] * p.y + self.c[9] * p.z,
            self.c[2] * p.x + self.c[6] * p.y + self.c[10] * p.z,
        )
    }

    pub fn basis(&self) -> (Vec3, Vec3, Vec3) {
        (
            Vec3::new(self.c[0], self.c[1], self.c[2]),
            Vec3::new(self.c[4], self.c[5], self.c[6]),
            Vec3::new(self.c[8], self.c[9], self.c[10]),
        )
    }
}

/// Translation * rotation(Y) * scale.
pub fn trs(pos: Vec3, yaw: f32, scale: Vec3) -> Mat4 {
    let (s, c) = yaw.sin_cos();
    Mat4 {
        c: [
            c * scale.x, 0.0, -s * scale.x, 0.0, //
            0.0, scale.y, 0.0, 0.0, //
            s * scale.z, 0.0, c * scale.z, 0.0, //
            pos.x, pos.y, pos.z, 1.0, //
        ],
    }
}

/// Forward vector for a yaw angle (yaw = 0 looks towards +Z).
pub fn yaw_dir(yaw: f32) -> Vec3 {
    Vec3::new(yaw.sin(), 0.0, yaw.cos())
}

/// Shortest signed angle difference b - a in (-PI, PI].
pub fn angle_diff(a: f32, b: f32) -> f32 {
    let mut d = (b - a) % (std::f32::consts::TAU);
    if d > std::f32::consts::PI {
        d -= std::f32::consts::TAU;
    } else if d < -std::f32::consts::PI {
        d += std::f32::consts::TAU;
    }
    d
}

/// Deterministic xorshift64* PRNG.
pub struct Rng(pub u64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        Rng(seed.max(1))
    }
    pub fn next_u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545F4914F6CDD1D)
    }
    pub fn f32(&mut self) -> f32 {
        (self.next_u64() >> 40) as f32 / (1u64 << 24) as f32
    }
    pub fn range(&mut self, lo: f32, hi: f32) -> f32 {
        lo + (hi - lo) * self.f32()
    }
    pub fn int(&mut self, lo: i64, hi: i64) -> i64 {
        lo + (self.next_u64() % (hi - lo + 1).max(1) as u64) as i64
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mul_identity() {
        let m = Mat4::identity();
        let a = trs(Vec3::new(1.0, 2.0, 3.0), 0.7, Vec3::new(2.0, 2.0, 2.0));
        let p = Vec3::new(0.3, -1.0, 5.0);
        assert!((a.transform_point(p) - m.mul(&a).transform_point(p)).length() < 1e-5);
    }

    #[test]
    fn perspective_near_far() {
        let m = Mat4::perspective(1.0, 1.5, 0.5, 100.0);
        let vp = m.mul(&Mat4::look_at(Vec3::ZERO, Vec3::new(0.0, 0.0, -1.0), Vec3::UP));
        // w = -z_eye for axis-aligned points; NDC z = clip.z / w must map near->0, far->1.
        let near_clip = vp.transform_point(Vec3::new(0.0, 0.0, -0.5));
        let far_clip = vp.transform_point(Vec3::new(0.0, 0.0, -100.0));
        let near_ndc = near_clip.z / 0.5;
        let far_ndc = far_clip.z / 100.0;
        assert!(near_ndc.abs() < 1e-3, "near ndc {}", near_ndc);
        assert!((far_ndc - 1.0).abs() < 1e-3, "far ndc {}", far_ndc);
    }

    #[test]
    fn look_at_forward() {
        let eye = Vec3::new(0.0, 0.0, 10.0);
        let m = Mat4::look_at(eye, Vec3::new(0.0, 0.0, 0.0), Vec3::UP);
        let fwd = Vec3::new(0.0, 0.0, 1.0);
        let t = m.transform_dir(fwd);
        assert!(t.z > 0.99);
    }

    #[test]
    fn yaw_math() {
        assert!((angle_diff(0.0, 0.1) - 0.1).abs() < 1e-6);
        assert!((angle_diff(3.0, -3.0) - 0.28318530).abs() < 1e-4);
        let d = yaw_dir(std::f32::consts::FRAC_PI_2);
        assert!(d.x > 0.99 && d.z.abs() < 1e-6);
    }

    #[test]
    fn rng_deterministic() {
        let mut a = Rng::new(42);
        let mut b = Rng::new(42);
        for _ in 0..100 {
            assert_eq!(a.next_u64(), b.next_u64());
        }
        let mut r = Rng::new(7);
        for _ in 0..100 {
            let v = r.f32();
            assert!((0.0..1.0).contains(&v));
        }
    }
}
