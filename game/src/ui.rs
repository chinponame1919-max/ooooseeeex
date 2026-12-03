use crate::city::ROAD;
use crate::font;
use crate::game::World;
use crate::math::Vec3;

/// pos(2) uv(2) color(4) shape(1) clip(2) clip_r(1) = 48 bytes.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct UiVertex {
    pub pos: [f32; 2],
    pub uv: [f32; 2],
    pub col: [f32; 4],
    pub shape: f32,
    pub clip: [f32; 2],
    pub clip_r: f32,
}

pub const SHAPE_RECT: f32 = 0.0;
pub const SHAPE_DISC: f32 = 1.0;
pub const SHAPE_RING: f32 = 2.0;
pub const SHAPE_STAR: f32 = 3.0;
pub const SHAPE_TRI: f32 = 4.0;

pub const UI_VERTEX_SIZE: u64 = 48;
pub const MAX_UI_VERTS: usize = 200_000;

pub struct UiBuilder {
    pub verts: Vec<UiVertex>,
    pub idx: Vec<u32>,
    pub clip: [f32; 2],
    pub clip_r: f32,
}

impl UiBuilder {
    pub fn new() -> Self {
        UiBuilder {
            verts: Vec::with_capacity(8192),
            idx: Vec::with_capacity(12288),
            clip: [0.0, 0.0],
            clip_r: 0.0,
        }
    }

    pub fn quad(
        &mut self,
        cx: f32,
        cy: f32,
        w: f32,
        h: f32,
        angle: f32,
        col: [f32; 4],
        shape: f32,
    ) {
        if self.verts.len() + 4 > MAX_UI_VERTS {
            return;
        }
        let (s, c) = angle.sin_cos();
        let hw = w * 0.5;
        let hh = h * 0.5;
        let corners = [
            (-hw, -hh),
            (hw, -hh),
            (hw, hh),
            (-hw, hh),
        ];
        let base = self.verts.len() as u32;
        for (ox, oy) in corners {
            let px = cx + ox * c - oy * s;
            let py = cy + ox * s + oy * c;
            self.verts.push(UiVertex {
                pos: [px, py],
                uv: [0.0, 0.0],
                col,
                shape,
                clip: self.clip,
                clip_r: self.clip_r,
            });
        }
        for i in [0u32, 1, 2, 0, 2, 3] {
            self.idx.push(base + i);
        }
    }

    pub fn set_clip(&mut self, cx: f32, cy: f32, r: f32) {
        self.clip = [cx, cy];
        self.clip_r = r;
    }

    pub fn clear_clip(&mut self) {
        self.clip_r = 0.0;
    }

    pub fn rect(&mut self, x: f32, y: f32, w: f32, h: f32, col: [f32; 4]) {
        self.quad(x + w * 0.5, y + h * 0.5, w, h, 0.0, col, SHAPE_RECT);
    }

    pub fn rect_c(&mut self, cx: f32, cy: f32, w: f32, h: f32, col: [f32; 4]) {
        self.quad(cx, cy, w, h, 0.0, col, SHAPE_RECT);
    }

    pub fn disc(&mut self, cx: f32, cy: f32, r: f32, col: [f32; 4]) {
        self.quad(cx, cy, r * 2.0, r * 2.0, 0.0, col, SHAPE_DISC);
    }

    pub fn ring(&mut self, cx: f32, cy: f32, r: f32, col: [f32; 4]) {
        self.quad(cx, cy, r * 2.0, r * 2.0, 0.0, col, SHAPE_RING);
    }

    pub fn star(&mut self, cx: f32, cy: f32, r: f32, angle: f32, col: [f32; 4]) {
        self.quad(cx, cy, r * 2.4, r * 2.4, angle, col, SHAPE_STAR);
    }

    pub fn tri(&mut self, cx: f32, cy: f32, r: f32, angle: f32, col: [f32; 4]) {
        self.quad(cx, cy, r * 2.0, r * 2.0, angle, col, SHAPE_TRI);
    }

    /// Draw a 5x7 bitmap-font string. (x, y) is the top-left of the first glyph.
    pub fn text(&mut self, x: f32, y: f32, scale: f32, col: [f32; 4], s: &str) {
        let mut cx = x;
        for ch in s.chars() {
            if let Some(rows) = font::glyph(ch) {
                for (ry, row) in rows.iter().enumerate() {
                    for (rx, c) in row.chars().enumerate() {
                        if c == 'X' {
                            self.rect(cx + rx as f32 * scale, y + ry as f32 * scale, scale, scale, col);
                        }
                    }
                }
            }
            cx += 6.0 * scale;
        }
    }

