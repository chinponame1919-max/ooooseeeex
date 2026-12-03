use crate::city::{City, GRID};
use crate::entities::{step_car, steer_towards, Car, Ped, Pickup, CAR_COLORS, PED_COLORS};
use crate::math::{angle_diff, Rng, Vec3};
use crate::mesh::Instance;

#[derive(Default)]
pub struct Input {
    pub fwd: bool,
    pub back: bool,
    pub left: bool,
    pub right: bool,
    pub sprint: bool,
    pub handbrake: bool,
    pub look_dx: f32,
    pub look_dy: f32,
    pub action: bool,
    pub touch_throttle: bool,
}

pub struct SkyState {
    pub sun_dir: Vec3,
    pub sun_color: Vec3,
    pub ambient: Vec3,
    pub zenith: Vec3,
    pub horizon: Vec3,
    pub night: f32,
}

pub struct World {
    pub city: City,
    pub rng: Rng,
    pub touch_mode: bool,
    pub on_foot: bool,
    pub player_pos: Vec3,
    pub player_yaw: f32,
    pub player_speed: f32,
    pub car: Car,
    pub cam_pos: Vec3,
    pub cam_look: Vec3,
    pub look_offset: f32,
    pub cam_ready: bool,
    pub traffic: Vec<Car>,
    pub police: Vec<Car>,
    pub peds: Vec<Ped>,
    pub pickups: Vec<Pickup>,
    pub money: i64,
    pub wanted: u32,
    pub heat: f32,
    pub health: f32,
    pub time_of_day: f32,
    pub messages: Vec<(String, f32, f32)>,
    pub zone: &'static str,
    pub zone_fade: f32,
    pub paused: bool,
    pub dead_timer: f32,
    pub busted_timer: f32,
    pub time: f32,
    pub input: Input,
    pub hint_timer: f32,
    pub had_police: bool,
}

const PED_COUNT: usize = 40;
const TRAFFIC_COUNT: usize = 26;
const PICKUP_COUNT: usize = 3;

impl World {
    pub fn new(seed: u64) -> World {
        let city = City::generate(seed);
        let rng = Rng::new(seed ^ 0xBEEF);
        let spawn = Vec3::new(city.road_centers[GRID / 2], 0.0, 0.0);
        let car = Car {
            pos: spawn,
            yaw: 0.0,
            speed: 0.0,
            tint: CAR_COLORS[0],
            lane: 0,
            siren: false,
        };
        let mut w = World {
            city,
            rng,
            touch_mode: false,
            on_foot: false,
            player_pos: spawn + Vec3::new(2.5, 0.0, 0.0),
            player_yaw: 0.0,
            player_speed: 0.0,
            car,
            cam_pos: spawn + Vec3::new(0.0, 4.0, -10.0),
            cam_look: spawn,
            look_offset: 0.0,
            cam_ready: false,
            traffic: Vec::new(),
            police: Vec::new(),
            peds: Vec::new(),
            pickups: Vec::new(),
            money: 500,
            wanted: 0,
            heat: 0.0,
            health: 100.0,
            time_of_day: 0.42,
            messages: Vec::new(),
            zone: "DOWNTOWN",
            zone_fade: 5.0,
            paused: false,
            dead_timer: 0.0,
            busted_timer: 0.0,
            time: 0.0,
            input: Input::default(),
            hint_timer: 12.0,
            had_police: false,
        };
        for _ in 0..TRAFFIC_COUNT {
            w.spawn_traffic();
        }
        for _ in 0..PED_COUNT {
            let p = w.city.random_sidewalk_point(&mut w.rng);
            w.peds.push(Ped {
                pos: p,
                yaw: w.rng.range(0.0, std::f32::consts::TAU),
                tint: PED_COLORS[(w.rng.next_u64() % PED_COLORS.len() as u64) as usize],
                timer: w.rng.range(1.0, 4.0),
                phase: w.rng.f32() * 10.0,
            });
        }
        for _ in 0..PICKUP_COUNT {
            w.respawn_pickup();
        }
        w.messages
            .push(("WELCOME TO RUST CITY".to_string(), 6.0, 6.0));
        w
    }

