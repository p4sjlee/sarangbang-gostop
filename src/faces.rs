//! 컴퓨터 플레이어의 화상 통화 창: 배경, 얼굴, 표정.
//! 표정은 눈썹, 눈, 입의 수치 묶음이고, 한 표정에서 다른 표정으로 부드럽게 이어진다.
use crate::effects::{alpha, bar, ell, paint_with};
use crate::gfx::*;
use crate::scenery::{mix, round_dist, PAPER};
use std::f32::consts::TAU;

/// 화면 속 창의 자리 (촐랑이, 영감님)
const CAM: (i32, i32) = (256, 172);
/// 촐랑이와 영감님의 창. 보이는 범위의 위쪽 두 귀퉁이에 붙인다
pub fn cams(view: Rect) -> [Rect; 2] {
    [view.x + 24, view.x + view.w - 24 - CAM.0].map(|x| Rect::new(x, view.y + 18, CAM.0, CAM.1))
}
/// 창 위쪽에서 얼굴 가운데까지
const HEAD_Y: f32 = 70.0;
const ROUND: f32 = 26.0;
const INK: Color = rgb(52, 26, 24);

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Mood {
    Calm,
    Think,
    Happy,
    Laugh,
    Smug,
    Shock,
    Sad,
    Angry,
    Tense,
}

#[derive(Clone, Copy)]
struct Pose {
    brow_y: f32,    // + 위로
    brow_tilt: f32, // + 화난 쪽, - 슬픈 쪽 (도)
    eye: f32,       // 뜬 정도. 0 이면 감은 눈
    arc: f32,       // 감은 눈의 휘어짐. + 웃는 눈
    pupil: f32,
    mouth_w: f32,
    curve: f32, // + 웃는 입
    open: f32,
    teeth: f32, // 이를 악문 정도
    blush: f32,
    sweat: f32,
    tears: f32,
    anger: f32,
    bounce: f32, // 들썩임
    tremble: f32,
    tilt: f32, // 고개 기울기(도)
}

impl Mood {
    fn pose(self) -> Pose {
        let calm = Pose {
            brow_y: 0.0, brow_tilt: 0.0, eye: 1.0, arc: 0.3, pupil: 1.0, mouth_w: 0.8, curve: 0.35, open: 0.0, teeth: 0.0,
            blush: 0.2, sweat: 0.0, tears: 0.0, anger: 0.0, bounce: 0.0, tremble: 0.0, tilt: 0.0,
        };
        match self {
            Mood::Calm => calm,
            Mood::Think => Pose { brow_y: 0.3, brow_tilt: 7.0, eye: 0.8, mouth_w: 0.45, curve: -0.25, tilt: 6.0, ..calm },
            Mood::Happy => Pose { brow_y: 0.5, brow_tilt: -5.0, eye: 1.05, mouth_w: 1.05, curve: 0.9, open: 0.3, blush: 0.7, bounce: 0.35, ..calm },
            Mood::Laugh => Pose { brow_y: 0.9, brow_tilt: -8.0, eye: 0.0, arc: 1.0, mouth_w: 1.25, curve: 0.7, open: 0.85, blush: 1.0, bounce: 1.0, ..calm },
            Mood::Smug => Pose { brow_y: 0.35, brow_tilt: 10.0, eye: 0.5, mouth_w: 1.05, curve: 1.0, blush: 0.4, tilt: -8.0, ..calm },
            Mood::Shock => Pose { brow_y: 1.5, brow_tilt: -6.0, eye: 1.45, pupil: 0.5, mouth_w: 0.62, curve: -0.2, open: 1.1, sweat: 1.0, blush: 0.0, tremble: 0.7, ..calm },
            Mood::Sad => Pose { brow_y: 0.4, brow_tilt: -20.0, eye: 0.6, pupil: 1.1, mouth_w: 0.85, curve: -0.9, open: 0.12, tears: 1.0, tilt: 5.0, ..calm },
            Mood::Angry => Pose { brow_y: -0.45, brow_tilt: 22.0, eye: 0.9, pupil: 0.75, mouth_w: 1.0, curve: -0.5, open: 0.4, teeth: 1.0, blush: 0.0, anger: 1.0, tremble: 1.0, ..calm },
            Mood::Tense => Pose { brow_y: 0.7, brow_tilt: -11.0, eye: 1.15, pupil: 0.75, mouth_w: 0.75, curve: -0.3, open: 0.12, teeth: 0.8, sweat: 1.0, tremble: 0.25, ..calm },
        }
    }