    pub fn text_centered(&mut self, cx: f32, y: f32, scale: f32, col: [f32; 4], s: &str) {
        let w = font::text_width(s, scale);
        self.text(cx - w * 0.5, y, scale, col, s);
    }

    /// Text with a 1px drop shadow.
    pub fn text_shadow(&mut self, x: f32, y: f32, scale: f32, col: [f32; 4], s: &str) {
        let sh = [0.0, 0.0, 0.0, 0.8];
        self.text(x + scale, y + scale, scale, sh, s);
        self.text(x, y, scale, col, s);
    }

    pub fn text_centered_shadow(&mut self, cx: f32, y: f32, scale: f32, col: [f32; 4], s: &str) {
        let w = font::text_width(s, scale);
        self.text_shadow(cx - w * 0.5, y, scale, col, s);
    }
}

const GREEN: [f32; 4] = [0.25, 0.85, 0.35, 1.0];
const GOLD: [f32; 4] = [1.0, 0.82, 0.15, 1.0];
const WHITE: [f32; 4] = [1.0, 1.0, 1.0, 1.0];
const DARK: [f32; 4] = [0.0, 0.0, 0.0, 0.45];

fn with_a(mut c: [f32; 4], a: f32) -> [f32; 4] {
    c[3] *= a;
    c
}