    fn spawn_traffic(&mut self) {
        let lane_idx = self.city.random_lane(&mut self.rng);
        let lane = &self.city.lanes[lane_idx];
        let along = self.rng.range(-self.city.half, self.city.half);
        let pos = match lane.axis {
            0 => Vec3::new(along, 0.0, lane.fixed),
            _ => Vec3::new(lane.fixed, 0.0, along),
        };
        self.traffic.push(Car {
            pos,
            yaw: if lane.axis == 0 {
                if lane.dir > 0.0 { std::f32::consts::FRAC_PI_2 } else { -std::f32::consts::FRAC_PI_2 }
            } else if lane.dir > 0.0 {
                0.0
            } else {
                std::f32::consts::PI
            },
            speed: self.rng.range(8.0, 15.0),
            tint: CAR_COLORS[(self.rng.next_u64() % CAR_COLORS.len() as u64) as usize],
            lane: lane_idx,
            siren: false,
        });
    }

    fn respawn_pickup(&mut self) {
        for _ in 0..40 {
            let p = self.city.random_sidewalk_point(&mut self.rng);
            if p.distance(self.player_pos) > 90.0 {
                self.pickups.push(Pickup { pos: p });
                return;
            }
        }
        let p = self.city.random_sidewalk_point(&mut self.rng);
        self.pickups.push(Pickup { pos: p });
    }

    fn message(&mut self, text: &str, dur: f32) {
        self.messages.push((text.to_string(), dur, dur));
        if self.messages.len() > 4 {
            self.messages.remove(0);
        }
    }

    fn crime(&mut self, stars: u32, text: &str) {
        self.wanted = (self.wanted + stars).min(5);
        self.heat = 0.0;
        self.message(text, 3.0);
    }

    pub fn player_active_pos(&self) -> Vec3 {
        if self.on_foot {
            self.player_pos
        } else {
            self.car.pos
        }
    }

    pub fn clock_string(&self) -> String {
        let total_min = (self.time_of_day * 24.0 * 60.0) as u32;
        format!("{:02}:{:02}", total_min / 60 % 24, total_min % 60)
    }

    pub fn sky(&self) -> SkyState {
        let ang = (self.time_of_day - 0.25) * std::f32::consts::TAU;
        let elev = ang.sin();
        let sun_dir = Vec3::new(ang.cos() * 0.65, elev.max(-0.35), 0.38).normalize();
        let day = elev.clamp(0.0, 1.0);
        let night = 1.0 - ((elev + 0.12) / 0.24).clamp(0.0, 1.0);
        let warm = Vec3::new(1.0, 0.55, 0.25);
        let white = Vec3::new(1.0, 0.96, 0.88);
        let sun_color = warm.lerp(white, day) * (0.15 + day * 1.05);
        let ambient = Vec3::new(0.14, 0.15, 0.2).lerp(Vec3::new(0.38, 0.4, 0.45), day);
        let zenith = Vec3::new(0.02, 0.03, 0.08).lerp(Vec3::new(0.25, 0.45, 0.8), day);
        let horizon = Vec3::new(0.05, 0.05, 0.1).lerp(Vec3::new(0.65, 0.72, 0.85), day * (1.0 - night * 0.6))
            + warm * (1.0 - day).clamp(0.0, 1.0) * 0.35 * (1.0 - night);
        SkyState {
            sun_dir,
            sun_color,
            ambient,
            zenith,
            horizon,
            night,
        }
    }

    pub fn speed_kmh(&self) -> u32 {
        (self.car.speed.abs() * 3.6).round() as u32
    }

