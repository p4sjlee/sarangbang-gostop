//! 효과음 합성기. 녹음 없이 파형을 직접 만든다.
use crate::game::Rng;
use std::f32::consts::{PI, TAU};

pub const RATE: f32 = 22050.0;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Sfx {
    Hit,     // 짝이 맞아 패끼리 짝!
    Smash,   // 폭탄 패를 있는 힘껏 쾅!
    Blanket, // 짝이 없어 담요에 턱
    Swish,   // 패를 치켜들어 휘두른다
    Scoop,   // 먹은 패를 쓸어 담는다
    Deal,    // 패 돌리기
    Tick,    // 패 위에 마우스
    Click,   // 버튼
    Turn,    // 내 차례 알림
    Coin,
    Cash,    // 돈이 쏟아진다
    Fuse,    // 휘이이~ 치지직
    Boom,
    Splat,   // 철퍼덕 뿌직
    Drop,    // 큰 것이 떨어지는 휘이이~
    Dung,    // 11월 뻑: 쿠쾅 뿌지지직
    Fly,     // 파리
    Kiss,
    Zap,     // 번개
    Sweep,   // 쓱싹쓱싹
    Rattle,  // 흔들기
    Sparkle,
    Birds,   // 고도리
    Strum,   // 가야금
    Gong,    // 징
    Go(u32), // 불길이 치솟는다. 고를 부를수록 크고 길다
    GoAsk(u32), // 고를 부를지 묻는 창에 불이 붙는다
    Burn(u32), // 창이 떠 있는 동안 타닥타닥 타는 소리. 이어서 틀 수 있게 앞뒤가 옅다
    Sizzle, // 불이 물을 맞아 치이익 꺼진다
    Fanfare,
    Sad,     // 뿌뿌뿌우~
    Wind,
    Boing,
    Firework,
}

#[derive(Clone, Copy)]
enum Wave {
    Sine,
    Square,
    Saw,
}

struct Synth<'a> {
    out: Vec<f32>,
    rng: &'a mut Rng,
}

