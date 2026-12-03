use crate::math::{angle_diff, trs, Vec3, Vec4};
use crate::mesh::{car_mesh, person_mesh, pickup_mesh, Instance, Mesh};

pub const CAR_COLORS: [Vec3; 8] = [
    Vec3::new(0.85, 0.1, 0.1),
    Vec3::new(0.1, 0.3, 0.85),
    Vec3::new(0.9, 0.75, 0.1),
    Vec3::new(0.15, 0.15, 0.18),
    Vec3::new(0.85, 0.85, 0.88),
    Vec3::new(0.2, 0.6, 0.3),
    Vec3::new(0.6, 0.25, 0.7),
    Vec3::new(0.9, 0.45, 0.1),
];

pub const PED_COLORS: [Vec3; 6] = [
    Vec3::new(0.9, 0.9, 0.95),
    Vec3::new(0.85, 0.3, 0.3),
    Vec3::new(0.3, 0.5, 0.85),
    Vec3::new(0.95, 0.8, 0.3),
    Vec3::new(0.4, 0.75, 0.45),
    Vec3::new(0.8, 0.5, 0.7),
];

#[derive(Clone, Copy)]
pub struct Car {
    pub pos: Vec3,
    pub yaw: f32,
    pub speed: f32,
    pub tint: Vec3,
    pub lane: usize,
    pub siren: bool,
}

impl Car {
    pub fn instance(&self, t: f32) -> Instance {
        let tint = if self.siren {
            let flash = (t * 8.0).sin() * 0.5 + 0.5;
            Vec3::new(0.3 + flash * 0.2, 0.3, 0.4 + flash * 0.6)
        } else {
            self.tint
        };
        Instance {
            model: trs(self.pos, self.yaw, Vec3::ONE).c,
            tint: [tint.x, tint.y, tint.z, 0.0],
        }
    }
}

#[derive(Clone, Copy)]
pub struct Ped {
    pub pos: Vec3,
    pub yaw: f32,
    pub tint: Vec3,
    pub timer: f32,
    pub phase: f32,
}

impl Ped {
    pub fn instance(&self, t: f32) -> Instance {
        let bob = (t * 9.0 + self.phase).sin().abs() * 0.06;
        let wobble = (t * 9.0 + self.phase).sin() * 0.06;
        Instance {
            model: trs(self.pos + Vec3::new(0.0, bob, 0.0), self.yaw + wobble, Vec3::ONE).c,
            tint: [self.tint.x, self.tint.y, self.tint.z, 0.0],
        }
    }
}

#[derive(Clone, Copy)]
pub struct Pickup {
    pub pos: Vec3,
}

impl Pickup {
    pub fn instance(&self, t: f32) -> Instance {
        let spin = t * 1.8;
        let bob = (t * 2.5).sin() * 0.15 + 1.0;
        Instance {
            model: trs(self.pos + Vec3::new(0.0, bob, 0.0), spin, Vec3::ONE).c,
            tint: [1.0, 0.85, 0.1, 0.0],
        }
    }
}

pub fn instance_of(pos: Vec3, yaw: f32, tint: Vec4) -> Instance {
    Instance {
        model: trs(pos, yaw, Vec3::ONE).c,
        tint: [tint.x, tint.y, tint.z, tint.w],
    }
}

pub fn meshes() -> (Mesh, Mesh, Mesh) {
    (car_mesh(), person_mesh(), pickup_mesh())
}

/// Arcade car physics step shared by the player car and the police.
pub fn step_car(pos: &mut Vec3, yaw: &mut f32, speed: &mut f32, throttle: f32, steer: f32, dt: f32) {
    let accel = 22.0 * throttle;
    let drag = *speed * 0.55;
    *speed += (accel - drag) * dt;
    *speed = speed.clamp(-12.0, 42.0);
    let steer_effect = steer * (*speed / 42.0).clamp(-1.0, 1.0) * 1.9 * dt * (*speed).signum();
    *yaw += steer_effect;
    let dir = crate::math::yaw_dir(*yaw);
    *pos += dir * *speed * dt;
}

/// Steer a car towards a target yaw with limited turn rate.
pub fn steer_towards(yaw: &mut f32, target: f32, rate: f32, dt: f32) {
    let d = angle_diff(*yaw, target);
    *yaw += d.clamp(-rate * dt, rate * dt);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn car_accelerates_and_moves() {
        let mut pos = Vec3::ZERO;
        let mut yaw = 0.0;
        let mut speed = 0.0;
        for _ in 0..120 {
            step_car(&mut pos, &mut yaw, &mut speed, 1.0, 0.0, 1.0 / 60.0);
        }
        assert!(speed > 15.0, "speed {}", speed);
        assert!(pos.z > 20.0, "pos {:?}", pos);
        assert!(yaw.abs() < 1e-4);
    }

    #[test]
    fn car_brakes_reverse() {
        let mut pos = Vec3::ZERO;
        let mut yaw = 0.0;
        let mut speed = 0.0;
        for _ in 0..60 {
            step_car(&mut pos, &mut yaw, &mut speed, 1.0, 0.0, 1.0 / 60.0);
        }
        let z_fwd = pos.z;
        for _ in 0..240 {
            step_car(&mut pos, &mut yaw, &mut speed, -1.0, 0.0, 1.0 / 60.0);
        }
        assert!(pos.z < z_fwd - 5.0);
        assert!(speed < 0.0);
    }

    #[test]
    fn steering_turns() {
        let mut pos = Vec3::ZERO;
        let mut yaw = 0.0;
        let mut speed = 20.0;
        for _ in 0..60 {
            step_car(&mut pos, &mut yaw, &mut speed, 1.0, 1.0, 1.0 / 60.0);
        }
        assert!(yaw > 0.5, "yaw {}", yaw);
    }

    #[test]
    fn steer_towards_limits_rate() {
        let mut yaw = 0.0;
        steer_towards(&mut yaw, 3.0, 1.0, 0.1);
        assert!((yaw - 0.1).abs() < 1e-5);
    }
}
