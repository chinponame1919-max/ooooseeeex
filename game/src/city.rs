use crate::math::{Rng, Vec3};
use crate::mesh::Mesh;

pub const GRID: usize = 12;
pub const BLOCK: f32 = 44.0;
pub const ROAD: f32 = 14.0;
pub const CELL: f32 = BLOCK + ROAD;

pub struct Aabb {
    pub min: Vec3,
    pub max: Vec3,
}

#[derive(Clone, Copy)]
pub struct Lane {
    /// 0 = moving along X (horizontal road, z fixed), 1 = moving along Z.
    pub axis: u8,
    /// Position of the lane on the fixed axis.
    pub fixed: f32,
    /// Lane offset along the road for spacing checks.
    pub along: f32,
    pub dir: f32,
}

pub struct City {
    pub span: f32,
    pub half: f32,
    pub road_centers: Vec<f32>,
    pub buildings: Vec<Aabb>,
    pub lanes: Vec<Lane>,
    pub mesh: Mesh,
    pub parks: Vec<(f32, f32)>,
}

fn zone_name(x: f32, z: f32, half: f32) -> &'static str {
    let downtown = x.abs() < half * 0.35 && z.abs() < half * 0.35;
    if downtown {
        "DOWNTOWN"
    } else if x < 0.0 && z < 0.0 {
        "SUNSET FIELDS"
    } else if x >= 0.0 && z < 0.0 {
        "NORTH MARKS"
    } else if x < 0.0 && z >= 0.0 {
        "OLD DOCKS"
    } else {
        "EAST GROVE"
    }
}