impl Synth<'_> {
    fn add(&mut self, i: usize, v: f32) {
        if i >= self.out.len() {
            self.out.resize(i + 1, 0.0);
        }
        self.out[i] += v;
    }

    /// f0 에서 f1 로 미끄러지는 음. decay 가 클수록 빨리 사그라든다
    #[allow(clippy::too_many_arguments)]
    fn tone(&mut self, at: f32, secs: f32, f0: f32, f1: f32, vol: f32, decay: f32, wave: Wave, vibrato: f32) {
        let (start, n) = ((at * RATE) as usize, (secs * RATE) as usize);
        let mut ph = 0.0f32;
        for i in 0..n {
            let (t, s) = (i as f32 / n as f32, i as f32 / RATE);
            // 높이가 그대로면 1 을 곱하는 셈이니 건너뛴다
            let slide = if f0 == f1 { 1.0 } else { (f1 / f0).powf(t) };
            let sway = if vibrato == 0.0 { 1.0 } else { 1.0 + vibrato * (s * 6.0 * TAU).sin() };
            let f = f0 * slide * sway;
            ph = (ph + f / RATE).fract();
            let v = match wave {
                Wave::Sine => (ph * TAU).sin(),
                Wave::Square => if ph < 0.5 { 0.6 } else { -0.6 },
                Wave::Saw => (ph * 2.0 - 1.0) * 0.7,
            };
            let edge = (s * 250.0).min((1.0 - t) * 12.0).min(1.0); // 딱딱 끊기는 잡음 방지
            self.add(start + i, v * vol * edge * (-decay * t).exp());
        }
    }

    /// 저역 통과 잡음. cut 0~1 이 c0 에서 c1 로 변한다. swell 이면 가운데가 크다
    #[allow(clippy::too_many_arguments)]
    fn noise(&mut self, at: f32, secs: f32, c0: f32, c1: f32, vol: f32, decay: f32, swell: bool) {
        let (start, n) = ((at * RATE) as usize, (secs * RATE) as usize);
        let mut low = 0.0;
        for i in 0..n {
            let t = i as f32 / n as f32;
            low += (self.rng.unit() * 2.0 - 1.0 - low) * (c0 + (c1 - c0) * t);
            let env = if swell { (t * PI).sin() } else { (1.0 - t) * (-decay * t).exp() };
            self.add(start + i, low * vol * env);
        }
    }

    /// 뜯는 현 (Karplus-Strong)
    fn pluck(&mut self, at: f32, secs: f32, f: f32, vol: f32) {
        let start = (at * RATE) as usize;
        let mut ring: Vec<f32> = (0..(RATE / f) as usize).map(|_| self.rng.unit() * 2.0 - 1.0).collect();
        let len = ring.len();
        let n = (secs * RATE) as usize;
        for i in 0..n {
            let v = ring[i % len];
            ring[i % len] = (v + ring[(i + 1) % len]) * 0.498;
            self.add(start + i, v * vol * ((n - i) as f32 / 800.0).min(1.0));
        }
    }

    /// 화투 두 장이 부딪는 소리. 낮게 '툭' 닿고 곧이어 '짝' 하며, 단단한 패의 까슬한 여운이 남는다
    fn hit(&mut self, vol: f32) {
        const GAP: f32 = 0.024; // '툭' 에서 '짝' 까지
        let n = (0.32 * RATE) as usize;
        let gap = (GAP * RATE) as usize;
        let mut out = vec![0.0f32; n];
        for (f, v, decay) in [(172.0, 0.10, 55.0), (345.0, 0.05, 70.0), (517.0, 0.12, 80.0)] {
            let w = TAU * f * (0.97 + self.rng.unit() * 0.06);
            let thud = |s: f32| v * (w * s).sin() * (-decay * s).exp();
            for (i, o) in out.iter_mut().enumerate() {
                let s = i as f32 / RATE;
                *o += thud(s) * (s * 1500.0).min(1.0);
                if i >= gap {
                    *o += thud(s - GAP) * 1.6;
                }
            }
        }
        // 같은 잡음을 여러 높이에서 울려 겹친다: (높이, 날카로움, 세기)
        let noise: Vec<f32> = (0..n).map(|_| self.rng.unit() * 2.0 - 1.0).collect();
        let mut ring = vec![0.0f32; n];
        for (f, q, v) in [(3300.0, 2.0, 0.35), (4700.0, 4.0, 0.8), (5250.0, 5.0, 1.0), (5900.0, 3.0, 0.8), (7300.0, 2.5, 0.75), (9400.0, 2.0, 1.0)] {
            let band = band_pass(&noise, f * (0.98 + self.rng.unit() * 0.04), q);
            let k = v / rms(&band);
            ring.iter_mut().zip(band).for_each(|(r, b)| *r += b * k);
        }
        let level = 0.25 / rms(&ring);
        for (i, (o, r)) in out.iter_mut().zip(ring).enumerate() {
            let env = if i < gap {
                0.12 * (i as f32 / 60.0).min(1.0)
            } else {
                let s = (i - gap) as f32 / RATE;
                let tail = (-15.0 * s - 0.6 * (s / 0.16).powi(2)).exp();
                (1.5 * (-320.0 * s).exp() + tail) * ((n - i) as f32 / 400.0).min(1.0)
            };
            *o += r * level * env;
        }
        // 잡음에 따라 세기가 들쭉날쭉하지 않게 평균 크기를 맞추고, 튀는 꼭대기는 눌러 준다
        let k = 0.09 / rms(&out);
        for (i, v) in out.into_iter().enumerate() {
            self.add(i, (v * k).tanh() * vol);
        }
    }

    /// 가벼운 패 소리 (돌릴 때, 쓸어 담을 때)
    fn slap(&mut self, at: f32, pitch: f32, vol: f32) {
        self.crack(at, 0.035, 9.0, vol);
        self.tone(at, 0.04, 900.0 * pitch, 520.0 * pitch, vol * 0.5, 5.0, Wave::Sine, 0.0);
    }

    /// 고음만 남긴 짧고 날카로운 잡음
    fn crack(&mut self, at: f32, secs: f32, decay: f32, vol: f32) {
        let (start, n) = ((at * RATE) as usize, (secs * RATE) as usize);
        let mut low = 0.0;
        for i in 0..n {
            let t = i as f32 / n as f32;
            let x = self.rng.unit() * 2.0 - 1.0;
            low += (x - low) * 0.3;
            self.add(start + i, (x - low) * vol * (1.0 - t) * (-decay * t).exp());
        }
    }

    /// 담요에 내려치는 소리. 천이 고음을 먹어 묵직한 '퍽' 과 바람 빠지는 소리만 남는다
    fn blanket(&mut self, pitch: f32) {
        self.tone(0.0, 0.17, 165.0 * pitch, 58.0, 1.2, 3.0, Wave::Sine, 0.0);
        self.tone(0.0, 0.06, 390.0 * pitch, 210.0 * pitch, 0.4, 4.0, Wave::Sine, 0.0);
        self.noise(0.0, 0.05, 0.4, 0.12, 1.4, 3.0, false);
        self.noise(0.004, 0.16, 0.14, 0.04, 1.7, 3.0, false);
        self.crack(0.0, 0.02, 5.0, 0.28); // 패 모서리가 살짝 부딪는 소리
        self.noise(0.05, 0.12, 0.3, 0.1, 0.13, 1.0, true); // 밀려나는 바람
    }

    /// 이글거리는 불길과 타닥타닥 튀는 소리. swell 이면 앞뒤가 옅고, 아니면 갑자기 붙어 사그라든다
    fn fire(&mut self, at: f32, secs: f32, vol: f32, snaps: usize, swell: bool) {
        let (start, n) = ((at * RATE) as usize, (secs * RATE) as usize);
        let (mut deep, mut mid, mut lick, mut goal) = (0.0f32, 0.0f32, 0.7f32, 0.7f32);
        for i in 0..n {
            let t = i as f32 / n as f32;
            // 1초에 열여섯 번쯤 세기가 바뀌며 펄럭인다
            if i % (RATE as usize / 16) == 0 {
                goal = 0.35 + 0.65 * self.rng.unit();
            }
            lick += (goal - lick) * 0.0016;
            let x = self.rng.unit() * 2.0 - 1.0;
            deep += (x - deep) * 0.025;
            mid += (x - mid) * 0.16;
            let env = if swell { (t * PI).sin().sqrt() } else { (t * 30.0).min(1.0) * (1.0 - t).powf(0.8) };
            self.add(start + i, (deep * 5.0 + mid * 0.8 * lick) * lick * env * vol);
        }
        for _ in 0..snaps {
            let t = self.rng.unit().powf(if swell { 1.0 } else { 1.3 }) * 0.92;
            let (when, loud) = (at + t * secs, (0.25 + 0.75 * self.rng.unit().powi(2)) * vol.sqrt());
            let secs = 0.004 + self.rng.unit() * 0.012;
            self.crack(when, secs, 4.0, loud);
            if self.rng.below(3) == 0 {
                let f = 500.0 + self.rng.unit() * 700.0;
                self.tone(when, 0.025, f, f * 0.4, loud * 0.45, 4.0, Wave::Sine, 0.0);
            }
        }
    }

    fn bell(&mut self, at: f32, f: f32, vol: f32) {
        self.tone(at, 0.5, f, f, vol, 5.0, Wave::Sine, 0.0);
        self.tone(at, 0.25, f * 2.76, f * 2.76, vol * 0.4, 6.0, Wave::Sine, 0.0);
    }

    fn brass(&mut self, at: f32, secs: f32, f0: f32, f1: f32, vol: f32, vibrato: f32) {
        self.tone(at, secs, f0, f1, vol, 0.6, Wave::Saw, vibrato);
        self.tone(at, secs, f0 * 1.005, f1 * 1.005, vol * 0.7, 0.6, Wave::Square, vibrato);
    }
}

