//! 달빛 아래 먹빛 바닥. 시작할 때 한 번 그려 두고 매 프레임 붙이기만 해서 가볍다.
//! 화투패의 빨강, 검정, 흰색이 돋보이도록 나머지는 모두 채도를 낮춘다.
use crate::effects::{alpha, bar_dist, ell, paint_with};
use crate::gfx::*;
use std::f32::consts::TAU;

/// 글자와 가는 선에 쓰는 한지색, 흐린 한지색, 강조하는 놋쇠색
pub const PAPER: Color = rgb(238, 230, 212);
pub const FAINT: Color = Color(238, 230, 212, 200);
/// 묻는 창의 바탕색
pub const PANEL_FILL: Color = rgb(24, 34, 39);
pub const BRASS: Color = rgb(222, 178, 104);
const INK: Color = rgb(20, 27, 31);

pub fn mix(a: Color, b: Color, t: f32) -> Color {
    let t = t.clamp(0.0, 1.0);
    let f = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t) as u8;
    Color(f(a.0, b.0), f(a.1, b.1), f(a.2, b.2), 255)
}

/// 둥근 사각형 가장자리까지의 거리 (안쪽이 음수)
pub fn round_dist(x: f32, y: f32, w: f32, h: f32, r: f32) -> f32 {
    let (dx, dy) = ((x - w / 2.0).abs() - w / 2.0 + r, (y - h / 2.0).abs() - h / 2.0 + r);
    dx.max(0.0).hypot(dy.max(0.0)) + dx.max(dy).min(0.0) - r
}

/// 매화 가지: (시작, 끝, 굵기)
const BRANCH: [((f32, f32), (f32, f32), f32); 10] = [
    ((1160.0, -240.0), (960.0, 20.0), 8.0), // 위쪽 여백에서 뻗어 들어온다
    ((960.0, 20.0), (900.0, 96.0), 7.0),
    ((900.0, 96.0), (822.0, 142.0), 5.5),
    ((822.0, 142.0), (760.0, 212.0), 4.2),
    ((760.0, 212.0), (672.0, 246.0), 2.8),
    ((672.0, 246.0), (604.0, 238.0), 1.6),
    ((822.0, 142.0), (742.0, 134.0), 2.6),
    ((742.0, 134.0), (690.0, 158.0), 1.5),
    ((760.0, 212.0), (770.0, 286.0), 2.2),
    ((770.0, 286.0), (742.0, 332.0), 1.3),
];
const BLOSSOMS: [(f32, f32, f32); 9] = [
    (604.0, 238.0, 9.0), (650.0, 240.0, 12.0), (690.0, 160.0, 11.0), (736.0, 130.0, 8.0), (742.0, 334.0, 9.0),
    (772.0, 268.0, 12.0), (716.0, 232.0, 8.0), (850.0, 122.0, 12.0), (806.0, 166.0, 9.0),
];

/// 바닥 그림의 범위. 이보다 넓은 창에서는 가장자리와 같은 색으로 이어 칠한다
const GROUND: Rect = Rect { x: -384, y: -240, w: 2048, h: 1280 };
const EDGE: Color = rgb(17, 27, 34);

