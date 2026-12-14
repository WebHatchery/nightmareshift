//! Procedural first-person windscreen for the experimental rainy fare.
use macroquad::prelude::*;

const HORIZON: f32 = 0.43;

#[cfg(not(target_arch = "wasm32"))]
pub fn draw(width: f32, height: f32, time: f32, wipers: bool, reduced_motion: bool) {
    draw_weather(
        vec2(width, height),
        time,
        wipers,
        reduced_motion,
        1.0,
        0.0,
        true,
    );
}

pub(super) fn draw_weather(
    size: Vec2,
    time: f32,
    wipers: bool,
    reduced_motion: bool,
    rain: f32,
    fog: f32,
    headlights: bool,
) {
    let (width, height) = (size.x, size.y);
    if width <= 0.0 || height <= 0.0 {
        return;
    }
    let view = View { width, height };
    let travel = if reduced_motion { 0.36 } else { time * 0.26 };
    view.sky();
    view.street(travel, rain < 0.1 || wipers);
    if !headlights {
        view.rect(0.0, HORIZON, 1.0, 0.38, rgba(0.005, 0.014, 0.024, 0.68));
    }
    if fog > 0.0 {
        view.rect(
            0.0,
            HORIZON - 0.17,
            1.0,
            0.37,
            rgba(0.24, 0.31, 0.34, fog * 0.52),
        );
    }
    view.glass(if reduced_motion { 1.6 } else { time }, wipers, rain);
    if wipers && !reduced_motion {
        view.wipers(time);
    }
    view.cab();
}

#[derive(Clone, Copy)]
struct View {
    width: f32,
    height: f32,
}

impl View {
    fn pt(self, x: f32, y: f32) -> Vec2 {
        vec2(x * self.width, y * self.height)
    }

    fn rect(self, x: f32, y: f32, w: f32, h: f32, color: Color) {
        let p = self.pt(x, y);
        draw_rectangle(p.x, p.y, w * self.width, h * self.height, color);
    }

    fn line(self, a: Vec2, b: Vec2, width: f32, color: Color) {
        draw_line(a.x, a.y, b.x, b.y, width * self.height, color);
    }

    fn quad(self, points: [(f32, f32); 4], color: Color) {
        let [a, b, c, d] = points.map(|(x, y)| self.pt(x, y));
        draw_triangle(a, b, c, color);
        draw_triangle(a, c, d, color);
    }

    fn sky(self) {
        for i in 0..26 {
            let f = i as f32 / 25.0;
            self.rect(
                0.0,
                f * HORIZON,
                1.0,
                HORIZON / 25.0 + 0.002,
                rgb(0.025 + f * 0.064, 0.038 + f * 0.11, 0.057 + f * 0.12),
            );
        }
        for i in 0..36 {
            let x = (i as f32 + 0.4 * noise(i, 11)) / 36.0;
            let central = (x - 0.49).abs().min(0.4) / 0.4;
            let top = HORIZON - (0.02 + 0.16 * central) * (0.24 + 0.76 * noise(i, 3));
            let wide = 0.013 + 0.031 * noise(i, 9);
            self.rect(
                x,
                top,
                wide,
                HORIZON - top + 0.015,
                rgb(0.024, 0.040, 0.057),
            );
            for j in 0..4 {
                if noise(i, j + 17) > 0.61 {
                    let sill = top + (j as f32 + 1.0) * 0.016;
                    if sill < HORIZON - 0.014 {
                        self.rect(
                            x + wide * 0.27,
                            sill,
                            wide * 0.20,
                            0.004,
                            rgba(0.56, 0.42, 0.23, 0.19),
                        );
                    }
                }
            }
        }
    }

    fn street(self, travel: f32, wipers: bool) {
        self.rect(0.0, HORIZON, 1.0, 1.0 - HORIZON, rgb(0.028, 0.044, 0.053));
        self.quad(
            [
                (0.469, HORIZON),
                (0.527, HORIZON),
                (1.09, 0.92),
                (-0.09, 0.92),
            ],
            rgb(0.072, 0.088, 0.105),
        );
        // Layer several low-opacity light cones rather than a hard-edge spotlight.
        for i in 0..9 {
            let spread = 0.51 - i as f32 * 0.042;
            self.quad(
                [
                    (0.490, HORIZON + 0.017),
                    (0.506, HORIZON + 0.017),
                    (0.50 + spread, 0.92),
                    (0.50 - spread, 0.92),
                ],
                rgba(0.52, 0.60, 0.57, if wipers { 0.033 } else { 0.023 }),
            );
        }
        for side in [-1.0, 1.0] {
            let x = 0.5 + side * 0.022;
            self.line(
                self.pt(x, HORIZON),
                self.pt(0.5 + side * 0.46, 0.82),
                0.0018,
                rgba(0.57, 0.62, 0.57, 0.45),
            );
        }
        for i in (0..14).rev() {
            let near = (travel + i as f32 / 14.0).rem_euclid(1.0);
            let far = (near - 0.036).max(0.0);
            let y = HORIZON + 0.42 * near * near;
            let y_far = HORIZON + 0.42 * far * far;
            let thick = 0.0064 * near * near + 0.0004;
            let far_thick = 0.0064 * far * far + 0.0004;
            let x = 0.498 - near * near * 0.042;
            let x_far = 0.498 - far * far * 0.042;
            self.quad(
                [
                    (x_far - far_thick, y_far),
                    (x_far + far_thick, y_far),
                    (x + thick, y),
                    (x - thick, y),
                ],
                rgba(0.81, 0.71, 0.44, (near * 0.75).clamp(0.10, 0.62)),
            );
        }
        for i in 0..5 {
            let p = (travel + i as f32 * 0.2).rem_euclid(1.0);
            self.street_lamp(-1.0, p);
            self.street_lamp(1.0, (p + 0.10).rem_euclid(1.0));
        }
    }