    pub fn update(&mut self, dt: f32) {
        if self.paused {
            return;
        }
        self.time += dt;
        self.time_of_day = (self.time_of_day + dt / 300.0) % 1.0;
        self.hint_timer -= dt;
        self.zone_fade -= dt;
        if self.dead_timer > 0.0 {
            self.dead_timer -= dt;
        }
        for m in self.messages.iter_mut() {
            m.1 -= dt;
        }
        self.messages.retain(|m| m.1 > 0.0);

        if self.dead_timer > 0.0 {
            self.update_camera(dt);
            return;
        }

        let fwd_key = self.input.fwd;
        let back_key = self.input.back;
        let left_key = self.input.left;
        let right_key = self.input.right;
        let sprint_key = self.input.sprint;
        let action_key = self.input.action;
        let throttle_touch = self.input.touch_throttle;
        let throttle = (fwd_key as i32 as f32) + if throttle_touch { 0.8 } else { 0.0 };
        let steer = (left_key as i32 as f32) - (right_key as i32 as f32);

        if self.on_foot {
            // Walking.
            let cam_fwd = crate::math::yaw_dir(self.car.yaw + self.look_offset);
            let cam_right = crate::math::yaw_dir(self.car.yaw + self.look_offset + std::f32::consts::FRAC_PI_2);
            let mut move_dir = Vec3::ZERO;
            if fwd_key {
                move_dir += cam_fwd;
            }
            if back_key {
                move_dir -= cam_fwd;
            }
            if left_key {
                move_dir -= cam_right;
            }
            if right_key {
                move_dir += cam_right;
            }
            let speed = if sprint_key { 8.5 } else { 4.2 };
            if move_dir.length() > 0.01 {
                move_dir = move_dir.normalize();
                self.player_yaw = move_dir.z.atan2(move_dir.x);
                self.player_pos += move_dir * speed * dt;
                self.player_speed = speed;
            } else {
                self.player_speed = 0.0;
            }
            let impact = self.city.collide(&mut self.player_pos, 0.45);
            let _ = impact;

            if action_key {
                self.input.action = false;
                if self.player_pos.distance(self.car.pos) < 4.0 {
                    self.on_foot = false;
                } else {
                    let mut stolen: Option<usize> = None;
                    for (i, t) in self.traffic.iter().enumerate() {
                        if t.pos.distance(self.player_pos) < 4.0 {
                            stolen = Some(i);
                            break;
                        }
                    }
                    if let Some(i) = stolen {
                        let mut t = self.traffic.remove(i);
                        t.speed = 0.0;
                        t.siren = false;
                        t.lane = usize::MAX;
                        self.car = t;
                        self.on_foot = false;
                        self.crime(1, "GRAND THEFT AUTO!");
                    }
                }
            }
        } else {
            // Driving.
            let mut throttle = throttle.clamp(-1.0, 1.0);
            if self.input.handbrake {
                self.car.speed *= 1.0 - (4.0 * dt).min(0.9);
                throttle = 0.0;
            }
            let before = self.car.pos;
            step_car(
                &mut self.car.pos,
                &mut self.car.yaw,
                &mut self.car.speed,
                throttle,
                steer,
                dt,
            );
            let impact = self.city.collide(&mut self.car.pos, 1.7);
            if impact > 0.01 {
                let hit = impact * self.car.speed.abs() * 0.06;
                if self.car.speed.abs() > 6.0 {
                    self.health -= hit + impact * 1.5;
                }
                self.car.speed *= -0.22;
            }
            let _ = before;

            if action_key {
                self.input.action = false;
                if self.car.speed.abs() < 6.0 {
                    self.on_foot = true;
                    let side = crate::math::yaw_dir(self.car.yaw - std::f32::consts::FRAC_PI_2);
                    self.player_pos = self.car.pos + side * 2.4;
                    self.city.collide(&mut self.player_pos, 0.45);
                }
            }
        }

        self.update_traffic(dt);
        self.update_police(dt);
        self.update_peds(dt);
        self.update_pickups();

        // Wanted decay.
        self.heat += dt;
        if self.heat > 22.0 && self.wanted > 0 {
            self.wanted -= 1;
            self.heat = 0.0;
            if self.wanted == 0 {
                self.message("YOU LOST THE COPS", 3.0);
            }
        }

        // Zone banner.
        let z = self.city.zone_name(self.player_active_pos());
        if z != self.zone {
            self.zone = z;
            self.zone_fade = 4.5;
        }

        // Death.
        if self.health <= 0.0 {
            self.wasted();
        }

        self.update_camera(dt);
    }