    /// 얼굴 옆에 뜨는 글자
    fn caption(self) -> Option<(&'static str, Color)> {
        match self {
            Mood::Laugh => Some(("ㅋㅋㅋ", YELLOW)),
            Mood::Shock => Some(("!!", rgb(255, 120, 90))),
            Mood::Sad => Some(("ㅠㅠ", rgb(130, 200, 255))),
            Mood::Think => Some(("음…", WHITE)),
            Mood::Smug => Some(("후훗", rgb(255, 190, 120))),
            _ => None,
        }
    }
}

impl Pose {
    fn toward(&mut self, to: &Pose, k: f32) {
        let pairs = [
            (&mut self.brow_y, to.brow_y), (&mut self.brow_tilt, to.brow_tilt), (&mut self.eye, to.eye), (&mut self.arc, to.arc),
            (&mut self.pupil, to.pupil), (&mut self.mouth_w, to.mouth_w), (&mut self.curve, to.curve), (&mut self.open, to.open),
            (&mut self.teeth, to.teeth), (&mut self.blush, to.blush), (&mut self.sweat, to.sweat), (&mut self.tears, to.tears),
            (&mut self.anger, to.anger), (&mut self.bounce, to.bounce), (&mut self.tremble, to.tremble), (&mut self.tilt, to.tilt),
        ];
        for (v, t) in pairs {
            *v += (t - *v) * k;
        }
    }
}

/// 한 사람의 감정 상태
pub struct Actor {
    pose: Pose,
    mood: Mood,
    left: f32,
    next: Vec<(f32, Mood, f32)>, // 남은 시간, 표정, 지속 시간
    gaze: (f32, f32),
    talk: f32,
    glitch: f32,
    clock: f32,
}

impl Actor {
    pub fn new(offset: f32) -> Actor {
        Actor { pose: Mood::Calm.pose(), mood: Mood::Calm, left: 0.0, next: vec![], gaze: (0.0, 0.0), talk: 0.0, glitch: 0.0, clock: offset }
    }

    pub fn reset(&mut self) {
        self.left = 0.0;
        self.next.clear();
    }

    /// delay 초 뒤에 secs 초 동안 표정을 짓는다
    pub fn feel(&mut self, mood: Mood, delay: f32, secs: f32) {
        self.next.push((delay, mood, secs));
    }

    /// 폭탄 같은 충격에 화면이 지직거린다
    pub fn jolt(&mut self) {
        self.glitch = 0.55;
    }

    /// base: 특별한 일이 없을 때의 표정, gaze: 바라보는 방향, talk: 말소리 크기 0~1
    pub fn update(&mut self, dt: f32, base: Mood, gaze: (f32, f32), talk: f32) {
        self.clock += dt;
        self.left -= dt;
        self.glitch = (self.glitch - dt).max(0.0);
        for n in &mut self.next {
            n.0 -= dt;
        }
        if let Some(i) = self.next.iter().position(|n| n.0 <= 0.0) {
            let (_, mood, secs) = self.next.remove(i);
            (self.mood, self.left) = (mood, secs);
        }
        if self.left <= 0.0 {
            self.mood = base;
        }
        self.pose.toward(&self.mood.pose(), 1.0 - (-dt * 11.0).exp());
        let k = 1.0 - (-dt * 7.0).exp();
        self.gaze.0 += (gaze.0 - self.gaze.0) * k;
        self.gaze.1 += (gaze.1 - self.gaze.1) * k;
        self.talk += (talk - self.talk) * (1.0 - (-dt * 28.0).exp());
    }

    #[cfg(test)]
    pub fn mood(&self) -> Mood {
        self.mood
    }
}

// ───────── 그림 ─────────