fn ground(x: f32, y: f32) -> Color {
    // 가운데로 모이는 부드러운 빛
    let far = ((x - 640.0) / 820.0).hypot((y - 380.0) / 560.0);
    let mut c = mix(rgb(44, 72, 74), rgb(15, 25, 32), far.powf(1.25));
    // 보름달: 바탕보다 조금 밝을 뿐인 원
    let m = (x - 640.0).hypot(y - 362.0);
    let moon = rgb(116, 132, 118);
    c = mix(c, moon, 0.20 * (-(m - 232.0).max(0.0) / 70.0).exp());
    if m < 233.0 {
        let blot = ((x * 0.013).sin() + (y * 0.017 + x * 0.006).cos()) * 0.03;
        c = mix(c, moon, (0.27 + blot) * (233.0 - m).min(1.0));
    }
    // 먹으로 친 가지. 멀수록 흐리다
    if (560.0..1180.0).contains(&x) && y < 350.0 {
        // 가장자리 한 점은 걸친 만큼만 칠한다
        let rough = ((x + y) * 0.21).sin() * 0.7;
        let ink = BRANCH.iter().map(|&(a, b, r)| r + rough - bar_dist(x, y, a, b) + 0.5).fold(0.0, f32::max);
        c = mix(c, rgb(12, 20, 25), 0.62 * ink.min(1.0));
        for (bx, by, r) in BLOSSOMS {
            let (u, v) = (x - bx, y - by);
            let d = u.hypot(v) / r;
            let petal = 0.62 + 0.38 * ((v.atan2(u) + bx) * 2.5).cos().abs();
            let cover = |edge: f32| ((edge - d) * r + 0.5).clamp(0.0, 1.0);
            c = mix(c, rgb(226, 158, 160), (0.72 - d * 0.25).max(0.0) * cover(petal));
            c = mix(c, BRASS, 0.7 * cover(0.2));
        }
    }
    // 천의 결
    let weave = (x * 1.9).sin() * (y * 1.9).sin() * 0.012;
    let dust = ((x.floor() * 12.9898 + y.floor() * 78.233).sin() * 43758.547).rem_euclid(1.0) * 0.022;
    mix(c, WHITE, (weave + dust).max(0.0))
}

/// 피 개수 숫자 0~9 (League Spartan, SIL OFL 1.1). tools/make_digits.py 로 만든다
const DIGITS: &[u8] = include_bytes!("../assets/digits.bin");
const DIGIT_H: i32 = 36;

/// 그림자까지 담은 동그란 배지. 80 x 80 가운데 반지름 32
fn badge(x: f32, y: f32, gold: bool) -> Option<Color> {
    let d = (x - 40.0).hypot(y - 40.0);
    if d > 32.0 {
        let s = (x - 40.0).hypot(y - 43.0);
        return Some(Color(0, 0, 0, (150.0 * (1.0 - (s - 29.0).max(0.0) / 8.0).max(0.0).powi(2)) as u8));
    }
    // 위에서 빛을 받은 듯 위는 밝고 아래는 어둡다
    let (top, bottom, rim) = if gold {
        (rgb(252, 226, 160), rgb(214, 158, 76), rgb(128, 82, 30))
    } else {
        (rgb(58, 76, 82), rgb(22, 32, 38), rgb(196, 160, 100))
    };
    Some(if d > 29.5 { rim } else { mix(top, bottom, (y - 10.0) / 60.0) })
}

pub struct Scenery {
    ground: Tex,
    petal: Tex,
    soft: Tex,
    /// 어두운 배지, 금빛 배지
    badges: [Tex; 2],
    /// 숫자 그림과 그 너비
    digits: Vec<(Tex, i32)>,
}

impl Scenery {
    pub fn new(g: &Gfx) -> Scenery {
        let mut rest = DIGITS;
        let digits = (0..10)
            .map(|_| {
                let w = rest[0] as i32;
                let (px, tail) = rest[1..].split_at((w * DIGIT_H) as usize);
                rest = tail;
                let px: Vec<u32> = px.iter().map(|&a| (a as u32) << 24 | 0xFF_FFFF).collect();
                (g.image(w, DIGIT_H, &px), w)
            })
            .collect();
        Scenery {
            ground: paint_with(g, GROUND.w, GROUND.h, 1, |x, y| Some(ground(x + GROUND.x as f32, y + GROUND.y as f32))),
            petal: paint_with(g, 32, 32, 4, |x, y| {
                // 끝이 갈라진 꽃잎
                let body = ell(x, y, 16.0, 17.0, 9.0 - (y - 17.0) * 0.25, 13.0) && !(y < 9.0 && (x - 16.0).abs() < (9.0 - y) * 0.8);
                body.then(|| mix(rgb(246, 222, 218), rgb(222, 150, 152), y / 30.0))
            }),
            // 네모난 것 둘레의 부드러운 빛, 그림자
            soft: paint_with(g, 96, 128, 1, |x, y| {
                let d = round_dist(x - 16.0, y - 16.0, 64.0, 96.0, 10.0);
                Some(alpha(WHITE, (1.0 - d.max(0.0) / 16.0).max(0.0).powi(2)))
            }),
            badges: [false, true].map(|gold| paint_with(g, 80, 80, 4, |x, y| badge(x, y, gold))),
            digits,
        }
    }