    fn wasted(&mut self) {
        self.message("WASTED", 4.0);
        self.money = (self.money - 100).max(0);
        self.respawn(false);
    }

    fn busted(&mut self) {
        self.message("BUSTED", 4.0);
        self.money = (self.money - 200).max(0);
        self.respawn(true);
    }

    fn respawn(&mut self, clear_police: bool) {
        self.health = 100.0;
        self.wanted = 0;
        self.heat = 0.0;
        self.police.clear();
        self.dead_timer = 2.5;
        let base = Vec3::new(self.city.road_centers[GRID / 2], 0.0, 0.0);
        if self.on_foot {
            self.player_pos = base + Vec3::new(2.5, 0.0, 0.0);
        } else {
            self.car.pos = base;
            self.car.yaw = 0.0;
            self.car.speed = 0.0;
        }
        let _ = clear_police;
    }

    fn update_camera(&mut self, dt: f32) {
        let target_yaw = self.car.yaw + self.look_offset;
        if !self.on_foot {
            // Spring the orbit back to behind-the-car while driving.
            self.look_offset *= 1.0 - (2.5 * dt).min(1.0);
        }
        let active = self.player_active_pos();
        let (dist, height, tgt_height) = if self.on_foot {
            (5.5, 2.4, 1.7)
        } else {
            (8.5 + self.car.speed.abs() * 0.07, 3.4, 1.9)
        };
        let desired = active - crate::math::yaw_dir(target_yaw) * dist + Vec3::new(0.0, height, 0.0);
        if !self.cam_ready {
            self.cam_pos = desired;
            self.cam_ready = true;
        } else {
            let k = 1.0 - (-8.0 * dt).exp();
            self.cam_pos = self.cam_pos.lerp(desired, k);
        }
        self.cam_look = active + Vec3::new(0.0, tgt_height, 0.0);
        let _ = target_yaw;
        let _ = dt;
        let _ = angle_diff(0.0, 0.0);
    }

    fn update_traffic(&mut self, dt: f32) {
        let half = self.city.half;
        // Slow down for the car ahead in the same lane.
        for i in 0..self.traffic.len() {
            let (target_speed, _blocked) = {
                let a = &self.traffic[i];
                let mut blocked = false;
                for (j, b) in self.traffic.iter().enumerate() {
                    if i == j || b.lane != a.lane {
                        continue;
                    }
                    let d = b.pos.distance(a.pos);
                    let fwd = crate::math::yaw_dir(a.yaw);
                    let rel = b.pos - a.pos;
                    if d < 11.0 && fwd.dot(rel) > 0.0 {
                        blocked = true;
                        break;
                    }
                }
                let pd = self.player_active_pos().distance(a.pos);
                let pl = if pd < 10.0 && !self.on_foot { true } else { false };
                if blocked || pl {
                    (0.0, true)
                } else {
                    (12.0, false)
                }
            };
            let car = &mut self.traffic[i];
            let accel = if car.speed > target_speed { -18.0 } else { 8.0 };
            car.speed = (car.speed + accel * dt).clamp(0.0, 16.0);
            let dir = crate::math::yaw_dir(car.yaw);
            car.pos += dir * car.speed * dt;
            // Lane keeping.
            let lane = &self.city.lanes[car.lane.min(self.city.lanes.len() - 1)];
            if car.lane != usize::MAX {
                match lane.axis {
                    0 => car.pos.z = lane.fixed,
                    _ => car.pos.x = lane.fixed,
                }
            }
            if car.pos.x > half + 30.0 {
                car.pos.x = -half - 30.0;
            }
            if car.pos.x < -half - 30.0 {
                car.pos.x = half + 30.0;
            }
            if car.pos.z > half + 30.0 {
                car.pos.z = -half - 30.0;
            }
            if car.pos.z < -half - 30.0 {
                car.pos.z = half + 30.0;
            }
        }
        // Player collision with traffic.
        if !self.on_foot {
            for i in 0..self.traffic.len() {
                let d = self.traffic[i].pos.distance(self.car.pos);
                if d < 3.8 && d > 1e-4 {
                    let n = (self.traffic[i].pos - self.car.pos) / d;
                    self.traffic[i].pos += n * (3.8 - d) * 0.6;
                    self.car.pos -= n * (3.8 - d) * 0.6;
                    let rel = self.car.speed.abs() - self.traffic[i].speed.abs();
                    if rel > 8.0 {
                        self.health -= rel * 0.35;
                        self.crime(1, "RECKLESS DRIVING!");
                    }
                    self.traffic[i].speed = self.traffic[i].speed.max(self.car.speed.abs() * 0.7);
                    self.car.speed *= 0.75;
                }
            }
        }
    }