/// 촐랑이: 뾰족한 주황 머리에 헤드폰
fn young(x: f32, y: f32) -> Option<Color> {
    let (dx, dy) = (x - 65.0, y - 66.0);
    let (r, a) = (dx.hypot(dy), dy.atan2(dx));
    for s in [-1.0, 1.0] {
        if ell(x, y, 65.0 + s * 46.0, 70.0, 8.0, 14.0) {
            return Some(if ell(x, y, 65.0 + s * 48.0, 66.0, 3.5, 7.0) { rgb(130, 240, 230) } else { rgb(25, 150, 160) });
        }
        if ell(x, y, 65.0 + s * 46.0, 70.0, 10.0, 16.0) {
            return Some(INK);
        }
    }
    if y < 64.0 && (47.0..54.5).contains(&r) && a.abs() > 0.1 && a.abs() < 3.04 && (r - 50.7).abs() > 2.6 {
        return Some(INK);
    }
    if y < 64.0 && (r - 50.7).abs() <= 2.6 {
        return Some(rgb(40, 190, 195));
    }
    // 앞머리: 삐죽삐죽한 끝
    let spike = ((a * 3.4).rem_euclid(1.0) - 0.5).abs() * 2.0;
    let fringe = 44.0 + ((x * 0.085).rem_euclid(1.0) - 0.5).abs() * 20.0 - dx.abs() * 0.12;
    if y < fringe && r < 47.0 + spike * 17.0 {
        let edge = r > 44.5 + spike * 17.0 || y > fringe - 2.2;
        let shine = ((x + y * 0.4) * 0.17).sin() > 0.55;
        return Some(if edge { rgb(135, 55, 10) } else if shine { rgb(255, 190, 80) } else { rgb(245, 140, 35) });
    }
    if ell(x, y, 65.0, 80.0, 4.5, 3.2) {
        return Some(rgb(236, 160, 120));
    }
    for (fx, fy) in [(36.0, 84.0), (42.0, 88.0), (88.0, 88.0), (94.0, 84.0)] {
        if ell(x, y, fx, fy, 1.5, 1.5) {
            return Some(rgb(215, 140, 95));
        }
    }
    if ell(x, y, 65.0, 71.0, 41.0, 47.0) {
        return Some(mix(rgb(255, 222, 184), rgb(240, 184, 140), (dx * 0.4 + dy) / 75.0));
    }
    ell(x, y, 65.0, 71.0, 43.5, 49.5).then_some(INK)
}

/// 영감님: 갓을 쓰고 흰 수염을 길렀다
fn elder(x: f32, y: f32) -> Option<Color> {
    let dx = x - 65.0;
    // 갓: 챙과 모자. 챙은 얇은 말총이라 살짝 비친다
    if ell(x, y, 65.0, 36.0, 63.0, 8.5) && !(ell(x, y, 65.0, 39.0, 44.0, 5.0) && y > 40.0) {
        return Some(if (y - 34.0).abs() < 1.0 { rgb(95, 90, 105) } else { Color(18, 16, 26, 240) });
    }
    if (2.0..36.0).contains(&y) && dx.abs() < 23.0 + y * 0.18 {
        return Some(if (dx.abs() - 12.0).abs() < 3.0 { rgb(48, 45, 60) } else { rgb(20, 18, 28) });
    }
    // 콧수염과 턱수염
    let line = |v: f32| (v * 0.9).sin() > 0.45;
    if ell(x, y, 53.0, 88.5, 15.0, 5.5) || ell(x, y, 77.0, 88.5, 15.0, 5.5) {
        return Some(if line(x + y) { rgb(205, 205, 215) } else { rgb(248, 248, 252) });
    }
    let beard = |o: f32| {
        let half = (28.0 + o) * (1.0 - ((y - 94.0) / (37.0 + o)).max(0.0).powi(2)).max(0.0).sqrt();
        y > 93.0 - o && dx.abs() < half
    };
    if beard(0.0) {
        return Some(if line(dx * 0.9 + (y * 0.2).sin() * 2.0) { rgb(208, 208, 220) } else { rgb(248, 248, 252) });
    }
    if beard(2.0) {
        return Some(rgb(120, 118, 135));
    }
    for s in [-1.0, 1.0] {
        if ell(x, y, 65.0 + s * 42.0, 56.0, 7.5, 17.0) {
            return Some(if line(y) { rgb(190, 190, 202) } else { rgb(232, 232, 240) });
        }
        if ell(x, y, 65.0 + s * 44.0, 73.0, 8.0, 11.0) {
            return Some(rgb(222, 165, 125));
        }
    }
    if ell(x, y, 65.0, 80.0, 7.0, 5.5) {
        return Some(rgb(226, 150, 115));
    }
    if ell(x, y, 65.0, 72.0, 41.0, 44.0) {
        // 이마 주름과 눈가 주름
        let brow = [46.0, 50.5].iter().any(|&w| (y - w - (dx * 0.09).cos() * 1.5).abs() < 0.7 && dx.abs() < 17.0);
        let crow = [-1.0, 1.0].iter().any(|&s| {
            [-4.0, 1.0, 6.0].iter().any(|&k| bar(x, y, (65.0 + s * 32.0, 68.0 + k * 0.4), (65.0 + s * 38.0, 68.0 + k * 1.3), 0.7))
        });
        if brow || crow {
            return Some(rgb(196, 138, 102));
        }
        return Some(mix(rgb(246, 208, 172), rgb(222, 165, 125), (dx * 0.4 + y - 66.0) / 70.0));
    }
    ell(x, y, 65.0, 72.0, 43.0, 46.0).then_some(INK)
}