impl City {
    pub fn generate(seed: u64) -> City {
        let mut rng = Rng::new(seed);
        let grid_f = GRID as f32;
        let span = grid_f * CELL;
        let half = span * 0.5;

        let mut road_centers = Vec::with_capacity(GRID + 1);
        for k in 0..=GRID {
            road_centers.push(-half + k as f32 * CELL);
        }

        let mut city = City {
            span,
            half,
            road_centers,
            buildings: Vec::new(),
            lanes: Vec::new(),
            mesh: Mesh::new(),
            parks: Vec::new(),
        };
        let m = &mut city.mesh;

        // Asphalt ground.
        m.push_quad_y(-half - 60.0, -half - 60.0, half + 60.0, half + 60.0, 0.0, Vec3::new(0.16, 0.16, 0.17));

        // Lane markings.
        let dash = Vec3::new(0.85, 0.75, 0.25);
        for &c in &city.road_centers {
            let mut z = -half;
            while z < half {
                m.push_box(Vec3::new(c, 0.02, z + 2.0), Vec3::new(0.3, 0.04, 3.6), dash, 0.0, 0.0);
                m.push_box(Vec3::new(z + 2.0, 0.02, c), Vec3::new(3.6, 0.04, 0.3), dash, 0.0, 0.0);
                z += 9.0;
            }
        }

        // Traffic lanes.
        for &c in &city.road_centers {
            for (offset, dir) in [(-3.4, 1.0), (3.4, -1.0)] {
                city.lanes.push(Lane { axis: 0, fixed: c + offset, along: 0.0, dir });
                city.lanes.push(Lane { axis: 1, fixed: c + offset, along: 0.0, dir });
            }
        }

        let palette: [Vec3; 6] = [
            Vec3::new(0.60, 0.58, 0.56),
            Vec3::new(0.38, 0.48, 0.60),
            Vec3::new(0.32, 0.32, 0.36),
            Vec3::new(0.58, 0.44, 0.36),
            Vec3::new(0.70, 0.66, 0.58),
            Vec3::new(0.45, 0.45, 0.50),
        ];

        let tree = crate::mesh::tree_mesh();
        for bx in 0..GRID {
            for bz in 0..GRID {
                let cx = -half + bx as f32 * CELL + CELL * 0.5;
                let cz = -half + bz as f32 * CELL + CELL * 0.5;
                let inner = BLOCK - 5.0;

                // Sidewalk ring.
                let sw = Vec3::new(0.52, 0.52, 0.53);
                m.push_box(Vec3::new(cx, 0.11, cz - inner * 0.5 + 1.25), Vec3::new(inner + 5.0, 0.22, 2.5), sw, 0.0, 0.0);
                m.push_box(Vec3::new(cx, 0.11, cz + inner * 0.5 - 1.25), Vec3::new(inner + 5.0, 0.22, 2.5), sw, 0.0, 0.0);
                m.push_box(Vec3::new(cx - inner * 0.5 + 1.25, 0.11, cz), Vec3::new(2.5, 0.22, inner), sw, 0.0, 0.0);
                m.push_box(Vec3::new(cx + inner * 0.5 - 1.25, 0.11, cz), Vec3::new(2.5, 0.22, inner), sw, 0.0, 0.0);

                let dist_c = (cx * cx + cz * cz).sqrt();
                let downtown = 1.0 - (dist_c / half).clamp(0.0, 1.0);

                if rng.f32() < 0.13 && downtown < 0.75 {
                    // Park block.
                    city.parks.push((cx, cz));
                    m.push_quad_y(cx - inner * 0.5, cz - inner * 0.5, cx + inner * 0.5, cz + inner * 0.5, 0.23, Vec3::new(0.15, 0.38, 0.16));
                    for _ in 0..7 {
                        let tx = cx + rng.range(-inner * 0.42, inner * 0.42);
                        let tz = cz + rng.range(-inner * 0.42, inner * 0.42);
                        let s = rng.range(0.8, 1.6);
                        for v in tree.verts.iter() {
                            let p = Vec3::new(v.pos[0], v.pos[1], v.pos[2]);
                            let wp = Vec3::new(p.x * s + tx, p.y * s, p.z * s + tz);
                            m.verts.push(crate::mesh::Vertex {
                                pos: [wp.x, wp.y, wp.z],
                                nrm: v.nrm,
                                col: v.col,
                                seed: 0.0,
                            });
                        }
                        let base = (m.verts.len() - tree.verts.len()) as u32;
                        for i in tree.idx.iter() {
                            m.idx.push(base + i);
                        }
                    }
                    continue;
                }

                // Buildings: 1-4 lots per block.
                let lots = if downtown > 0.6 { rng.int(1, 2) } else { rng.int(2, 4) };
                let spots: [(f32, f32); 4] = [
                    (cx - inner * 0.25, cz - inner * 0.25),
                    (cx + inner * 0.25, cz - inner * 0.25),
                    (cx - inner * 0.25, cz + inner * 0.25),
                    (cx + inner * 0.25, cz + inner * 0.25),
                ];
                let order: Vec<usize> = {
                    let mut o: Vec<usize> = (0..4).collect();
                    for i in (1..o.len()).rev() {
                        let j = (rng.next_u64() % (i as u64 + 1)) as usize;
                        o.swap(i, j);
                    }
                    o
                };
                for &slot in order.iter().take(lots as usize) {
                    let (lx, lz) = spots[slot];
                    let fw = rng.range(11.0, 17.0);
                    let fd = rng.range(11.0, 17.0);
                    let h = 6.0 + downtown * downtown * 78.0 * rng.range(0.4, 1.25) + rng.range(0.0, 8.0);
                    let col = palette[(rng.next_u64() % palette.len() as u64) as usize];
                    let seed = rng.f32();
                    m.push_box(Vec3::new(lx, h * 0.5, lz), Vec3::new(fw, h, fd), col, 0.0, seed.max(0.01));
                    if rng.f32() < 0.5 {
                        m.push_box(
                            Vec3::new(lx, h + 1.2, lz),
                            Vec3::new(fw * 0.55, 2.4, fd * 0.55),
                            col * 0.8,
                            0.0,
                            0.0,
                        );
                    }
                    city.buildings.push(Aabb {
                        min: Vec3::new(lx - fw * 0.5, 0.0, lz - fd * 0.5),
                        max: Vec3::new(lx + fw * 0.5, h, lz + fd * 0.5),
                    });
                }
            }
        }

        city
    }