    fn update_police(&mut self, dt: f32) {
        let want = self.wanted as usize;
        while self.police.len() < want {
            let lane_idx = self.city.random_lane(&mut self.rng);
            let lane = self.city.lanes[lane_idx].clone();
            let along = self.rng.range(-self.city.half, self.city.half);
            let pos = match lane.axis {
                0 => Vec3::new(along, 0.0, lane.fixed),
                _ => Vec3::new(lane.fixed, 0.0, along),
            };
            if pos.distance(self.player_active_pos()) < 50.0 {
                continue;
            }
            self.police.push(Car {
                pos,
                yaw: 0.0,
                speed: 10.0,
                tint: Vec3::new(0.9, 0.9, 0.95),
                lane: usize::MAX,
                siren: true,
            });
            self.had_police = true;
        }
        while self.police.len() > want {
            self.police.pop();
        }
        if self.wanted == 0 {
            self.police.clear();
        }

        for idx in 0..self.police.len() {
            let target = self.player_active_pos();
            let mut p = self.police[idx];
            let to_target = target - p.pos;
            let dist = to_target.length();
            let desired_yaw = to_target.z.atan2(to_target.x) - std::f32::consts::FRAC_PI_2;
            steer_towards(&mut p.yaw, desired_yaw, 2.4, dt);
            let target_speed = if dist > 12.0 { 26.0 } else if dist > 5.0 { 12.0 } else { 2.0 };
            p.speed += ((target_speed - p.speed) * 1.5).clamp(-30.0 * dt, 16.0 * dt);
            p.speed = p.speed.clamp(0.0, 30.0);
            let dir = crate::math::yaw_dir(p.yaw);
            p.pos += dir * p.speed * dt;
            self.city.collide(&mut p.pos, 1.7);
            if dist < 4.2 && !self.on_foot {
                let n = (self.car.pos - p.pos).normalize();
                self.car.pos += n * 0.8;
                self.health -= 6.0 * dt * 10.0 * dt;
                self.car.speed *= 0.9;
            }
            self.police[idx] = p;
        }

        // Busted check.
        if self.on_foot {
            let mut close = false;
            for p in &self.police {
                if p.pos.distance(self.player_pos) < 5.0 && p.speed < 6.0 {
                    close = true;
                    break;
                }
            }
            if close {
                self.busted_timer += dt;
                if self.busted_timer > 1.6 {
                    self.busted_timer = 0.0;
                    self.busted();
                }
            } else {
                self.busted_timer = 0.0;
            }
        }
    }