/// 몸통 (폭 200, 높이 100)
fn body(x: f32, y: f32, who: usize) -> Option<Color> {
    let dx = x - 100.0;
    let edge = |o: f32| y > 14.0 - o + dx.abs().powf(2.2) / 520.0 && dx.abs() < 92.0 + o;
    if !edge(2.5) {
        return None;
    }
    if !edge(0.0) {
        return Some(INK);
    }
    if who == 0 {
        // 후드티: 끈, 별 무늬
        if (dx.abs() - 12.0).abs() < 1.6 && (24.0..62.0).contains(&y) {
            return Some(WHITE);
        }
        if ell(x, y, 100.0, 12.0, 44.0, 15.0) && !ell(x, y, 100.0, 8.0, 34.0, 13.0) {
            return Some(rgb(110, 50, 190));
        }
        return Some(mix(rgb(150, 80, 235), rgb(80, 36, 150), (y + dx.abs() * 0.3) / 110.0));
    }
    // 도포: 겹친 깃과 고름
    let lapel = (dx - (y - 14.0) * 0.42).abs() < 7.0 || (dx + (y - 14.0) * 0.42).abs() < 7.0;
    if lapel && y < 70.0 {
        return Some(if (dx - (y - 14.0) * 0.42).abs() < 7.0 { rgb(250, 250, 250) } else { rgb(225, 228, 235) });
    }
    Some(mix(rgb(120, 165, 200), rgb(60, 95, 140), (y + dx.abs() * 0.3) / 110.0))
}

/// 창 안의 배경. 초점이 나간 방처럼 흐릿하게
fn room(x: f32, y: f32, who: usize) -> Color {
    let lamp = |cx: f32, cy: f32, r: f32| (1.0 - (x - cx).hypot(y - cy) / r).max(0.0);
    if who == 0 {
        // 저녁 방의 스탠드와 동그란 불빛들
        let mut c = mix(rgb(74, 84, 112), rgb(38, 42, 62), y / 172.0);
        c = mix(c, rgb(240, 176, 120), lamp(28.0, 30.0, 120.0) * 0.7);
        for (cx, cy, r) in [(206.0, 34.0, 15.0), (230.0, 62.0, 11.0), (192.0, 74.0, 8.0), (222.0, 98.0, 13.0)] {
            let d = (x - cx).hypot(y - cy) - r;
            c = mix(c, rgb(250, 206, 150), 0.3 * (0.5 - d / 3.0).clamp(0.0, 1.0));
        }
        c
    } else {
        // 창호지로 드는 햇살
        let c = mix(rgb(196, 176, 142), rgb(120, 98, 76), y / 172.0);
        let near = |v: f32, step: f32| (1.0 - ((v / step).fract() - 0.5).abs() * step / 2.2).max(0.0);
        let lattice = near(x + 6.0, 32.0).max(near(y + 10.0, 36.0));
        mix(mix(c, rgb(255, 238, 204), lamp(60.0, 20.0, 190.0) * 0.8), rgb(120, 92, 66), lattice * 0.35)
    }
}