    pub fn zone_name(&self, pos: Vec3) -> &'static str {
        zone_name(pos.x, pos.z, self.half)
    }

    pub fn random_sidewalk_point(&self, rng: &mut Rng) -> Vec3 {
        let bx = rng.int(0, GRID as i64 - 1) as usize;
        let bz = rng.int(0, GRID as i64 - 1) as usize;
        let cx = -self.half + bx as f32 * CELL + CELL * 0.5;
        let cz = -self.half + bz as f32 * CELL + CELL * 0.5;
        let edge = rng.int(0, 3);
        let t = rng.range(-1.0, 1.0) * (BLOCK - 5.0) * 0.5;
        let off = (BLOCK - 5.0) * 0.5 + 1.25;
        let p = match edge {
            0 => Vec3::new(cx + t, 0.0, cz - off),
            1 => Vec3::new(cx + t, 0.0, cz + off),
            2 => Vec3::new(cx - off, 0.0, cz + t),
            _ => Vec3::new(cx + off, 0.0, cz + t),
        };
        p
    }

    pub fn random_lane(&self, rng: &mut Rng) -> usize {
        (rng.next_u64() % self.lanes.len() as u64) as usize
    }

    /// Push a circle out of every building it overlaps. Returns total impact magnitude.
    pub fn collide(&self, pos: &mut Vec3, radius: f32) -> f32 {
        let mut impact = 0.0;
        for _ in 0..6 {
            for b in &self.buildings {
                if pos.y > b.max.y + 1.0 {
                    continue;
                }
                let cx = pos.x.clamp(b.min.x, b.max.x);
                let cz = pos.z.clamp(b.min.z, b.max.z);
                let dx = pos.x - cx;
                let dz = pos.z - cz;
                let d2 = dx * dx + dz * dz;
                if d2 < radius * radius {
                    let d = d2.sqrt();
                    let (nx, nz) = if d > 1e-5 {
                        (dx / d, dz / d)
                    } else {
                        // Deep inside: push along the smallest penetration axis.
                        let push_x_pos = b.max.x - pos.x;
                        let push_x_neg = pos.x - b.min.x;
                        let push_z_pos = b.max.z - pos.z;
                        let push_z_neg = pos.z - b.min.z;
                        let m = push_x_pos.min(push_x_neg).min(push_z_pos.min(push_z_neg));
                        if m == push_x_pos {
                            (1.0, 0.0)
                        } else if m == push_x_neg {
                            (-1.0, 0.0)
                        } else if m == push_z_pos {
                            (0.0, 1.0)
                        } else {
                            (0.0, -1.0)
                        }
                    };
                    let pen = radius - d;
                    pos.x += nx * pen;
                    pos.z += nz * pen;
                    impact += pen;
                }
            }
        }
        // World bounds.
        let lim = self.half + 50.0;
        if pos.x < -lim {
            pos.x = -lim;
            impact += 0.1;
        }
        if pos.x > lim {
            pos.x = lim;
            impact += 0.1;
        }
        if pos.z < -lim {
            pos.z = -lim;
            impact += 0.1;
        }
        if pos.z > lim {
            pos.z = lim;
            impact += 0.1;
        }
        impact
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deterministic_generation() {
        let a = City::generate(12345);
        let b = City::generate(12345);
        assert_eq!(a.buildings.len(), b.buildings.len());
        assert_eq!(a.mesh.verts.len(), b.mesh.verts.len());
        assert!(!a.buildings.is_empty());
        assert!(!a.lanes.is_empty());
    }

    #[test]
    fn buildings_inside_bounds() {
        let city = City::generate(1);
        for b in &city.buildings {
            assert!(b.min.x > -city.half - 1.0 && b.max.x < city.half + 1.0);
            assert!(b.min.z > -city.half - 1.0 && b.max.z < city.half + 1.0);
            assert!(b.max.y > 3.0 && b.max.y < 120.0);
        }
    }

    #[test]
    fn collision_pushes_out() {
        let city = City::generate(7);
        let b = &city.buildings[0];
        let mut p = Vec3::new(
            (b.min.x + b.max.x) * 0.5,
            0.0,
            (b.min.z + b.max.z) * 0.5,
        );
        let before = p;
        let impact = city.collide(&mut p, 1.5);
        assert!(impact > 0.0);
        assert_ne!(p, before);
        for bb in &city.buildings {
            let cx = p.x.clamp(bb.min.x, bb.max.x);
            let cz = p.z.clamp(bb.min.z, bb.max.z);
            let d = ((p.x - cx).powi(2) + (p.z - cz).powi(2)).sqrt();
            assert!(d >= 1.49, "still inside building after resolve");
        }
    }

    #[test]
    fn zones() {
        let city = City::generate(3);
        assert_eq!(city.zone_name(Vec3::ZERO), "DOWNTOWN");
        assert_eq!(city.zone_name(Vec3::new(-250.0, 0.0, -250.0)), "SUNSET FIELDS");
        assert_eq!(city.zone_name(Vec3::new(250.0, 0.0, -250.0)), "NORTH MARKS");
        assert_eq!(city.zone_name(Vec3::new(-250.0, 0.0, 250.0)), "OLD DOCKS");
        assert_eq!(city.zone_name(Vec3::new(250.0, 0.0, 250.0)), "EAST GROVE");
    }
}