/// Builds the whole GTA-style desktop HUD in screen pixels.
pub fn build_hud(world: &World, w: f32, h: f32, fps: f32) -> UiBuilder {
    let mut ui = UiBuilder::new();
    let s = (h / 1080.0).clamp(0.6, 3.0);

    // ---- Money (top right) ----
    let money_str = format!("${:07}", world.money.max(0));
    let mw = font::text_width(&money_str, 4.0 * s);
    ui.text_shadow(w - 28.0 * s - mw, 24.0 * s, 4.0 * s, GREEN, &money_str);

    // ---- Wanted stars (below money) ----
    let star_r = 13.0 * s;
    for i in 0..5u32 {
        let cx = w - 28.0 * s - star_r - i as f32 * (star_r * 2.6);
        let cy = 24.0 * s + 42.0 * s + star_r;
        if i < world.wanted {
            ui.star(cx, cy, star_r, 0.0, GOLD);
        } else {
            ui.star(cx, cy, star_r, 0.0, [0.15, 0.15, 0.15, 0.55]);
        }
    }

    // ---- Health bar (below stars) ----
    let bar_w = 210.0 * s;
    let bar_h = 14.0 * s;
    let bar_x = w - 28.0 * s - bar_w;
    let bar_y = 24.0 * s + 42.0 * s + star_r * 2.0 + 14.0 * s;
    ui.rect(bar_x, bar_y, bar_w, bar_h, [0.0, 0.0, 0.0, 0.55]);
    let hp = (world.health / 100.0).clamp(0.0, 1.0);
    let hp_col = if hp > 0.35 {
        [0.85, 0.2, 0.2, 0.95]
    } else {
        [1.0, 0.1, 0.1, 1.0]
    };
    ui.rect(bar_x, bar_y, bar_w * hp, bar_h, hp_col);

    // ---- Zone banner (top left, fades out) ----
    if world.zone_fade > 0.0 && world.dead_timer <= 0.0 {
        let a = (world.zone_fade / 1.2).min(1.0);
        ui.text_shadow(30.0 * s, 26.0 * s, 5.5 * s, with_a([0.95, 0.9, 0.75, 1.0], a), world.zone);
    }

    // ---- FPS (top left, small) ----
    ui.text_shadow(30.0 * s, 80.0 * s, 2.0 * s, with_a([0.8, 0.8, 0.8, 1.0], 0.7), &format!("FPS {}", fps as u32));

    // ---- Minimap (bottom left) ----
    let mm_r = 110.0 * s;
    let mm_cx = 40.0 * s + mm_r;
    let mm_cy = h - 40.0 * s - mm_r;
    let view_radius = 170.0;
    let scale = mm_r / view_radius;

    // Clock above the minimap.
    let clock = world.clock_string();
    ui.text_shadow(mm_cx - font::text_width(&clock, 3.0 * s) * 0.5, mm_cy - mm_r - 34.0 * s, 3.0 * s, WHITE, &clock);

    ui.set_clip(mm_cx, mm_cy, mm_r);
    ui.disc(mm_cx, mm_cy, mm_r, [0.05, 0.07, 0.06, 0.82]);

    // Roads.
    let px = world.player_active_pos();
    for &c in &world.city.road_centers {
        let x1 = mm_cx + (c - ROAD * 0.5 - px.x) * scale;
        let x2 = mm_cx + (c + ROAD * 0.5 - px.x) * scale;
        if x2 > mm_cx - mm_r && x1 < mm_cx + mm_r {
            ui.rect_c((x1 + x2) * 0.5, mm_cy, x2 - x1, mm_r * 2.0 + 8.0, [0.45, 0.45, 0.47, 0.9]);
        }
        let y1 = mm_cy + (c - ROAD * 0.5 - px.z) * scale;
        let y2 = mm_cy + (c + ROAD * 0.5 - px.z) * scale;
        if y2 > mm_cy - mm_r && y1 < mm_cy + mm_r {
            ui.rect_c(mm_cx, (y1 + y2) * 0.5, mm_r * 2.0 + 8.0, y2 - y1, [0.45, 0.45, 0.47, 0.9]);
        }
    }

    // Park blips.
    for &(pxw, pzw) in &world.city.parks {
        let bx = mm_cx + (pxw - px.x) * scale;
        let by = mm_cy + (pzw - px.z) * scale;
        if (bx - mm_cx).powi(2) + (by - mm_cy).powi(2) < (mm_r - 6.0 * s).powi(2) {
            ui.disc(bx, by, 7.0 * s, [0.25, 0.65, 0.3, 0.9]);
        }
    }

    // Pickup blips.
    for p in &world.pickups {
        let bx = mm_cx + (p.pos.x - px.x) * scale;
        let by = mm_cy + (p.pos.z - px.z) * scale;
        if (bx - mm_cx).powi(2) + (by - mm_cy).powi(2) < (mm_r - 6.0 * s).powi(2) {
            ui.disc(bx, by, 5.5 * s, [1.0, 0.85, 0.1, 1.0]);
        }
    }

    // Police blips (flashing).
    let flash = (world.time * 6.0).sin() * 0.5 + 0.5;
    for p in &world.police {
        let bx = mm_cx + (p.pos.x - px.x) * scale;
        let by = mm_cy + (p.pos.z - px.z) * scale;
        if (bx - mm_cx).powi(2) + (by - mm_cy).powi(2) < (mm_r - 6.0 * s).powi(2) {
            ui.disc(bx, by, 6.0 * s, [0.15 + flash * 0.3, 0.3, 1.0, 1.0]);
        }
    }

    // Player arrow.
    let yaw = if world.on_foot { world.player_yaw } else { world.car.yaw };
    ui.tri(mm_cx, mm_cy, 11.0 * s, std::f32::consts::PI - yaw, WHITE);
    ui.clear_clip();
    ui.ring(mm_cx, mm_cy, mm_r + 1.5 * s, [0.0, 0.0, 0.0, 0.85]);

    // ---- Speedometer (bottom right) ----
    let gauge_r = 78.0 * s;
    let gx = w - 60.0 * s - gauge_r;
    let gy = h - 60.0 * s - gauge_r;
    ui.disc(gx, gy, gauge_r, [0.0, 0.0, 0.0, 0.5]);
    ui.ring(gx, gy, gauge_r, [0.9, 0.9, 0.95, 0.8]);
    let frac = (world.car.speed.abs() / 42.0).clamp(0.0, 1.0);
    let needle_a = (135.0 + 270.0 * frac).to_radians();
    let ndx = needle_a.cos();
    let ndy = needle_a.sin();
    let nl = gauge_r * 0.72;
    ui.quad(
        gx + ndx * nl * 0.5,
        gy + ndy * nl * 0.5,
        nl,
        5.0 * s,
        needle_a + std::f32::consts::FRAC_PI_2,
        [1.0, 0.25, 0.2, 0.95],
        SHAPE_RECT,
    );
    let kmh = world.speed_kmh();
    let kmh_str = format!("{}", kmh);
    ui.text_centered(gx, gy - 26.0 * s, 3.2 * s, WHITE, &kmh_str);
    ui.text_centered(gx, gy + 22.0 * s, 2.0 * s, [0.8, 0.8, 0.85, 0.9], "KM/H");

    // ---- Messages (center, above bottom) ----
    let mut my = h * 0.68;
    for (text, left, total) in world.messages.iter().rev() {
        let a = (left / (total * 0.35).max(0.5)).min(1.0);
        let tw = font::text_width(text, 3.2 * s);
        ui.rect_c(w * 0.5, my + 12.0 * s, tw + 40.0 * s, 34.0 * s, with_a(DARK, a * 0.9));
        ui.text_centered_shadow(w * 0.5, my, 3.2 * s, with_a(GOLD, a), text);
        my += 44.0 * s;
    }

    // ---- Controls hint ----
    if world.hint_timer > 0.0 && world.dead_timer <= 0.0 {
        let a = (world.hint_timer / 2.0).min(1.0);
        let lines = [
            "WASD DRIVE+WALK / MOUSE LOOK",
            "F ENTER+EXIT CAR / SPACE HANDBRAKE",
            "SHIFT SPRINT / ESC PAUSE",
        ];
        let mut ly = h - 60.0 * s - (lines.len() as f32) * 26.0 * s;
        for l in lines.iter() {
            ui.text_centered_shadow(w * 0.5, ly, 2.4 * s, with_a([0.9, 0.9, 0.9, 1.0], a), l);
            ly += 26.0 * s;
        }
    }

    // ---- Busted progress ----
    if world.busted_timer > 0.05 {
        ui.text_centered_shadow(w * 0.5, h * 0.32, 3.5 * s, [0.4, 0.6, 1.0, 1.0], "BUSTED IN");
    }

    // ---- Pause menu ----
    if world.paused {
        ui.rect(0.0, 0.0, w, h, [0.0, 0.0, 0.0, 0.62]);
        ui.text_centered_shadow(w * 0.5, h * 0.36, 8.0 * s, WHITE, "PAUSED");
        let lines = [
            "ESC RESUME",
            "WASD MOVE / MOUSE LOOK",
            "F ENTER+EXIT CAR",
            "SPACE HANDBRAKE / SHIFT SPRINT",
        ];
        let mut ly = h * 0.5;
        for l in lines.iter() {
            ui.text_centered_shadow(w * 0.5, ly, 3.0 * s, [0.85, 0.85, 0.85, 1.0], l);
            ly += 40.0 * s;
        }
        ui.text_centered_shadow(w * 0.5, h * 0.88, 2.4 * s, [0.6, 0.6, 0.65, 1.0], "RUST + WGPU + WGSL ONLY");
    }

    ui
}

