//! 폭탄, 뻑, 쪽 같은 사건에 붙는 화면 효과.
//! 그림은 모두 시작할 때 코드로 그려 텍스처로 만든다.
use crate::game::{Card, Rng};
use crate::gfx::*;
use std::f32::consts::{PI, TAU};

pub const ORANGE: Color = rgb(255, 130, 30);
pub const PINK: Color = rgb(255, 110, 170);
pub const SKY: Color = rgb(120, 210, 255);
pub const MINT: Color = rgb(120, 255, 150);
const DUST: Color = rgb(200, 180, 140);
const PARTY: [Color; 6] = [RED, YELLOW, rgb(70, 200, 120), rgb(80, 150, 255), rgb(240, 120, 220), WHITE];

pub fn alpha(c: Color, a: f32) -> Color {
    Color(c.0, c.1, c.2, (a.clamp(0.0, 1.0) * c.3 as f32) as u8)
}

fn ease_out(p: f32) -> f32 {
    1.0 - (1.0 - p).powi(3)
}

/// 0 에서 올라왔다가 끝에서 사라지는 밝기
fn envelope(p: f32) -> f32 {
    (p * 8.0).min((1.0 - p) * 3.0).clamp(0.0, 1.0)
}

// ───────── 그림 ─────────

fn paint(g: &Gfx, w: i32, h: i32, f: impl Fn(f32, f32) -> Option<Color> + Sync) -> Tex {
    paint_with(g, w, h, 4, f)
}

/// 점마다 색을 정하는 함수를 n x n 으로 샘플링해 매끈한 텍스처를 만든다
pub fn paint_with(g: &Gfx, w: i32, h: i32, n: u32, f: impl Fn(f32, f32) -> Option<Color> + Sync) -> Tex {
    g.image(w, h, &plot(w, h, n, f))
}

/// 점마다 f 를 불러 그림의 색을 계산한다
fn plot(w: i32, h: i32, n: u32, f: impl Fn(f32, f32) -> Option<Color> + Sync) -> Vec<u32> {
    let step = 1.0 / n as f32;
    by_rows(h, w * h * (n * n) as i32, |y, px| {
        for x in 0..w {
            let mut sum = [0u32; 4];
            for k in 0..n * n {
                let (sx, sy) = (((k % n) as f32 + 0.5) * step, ((k / n) as f32 + 0.5) * step);
                if let Some(c) = f(x as f32 + sx, y as f32 + sy) {
                    let a = c.3 as u32;
                    sum = [sum[0] + a, sum[1] + c.0 as u32 * a, sum[2] + c.1 as u32 * a, sum[3] + c.2 as u32 * a];
                }
            }
            let a = sum[0].max(1);
            px.push((sum[0] / (n * n)) << 24 | (sum[1] / a) << 16 | (sum[2] / a) << 8 | (sum[3] / a));
        }
    })
}

pub fn ell(x: f32, y: f32, cx: f32, cy: f32, rx: f32, ry: f32) -> bool {
    ((x - cx) / rx).powi(2) + ((y - cy) / ry).powi(2) < 1.0
}

/// 두 점을 잇는 두께 r 의 막대
pub fn bar(x: f32, y: f32, a: (f32, f32), b: (f32, f32), r: f32) -> bool {
    bar_dist(x, y, a, b) < r
}