    pub fn draw(&self, g: &Gfx, t: f32, quality: f32, shake: (i32, i32)) {
        let v = g.view();
        g.cover(EDGE);
        g.sprite(self.ground, Rect::new(GROUND.x + shake.0, GROUND.y + shake.1, GROUND.w, GROUND.h), 0.0, 255);
        // 드문드문 날리는 꽃잎. 시간만으로 자리가 정해진다
        for k in 0..(11.0 * quality) as usize {
            let f = k as f32;
            let y = (f * 173.0 + t * (18.0 + (f * 7.3) % 16.0)) % (v.h + 60) as f32 + (v.y - 30) as f32;
            let x = (f * 271.0 + t * 13.0 + (t * 0.7 + f).sin() * 46.0).rem_euclid((v.w + 60) as f32) + (v.x - 30) as f32;
            let size = 11.0 + (f * 3.7) % 8.0;
            let turn = 0.35 + 0.65 * (t * 1.3 + f).sin().abs();
            g.blit(self.petal, x, y, size * turn, size, t * 32.0 + f * 50.0, Color(255, 255, 255, 170), false);
        }
    }

    /// 내 차례에 켜지는 내 자리의 불빛. 창 아래쪽 h 만큼을 따뜻하게 물들이고 위에 놋쇠 줄을 두른다
    pub fn my_side(&self, g: &Gfx, h: i32, on: f32, t: f32) {
        if on < 0.01 {
            return;
        }
        let v = g.view();
        let (l, r, bottom) = (v.x as f32, (v.x + v.w) as f32, (v.y + v.h) as f32);
        let top = bottom - h as f32;
        // 천천히 숨 쉬듯 밝기가 바뀐다
        let on = on * (0.9 + 0.1 * (t * 2.6).sin());
        let row = |y: f32, c: Color, a: f32| ((l, y), (r, y), alpha(c, a * on));
        let (near, deep) = (rgb(150, 98, 44), rgb(96, 56, 26));
        g.band(&[row(top - 26.0, BRASS, 0.0), row(top, BRASS, 0.22)]);
        g.band(&[row(top, near, 0.85), row(bottom, deep, 0.85)]);
        g.band(&[row(top - 1.5, BRASS, 1.0), row(top + 1.5, BRASS, 1.0)]);
    }

    /// 이름과 점수, 가진 돈. 차례인 사람은 놋쇠색으로 채운다
    pub fn plate(&self, g: &mut Gfx, r: Rect, active: bool, name: &str, note: &str, money: &str) {
        let (fill, strong, weak) = if active { (BRASS, INK, Color(20, 27, 31, 190)) } else { (Color(10, 16, 20, 150), PAPER, FAINT) };
        if active {
            self.halo(g, r, 16.0, Color(222, 178, 104, 70), true);
        }
        g.round(r.x, r.y, r.w, r.h, 20, fill);
        // 윗줄은 이름과 점수, 아랫줄은 돈
        let right = r.x + r.w - 16;
        g.text(r.x + 16, r.y + 5, 25, strong, name);
        let w = g.text_width(note, 26);
        g.text(right - w, r.y + 5, 26, if active { INK } else { BRASS }, note);
        let w = g.text_width(money, 23);
        g.text(right - w, r.y + 35, 23, weak, money);
    }

    /// 먹은 패 옆에 세우는 내 이름판. 점수를 가장 크게 적는다
    pub fn tall_plate(&self, g: &mut Gfx, r: Rect, active: bool, name: &str, note: &str, money: &str) {
        let (fill, strong, point) = if active { (BRASS, INK, INK) } else { (Color(10, 16, 20, 190), PAPER, BRASS) };
        if active {
            self.halo(g, r, 16.0, Color(222, 178, 104, 70), true);
        }
        g.round(r.x, r.y, r.w, r.h, 22, fill);
        let cx = r.x + r.w / 2;
        g.text_center(cx, r.y + 32, 27, strong, name);
        for (y, size, c, text) in [(87, 48, point, note), (145, 28, strong, money)] {
            // 길어지면 판을 넘지 않을 만큼만 줄인다
            let size = (18..=size).rev().step_by(2).find(|&k| g.text_width(text, k) <= r.w - 20).unwrap_or(18);
            g.text_center(cx, r.y + y, size, c, text);
        }
    }