/// 도레미솔라 음계의 k 번째 음
fn scale(base: f32, k: usize) -> f32 {
    base * 2f32.powf((k / 5) as f32 + [0.0, 2.0, 4.0, 7.0, 9.0][k % 5] / 12.0)
}

fn rms(x: &[f32]) -> f32 {
    (x.iter().map(|v| v * v).sum::<f32>() / x.len() as f32).sqrt()
}

/// f 근처만 남긴다. q 가 클수록 좁다
fn band_pass(x: &[f32], f: f32, q: f32) -> Vec<f32> {
    let (sin, cos) = (TAU * f / RATE).sin_cos();
    let a = sin / (2.0 * q);
    let (mut x1, mut x2, mut y1, mut y2) = (0.0, 0.0, 0.0, 0.0);
    x.iter()
        .map(|&v| {
            let y = (a * (v - x2) + 2.0 * cos * y1 - (1.0 - a) * y2) / (1.0 + a);
            (x2, x1, y2, y1) = (x1, v, y1, y);
            y
        })
        .collect()
}

pub fn render(sound: Sfx, rng: &mut Rng) -> Vec<f32> {
    use Wave::*;
    let vary = 0.88 + rng.unit() * 0.24; // 반복해도 똑같이 들리지 않게
    let mut s = Synth { out: vec![], rng };
    match sound {
        Sfx::Hit => s.hit(1.7),
        Sfx::Smash => {
            // 짝! 하는 소리에 바닥까지 울리는 저음과 터지는 바람을 얹는다
            s.hit(2.0);
            s.crack(0.0, 0.05, 5.0, 0.7);
            s.tone(0.0, 0.38, 170.0 * vary, 38.0, 1.5, 3.0, Sine, 0.0);
            s.noise(0.0, 0.22, 0.5, 0.05, 1.3, 3.0, false);
        }
        Sfx::Blanket => s.blanket(vary),
        Sfx::Swish => s.noise(0.0, 0.15, 0.15, 0.95, 0.4, 0.0, true),
        Sfx::Scoop => {
            for k in 0..3 {
                s.noise(k as f32 * 0.075, 0.07, 0.8, 0.3, 0.3, 0.0, true);
                s.slap(k as f32 * 0.075 + 0.05, 1.1 + k as f32 * 0.12, 0.4);
            }
        }
        Sfx::Deal => {
            for k in 0..14 {
                let v = 0.9 + s.rng.unit() * 0.6;
                s.slap(k as f32 * 0.055, 1.3 * v, 0.4);
            }
        }
        Sfx::Tick => s.tone(0.0, 0.025, 1500.0 * vary, 1200.0, 0.07, 3.0, Sine, 0.0),
        Sfx::Click => {
            s.tone(0.0, 0.05, 700.0, 1100.0, 0.25, 2.0, Sine, 0.0);
            s.noise(0.0, 0.02, 0.9, 0.9, 0.2, 2.0, false);
        }
        Sfx::Turn => {
            s.bell(0.0, 784.0, 0.13);
            s.bell(0.1, 1175.0, 0.13);
        }
        Sfx::Coin => {
            s.tone(0.0, 0.07, 988.0, 988.0, 0.2, 0.5, Square, 0.0);
            s.tone(0.07, 0.3, 1319.0, 1319.0, 0.2, 3.0, Square, 0.0);
        }
        Sfx::Cash => {
            for k in 0..22 {
                let (at, f) = (k as f32 * 0.06 + s.rng.unit() * 0.03, 1800.0 + s.rng.unit() * 1900.0);
                s.bell(at, f, 0.1);
            }
        }
        Sfx::Fuse => {
            s.tone(0.0, 0.7, 2000.0, 420.0, 0.22, 0.0, Sine, 0.02);
            s.noise(0.0, 0.7, 0.95, 0.95, 0.13, 0.0, false);
            for k in 0..14 {
                let at = k as f32 * 0.05 + s.rng.unit() * 0.03;
                s.noise(at, 0.012, 1.0, 1.0, 0.3, 0.0, false);
            }
        }
        Sfx::Boom => {
            s.noise(0.0, 0.12, 1.0, 0.6, 0.9, 2.0, false);
            s.tone(0.0, 1.0, 150.0, 28.0, 0.95, 2.5, Sine, 0.0);
            s.noise(0.02, 1.7, 0.35, 0.02, 1.1, 1.5, false);
            for k in 0..9 {
                let (at, v) = (0.35 + s.rng.unit() * 0.9, 0.05 + s.rng.unit() * 0.1);
                s.tone(at, 0.04, 300.0 + k as f32 * 60.0, 120.0, v, 2.0, Sine, 0.0); // 떨어지는 파편
            }
        }
        Sfx::Splat => {
            s.noise(0.0, 0.18, 0.7, 0.1, 0.9, 3.0, false);
            s.tone(0.0, 0.16, 260.0, 60.0, 0.6, 1.5, Sine, 0.0);
            // 뿌지직
            for k in 0..11 {
                let f = 95.0 - k as f32 * 3.5 + s.rng.unit() * 25.0;
                s.tone(0.2 + k as f32 * 0.045, 0.05, f * 1.3, f * 0.8, 0.4, 0.8, Saw, 0.0);
            }
        }
        Sfx::Drop => s.tone(0.0, 0.55, 1900.0, 260.0, 0.3, 0.0, Sine, 0.02),
        Sfx::Dung => {
            s.noise(0.0, 0.3, 0.9, 0.1, 1.0, 2.0, false);
            s.tone(0.0, 0.9, 150.0, 30.0, 1.0, 2.5, Sine, 0.0);
            s.noise(0.03, 0.8, 0.3, 0.03, 1.0, 1.5, false);
            // 길고 걸쭉한 뿌지지직, 끝에 한 번 더 뿌웅
            for k in 0..24 {
                let f = 110.0 - k as f32 * 2.6 + s.rng.unit() * 30.0;
                s.tone(0.28 + k as f32 * 0.042, 0.05, f * 1.35, f * 0.8, 0.5, 0.8, Saw, 0.0);
            }
            s.tone(1.4, 0.4, 95.0, 62.0, 0.45, 0.8, Saw, 0.12);
        }
        Sfx::Fly => {
            s.tone(0.0, 0.5, 210.0, 260.0, 0.1, 0.0, Saw, 0.06);
            s.tone(0.45, 0.6, 270.0, 180.0, 0.1, 0.8, Saw, 0.08);
        }
        Sfx::Kiss => {
            s.tone(0.0, 0.12, 420.0, 1700.0, 0.4, 0.0, Sine, 0.0);
            s.noise(0.11, 0.05, 0.9, 0.5, 0.6, 3.0, false);
            for k in 0..4 {
                s.bell(0.2 + k as f32 * 0.08, scale(1047.0, k + 1), 0.13);
            }
        }
        Sfx::Zap => {
            s.noise(0.0, 0.35, 1.0, 0.2, 0.8, 3.0, false);
            s.tone(0.0, 0.3, 1400.0, 70.0, 0.4, 1.5, Saw, 0.3);
            s.slap(0.0, 2.2, 0.7);
        }
        Sfx::Sweep => {
            for k in 0..5 {
                let (c0, c1) = if k % 2 == 0 { (0.25, 0.7) } else { (0.7, 0.25) };
                s.noise(k as f32 * 0.24, 0.21, c0, c1, 0.5, 0.0, true);
            }
            for k in 0..6 {
                s.bell(1.2 + k as f32 * 0.05, scale(1047.0, k), 0.13);
            }
        }
        Sfx::Rattle => {
            for k in 0..14 {
                s.noise(k as f32 * 0.085, 0.06, 1.0, 0.7, if k % 2 == 0 { 0.5 } else { 0.28 }, 2.0, false);
                s.tone(k as f32 * 0.085, 0.05, if k % 2 == 0 { 520.0 } else { 390.0 }, 330.0, 0.2, 2.0, Sine, 0.0);
            }
        }
        Sfx::Sparkle => {
            for k in 0..9 {
                s.bell(k as f32 * 0.055, scale(880.0, k), 0.15);
            }
        }
        Sfx::Birds => {
            for k in 0..11 {
                let (at, f) = (k as f32 * 0.16 + s.rng.unit() * 0.05, 2300.0 + s.rng.unit() * 1300.0);
                s.tone(at, 0.06, f, f * 1.35, 0.16, 0.0, Sine, 0.0);
                s.tone(at + 0.06, 0.07, f * 1.35, f * 0.8, 0.16, 0.5, Sine, 0.0);
            }
        }
        Sfx::Strum => {
            for k in 0..11 {
                s.pluck(k as f32 * 0.075, 1.1, scale(196.0, k), 0.28);
            }
            s.pluck(0.95, 1.3, 392.0, 0.35);
        }
        Sfx::Gong => {
            for (f, v) in [(98.0, 0.5), (147.0, 0.3), (233.0, 0.22), (311.0, 0.16), (419.0, 0.1)] {
                s.tone(0.0, 2.2, f * 1.03, f, v, 3.0, Sine, 0.004);
            }
            s.noise(0.0, 0.5, 0.6, 0.1, 0.3, 3.0, false);
        }
        Sfx::Go(n) => {
            let n = n.clamp(1, 6);
            let k = n as f32;
            // 화악 빨아들였다가 글자가 찍히는 때에 펑 하고 불길이 솟는다
            let hit = crate::effects::STAMP_FALL;
            s.noise(0.0, hit + 0.05, 0.03, 0.5, 0.5 + 0.08 * k, 0.0, true);
            s.tone(hit, 0.35 + 0.06 * k, 120.0, 32.0, 0.45 + 0.13 * k, 2.5, Sine, 0.0);
            s.noise(hit, 0.45 + 0.1 * k, 0.5, 0.05, 0.55 + 0.11 * k, 1.6, false);
            let long = 1.1 + 0.2 * k;
            s.fire(hit, long, 0.5 + 0.17 * k, 14 + 9 * n as usize, false);
            if n >= 3 {
                // 한 번 더 솟구친다
                s.noise(hit + 0.4, 0.5, 0.04, 0.35, 0.5 + 0.09 * k, 0.0, true);
            }
            if n >= 4 {
                s.tone(hit, long, 52.0, 40.0, 0.12 * k, 1.0, Sine, 0.05); // 땅이 울린다
            }
            for at in crate::effects::meteors(n) {
                s.tone(at, 0.3, 140.0, 34.0, 0.9, 3.0, Sine, 0.0);
                s.noise(at, 0.4, 0.45, 0.04, 0.9, 2.5, false);
            }
        }
        Sfx::GoAsk(n) => {
            let k = n.clamp(1, 6) as f32;
            s.noise(0.0, 0.4, 0.04, 0.45, 0.4 + 0.1 * k, 0.0, true); // 화르륵
            s.tone(0.18, 0.3, 110.0, 40.0, 0.2 + 0.09 * k, 2.5, Sine, 0.0);
            s.fire(0.15, 1.2, 0.3 + 0.1 * k, 10 + 4 * k as usize, false);
        }
        Sfx::Burn(n) => {
            let k = n.clamp(1, 6) as f32;
            s.fire(0.0, 2.4, 0.2 + 0.07 * k, 14 + 6 * k as usize, true);
        }
        Sfx::Sizzle => {
            s.noise(0.0, 0.12, 0.3, 0.1, 0.5, 2.0, false);
            s.noise(0.05, 1.3, 0.9, 0.35, 0.4, 3.0, false);
        }
        Sfx::Fanfare => {
            for (at, f, d) in [(0.0, 523.0, 0.11), (0.12, 523.0, 0.11), (0.24, 523.0, 0.11), (0.36, 698.0, 0.3), (0.68, 587.0, 0.13), (0.82, 698.0, 0.13)] {
                s.brass(at, d, f, f, 0.22, 0.0);
                s.brass(at, d, f * 0.75, f * 0.75, 0.12, 0.0);
            }
            for f in [523.0, 659.0, 784.0, 1047.0] {
                s.brass(0.97, 0.9, f, f, 0.13, 0.01);
            }
        }
        Sfx::Sad => {
            for (k, f) in [311.0, 294.0, 277.0].into_iter().enumerate() {
                s.brass(k as f32 * 0.3, 0.27, f, f * 0.97, 0.25, 0.01);
            }
            s.brass(0.9, 1.0, 262.0, 225.0, 0.28, 0.04);
        }
        Sfx::Wind => {
            s.noise(0.0, 1.9, 0.03, 0.12, 1.2, 0.0, true);
            s.tone(0.1, 1.6, 520.0, 380.0, 0.06, 0.0, Sine, 0.08);
        }
        Sfx::Boing => s.tone(0.0, 0.45, 150.0 * vary, 330.0 * vary, 0.35, 2.0, Sine, 0.22),
        Sfx::Firework => {
            s.noise(0.0, 0.5, 0.8, 0.08, 0.6, 3.0, false);
            s.tone(0.0, 0.3, 130.0 * vary, 45.0, 0.6, 2.0, Sine, 0.0);
            for _ in 0..12 {
                let at = 0.2 + s.rng.unit() * 0.6;
                s.noise(at, 0.015, 1.0, 1.0, 0.2, 0.0, false);
            }
        }
    }
    s.out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 고는 부를수록 소리에 담긴 힘이 커진다
    #[test]
    fn go_grows_louder() {
        for make in [Sfx::Go as fn(u32) -> Sfx, Sfx::GoAsk, Sfx::Burn] {
            let power = |n| render(make(n), &mut Rng::new(7)).iter().map(|v| (v * 0.8).tanh().powi(2)).sum::<f32>();
            let all: Vec<f32> = (1..=6).map(power).collect();
            println!("{all:.0?}");
            assert!(all.windows(2).all(|w| w[1] > w[0] * 1.05), "{all:?}");
        }
    }

    #[test]
    fn every_sound_is_audible_and_sane() {
        let all = [
            Sfx::Hit, Sfx::Smash, Sfx::Blanket, Sfx::Swish, Sfx::Scoop, Sfx::Deal, Sfx::Tick, Sfx::Click, Sfx::Turn, Sfx::Coin, Sfx::Cash, Sfx::Fuse,
            Sfx::Boom, Sfx::Splat, Sfx::Drop, Sfx::Dung, Sfx::Fly, Sfx::Kiss, Sfx::Zap, Sfx::Sweep, Sfx::Rattle, Sfx::Sparkle, Sfx::Birds,
            Sfx::Strum, Sfx::Gong, Sfx::Go(1), Sfx::Go(3), Sfx::Go(9), Sfx::GoAsk(1), Sfx::GoAsk(6), Sfx::Burn(1), Sfx::Burn(6), Sfx::Sizzle, Sfx::Fanfare, Sfx::Sad, Sfx::Wind, Sfx::Boing, Sfx::Firework,
        ];
        for s in all {
            let pcm = render(s, &mut Rng::new(7));
            let peak = pcm.iter().fold(0.0f32, |a, v| a.max(v.abs()));
            let secs = pcm.len() as f32 / RATE;
            println!("{s:?}: {secs:.2}s peak {peak:.2}");
            assert!(pcm.iter().all(|v| v.is_finite()));
            assert!((0.03..3.5).contains(&peak), "{s:?} peak {peak}");
            assert!((0.02..3.0).contains(&secs), "{s:?} {secs}s");
        }
    }
}