/// 두 점을 잇는 선까지의 거리
pub fn bar_dist(x: f32, y: f32, a: (f32, f32), b: (f32, f32)) -> f32 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let t = (((x - a.0) * dx + (y - a.1) * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
    (x - a.0 - t * dx).hypot(y - a.1 - t * dy)
}

fn poop(x: f32, y: f32, main: Color, light: Color, edge: Color) -> Option<Color> {
    let body = |o: f32| {
        ell(x, y, 48.0, 74.0, 38.0 + o, 15.0 + o)
            || ell(x, y, 48.0, 55.0, 28.0 + o, 13.0 + o)
            || ell(x, y, 48.0, 38.0, 18.0 + o, 11.0 + o)
            || bar(x, y, (48.0, 32.0), (55.0, 16.0), 5.0 + o)
    };
    if !body(3.0) {
        return None;
    }
    if !body(0.0) {
        return Some(edge);
    }
    for ex in [37.0, 59.0] {
        if ell(x, y, ex + 1.0, 55.0, 3.5, 4.5) {
            return Some(BLACK);
        }
        if ell(x, y, ex, 54.0, 7.5, 9.0) {
            return Some(WHITE);
        }
    }
    if ell(x, y, 48.0, 69.0, 13.0, 8.0) && y > 69.0 {
        return Some(edge);
    }
    let shine = ell(x, y, 30.0, 70.0, 9.0, 4.0) || ell(x, y, 38.0, 35.0, 6.0, 3.0);
    Some(if shine { light } else { main })
}

pub fn bomb(x: f32, y: f32) -> Option<Color> {
    // 심지 끝은 (82, 10)
    if bar(x, y, (68.0, 32.0), (72.0, 18.0), 3.0) || bar(x, y, (72.0, 18.0), (82.0, 10.0), 3.0) {
        return Some(rgb(225, 190, 130));
    }
    if ell(x, y, 30.0, 40.0, 8.0, 5.0) {
        return Some(rgb(190, 200, 225));
    }
    // 화난 눈썹, 눈, 이빨
    if bar(x, y, (24.0, 50.0), (38.0, 56.0), 2.5) || bar(x, y, (66.0, 50.0), (52.0, 56.0), 2.5) {
        return Some(RED);
    }
    for ex in [33.0, 57.0] {
        if ell(x, y, ex, 63.0, 2.5, 3.0) {
            return Some(BLACK);
        }
        if ell(x, y, ex, 62.0, 6.5, 6.5) {
            return Some(WHITE);
        }
    }
    if (34.0..56.0).contains(&x) && (74.0..81.0).contains(&y) {
        return Some(if (x as i32 - 34) % 6 == 0 { BLACK } else { WHITE });
    }
    if ell(x, y, 45.0, 58.0, 34.0, 34.0) {
        return Some(rgb(45, 48, 62));
    }
    (ell(x, y, 45.0, 58.0, 37.0, 37.0) || bar(x, y, (62.0, 38.0), (68.0, 32.0), 9.0)).then_some(rgb(15, 15, 22))
}

fn lips(x: f32, y: f32) -> Option<Color> {
    let seam = 40.0 + ((x - 64.0) / 14.0).cos() * 3.0;
    let shape = |o: f32| {
        (y < seam && (ell(x, y, 44.0, 38.0, 34.0 + o, 26.0 + o) || ell(x, y, 84.0, 38.0, 34.0 + o, 26.0 + o)))
            || (y >= seam && ell(x, y, 64.0, 38.0, 54.0 + o, 32.0 + o))
    };
    if !shape(3.0) {
        return None;
    }
    if !shape(0.0) || (y - seam).abs() < 2.5 {
        return Some(rgb(110, 0, 35));
    }
    if ell(x, y, 50.0, 56.0, 12.0, 4.0) || ell(x, y, 38.0, 24.0, 8.0, 3.5) {
        return Some(rgb(255, 170, 190));
    }
    Some(rgb(230, 25, 75))
}

fn broom(x: f32, y: f32) -> Option<Color> {
    if y > 124.0 {
        let half = 22.0 + (y - 124.0) * 0.42;
        let ragged = 192.0 + (x * 0.9).sin() * 6.0;
        if (x - 60.0).abs() > half || y > ragged {
            return None;
        }
        let straw = ((x - 60.0) / half * 34.0).sin();
        return Some(if straw > 0.3 { rgb(240, 200, 100) } else { rgb(205, 155, 60) });
    }
    if y > 104.0 {
        let red = (x - 60.0).abs() < 22.0;
        return red.then_some(if (y as i32) % 8 < 2 { WHITE } else { RED });
    }
    ((x - 60.0).abs() < 5.0).then_some(if x < 58.0 { rgb(190, 125, 70) } else { rgb(140, 85, 45) })
}

/// 고도리 새. up = 날개를 든 그림
fn bird(x: f32, y: f32, up: bool) -> Option<Color> {
    let tip = if up { (38.0, 4.0) } else { (36.0, 76.0) };
    if ell(x, y, 78.0, 34.0, 2.5, 2.5) {
        return Some(BLACK);
    }
    for (r, spread) in [(9.0, 0.0), (6.0, 13.0)] {
        if bar(x, y, (50.0, 42.0), (tip.0 - spread, tip.1), r) {
            return Some(if spread > 0.0 { rgb(200, 60, 40) } else { rgb(255, 150, 40) });
        }
    }
    if bar(x, y, (84.0, 37.0), (95.0, 39.0), 3.0) {
        return Some(rgb(255, 230, 90));
    }
    if ell(x, y, 58.0, 48.0, 20.0, 8.0) {
        return Some(WHITE);
    }
    let body = ell(x, y, 54.0, 43.0, 28.0, 14.0) || ell(x, y, 76.0, 36.0, 12.0, 11.0);
    (body || bar(x, y, (30.0, 42.0), (8.0, 34.0), 6.0)).then_some(rgb(225, 70, 45))
}

/// 타오르는 불꽃 한 바퀴의 그림 수와 걸리는 시간
const FIRE_FRAMES: usize = 28;
const FIRE_LOOP: f32 = 1.5;
const FIRE_W: i32 = 192;
const FIRE_H: i32 = 256;

/// 매끄럽게 굽이치는 0.5 안팎의 무늬. 세로로 wrap 칸마다 되풀이된다
fn cloud(x: f32, y: f32, wrap: i32, seed: i32) -> f32 {
    // 격자점마다 정해진 방향(22.5도 간격)으로 기운다
    const DIRS: [(f32, f32); 16] = [
        (1.0, 0.0), (0.924, 0.383), (0.707, 0.707), (0.383, 0.924), (0.0, 1.0), (-0.383, 0.924), (-0.707, 0.707), (-0.924, 0.383),
        (-1.0, 0.0), (-0.924, -0.383), (-0.707, -0.707), (-0.383, -0.924), (0.0, -1.0), (0.383, -0.924), (0.707, -0.707), (0.924, -0.383),
    ];
    let (i, j) = (x.floor(), y.floor());
    let (fx, fy) = (x - i, y - j);
    let (i, j) = (i as i32, j as i32);
    let at = |di: i32, dj: i32| {
        let mut h = ((i + di) * 374761 + (j + dj).rem_euclid(wrap) * 668265 + seed * 69069) as u32;
        h = (h ^ h >> 13).wrapping_mul(1274126177);
        let d = DIRS[((h ^ h >> 16) >> 12 & 15) as usize];
        d.0 * (fx - di as f32) + d.1 * (fy - dj as f32)
    };
    let smooth = |v: f32| v * v * v * (v * (v * 6.0 - 15.0) + 10.0);
    let (u, v) = (smooth(fx), smooth(fy));
    let row = |dj: i32| {
        let a = at(0, dj);
        a + (at(1, dj) - a) * u
    };
    let a = row(0);
    0.5 + 0.8 * (a + (row(1) - a) * v)
}

/// 불꽃 한 점. time 이 0 에서 1 로 가면 무늬가 위로 한 바퀴 흘러 처음으로 이어진다.
/// 비치는 얇은 자락 네 겹이 포개진 모양이다. 자락은 가장자리가 밝고 안쪽으로 갈수록 옅다
fn flame(x: f32, y: f32, time: f32) -> Option<Color> {
    let step = |a: f32, b: f32, v: f32| {
        let t = ((v - a) / (b - a)).clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    };
    let (u, down) = (x / FIRE_W as f32, y / FIRE_H as f32);
    let up = 1.0 - down;
    // 그림의 네 가장자리는 옆 불꽃과 이어지게 옅어진다
    let fade = step(0.0, 0.24, u.min(1.0 - u)) * step(0.0, 0.3, down) * step(0.0, 0.16, up);
    // 위로 갈수록 크게 휘말린다
    let curl = 0.35 + 0.65 * up;
    let mut heat = 0.0;
    for (k, (sx, sy, gain)) in [(3.0, 1.3, 0.95), (4.4, 1.7, 0.7), (2.3, 1.0, 0.6), (5.5, 2.0, 0.45)].into_iter().enumerate() {
        let s = k as i32 * 10;
        let (px, py) = (u * sx + k as f32 * 7.3, down * sy + time * 4.0);
        // 무늬를 두 번 비틀면 끝이 말리고 실처럼 늘어난다
        let (ax, ay) = (cloud(px, py, 4, s + 1) - 0.5, cloud(px + 5.2, py, 4, s + 2) - 0.5);
        let (qx, qy) = (px + ax * 1.7 * curl, py + ay * 1.5 * curl);
        let (bx, by) = (cloud(qx * 2.0, qy * 2.0, 8, s + 3) - 0.5, cloud(qx * 2.0 + 3.1, qy * 2.0, 8, s + 4) - 0.5);
        let (qx, qy) = (qx + bx * 0.6 * curl, qy + by * 0.7 * curl);
        let f = cloud(qx * 1.5, qy, 4, s + 5) * 0.8 + cloud(qx * 3.0, qy * 2.0, 8, s + 6) * 0.2;
        let d = f - (0.44 + 0.26 * up);
        if d > 0.0 {
            heat += gain * (1.05 * step(0.0, 0.045, d) * (-(d - 0.03).max(0.0) * 13.0).exp() + 0.22 * step(0.0, 0.08, d));
        }
    }
    let h = heat * fade;
    if h < 0.004 {
        return None;
    }
    let ramp = [(0.0, rgb(110, 22, 0)), (0.3, rgb(196, 62, 2)), (0.62, rgb(248, 128, 10)), (0.95, rgb(255, 186, 44)), (1.5, rgb(255, 236, 140))];
    let k = ramp.iter().rposition(|r| h >= r.0).unwrap_or(0).min(ramp.len() - 2);
    let (a, b) = (ramp[k], ramp[k + 1]);
    Some(alpha(crate::scenery::mix(a.1, b.1, ((h - a.0) / (b.0 - a.0)).min(1.0)), (h * 1.25).min(1.0)))
}

/// 불꽃 그림을 모두 만든다
fn fire_frames(g: &Gfx) -> Vec<Tex> {
    g.images(FIRE_W, FIRE_H, FIRE_FRAMES, |k| plot(FIRE_W, FIRE_H, 1, |x, y| flame(x, y, k as f32 / FIRE_FRAMES as f32)))
}

pub struct Art {
    /// 타오르는 불꽃을 차례로 담은 그림
    fire: Vec<Tex>,
    glow: Tex,
    ring: Tex,
    bomb: Tex,
    poop: Tex,
    gold: Tex,
    lips: Tex,
    heart: Tex,
    star: Tex,
    coin: Tex,
    broom: Tex,
    birds: [Tex; 2],
    weed: Tex,
}

impl Art {
    pub fn new(g: &Gfx) -> Art {
        let white = |a: f32| Some(alpha(WHITE, a));
        Art {
            fire: fire_frames(g),
            glow: paint(g, 64, 64, |x, y| white((1.0 - (x - 32.0).hypot(y - 32.0) / 32.0).max(0.0).powf(1.6))),
            ring: paint(g, 256, 256, |x, y| {
                let d = (x - 128.0).hypot(y - 128.0) / 128.0;
                white(if d < 0.97 { d.powi(9) } else { 0.0 })
            }),
            bomb: paint(g, 96, 96, bomb),
            poop: paint(g, 96, 96, |x, y| poop(x, y, rgb(140, 85, 35), rgb(200, 145, 85), rgb(65, 35, 12))),
            gold: paint(g, 96, 96, |x, y| poop(x, y, rgb(255, 200, 40), rgb(255, 250, 190), rgb(150, 90, 0))),
            lips: paint(g, 128, 76, lips),
            heart: paint(g, 48, 48, |x, y| {
                let (u, v) = ((x - 24.0) / 18.0, (22.0 - y) / 18.0);
                ((u * u + v * v - 1.0).powi(3) < u * u * v * v * v).then_some(WHITE)
            }),
            star: paint(g, 48, 48, |x, y| {
                let (u, v) = (x - 24.0, y - 24.0);
                let a = (u.atan2(-v) + TAU).rem_euclid(TAU / 5.0) - PI / 5.0;
                (u.hypot(v) < 10.0 + 13.0 * (a.abs() / (PI / 5.0)).powf(1.3)).then_some(WHITE)
            }),
            coin: paint(g, 48, 48, |x, y| match (x - 24.0).hypot(y - 24.0) {
                d if d > 23.0 => None,
                d if d > 20.0 => Some(rgb(150, 95, 0)),
                d if d > 15.0 => Some(rgb(255, 225, 90)),
                _ if (x - 24.0).abs() < 5.0 && (y - 24.0).abs() < 5.0 => Some(rgb(120, 75, 0)),
                _ => Some(rgb(240, 180, 30)),
            }),
            broom: paint(g, 120, 200, broom),
            birds: [true, false].map(|up| paint(g, 100, 84, |x, y| bird(x, y, up))),
            weed: paint(g, 96, 96, |x, y| {
                let (u, v) = (x - 48.0, y - 48.0);
                (0..9).find_map(|i| {
                    let (s, c) = (i as f32 * 0.72).sin_cos();
                    let d = ((u * c + v * s) / (44.0 - i as f32 * 2.0)).hypot((v * c - u * s) / (16.0 + i as f32 * 3.0));
                    ((d - 1.0).abs() < 0.07).then_some(if i % 2 == 0 { rgb(190, 145, 80) } else { rgb(130, 92, 45) })
                })
            }),
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn line(&self, g: &Gfx, a: (f32, f32), b: (f32, f32), w: f32, c: Color, add: bool) {
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        g.slab((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0, dx.hypot(dy) + w * 0.5, w, dy.atan2(dx).to_degrees(), c, add);
    }

    /// 밑동 가운데가 (x, y) 인 불꽃 하나. phase 로 서로 다르게 일렁인다
    #[allow(clippy::too_many_arguments)]
    fn fire(&self, g: &Gfx, x: f32, y: f32, w: f32, h: f32, angle: f32, t: f32, phase: f32, a: f32) {
        let k = ((t / FIRE_LOOP + phase).rem_euclid(1.0) * FIRE_FRAMES as f32) as usize % FIRE_FRAMES;
        // 기울여도 밑동은 제자리에 둔다
        let (s, c) = angle.to_radians().sin_cos();
        g.blit(self.fire[k], x + s * h / 2.0, y - c * h / 2.0, w, h, angle, alpha(WHITE, a), false);
    }

    /// x 부터 너비 w 만큼 이어진 불길. 밑동이 y 이고 h 는 가장 높이 오르는 높이
    #[allow(clippy::too_many_arguments)]
    pub fn blaze(&self, g: &Gfx, x: f32, y: f32, w: f32, h: f32, t: f32, a: f32) {
        self.dying_blaze(g, x, y, w, h, t, a, 1.0);
    }

    /// left 가 1 에서 0 으로 가면 불꽃의 수와 자리는 그대로인 채 주저앉아 꺼진다
    #[allow(clippy::too_many_arguments)]
    fn dying_blaze(&self, g: &Gfx, x: f32, y: f32, w: f32, h: f32, t: f32, a: f32, left: f32) {
        let a = a * (left * 2.0).min(1.0);
        // 작은 불은 무늬가 자잘해 보이지 않게 넓게 편다
        let each = (h * (1.7 - h / 250.0).clamp(0.85, 1.5)).min(w);
        let n = ((w - each) / (each * 0.45)).ceil() as i32 + 1;
        let gap = if n > 1 { (w - each) / (n - 1) as f32 } else { 0.0 };
        g.blit(self.glow, x + w / 2.0, y - h * 0.2, w * 1.3, h * 2.0, 0.0, alpha(rgb(255, 80, 10), a * 0.5), true);
        for i in 0..n {
            let f = i as f32;
            let tall = h * left * (0.74 + 0.26 * (t * 3.1 + f * 2.3).sin() * (t * 1.9 + f * 1.1).cos());
            // 밑동이 자로 그은 듯 나란하지 않게 한다
            let foot = y + (f * 2.7).sin() * h * 0.05;
            self.fire(g, x + each / 2.0 + gap * f, foot, each, tall, 0.0, t, f * 0.37, a);
        }
    }

    /// 뻑 더미 표시: 작은 똥, 냄새, 파리
    pub fn stink(&self, g: &Gfx, x: f32, y: f32, t: f32) {
        for k in 0..3 {
            let rise = (t * 0.5 + k as f32 / 3.0).fract();
            let bx = x - 22.0 + k as f32 * 22.0;
            for i in 0..7 {
                let yy = y - 24.0 - rise * 36.0 - i as f32 * 4.0;
                let sway = (yy * 0.16 + t * 3.0 + k as f32).sin() * 5.0;
                g.blit(self.glow, bx + sway, yy, 11.0, 11.0, 0.0, alpha(rgb(190, 215, 70), (1.0 - rise) * 0.7), false);
            }
        }
        let bob = (t * 4.0).sin() * 2.0;
        g.blit(self.poop, x, y - bob / 2.0, 54.0, 54.0 + bob, 0.0, WHITE, false);
        for k in 0..2 {
            let a = t * (4.0 + k as f32) + k as f32 * 2.0;
            let (fx, fy) = (x + a.cos() * 42.0, y - 14.0 + (a * 1.7).sin() * 22.0);
            let flap = 5.0 + (t * 60.0).sin() * 3.0;
            for s in [-4.0, 4.0] {
                g.blit(self.glow, fx + s, fy - 4.0, 9.0, flap + 4.0, 0.0, WHITE, false);
            }
            g.slab(fx, fy, 6.0, 5.0, 0.0, BLACK, false);
        }
    }

    /// 고를 부른 사람의 이름판 둘레에 타오르는 불. left 는 꺼지지 않고 남은 정도(0~1)
    #[allow(clippy::too_many_arguments)]
    pub fn fire_strip(&self, g: &Gfx, x: f32, y: f32, w: f32, level: u32, t: f32, left: f32) {
        self.dying_blaze(g, x, y, w, 74.0 + 12.0 * level.min(6) as f32, t, 1.0, left);
    }

    /// 고가 쌓인 판에 은은히 도는 열기. level 은 부른 횟수를 따라 서서히 오르내리는 값(0~6)이다.
    /// 패 밑에 깔린다. 달빛이 달아오르고 불티가 떠오르며, 두 번째부터 달에서 열기가 번지고
    /// 세 번째부터 가장자리가 붉게 숨쉬고 네 번째부터 바닥 끝에 낮은 불길이 인다
    pub fn simmer(&self, g: &Gfx, level: f32, t: f32, quality: f32) {
        if level < 0.02 {
            return;
        }
        let v = g.view();
        let (left, top, wide, high) = (v.x as f32, v.y as f32, v.w as f32, v.h as f32);
        let k = level.min(6.0);
        // n 번째 고부터 서서히 나타나는 정도
        let from = |n: f32| (k - n + 1.0).clamp(0.0, 1.0);
        let (mx, my) = (640.0, 362.0);
        // 심장이 뛰듯 두 박자로 두근거린다. 빠르기는 그대로 두어야 횟수가 바뀔 때 튀지 않는다
        let beat = (t * 2.4).sin().max(0.0).powi(3) + 0.5 * (t * 2.4 - 1.1).sin().max(0.0).powi(3);
        let size = 640.0 + 30.0 * beat;
        g.blit(self.glow, mx, my, size, size, 0.0, alpha(rgb(255, 96, 30), from(1.0) * (0.07 + 0.03 * k + 0.012 * k * beat)), true);
        if k > 1.0 {
            for i in 0..2 {
                let q = (t * 0.22 + i as f32 / 2.0).fract();
                let size = 464.0 + 420.0 * q;
                let a = from(2.0) * (0.05 + 0.022 * k) * (1.0 - q) * (q * 8.0).min(1.0);
                g.blit(self.ring, mx, my, size, size, 0.0, alpha(rgb(255, 140, 60), a), true);
            }
        }
        if k > 2.0 {
            let a = from(3.0) * (0.05 + 0.03 * k) * (0.75 + 0.25 * beat);
            for x in [left, left + wide] {
                g.blit(self.glow, x, top + high / 2.0, 300.0, high * 1.5, 0.0, alpha(rgb(255, 50, 14), a), true);
            }
        }
        if k > 3.0 {
            self.blaze(g, left - 30.0, top + high + 16.0, wide + 60.0, 46.0 + 16.0 * (k - 3.0), t * 0.7, from(4.0) * 0.5);
        }
        // 흔들리며 떠오르는 불티. 시간만으로 자리가 정해진다
        let most = k * 9.0 * quality;
        for i in 0..most.ceil() as i32 {
            let f = i as f32;
            let rise = (t * (0.07 + (f * 0.013) % 0.06) + f * 0.381).fract();
            let x = left + (f * 0.618).fract() * wide + (t * 1.1 + f * 1.7).sin() * 22.0;
            let y = top + high * (1.04 - rise * 0.95);
            let size = 7.0 + (f * 3.1) % 7.0;
            let blink = 0.7 + 0.3 * (t * 5.0 + f * 2.0).sin();
            let a = (most - f).min(1.0) * (1.0 - rise) * (rise * 10.0).min(1.0) * blink * 0.85;
            g.blit(self.glow, x, y, size * 2.6, size * 2.6, 0.0, alpha(rgb(255, 90, 20), a * 0.45), true);
            g.blit(self.glow, x, y, size, size, 0.0, alpha(rgb(255, 200, 110), a), true);
        }
    }
}

// ───────── 움직임 ─────────

/// '3고!' 가 떨어져 찍히기까지 걸리는 시간
pub const STAMP_FALL: f32 = 0.28;

/// 고를 부르면 떨어지는 불덩이가 땅에 닿는 때(초). 다섯 번째부터 떨어진다
pub fn meteors(level: u32) -> Vec<f32> {
    let n = [0, 3, 5][(level.clamp(4, 6) - 4) as usize];
    (0..n).map(|i| STAMP_FALL + 0.42 + 0.24 * i as f32).collect()
}
/// 불덩이가 떨어지는 데 걸리는 시간
pub const METEOR: f32 = 0.42;

/// 고를 부를수록 뜨거워지는 색
pub fn heat(level: u32) -> Color {
    let c = [rgb(255, 196, 70), rgb(255, 164, 44), rgb(255, 128, 34), rgb(255, 92, 28), rgb(255, 62, 24), rgb(255, 226, 120)];
    c[(level.clamp(1, 6) - 1) as usize]
}

/// 11월의 거대한 똥이 바닥에 닿기까지 걸리는 시간
pub const BIG_FALL: f32 = 0.55;

#[derive(Clone, Copy)]
pub enum Look {
    Confetti,
    Text(&'static str),
    Glow, // 빛나는 점
    Puff, // 연기, 먼지
    Blob, // 튀는 덩어리
    Heart,
    Star,
    Coin,
    Poop,
    Gold, // 황금 똥
}

/// 날아다니는 조각
struct Bit {
    look: Look,
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    gravity: f32,
    drag: f32,
    size: f32,
    grow: f32,
    angle: f32,
    spin: f32,
    life: f32,
    full: f32,
    color: Color,
}

/// 한 지점에서 조각을 흩뿌리는 방법
#[derive(Clone, Copy)]
pub struct Spray {
    pub look: Look,
    pub n: usize,
    pub speed: f32,
    /// 위로 치솟는 속도
    pub lift: f32,
    pub gravity: f32,
    pub drag: f32,
    pub size: f32,
    pub grow: f32,
    pub life: f32,
    pub color: Color,
}

impl Spray {
    pub const fn new(look: Look, n: usize, speed: f32, size: f32, life: f32, color: Color) -> Spray {
        Spray { look, n, speed, lift: 0.0, gravity: 0.0, drag: 1.5, size, grow: 0.0, life, color }
    }
}

#[derive(Clone, Copy)]
pub enum Scene {
    Bomb { from: (f32, f32) },
    Ring { size: f32, color: Color },
    Scorch { size: f32 },
    Poop,
    /// 11월 뻑: 화면을 뒤덮는 거대한 똥
    BigPoop,
    Gold,
    /// 11월 뻑을 먹을 때: 거대한 황금 똥
    BigGold,
    /// 하늘에서 쏟아지는 똥 (Look::Poop) 이나 황금 똥 (Look::Gold)
    Rain { look: Look },
    Kiss,
    Bolt { seed: u32 },
    Broom,
    Halo { color: Color },
    Reveal { cards: [Card; 3] },
    Flames { level: u32 },
    /// 하늘에서 떨어지는 불덩이. 자리는 떨어질 곳이다
    Meteor,
    /// 고를 부른 횟수가 위에서 떨어져 쾅 찍힌다. 부를수록 크고 오래 떤다
    Stamp { level: u32 },
    Rocket { color: Color },
    Loot { from: (f32, f32) },
    Birds,
    Ribbon { color: Color },
    Weed,
    /// 패가 바닥을 때리는 순간. 세기 1 = 짝이 맞았을 때
    Slap { power: f32 },
}

struct Item {
    scene: Scene,
    x: f32,
    y: f32,
    t: f32, // 음수면 아직 시작 전
    dur: f32,
}

pub struct Effects {
    items: Vec<Item>,
    bits: Vec<Bit>,
    flash: f32,
    flash_color: Color,
    rng: Rng,
    time: f32,
    /// 1 이면 모든 조각을, 작을수록 적게 그린다
    pub quality: f32,
    frame: f32, // 최근 프레임 시간 평균(초)
    /// 여백까지 창에 보이는 범위. 화면을 가로지르거나 뒤덮는 효과가 쓴다
    pub view: Rect,
}

fn arc(from: (f32, f32), to: (f32, f32), height: f32, p: f32) -> (f32, f32) {
    (from.0 + (to.0 - from.0) * p, from.1 + (to.1 - from.1) * p - height * 4.0 * p * (1.0 - p))
}

/// 오른쪽 위 하늘에서 비스듬히 떨어지는 불덩이의 자리
fn falling(x: f32, y: f32, top: f32, p: f32) -> (f32, f32) {
    let far = (y - top + 120.0) * (1.0 - p);
    (x + far * 0.55, y - far)
}

impl Effects {
    pub fn new(seed: u64) -> Effects {
        Effects { items: vec![], bits: vec![], flash: 0.0, flash_color: WHITE, rng: Rng::new(seed), time: 0.0, quality: 1.0, frame: 0.0, view: Rect::new(0, 0, 1280, 800) }
    }

    pub fn clear(&mut self) {
        self.items.clear();
        self.bits.clear();
        self.flash = 0.0;
    }

    pub fn add(&mut self, scene: Scene, x: f32, y: f32, delay: f32, dur: f32) {
        self.items.push(Item { scene, x, y, t: -delay, dur });
    }

    #[cfg(test)]
    pub fn idle(&self) -> bool {
        self.items.is_empty() && self.bits.is_empty() && self.flash == 0.0
    }

    pub fn flash(&mut self, strength: f32, color: Color) {
        self.flash = self.flash.max(strength);
        self.flash_color = color;
    }

    /// 이 자리에 똥이 떨어지는 중인가
    pub fn dropping(&self, x: f32, y: f32) -> bool {
        self.items.iter().any(|i| matches!(i.scene, Scene::Poop | Scene::BigPoop) && i.x == x && i.y == y)
    }

    /// 느린 컴퓨터에서는 조각 수를 줄여 진행이 끊기지 않게 한다
    pub fn adapt(&mut self, frame_secs: f32) {
        self.frame += (frame_secs.min(0.2) - self.frame) * 0.08;
        if self.frame > 0.028 {
            self.quality = (self.quality - frame_secs * 0.8).max(0.25);
        } else if self.frame < 0.021 {
            self.quality = (self.quality + frame_secs * 0.05).min(1.0);
        }
    }

    pub fn spray(&mut self, x: f32, y: f32, s: Spray) {
        // 남는 소수점은 확률로 돌려 한 개씩 뿌릴 때도 같은 비율로 준다
        let n = (s.n as f32 * self.quality + self.rng.unit()) as usize;
        for _ in 0..n.min(s.n) {
            let a = self.rng.unit() * TAU;
            let v = s.speed * (0.15 + 0.85 * self.rng.unit());
            let life = s.life * (0.5 + 0.5 * self.rng.unit());
            self.bits.push(Bit {
                look: s.look,
                x,
                y,
                vx: a.cos() * v,
                vy: a.sin() * v - s.lift,
                gravity: s.gravity,
                drag: s.drag,
                size: s.size * (0.6 + 0.6 * self.rng.unit()),
                grow: s.grow,
                angle: self.rng.unit() * 360.0,
                spin: (self.rng.unit() - 0.5) * 500.0,
                life,
                full: life,
                color: s.color,
            });
        }
    }

    /// 색종이 또는 글자 뿌리기
    pub fn burst(&mut self, x: f32, y: f32, n: usize, look: Look) {
        for _ in 0..n {
            let color = PARTY[self.rng.below(PARTY.len())];
            let s = Spray::new(look, 1, 600.0, 11.0, 2.0, color);
            self.spray(x, y, Spray { lift: 220.0, gravity: 700.0, drag: 0.0, ..s });
        }
    }

    pub fn explode(&mut self, x: f32, y: f32, power: f32) {
        self.flash(0.65 * power, rgb(255, 235, 190));
        self.add(Scene::Scorch { size: 260.0 * power }, x, y, 0.0, 5.0);
        self.add(Scene::Ring { size: 900.0 * power, color: rgb(255, 230, 170) }, x, y, 0.0, 0.6);
        self.add(Scene::Ring { size: 560.0 * power, color: ORANGE }, x, y, 0.08, 0.6);
        let n = |k: f32| (k * power) as usize;
        let smoke = Spray::new(Look::Puff, n(26.0), 260.0 * power, 60.0, 1.8, rgb(70, 62, 60));
        self.spray(x, y, Spray { lift: 70.0, gravity: -60.0, drag: 2.5, grow: 70.0, ..smoke });
        for (speed, size, color) in [(420.0, 110.0, rgb(255, 60, 10)), (300.0, 90.0, ORANGE), (170.0, 80.0, YELLOW)] {
            let fire = Spray::new(Look::Glow, n(20.0), speed * power, size, 0.7, color);
            self.spray(x, y, Spray { drag: 4.0, grow: 60.0, ..fire });
        }
        let ember = Spray::new(Look::Glow, n(50.0), 900.0 * power, 14.0, 1.4, rgb(255, 180, 60));
        self.spray(x, y, Spray { lift: 200.0, gravity: 700.0, drag: 0.8, ..ember });
        let rubble = Spray::new(Look::Blob, n(22.0), 650.0 * power, 12.0, 1.4, rgb(60, 40, 30));
        self.spray(x, y, Spray { lift: 260.0, gravity: 1100.0, drag: 0.4, ..rubble });
        self.burst(x, y, n(9.0), Look::Text("펑"));
    }

    pub fn splat(&mut self, x: f32, y: f32) {
        self.add(Scene::Ring { size: 320.0, color: rgb(170, 120, 60) }, x, y + 20.0, 0.0, 0.4);
        for c in [rgb(120, 72, 28), rgb(160, 105, 50)] {
            let s = Spray::new(Look::Blob, 22, 420.0, 17.0, 1.1, c);
            self.spray(x, y + 20.0, Spray { lift: 260.0, gravity: 1100.0, drag: 0.3, ..s });
        }
        let gas = Spray::new(Look::Puff, 12, 120.0, 46.0, 1.6, rgb(165, 190, 60));
        self.spray(x, y, Spray { lift: 40.0, gravity: -40.0, grow: 40.0, ..gas });
    }

    /// 11월의 거대한 똥이 떨어진 순간
    pub fn dung_blast(&mut self, x: f32, y: f32) {
        self.flash(0.6, rgb(150, 100, 30));
        for (delay, size, color) in [(0.0, 1100.0, rgb(210, 160, 80)), (0.12, 800.0, rgb(170, 190, 60)), (0.24, 520.0, rgb(170, 120, 60))] {
            self.add(Scene::Ring { size, color }, x, y, delay, 0.6);
        }
        for (n, speed, c) in [(50, 900.0, rgb(120, 72, 28)), (40, 700.0, rgb(160, 105, 50)), (20, 500.0, rgb(200, 145, 85))] {
            let s = Spray::new(Look::Blob, n, speed, 26.0, 1.6, c);
            self.spray(x, y, Spray { lift: 380.0, gravity: 1100.0, drag: 0.3, ..s });
        }
        let gas = Spray::new(Look::Puff, 34, 380.0, 90.0, 2.0, rgb(165, 190, 60));
        self.spray(x, y, Spray { lift: 50.0, gravity: -50.0, grow: 70.0, ..gas });
        self.burst(x, y, 9, Look::Text("뿌직"));
        self.add(Scene::Rain { look: Look::Poop }, x, y, 0.35, 1.1);
    }

    /// 불이 꺼진 이름판에서 피어오르는 김
    pub fn douse(&mut self, r: Rect) {
        for k in 0..5 {
            let x = r.x as f32 + r.w as f32 * (k as f32 + 0.5) / 5.0;
            let steam = Spray::new(Look::Puff, 5, 45.0, 34.0, 1.7, rgb(176, 182, 186));
            self.spray(x, r.y as f32 + 8.0, Spray { lift: 60.0, gravity: -50.0, grow: 42.0, ..steam });
        }
    }

    /// 담요에서 풀썩 오르는 먼지와 불티
    pub fn slam(&mut self, x: f32, y: f32, power: f32) {
        self.add(Scene::Slap { power }, x, y, 0.0, 0.28);
        let n = |k: f32| (k * power) as usize;
        let dust = Spray::new(Look::Puff, n(16.0), 330.0 * power, 30.0, 0.6, DUST);
        self.spray(x, y + 20.0, Spray { drag: 5.0, grow: 60.0, ..dust });
        let spark = Spray::new(Look::Glow, n(22.0), 640.0 * power, 13.0, 0.55, rgb(255, 205, 90));
        self.spray(x, y, Spray { lift: 160.0, gravity: 900.0, ..spark });
    }

    /// 폭탄 패 한 장 한 장의 타격
    pub fn smash(&mut self, x: f32, y: f32, power: f32) {
        self.flash(0.22 * power, rgb(255, 240, 200));
        self.add(Scene::Ring { size: 520.0 * power, color: ORANGE }, x, y, 0.0, 0.4);
        let n = |k: f32| (k * power) as usize;
        let rubble = Spray::new(Look::Blob, n(12.0), 520.0 * power, 10.0, 0.9, rgb(60, 40, 30));
        self.spray(x, y, Spray { lift: 260.0, gravity: 1200.0, drag: 0.4, ..rubble });
    }

    /// 고의 횟수가 찍히는 순간 불똥과 불덩이가 터진다. 부를수록 크다
    pub fn go_hit(&mut self, x: f32, y: f32, level: u32, power: f32) {
        let k = (0.6 + 0.16 * level.min(6) as f32) * power;
        // 거듭 찍힐 때는 눈이 부시지 않게 처음 한 번만 번쩍인다
        if power >= 1.0 {
            self.flash(0.1 + 0.03 * level.min(6) as f32, rgb(255, 150, 60));
        }
        for i in 0..level.min(3) {
            self.add(Scene::Ring { size: (420.0 + 260.0 * i as f32) * k, color: heat(level) }, x, y, i as f32 * 0.08, 0.55);
        }
        let n = |v: f32| (v * k) as usize;
        for (count, speed, size, color) in [(16.0, 420.0, 120.0, rgb(255, 50, 8)), (12.0, 300.0, 90.0, ORANGE)] {
            let fire = Spray::new(Look::Glow, n(count), speed * k, size, 0.7, color);
            self.spray(x, y, Spray { lift: 90.0, drag: 3.0, grow: 40.0, ..fire });
        }
        self.embers(x, y, n(70.0), 760.0 * k);
    }

    /// 튀어 오르는 불똥
    fn embers(&mut self, x: f32, y: f32, n: usize, speed: f32) {
        for color in [rgb(255, 120, 30), rgb(255, 200, 90)] {
            let s = Spray::new(Look::Glow, n / 2, speed, 11.0, 1.5, color);
            self.spray(x, y, Spray { lift: 220.0, gravity: 260.0, drag: 1.2, ..s });
        }
    }

    /// 불덩이가 떨어져 터진다
    fn meteor_hit(&mut self, x: f32, y: f32) {
        self.add(Scene::Scorch { size: 200.0 }, x, y, 0.0, 1.6);
        self.add(Scene::Ring { size: 420.0, color: ORANGE }, x, y, 0.0, 0.45);
        let fire = Spray::new(Look::Glow, 14, 330.0, 90.0, 0.6, rgb(255, 80, 14));
        self.spray(x, y, Spray { lift: 80.0, drag: 3.0, grow: 50.0, ..fire });
        self.embers(x, y, 30, 520.0);
    }

    pub fn hearts(&mut self, x: f32, y: f32) {
        self.add(Scene::Ring { size: 380.0, color: PINK }, x, y, 0.0, 0.5);
        for c in [PINK, rgb(255, 60, 100), rgb(255, 190, 215)] {
            let s = Spray::new(Look::Heart, 10, 260.0, 34.0, 1.9, c);
            self.spray(x, y, Spray { lift: 90.0, gravity: -130.0, ..s });
        }
    }

    pub fn sparks(&mut self, x: f32, y: f32, color: Color) {
        self.add(Scene::Ring { size: 300.0, color }, x, y, 0.0, 0.35);
        let s = Spray::new(Look::Glow, 40, 620.0, 16.0, 0.8, color);
        self.spray(x, y, Spray { lift: 120.0, gravity: 600.0, ..s });
    }

    pub fn stars(&mut self, x: f32, y: f32, n: usize) {
        for c in [YELLOW, MINT, WHITE] {
            let s = Spray::new(Look::Star, n / 3, 330.0, 28.0, 1.4, c);
            self.spray(x, y, Spray { lift: 120.0, gravity: 260.0, ..s });
        }
    }

    pub fn coins(&mut self, x: f32, y: f32, n: usize) {
        let s = Spray::new(Look::Coin, n, 420.0, 30.0, 2.2, WHITE);
        self.spray(x, y, Spray { lift: 480.0, gravity: 1000.0, drag: 0.2, ..s });
    }

    pub fn firework(&mut self, x: f32, y: f32, color: Color) {
        self.spray(x, y, Spray::new(Look::Glow, 1, 0.0, 260.0, 0.35, WHITE));
        for (n, speed, c) in [(70, 420.0, color), (30, 230.0, WHITE)] {
            let s = Spray::new(Look::Glow, n, speed, 17.0, 1.5, c);
            self.spray(x, y, Spray { gravity: 170.0, ..s });
        }
    }

    /// 창에 보이는 범위: 왼쪽, 위, 너비, 아래
    fn edges(&self) -> (f32, f32, f32, f32) {
        let v = self.view;
        (v.x as f32, v.y as f32, v.w as f32, (v.y + v.h) as f32)
    }

    /// 여러 발의 폭죽을 차례로 쏘아 올린다
    pub fn fireworks(&mut self, n: usize) {
        for i in 0..n {
            let x = 160.0 + self.rng.unit() * 960.0;
            let y = 90.0 + self.rng.unit() * 230.0;
            let color = PARTY[self.rng.below(5)];
            self.add(Scene::Rocket { color }, x, y, i as f32 * 0.28, 0.6);
        }
    }

    pub fn update(&mut self, dt: f32) {
        self.time += dt;
        let (left, top, wide, bottom) = self.edges();
        self.flash = (self.flash - dt * 2.2).max(0.0);
        for b in &mut self.bits {
            b.life -= dt;
            let slow = (-b.drag * dt).exp();
            b.vx *= slow;
            b.vy = b.vy * slow + b.gravity * dt;
            b.x += b.vx * dt;
            b.y += b.vy * dt;
            b.size += b.grow * dt;
            b.angle += b.spin * dt;
        }
        self.bits.retain(|b| b.life > 0.0 && b.y < bottom + 60.0);

        // 장면이 진행되면서 흘리는 조각
        let mut items = std::mem::take(&mut self.items);
        for i in &mut items {
            i.t += dt;
            let p = i.t / i.dur;
            if !(0.0..1.0).contains(&p) {
                if let (true, Scene::Rocket { color }) = (p >= 1.0, i.scene) {
                    self.firework(i.x, i.y, color);
                }
                if p >= 1.0 && matches!(i.scene, Scene::Meteor) {
                    self.meteor_hit(i.x, i.y);
                }
                continue;
            }
            // 화면 주사율과 상관없이 초당 rate 개
            let roll = self.rng.unit();
            let count = |rate: f32| (rate * dt + roll) as usize;
            match i.scene {
                Scene::Bomb { from } => {
                    let n = count(90.0);
                    let (x, y) = arc(from, (i.x, i.y), 170.0, p);
                    let s = Spray::new(Look::Glow, n, 150.0, 15.0, 0.4, rgb(255, 210, 90));
                    self.spray(x + 30.0, y - 40.0, s);
                }
                Scene::Broom => {
                    let n = count(70.0);
                    let s = Spray::new(Look::Puff, n, 130.0, 34.0, 1.0, DUST);
                    self.spray(300.0 + 700.0 * p, 480.0, Spray { lift: 60.0, grow: 50.0, ..s });
                    let n = count(18.0);
                    let s = Spray::new(Look::Star, n, 200.0, 24.0, 0.9, YELLOW);
                    self.spray(280.0 + 700.0 * p, 400.0, Spray { lift: 80.0, ..s });
                }
                Scene::Weed => {
                    let n = count(24.0);
                    let s = Spray::new(Look::Puff, n, 50.0, 26.0, 1.0, DUST);
                    self.spray(left - 60.0 + (wide + 120.0) * p, i.y + 40.0, Spray { lift: 30.0, grow: 40.0, ..s });
                }
                Scene::Flames { level } => {
                    // 불길 위로 날리는 불똥
                    for _ in 0..count((30.0 + 26.0 * level.min(6) as f32) * wide / 1280.0) {
                        let x = left + self.rng.unit() * wide;
                        let c = [ORANGE, YELLOW, rgb(255, 90, 20)][self.rng.below(3)];
                        let s = Spray::new(Look::Glow, 1, 90.0, 10.0, 1.6, c);
                        self.spray(x, bottom - 60.0, Spray { lift: 260.0 + 50.0 * level.min(6) as f32, gravity: -60.0, drag: 0.4, ..s });
                    }
                }
                Scene::Meteor => {
                    let (x, y) = falling(i.x, i.y, top, p);
                    let s = Spray::new(Look::Glow, count(80.0), 70.0, 46.0, 0.45, rgb(255, 96, 20));
                    self.spray(x, y, Spray { grow: -40.0, ..s });
                }
                Scene::Rain { look } => {
                    for _ in 0..count(42.0 * wide / 1280.0) {
                        let x = left + self.rng.unit() * wide;
                        let s = Spray::new(look, 1, 60.0, 58.0, 2.6, WHITE);
                        self.spray(x, top - 40.0, Spray { lift: -260.0, gravity: 700.0, drag: 0.0, ..s });
                    }
                }
                Scene::Loot { from } => {
                    let n = count(60.0);
                    let (x, y) = arc(from, (i.x, i.y), 120.0, ease_out(p));
                    self.spray(x, y, Spray::new(Look::Glow, n, 50.0, 14.0, 0.5, YELLOW));
                }
                _ => {}
            }
        }
        items.retain(|i| i.t < i.dur);
        items.append(&mut self.items); // 터진 폭죽 등이 새로 만든 장면
        self.items = items;
    }

    /// 카드 아래에 깔리는 것
    pub fn draw_under(&self, g: &Gfx, art: &Art) {
        for i in self.items.iter().filter(|i| i.t >= 0.0) {
            if let Scene::Scorch { size } = i.scene {
                let a = envelope(i.t / i.dur) * 0.85;
                g.blit(art.glow, i.x, i.y, size, size * 0.75, 0.0, alpha(Color(10, 5, 0, 255), a), false);
                g.blit(art.glow, i.x, i.y, size * 0.6, size * 0.45, 0.0, alpha(ORANGE, a - i.t * 0.5), true);
            }
        }
    }

    pub fn draw(&self, g: &mut Gfx, art: &Art, cards: &[Tex]) {
        for i in self.items.iter().filter(|i| i.t >= 0.0) {
            self.draw_item(g, art, cards, i);
        }
        for b in &self.bits {
            let fade = (b.life / b.full * 2.0).min(1.0);
            let c = alpha(b.color, fade);
            let s = b.size;
            match b.look {
                Look::Confetti => {
                    let flip = 0.25 + 0.75 * (b.life * 14.0).sin().abs();
                    g.slab(b.x, b.y, s * flip, 9.0, b.angle, c, false);
                }
                Look::Text(t) => g.outlined(b.x as i32, b.y as i32, 30, c, t),
                Look::Glow => g.blit(art.glow, b.x, b.y, s, s, 0.0, c, true),
                Look::Puff => g.blit(art.glow, b.x, b.y, s, s, 0.0, alpha(c, 0.55), false),
                Look::Blob => {
                    let stretch = 1.0 + b.vx.hypot(b.vy) / 900.0;
                    let a = b.vy.atan2(b.vx).to_degrees();
                    // glow 를 겹쳐 가장자리가 또렷한 덩어리로 만든다
                    for _ in 0..3 {
                        g.blit(art.glow, b.x, b.y, s * 1.6 * stretch, s * 1.6, a, c, false);
                    }
                }
                Look::Heart => g.blit(art.heart, b.x, b.y, s, s, (b.life * 6.0).sin() * 18.0, c, false),
                Look::Star => g.blit(art.star, b.x, b.y, s, s, b.angle, c, false),
                Look::Poop => g.blit(art.poop, b.x, b.y, s, s, (b.life * 7.0).sin() * 25.0, c, false),
                Look::Gold => g.blit(art.gold, b.x, b.y, s, s, (b.life * 7.0).sin() * 25.0, c, false),
                Look::Coin => g.blit(art.coin, b.x, b.y, s * (b.life * 9.0).cos().abs().max(0.12), s, 0.0, c, false),
            }
        }
        if self.flash > 0.0 {
            g.cover(alpha(self.flash_color, self.flash));
        }
    }

    fn draw_item(&self, g: &mut Gfx, art: &Art, cards: &[Tex], i: &Item) {
        let (x, y, t) = (i.x, i.y, i.t);
        let p = (t / i.dur).min(1.0);
        let (left, top, wide, bottom) = self.edges();
        match i.scene {
            Scene::Bomb { from } => {
                let (bx, by) = arc(from, (x, y), 170.0, p);
                // 터지기 직전에 부풀며 붉어진다
                let swell = 1.0 + 0.45 * p * p + 0.08 * (t * 50.0).sin() * p;
                let s = 110.0 * swell;
                let heat = (255.0 * (1.0 - 0.6 * p * p)) as u8;
                let tilt = (t * 14.0).sin() * 14.0;
                g.blit(art.glow, bx, y + 50.0, 120.0 * p, 34.0 * p, 0.0, Color(0, 0, 0, 150), false);
                g.blit(art.bomb, bx, by, s, s, tilt, Color(255, heat, heat, 255), false);
                let (sin, cos) = tilt.to_radians().sin_cos();
                let (ox, oy) = (0.354 * s, -0.396 * s);
                let (fx, fy) = (bx + ox * cos - oy * sin, by + ox * sin + oy * cos);
                let f = 50.0 + 24.0 * (t * 70.0).sin();
                g.blit(art.glow, fx, fy, f, f, 0.0, ORANGE, true);
                g.blit(art.star, fx, fy, f * 0.6, f * 0.6, t * 900.0, YELLOW, true);
            }
            Scene::Ring { size, color } => {
                let s = size * ease_out(p);
                g.blit(art.ring, x, y, s, s, 0.0, alpha(color, 1.0 - p), true);
            }
            Scene::Scorch { .. } | Scene::Rain { .. } => {}
            Scene::Poop => {
                let fall = 0.35;
                if t < fall {
                    let q = t / fall;
                    g.blit(art.poop, x, y - 420.0 * (1.0 - q * q), 130.0, 155.0, 0.0, WHITE, false);
                } else {
                    // 철퍼덕 눌렸다가 출렁인 뒤 작은 표시로 줄어든다
                    let u = t - fall;
                    let wob = (-u * 5.0).exp() * (u * 24.0).cos() * 0.5;
                    let shrink = ((u - 0.9) / (i.dur - fall - 0.9)).clamp(0.0, 1.0);
                    let s = 150.0 + (54.0 - 150.0) * shrink;
                    let h = s * (1.0 - wob);
                    g.blit(art.poop, x, y + (s - h) / 2.0, s * (1.0 + wob), h, 0.0, WHITE, false);
                }
            }
            Scene::BigPoop => {
                g.cover(alpha(BLACK, envelope(p) * 0.5));
                if t < BIG_FALL {
                    // 그림자가 커지다가 화면 밖에서 뚝 떨어진다
                    let q = (t / BIG_FALL).powi(2);
                    g.blit(art.glow, x, y + 70.0, 420.0 * q, 120.0 * q, 0.0, Color(0, 0, 0, 230), false);
                    g.blit(art.poop, x, y - 90.0 - (760.0 - top) * (1.0 - q), 330.0, 400.0, 0.0, WHITE, false);
                } else {
                    let u = t - BIG_FALL;
                    let wob = (-u * 3.6).exp() * (u * 20.0).cos() * 0.5;
                    let shrink = ((u - 1.5) / (i.dur - BIG_FALL - 1.5)).clamp(0.0, 1.0).powi(2);
                    let s = 360.0 + (54.0 - 360.0) * shrink;
                    let h = s * (1.0 - wob);
                    // 바닥에 닿은 채로 출렁이다가 작은 표시로 줄어든다
                    let foot = y + 90.0 + (27.0 - 90.0) * shrink;
                    g.blit(art.poop, x, foot - h / 2.0, s * (1.0 + wob), h, 0.0, WHITE, false);
                }
            }
            Scene::BigGold => {
                // 더미에서 솟아올라 화면 가운데에서 크게 빛난다
                let a = envelope(p);
                g.cover(alpha(BLACK, a * 0.45));
                let q = ease_out((p * 2.5).min(1.0));
                let (cx, cy) = (x + (640.0 - x) * q, y + (380.0 - y) * q);
                self.halo(g, art, cx, cy, 900.0, alpha(YELLOW, a * 0.8));
                g.blit(art.glow, cx, cy, 620.0 * q, 620.0 * q, 0.0, alpha(ORANGE, a * 0.7), true);
                let s = (90.0 + 240.0 * q) * (1.0 + 0.05 * (t * 16.0).sin());
                g.blit(art.gold, cx, cy, s, s, (t * 7.0).sin() * 10.0, alpha(WHITE, a), false);
            }
            Scene::Gold => {
                let a = envelope(p);
                let rise = ease_out(p) * 110.0;
                self.halo(g, art, x, y - rise, 230.0, alpha(YELLOW, a * 0.8));
                let s = 90.0 + 70.0 * ease_out((p * 2.0).min(1.0));
                g.blit(art.gold, x, y - rise, s, s, (t * 9.0).sin() * 12.0, alpha(WHITE, a), false);
            }
            Scene::Kiss => {
                // 양쪽에서 다가와 쪽! 하고 만난 뒤 하나로 합쳐진다
                let meet = 0.35;
                if t < meet {
                    let d = 230.0 * (1.0 - (t / meet).powi(2)) + 20.0;
                    for (s, tilt) in [(-1.0, 12.0), (1.0, -12.0)] {
                        g.blit(art.lips, x + s * d, y, 120.0, 72.0, tilt, WHITE, false);
                    }
                } else {
                    let u = t - meet;
                    let s = 1.6 + 0.9 * (-u * 7.0).exp() * (u * 22.0).cos();
                    let a = ((1.0 - p) * 3.0).min(1.0);
                    g.blit(art.lips, x, y, 128.0 * s, 76.0 * s, (u * 8.0).sin() * 6.0, alpha(WHITE, a), false);
                }
            }
            Scene::Bolt { seed } => {
                // 몇 프레임마다 모양이 바뀌는 번개
                let mut r = Rng::new(((seed as u64) << 20) + (t * 22.0) as u64 * 7919 + 77);
                for _ in 0..4 {
                    r.next();
                }
                let a = 1.0 - p * p;
                let mut at = (x + (r.unit() - 0.5) * 160.0, top - 10.0);
                for k in 1..=9 {
                    let q = k as f32 / 9.0;
                    let jitter = if k == 9 { 0.0 } else { (r.unit() - 0.5) * 110.0 };
                    let to = (at.0 + (x - at.0) * q + jitter, top + (y - top) * q);
                    art.line(g, at, to, 26.0, alpha(rgb(60, 130, 255), a * 0.4), true);
                    art.line(g, at, to, 9.0, alpha(SKY, a), true);
                    art.line(g, at, to, 4.0, alpha(WHITE, a), false);
                    if k % 3 == 0 {
                        let fork = (to.0 + (r.unit() - 0.5) * 200.0, to.1 + 60.0);
                        art.line(g, to, fork, 4.0, alpha(SKY, a * 0.8), true);
                    }
                    at = to;
                }
                g.blit(art.glow, x, y, 260.0, 260.0, 0.0, alpha(SKY, a), true);
            }
            Scene::Broom => {
                let sway = (p * TAU * 3.0).sin();
                let bx = 300.0 + 700.0 * p + sway * 70.0;
                g.blit(art.broom, bx, 360.0 - sway.abs() * 16.0, 180.0, 300.0, 14.0 + sway * 24.0, alpha(WHITE, envelope(p)), false);
            }
            Scene::Halo { color } => self.halo(g, art, x, y, 900.0, alpha(color, envelope(p) * 0.55)),
            Scene::Reveal { cards: shown } => {
                let a = envelope(p);
                g.cover(alpha(BLACK, a * 0.5));
                self.halo(g, art, x, y, 420.0, alpha(YELLOW, a * 0.7));
                let grow = ease_out((p * 5.0).min(1.0)) * ((1.0 - p) * 6.0).min(1.0);
                let (w, h) = (118.0 * grow, 184.0 * grow);
                let jolt = (t * 48.0).sin();
                for (k, &c) in shown.iter().enumerate() {
                    let side = k as f32 - 1.0;
                    let cx = x + side * 128.0 * grow + jolt * 13.0;
                    let cy = y + side.abs() * 16.0 + (t * 39.0 + k as f32).cos() * 9.0;
                    g.blit(cards[c as usize], cx, cy, w, h, side * 11.0 + jolt * 7.0, WHITE, false);
                }
                for s in [-1.0, 1.0] {
                    for k in 0..3 {
                        let ax = x + s * (215.0 + k as f32 * 20.0 + jolt * 8.0);
                        let half = 46.0 + k as f32 * 14.0;
                        art.line(g, (ax, y - half), (ax + s * 14.0, y), 5.0, alpha(WHITE, a), false);
                        art.line(g, (ax + s * 14.0, y), (ax, y + half), 5.0, alpha(WHITE, a), false);
                    }
                }
            }
            Scene::Flames { level } => {
                // 아래에서 화르륵 솟는다. 네 번째부터는 양옆도, 여섯 번째부터는 위쪽도 타오른다
                let n = level.min(6) as f32;
                let up = ease_out((p * 4.0).min(1.0)) * ((1.0 - p) * 4.0).min(1.0);
                let h = (100.0 + 58.0 * n) * up;
                let a = up.min(1.0);
                if level >= 4 {
                    let tall = (bottom - top) * (0.55 + 0.12 * (n - 4.0)) * up;
                    for (x, tilt) in [(left + 30.0, 5.0), (left + wide - 30.0, -5.0)] {
                        for k in 0..2 {
                            let f = k as f32;
                            art.fire(g, x + (f - 0.5) * 50.0, bottom + 20.0, 300.0, tall * (1.0 - 0.25 * f), tilt, t, 0.2 + f * 0.45 + x * 0.001, a * 0.9);
                        }
                    }
                }
                if level >= 6 {
                    // 위쪽 가장자리에서 거꾸로 드리운 불
                    for k in 0..14 {
                        let f = k as f32;
                        art.fire(g, left + wide * (f + 0.5) / 14.0, top - 14.0, wide / 6.0, (165.0 + 35.0 * (f * 2.3).sin()) * up, 180.0, t, f * 0.31, a * 0.8);
                    }
                }
                art.blaze(g, left - 40.0, bottom + 24.0, wide + 80.0, h.max(1.0), t, a);
            }
            Scene::Meteor => {
                let (mx, my) = falling(x, y, top, p);
                art.fire(g, mx - 8.0, my + 34.0, 150.0, 260.0, 29.0, t, 0.3, 1.0);
                g.blit(art.glow, mx, my, 130.0, 130.0, 0.0, ORANGE, true);
                g.blit(art.glow, mx, my, 64.0, 64.0, 0.0, rgb(255, 244, 200), true);
            }
            Scene::Stamp { level } => {
                let n = level.min(6) as f32;
                let u = t - STAMP_FALL;
                let fall = (t / STAMP_FALL).min(1.0).powi(2);
                // 떨어지며 작아지고, 찍힌 뒤에는 출렁이다가 부를수록 심하게 떤다
                let wob = if u > 0.0 { 0.22 * (-u * 6.0).exp() * (u * 26.0).cos() } else { 1.1 * (1.0 - fall) };
                let gone = ((i.dur - t) / 0.3).clamp(0.0, 1.0);
                let size = (104.0 + 17.0 * n) * (1.0 + wob) * (1.0 + 0.3 * (1.0 - gone));
                let jolt = if u > 0.0 { (n - 1.0) * 1.7 * gone } else { 0.0 };
                let (cx, cy) = (x + (t * 71.0).sin() * jolt, y - 260.0 * (1.0 - fall) + (t * 83.0).cos() * jolt);
                let a = fall.max(0.15).min(gone);
                // 글자 뒤에서 이글이글 타오른다
                let burn = if u > 0.0 { 0.6 + 0.4 * ease_out((u * 4.0).min(1.0)) } else { 0.6 };
                let wide = size * 2.7;
                art.blaze(g, cx - wide / 2.0, cy + size * 0.55, wide, size * (1.35 + 0.17 * n) * burn, t, a);
                // 여섯 번째부터는 금빛과 붉은빛을 오간다
                let c = if level >= 6 { crate::scenery::mix(heat(level), rgb(255, 90, 50), 0.5 - 0.5 * (t * 9.0).cos()) } else { heat(level) };
                // 글자 그림을 크기마다 만들지 않게 띄엄띄엄 바꾼다
                g.outlined(cx as i32, cy as i32, (size / 8.0) as u32 * 8, alpha(c, a), &format!("{level}고!"));
                // 글자 밑동을 핥는 불
                art.blaze(g, cx - wide * 0.45, cy + size * 0.66, wide * 0.9, size * (0.42 + 0.04 * n) * burn, t + 0.4, a * 0.85);
            }
            Scene::Rocket { color } => {
                let q = ease_out(p);
                let ry = bottom + 20.0 + (y - bottom - 20.0) * q;
                art.line(g, (x, ry + 70.0 * (1.0 - p) + 8.0), (x, ry), 5.0, alpha(color, 0.8), true);
                g.blit(art.glow, x, ry, 34.0, 34.0, 0.0, WHITE, true);
            }
            Scene::Loot { from } => {
                for k in 0..4 {
                    let q = ease_out((p * 1.3 - k as f32 * 0.09).clamp(0.0, 1.0));
                    let (cx, cy) = arc(from, (x, y), 120.0, q);
                    let w = 38.0 * (t * 11.0 + k as f32).cos().abs().max(0.15);
                    g.blit(art.coin, cx, cy, w, 38.0, 0.0, WHITE, false);
                }
            }
            Scene::Birds => {
                for k in 0..3 {
                    let f = k as f32;
                    let bx = left - 120.0 - f * 130.0 + (wide + 520.0) * p;
                    let by = y + (f - 1.0) * 85.0 + (t * 5.0 + f * 2.0).sin() * 26.0;
                    let wing = art.birds[((t * 11.0 + f * 0.6) as usize) % 2];
                    g.blit(wing, bx, by, 190.0, 160.0, (t * 5.0 + f * 2.0).cos() * 8.0, WHITE, false);
                }
            }
            Scene::Ribbon { color } => {
                // 왼쪽에서 풀려 나와 오른쪽으로 빠져나가는 비단 띠
                let (head, tail) = (ease_out((p * 2.2).min(1.0)), ((p - 0.6) / 0.4).clamp(0.0, 1.0));
                for lane in 0..3 {
                    let l = lane as f32;
                    let (x0, x1) = (left + wide * tail, left + wide * head);
                    let steps = ((x1 - x0) / 8.0).ceil().max(0.0) as i32;
                    let (mut silk, mut upper, mut lower) = (vec![], vec![], vec![]);
                    for k in 0..=steps {
                        let sx = (x0 + k as f32 * 8.0).min(x1);
                        let wave = sx * 0.009 + t * 5.0 + l * 1.8;
                        let ry = y + (l - 1.0) * 125.0 + wave.sin() * 34.0;
                        let lit = 0.72 + 0.28 * wave.cos();
                        let c = Color((color.0 as f32 * lit) as u8, (color.1 as f32 * lit) as u8, (color.2 as f32 * lit) as u8, 235);
                        let gold = Color(255, 230, 140, 220);
                        silk.push(((sx, ry - 23.0), (sx, ry + 23.0), c));
                        upper.push(((sx, ry - 18.0), (sx, ry - 15.0), gold));
                        lower.push(((sx, ry + 15.0), (sx, ry + 18.0), gold));
                    }
                    [silk, upper, lower].iter().for_each(|b| g.band(b));
                }
            }
            Scene::Weed => {
                let hop = (t * 7.0).sin().abs() * 46.0;
                let wx = left - 60.0 + (wide + 120.0) * p;
                g.blit(art.glow, wx, y + 52.0, 110.0, 24.0, 0.0, Color(0, 0, 0, 130), false);
                g.blit(art.weed, wx, y - hop, 110.0, 110.0, t * 420.0, WHITE, false);
                for k in 0..7 {
                    let f = k as f32;
                    let lx = (f * 210.0 + t * 900.0) % (wide + 220.0) + left - 100.0;
                    let ly = 130.0 + f * 83.0;
                    art.line(g, (lx - 90.0, ly), (lx, ly), 3.0, alpha(WHITE, envelope(p) * 0.35), false);
                }
            }
            Scene::Slap { power } => {
                let q = ease_out(p);
                let fade = 1.0 - p;
                // 첫 순간의 번쩍임과 넓게 퍼지는 충격파
                let core = 330.0 * power * (1.0 - p * 3.0).max(0.0);
                g.blit(art.glow, x, y, core, core * 0.8, 0.0, rgb(255, 245, 200), true);
                let wide = 90.0 + 330.0 * power * q;
                g.blit(art.ring, x, y, wide, wide * 0.72, 0.0, alpha(rgb(255, 235, 180), fade), true);
            }
        }
    }

    /// 은은하게 숨 쉬는 둥근 금빛 후광과 그 안에서 반짝이는 별.
    /// 전범기를 떠올리게 하므로 빛줄기가 방사형으로 뻗는 무늬는 쓰지 않는다
    fn halo(&self, g: &Gfx, art: &Art, x: f32, y: f32, len: f32, c: Color) {
        let wide = len * (1.5 + 0.06 * (self.time * 3.0).sin());
        g.blit(art.glow, x, y, wide, wide, 0.0, c, true);
        let n = if self.quality < 0.6 { 9 } else { 18 };
        for k in 0..n {
            // 줄을 이루지 않게 고루 흩고, 저마다 다른 때에 반짝인다
            let f = k as f32;
            let (s, cos) = (f * 2.4).sin_cos();
            let r = len * 0.6 * ((f + 1.5) / (n as f32 + 1.0)).sqrt();
            let shine = (self.time * 3.2 + f * 1.9).sin().max(0.0);
            let size = (len * 0.045).clamp(14.0, 34.0) * shine;
            g.blit(art.star, x + cos * r, y + s * r, size, size, 0.0, c, true);
        }
    }
}