    /// 이번 판의 선을 알리는 붉은 딱지
    pub fn lead(&self, g: &mut Gfx, cx: i32, cy: i32) {
        g.round(cx - 20, cy - 20, 40, 40, 20, rgb(190, 44, 44));
        g.text_center(cx, cy, 28, WHITE, "선");
    }

    /// 지름 size 의 동그란 배지에 수를 적는다
    pub fn count(&self, g: &Gfx, cx: f32, cy: f32, size: f32, gold: bool, n: u32) {
        g.blit(self.badges[gold as usize], cx, cy, size * 1.25, size * 1.25, 0.0, WHITE, false);
        let ink = if gold { rgb(62, 34, 10) } else { rgb(250, 240, 218) };
        let h = size * 0.5;
        let (k, gap) = (h / DIGIT_H as f32, size * 0.015);
        let shown: Vec<(Tex, f32)> = n.to_string().bytes().map(|b| self.digits[(b - b'0') as usize]).map(|(t, w)| (t, w as f32 * k)).collect();
        let mut x = cx - (shown.iter().map(|d| d.1).sum::<f32>() + gap * (shown.len() - 1) as f32) / 2.0;
        for (t, w) in shown {
            g.blit(t, x + w / 2.0, cy, w, h, 0.0, ink, false);
            x += w + gap;
        }
    }

    /// 네모 둘레로 spread 만큼 번지는 빛(add) 또는 그림자
    pub fn halo(&self, g: &Gfx, r: Rect, spread: f32, c: Color, add: bool) {
        self.halo_tilted(g, r, spread, 0.0, c, add);
    }

    pub fn halo_tilted(&self, g: &Gfx, r: Rect, spread: f32, angle: f32, c: Color, add: bool) {
        let (w, h) = (r.w as f32, r.h as f32);
        g.blit(self.soft, r.x as f32 + w / 2.0, r.y as f32 + h / 2.0, w + spread * 2.0, h + spread * 2.0, angle, c, add);
    }

    /// 규칙 창
    pub fn panel(&self, g: &Gfx, x: i32, y: i32, w: i32, h: i32) {
        self.halo(g, Rect::new(x, y + 10, w, h), 70.0, Color(0, 0, 0, 170), false);
        Self::board(g, Rect::new(x, y, w, h));
    }

    /// 바닥 위쪽에 띄우는 창. 바로 아래 패가 어두워지지 않게 그림자가 좁다
    pub fn strip(&self, g: &Gfx, r: Rect) {
        self.halo(g, r, 16.0, Color(0, 0, 0, 150), false);
        Self::board(g, r);
    }

    fn board(g: &Gfx, r: Rect) {
        g.round(r.x - 1, r.y - 1, r.w + 2, r.h + 2, 25, rgb(74, 88, 88));
        g.round(r.x, r.y, r.w, r.h, 24, PANEL_FILL);
    }
}

/// 카드 뒷면: 무늬 없는 붉은색에 작은 매화 하나
pub fn card_back(x: f32, y: f32, w: f32, h: f32) -> Option<Color> {
    let d = round_dist(x, y, w, h, 14.0);
    if d > 0.0 {
        return None;
    }
    let base = mix(rgb(190, 44, 44), rgb(150, 28, 34), y / h);
    if d > -4.0 {
        return Some(mix(base, INK, 0.35));
    }
    let (u, v) = (x - w / 2.0, y - h / 2.0);
    let (r, a) = (u.hypot(v), v.atan2(u) + TAU / 4.0);
    let petal = 13.0 + 7.0 * (a * 2.5).cos().abs();
    Some(if r < petal && r > 4.5 { mix(base, PAPER, 0.3) } else { base })
}