pub struct FaceArt {
    rooms: [Tex; 2],
    bodies: [Tex; 2],
    heads: [Tex; 2],
    glasses: Tex,
    frame: Tex,
    disc: Tex,
    soft: Tex,
}

impl FaceArt {
    pub fn new(g: &Gfx) -> FaceArt {
        let (w, h) = CAM;
        FaceArt {
            rooms: [0, 1].map(|who| {
                paint_with(g, w, h, 4, |x, y| (round_dist(x, y, w as f32, h as f32, ROUND) < 0.0).then(|| room(x, y, who)))
            }),
            bodies: [0, 1].map(|who| paint_with(g, 200, 100, 4, |x, y| body(x, y, who))),
            // 창을 키워도 선명하도록 두 배 크기로
            heads: [young as fn(f32, f32) -> Option<Color>, elder].map(|f| paint_with(g, 260, 280, 4, |x, y| f(x / 2.0, y / 2.0 - 2.0))),
            glasses: paint_with(g, 160, 60, 4, |x, y| {
                let ring = [46.0, 114.0].iter().any(|&c| ((x - c).hypot(y - 30.0) - 25.0).abs() < 2.4);
                (ring || (y - 26.0).abs() < 2.2 && (71.0..89.0).contains(&x)).then_some(rgb(150, 105, 40))
            }),
            frame: paint_with(g, w, h, 4, |x, y| {
                let d = round_dist(x, y, w as f32, h as f32, ROUND);
                (d < 0.0 && d > -2.5).then_some(WHITE)
            }),
            disc: paint_with(g, 64, 64, 4, |x, y| ell(x, y, 32.0, 32.0, 31.0, 31.0).then_some(WHITE)),
            soft: paint_with(g, 64, 64, 1, |x, y| Some(alpha(WHITE, (1.0 - (x - 32.0).hypot(y - 32.0) / 32.0).max(0.0)))),
        }
    }