    fn update_peds(&mut self, dt: f32) {
        let active = self.player_active_pos();
        let car_speed = if self.on_foot { 0.0 } else { self.car.speed.abs() };
        let n = self.peds.len();
        for i in 0..n {
            let ped = &mut self.peds[i];
            ped.timer -= dt;
            let d = ped.pos.distance(active);
            if car_speed > 8.0 && d < 14.0 {
                ped.yaw = (ped.pos - active).z.atan2((ped.pos - active).x);
                ped.pos += crate::math::yaw_dir(ped.yaw) * 5.0 * dt;
            } else {
                ped.pos += crate::math::yaw_dir(ped.yaw) * 1.7 * dt;
            }
            self.city.collide(&mut self.peds[i].pos, 0.4);

            if car_speed > 9.0 && d < 1.9 {
                self.crime(1, "PEDESTRIAN DOWN! WANTED +1");
                self.peds[i].pos = self.city.random_sidewalk_point(&mut self.rng);
                self.peds[i].timer = self.rng.range(1.5, 5.0);
            } else if self.peds[i].timer <= 0.0 {
                self.peds[i].timer = self.rng.range(1.5, 5.0);
                self.peds[i].yaw += self.rng.range(-1.5, 1.5);
            }
        }
    }

    fn update_pickups(&mut self) {
        let active = self.player_active_pos();
        let mut i = 0;
        while i < self.pickups.len() {
            if self.pickups[i].pos.distance(active) < 3.5 {
                self.pickups.remove(i);
                self.money += 150;
                self.message("DELIVERY COMPLETE! +$150", 3.5);
                self.respawn_pickup();
            } else {
                i += 1;
            }
        }
    }

    pub fn player_instance(&self) -> Instance {
        crate::entities::instance_of(
            self.player_pos + Vec3::new(0.0, 0.0, 0.0),
            self.player_yaw,
            crate::math::Vec4::new(1.0, 0.95, 0.85, 0.0),
        )
    }

    pub fn toggle_pause(&mut self) {
        self.paused = !self.paused;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn world_steps_without_nan() {
        let mut w = World::new(99);
        w.input.fwd = true;
        for _ in 0..300 {
            w.update(1.0 / 60.0);
            assert!(w.car.pos.x.is_finite() && w.car.pos.z.is_finite());
            assert!(w.cam_pos.x.is_finite());
        }
        assert!(w.speed_kmh() > 5, "kmh {}", w.speed_kmh());
    }

    #[test]
    fn enter_exit_car() {
        let mut w = World::new(5);
        assert!(!w.on_foot);
        w.input.action = true;
        w.car.speed = 0.0;
        w.update(1.0 / 60.0);
        assert!(w.on_foot);
        // Walk back to the car and re-enter.
        w.player_pos = w.car.pos + Vec3::new(1.0, 0.0, 0.0);
        w.input.action = true;
        w.update(1.0 / 60.0);
        assert!(!w.on_foot);
    }

    #[test]
    fn pickup_gives_money() {
        let mut w = World::new(11);
        let start = w.money;
        w.pickups[0].pos = w.car.pos + Vec3::new(0.5, 0.0, 0.0);
        w.update(1.0 / 60.0);
        assert_eq!(w.money, start + 150);
    }

    #[test]
    fn wanted_and_police() {
        let mut w = World::new(21);
        w.crime(2, "TEST");
        assert_eq!(w.wanted, 2);
        for _ in 0..300 {
            w.update(1.0 / 60.0);
        }
        assert_eq!(w.police.len(), 2);
        w.wanted = 0;
        for _ in 0..5 {
            w.update(1.0 / 60.0);
        }
        assert!(w.police.is_empty());
    }

    #[test]
    fn clock_format() {
        let mut w = World::new(1);
        w.time_of_day = 0.5;
        assert_eq!(w.clock_string(), "12:00");
        w.time_of_day = 0.0;
        assert_eq!(w.clock_string(), "00:00");
    }

    #[test]
    fn traffic_stays_on_lanes() {
        let mut w = World::new(31);
        for _ in 0..1200 {
            w.update(1.0 / 60.0);
        }
        for t in &w.traffic {
            if t.lane != usize::MAX {
                let lane = &w.city.lanes[t.lane];
                match lane.axis {
                    0 => assert!((t.pos.z - lane.fixed).abs() < 0.5),
                    _ => assert!((t.pos.x - lane.fixed).abs() < 0.5),
                }
            }
        }
    }
}