pub fn ui_bytes(b: &UiBuilder) -> (&[u8], &[u8]) {
    unsafe {
        let vb = std::slice::from_raw_parts(
            b.verts.as_ptr() as *const u8,
            b.verts.len() * UI_VERTEX_SIZE as usize,
        );
        let ib = std::slice::from_raw_parts(
            b.idx.as_ptr() as *const u8,
            b.idx.len() * 4,
        );
        (vb, ib)
    }
}

pub fn tint_of(_v: Vec3) -> [f32; 4] {
    [1.0, 1.0, 1.0, 0.0]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hud_builds_quads() {
        let w = World::new(3);
        let ui = build_hud(&w, 1920.0, 1080.0, 60.0);
        assert!(ui.verts.len() > 100);
        assert!(ui.idx.len() == ui.verts.len() / 4 * 6);
        for v in &ui.verts {
            assert!(v.pos[0].is_finite() && v.pos[1].is_finite());
        }
    }

    #[test]
    fn hud_paused_overlay() {
        let mut w = World::new(4);
        w.paused = true;
        let ui = build_hud(&w, 1280.0, 720.0, 60.0);
        assert!(ui.verts.len() > 100);
    }

    #[test]
    fn ui_bytes_len() {
        let mut b = UiBuilder::new();
        b.rect(0.0, 0.0, 10.0, 10.0, [1.0, 0.0, 0.0, 1.0]);
        let (vb, ib) = ui_bytes(&b);
        assert_eq!(vb.len(), 4 * 48);
        assert_eq!(ib.len(), 6 * 4);
    }
}