    /// who: 0 촐랑이, 1 영감님
    pub fn draw(&self, g: &mut Gfx, who: usize, a: &Actor) {
        let cam = cams(g.view())[who];
        let (t, p) = (a.clock, &a.pose);
        let mid = cam.x as f32 + cam.w as f32 / 2.0;
        g.sprite(self.rooms[who], cam, 0.0, 255);
        g.clip(Some(Rect::new(cam.x + 3, cam.y + 3, cam.w - 6, cam.h - 6)));

        // 숨쉬기, 들썩임, 떨림, 말할 때의 끄덕임
        let hop = (t * 15.0).sin().abs() * 7.0 * p.bounce;
        let jitter = (t * 71.0).sin() * 2.2 * p.tremble;
        let breath = (t * 1.9).sin() * 1.6;
        let cx = mid + jitter + (t * 0.7).sin() * 3.0 + a.gaze.0 * 3.0;
        let cy = cam.y as f32 + HEAD_Y + breath - hop + a.talk * 2.5 + a.gaze.1 * 2.0;
        let turn = p.tilt + (t * 0.9).sin() * 1.8 + (t * 15.0).sin() * 3.0 * p.bounce;
        g.blit(self.bodies[who], mid + jitter * 0.4, cam.y as f32 + 162.0 + breath - hop * 0.5, 200.0, 100.0, 0.0, WHITE, false);

        let (sin, cos) = turn.to_radians().sin_cos();
        // 얼굴 가운데를 기준으로 한 자리를 고개 기울기만큼 돌린다
        let at = |x: f32, y: f32| (cx + x * cos - y * sin, cy + x * sin + y * cos);
        let put = |tex: Tex, x: f32, y: f32, w: f32, h: f32, extra: f32, c: Color| {
            let (px, py) = at(x, y);
            g.blit(tex, px, py, w, h, turn + extra, c, false);
        };
        let hot = (p.anger * 38.0) as u8;
        let tint = Color(255, 255 - hot, 255 - hot, 255);
        put(self.heads[who], 0.0, 4.0, 130.0, 140.0, 0.0, tint);
        for s in [-1.0, 1.0] {
            put(self.soft, s * 27.0, 20.0, 30.0, 20.0, 0.0, alpha(rgb(255, 60, 70), (p.blush * 0.6).max(p.anger * 0.9)));
        }

        // 눈: 이따금 깜빡이고, 감으면 휜 선이 된다
        let phase = (t + who as f32 * 1.3) % 3.4;
        let blink = if phase < 0.14 { (phase / 0.14 * 2.0 - 1.0).abs() } else { 1.0 };
        let eye = p.eye * blink;
        for s in [-1.0, 1.0] {
            let ex = s * 17.5;
            if eye > 0.16 {
                let (w, h) = (22.0 + p.eye * 2.0, 25.0 * eye);
                put(self.disc, ex, 2.0, w + 3.0, h + 3.0, 0.0, INK);
                put(self.disc, ex, 2.0, w, h, 0.0, WHITE);
                let r = 11.5 * p.pupil;
                let (gx, gy) = (a.gaze.0 * 5.0, a.gaze.1 * 5.0 * eye.min(1.0));
                put(self.disc, ex + gx, 2.0 + gy, r, r.min(h), 0.0, rgb(38, 22, 20));
                put(self.disc, ex + gx - 2.0, gy - r * 0.2, r * 0.34, (r * 0.34).min(h * 0.4), 0.0, WHITE);
            } else {
                for i in -5..=5 {
                    let u = i as f32 / 5.0;
                    put(self.disc, ex + u * 11.0, 4.0 - p.arc * 7.0 * (1.0 - u * u), 4.5, 4.5, 0.0, INK);
                }
            }
            // 눈썹
            let (thick, c) = if who == 0 { (6.0, rgb(92, 38, 10)) } else { (9.0, rgb(240, 240, 246)) };
            let by = -14.0 - p.brow_y * 5.0;
            put(self.disc, ex, by, 26.0, thick + 2.5, -s * p.brow_tilt, alpha(INK, if who == 0 { 0.0 } else { 0.55 }));
            put(self.disc, ex, by, 25.0, thick, -s * p.brow_tilt, c);
        }
        if who == 1 {
            put(self.glasses, 0.0, 3.0, 82.0, 31.0, 0.0, WHITE);
        }

        // 입: 위아래 선을 따라 띠를 이어 어떤 모양으로도 부드럽게 변한다. 말소리가 클수록 벌어진다
        let open = (p.open * (1.0 - 0.45 * a.talk) + a.talk * 0.9) * 17.0;
        let half = 14.0 * p.mouth_w * (1.0 - 0.18 * a.talk);
        let my = if who == 0 { 27.0 } else { 31.0 };
        // u: 왼쪽 끝 -1 ~ 오른쪽 끝 1. 윗입술의 높이와 벌어진 깊이
        let lip = |u: f32| (my + p.curve * (3.5 - 8.0 * u * u), open * (1.0 - u * u).max(0.0).sqrt());
        let fill = |g: &Gfx, c: Color, span: &dyn Fn(f32, f32) -> (f32, f32)| {
            let points: Vec<_> = (-16..=16)
                .map(|i| {
                    // 끝으로 갈수록 촘촘하게 나눠 둥근 입꼬리를 만든다
                    let u = (i as f32 / 16.0 * TAU / 4.0).sin();
                    let (top, deep) = lip(u);
                    let (y0, y1) = span(top, deep);
                    (at(u * half, y0), at(u * half, y1), c)
                })
                .collect();
            g.band(&points);
        };
        for u in [-1.0, 1.0] {
            put(self.disc, u * half, lip(u).0, 3.6, 3.6, 0.0, INK);
        }
        fill(g, INK, &|top, deep| (top - 1.7, top + deep + 1.7));
        if open > 1.5 {
            let teeth = |deep: f32| {
                let least = (deep * 0.3).min(4.5);
                least + (deep - least) * p.teeth * (1.0 - a.talk)
            };
            fill(g, rgb(125, 20, 34), &|top, deep| (top, top + deep));
            fill(g, rgb(240, 110, 115), &|top, deep| (top + deep * 0.62, top + deep));
            fill(g, WHITE, &|top, deep| (top, top + teeth(deep)));
            if p.teeth > 0.5 && a.talk < 0.3 {
                for u in [-0.75, -0.375, 0.0, 0.375, 0.75] {
                    let (top, deep) = lip(u);
                    let (px, py) = at(u * half, top + deep / 2.0);
                    g.slab(px, py, 1.4, deep, turn, rgb(150, 150, 160), false);
                }
            }
        }

        // 땀, 눈물, 핏줄
        if p.sweat > 0.1 {
            for k in 0..2 {
                let q = (t * 0.7 + k as f32 * 0.5).fract();
                let x = if k == 0 { 36.0 } else { -35.0 };
                put(self.disc, x, -14.0 + q * 42.0, 7.0, 10.0, 0.0, alpha(rgb(120, 205, 255), p.sweat * (1.0 - q)));
            }
        }
        if p.tears > 0.1 {
            for s in [-1.0, 1.0] {
                for k in 0..3 {
                    let q = (t * 0.9 + k as f32 / 3.0).fract();
                    put(self.disc, s * (19.0 + q * 5.0), 12.0 + q * 42.0, 7.5, 11.0, 0.0, alpha(rgb(110, 190, 255), p.tears * (1.0 - q * q)));
                }
            }
        }
        if p.anger > 0.2 {
            let s = 1.0 + (t * 11.0).sin() * 0.18;
            for k in 0..4 {
                let (dy, dx) = (k as f32 * TAU / 4.0 + 0.78).sin_cos();
                let (px, py) = at(31.0 + dx * 7.0 * s, -26.0 + dy * 7.0 * s);
                g.slab(px, py, 9.0 * s, 3.4, turn + k as f32 * 90.0, alpha(rgb(230, 20, 30), p.anger), false);
            }
            // 양쪽 귀에서 뿜는 김
            for k in 0..6 {
                let side = if k % 2 == 0 { -1.0 } else { 1.0 };
                let q = (t * 1.5 + k as f32 / 6.0).fract();
                let size = 12.0 + q * 24.0;
                put(self.soft, side * (52.0 + q * 34.0), -4.0 - q * 16.0, size, size, 0.0, alpha(WHITE, p.anger * (1.0 - q)));
            }
        }
        if let Some((text, c)) = a.mood.caption() {
            let bob = (t * 7.0).sin() * 3.0;
            g.outlined(cam.x + cam.w - 48, cam.y + 40 + bob as i32, 22, c, text);
        }

        // 충격을 받으면 화면이 지직거린다
        if a.glitch > 0.0 {
            let mut h = (t * 30.0) as u32 * 7919 + who as u32;
            for _ in 0..16 {
                h = h.wrapping_mul(1_103_515_245).wrapping_add(12345);
                let (y, x) = ((h >> 8) as i32 % cam.h, (h >> 17) as i32 % 160);
                let c = [Color(255, 255, 255, 120), Color(0, 255, 220, 100), Color(255, 0, 120, 100), Color(0, 0, 0, 150)][(h >> 12) as usize % 4];
                g.rect(cam.x + x, cam.y + y, cam.w - x, 2 + (h >> 20) as i32 % 6, c);
            }
        }
        g.clip(None);

        // 말하는 동안 마이크 막대가 움직이고 테두리가 밝아진다
        let live = a.talk > 0.05;
        for k in 0..4 {
            let wave = (t * 17.0 + k as f32 * 1.7).sin().abs();
            let h = 3 + (a.talk * 15.0 * wave) as i32;
            g.rect(cam.x + 23 + k * 6, cam.y + 72 - h, 3, h, if live { rgb(160, 230, 180) } else { Color(255, 255, 255, 90) });
        }
        let edge = if live { rgb(160, 230, 180) } else { alpha(PAPER, 0.35) };
        g.blit(self.frame, mid, cam.y as f32 + cam.h as f32 / 2.0, cam.w as f32, cam.h as f32, 0.0, edge, false);
    }
}