    fn street_lamp(self, side: f32, p: f32) {
        let depth = p * p;
        let bend = 0.022 + 0.50 * depth;
        let base = HORIZON + 0.38 * depth;
        let top = base - 0.31 * p;
        let pole = 0.5 + side * bend;
        let bulb = pole - side * (0.049 * depth + 0.003);
        let fade = (p * 4.0).min(1.0) * ((1.0 - p) * 10.0).min(1.0);
        let upper = self.pt(pole, top);
        self.line(
            self.pt(pole, base),
            upper,
            0.005 * p,
            rgba(0.012, 0.019, 0.029, fade),
        );
        self.line(
            upper,
            self.pt(bulb, top),
            0.004 * p,
            rgba(0.020, 0.031, 0.038, fade),
        );
        let light = self.pt(bulb, top);
        for k in (1..=5).rev() {
            draw_circle(
                light.x,
                light.y,
                self.height * (0.0017 + 0.005 * p) * k as f32,
                rgba(0.98, 0.56, 0.27, fade * 0.055),
            );
        }
        let streak = 0.018 * depth;
        self.quad(
            [
                (bulb - streak * 0.18, base),
                (bulb + streak * 0.18, base),
                (bulb + streak, base + 0.12 * depth),
                (bulb - streak, base + 0.12 * depth),
            ],
            rgba(0.89, 0.49, 0.25, fade * 0.15),
        );
        draw_circle(
            light.x,
            light.y,
            self.height * (0.0013 + 0.0038 * p),
            rgba(1.00, 0.82, 0.55, fade * 0.83),
        );
    }

    fn glass(self, time: f32, wipers: bool, rain: f32) {
        self.rect(
            0.0,
            0.0,
            1.0,
            0.81,
            rgba(0.12, 0.23, 0.29, (if wipers { 0.05 } else { 0.22 }) * rain),
        );
        for i in 0..(156.0 * rain) as u32 {
            let x = noise(i, 6);
            let y = 0.11 + 0.67 * (noise(i, 1) + time * (0.22 + 0.32 * noise(i, 8))).fract();
            let len = 0.008 + 0.052 * noise(i, 4);
            let swept = (0.10..0.90).contains(&x) && y > 0.24;
            let alpha = (0.045 + 0.18 * noise(i, 15)) * if wipers && swept { 0.23 } else { 1.0 };
            self.line(
                self.pt(x, y),
                self.pt(x - len * 0.18, y + len),
                0.0013,
                rgba(0.61, 0.76, 0.83, alpha),
            );
        }
    }

    fn wipers(self, time: f32) {
        let phase = (time * 0.55).rem_euclid(1.0);
        let sweep = if phase < 0.6 {
            (phase * std::f32::consts::PI / 0.6).sin().powi(2)
        } else {
            0.0
        };
        for root in [0.41, 0.76] {
            let angle = 0.23 + sweep * 1.19;
            let origin = self.pt(root, 0.803);
            let middle = self.pt(root - 0.16 * angle.cos(), 0.803 - 0.25 * angle.sin());
            let tip = self.pt(root - 0.25 * angle.cos(), 0.803 - 0.38 * angle.sin());
            self.line(origin, middle, 0.0070, rgb(0.019, 0.027, 0.034));
            self.line(middle, tip, 0.0080, rgb(0.014, 0.018, 0.024));
            self.line(
                middle + Vec2::Y,
                tip + Vec2::Y,
                0.0016,
                rgb(0.25, 0.29, 0.31),
            );
        }
    }

    fn cab(self) {
        let shell = rgb(0.016, 0.023, 0.033);
        let trim = rgb(0.090, 0.112, 0.128);
        self.quad([(0.0, 0.0), (1.0, 0.0), (1.0, 0.155), (0.0, 0.105)], shell);
        self.quad(
            [(0.0, 0.0), (0.065, 0.10), (0.16, 0.84), (0.0, 0.90)],
            shell,
        );
        self.quad(
            [(0.945, 0.111), (1.0, 0.0), (1.0, 0.89), (0.86, 0.84)],
            shell,
        );
        self.quad([(0.0, 0.74), (1.0, 0.74), (1.0, 1.0), (0.0, 1.0)], shell);
        self.quad(
            [(0.0, 0.72), (0.23, 0.768), (0.77, 0.768), (1.0, 0.72)],
            shell,
        );
        self.quad(
            [(0.0, 0.726), (0.23, 0.776), (0.77, 0.776), (1.0, 0.726)],
            trim,
        );
        self.line(self.pt(0.066, 0.109), self.pt(0.147, 0.747), 0.003, trim);
        self.line(self.pt(0.952, 0.133), self.pt(0.872, 0.746), 0.003, trim);
        self.rect(0.0, 0.81, 1.0, 0.19, rgb(0.021, 0.031, 0.040));
    }
}

fn rgba(r: f32, g: f32, b: f32, a: f32) -> Color {
    Color::new(r, g, b, a)
}

fn rgb(r: f32, g: f32, b: f32) -> Color {
    rgba(r, g, b, 1.0)
}

fn noise(i: u32, salt: u32) -> f32 {
    let n = i.wrapping_mul(0x2c1b_3c6d) ^ salt.wrapping_mul(0x297a_2d39);
    let n = (n ^ (n >> 15)).wrapping_mul(0x1b87_3593);
    ((n ^ (n >> 13)) & 0xffff) as f32 / 65_535.0
}
