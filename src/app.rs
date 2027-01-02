// App 의 상태와 화면 배치. 진행, 입력, 그리기는 아래 모듈에 나눠 둔다

mod draw;
mod input;
mod play;

pub use draw::{draw_tools, draw_update};
pub use input::click_tools;

use crate::audio::{self, Audio, Line};
use crate::effects::*;
use crate::faces::{Actor, FaceArt, Mood, cams};
use crate::game::{self, month, score, Card, Combo, Event, Game, Phase, Rng, Rules, CARDS, PLAYERS};
use crate::gfx::*;
use crate::scenery::{self, Scenery, BRASS, PAPER};
use crate::sfx::Sfx;
use crate::{cards, settings, update};

pub const W: i32 = 1280;
pub const H: i32 = 800;
const CW: i32 = 62;
const CH: i32 = 96;
const NAMES: [&str; PLAYERS] = ["나", "촐랑이", "영감님"];
const START_MONEY: i64 = 1_000_000;
const DECK_POS: (i32, i32) = (609, 310);
/// 폭탄 뒤에 모자란 장수만큼 쥐는 폭탄 패. 규칙에는 없는 화면용 번호로, 사람마다 BOMBS 장씩 CARDS 번부터 쓴다
const BOMBS: usize = 6;
const SPRITES: usize = CARDS + BOMBS * PLAYERS;
fn bomb_card(p: usize, i: usize) -> Card {
    (CARDS + p * BOMBS + i) as Card
}
fn is_bomb_card(c: Card) -> bool {
    c as usize >= CARDS
}
/// 손패의 오른쪽 끝. 그 오른쪽은 단추 자리다
fn hand_right(view: Rect) -> i32 {
    view.x + view.w - 160
}
/// 손패 사이의 간격
const HAND_STEP: i32 = 78;
/// 내 이름, 점수, 돈을 적는 판. 누르면 규칙 창이 열린다. 바로 오른쪽부터 먹은 패를 놓는다
fn my_plate(view: Rect) -> Rect {
    Rect::new(view.x + 20, view.y + view.h - 202, 184, 180)
}
/// 오른쪽 아래 구석의 단추들. 오른쪽 끝에 위에서부터 최소화, 최대화면, 닫기를 놓고 최소화 왼쪽에 음소거를 둔다.
/// 손패와 규칙 창, 영감님이 먹은 패에 가리지 않는 자리다
fn corner_button(view: Rect, col: i32, row: i32) -> Rect {
    Rect::new(view.x + view.w - 74 - col * 68, view.y + view.h - 72 - row * 68, 60, 60)
}
fn mute_button(view: Rect) -> Rect {
    corner_button(view, 1, 2)
}
fn min_button(view: Rect) -> Rect {
    corner_button(view, 0, 2)
}
fn full_button(view: Rect) -> Rect {
    corner_button(view, 0, 1)
}
fn quit_button(view: Rect) -> Rect {
    corner_button(view, 0, 0)
}
/// 새 버전을 알리는 단추. 두 상대의 창 사이 맨 위라 패를 가리지 않는다
const UPDATE_BUTTON: Rect = Rect { x: 460, y: 4, w: 360, h: 44 };
/// 내 차례에 밝아지는 자리의 높이. 이름판, 먹은 패, 손패를 모두 담는다
const MY_SIDE_H: i32 = 222;
/// 창 왼쪽 끝에서 내 먹은 패까지의 거리
const MY_TAKEN_X: i32 = 218;
/// 치는 도중에 묻는 창들. 바닥 패를 가리지 않게 두 상대의 창 사이, 바닥 위쪽에 띄운다
const ASK_PANEL: Rect = Rect { x: 296, y: 8, w: 688, h: 176 };
const GO_PANEL: Rect = Rect { x: 296, y: 13, w: 688, h: 176 };
/// 판이 끝나면 뜨는 결과 창. 내 먹은 패와 손패를 가리지 않게 그 위에서 끝난다
const OVER_PANEL: Rect = Rect { x: 292, y: 112, w: 696, h: 452 };
/// 고 창이 위에서 떨어져 자리 잡는 시간
const GO_DROP: f32 = 0.4;

#[derive(Clone, Copy)]
struct Sprite {
    x: f32,
    y: f32,
    scale: f32,
    spin: f32, // 충격으로 돌아간 각도
}

/// 치켜들었다가 내리꽂는 중인 패
struct Slam {
    card: Card,
    from: Sprite,
    t: f32,
    /// 짝이 맞으면 1, 폭탄이면 1 보다 크다
    power: f32,
    /// 치켜들어 내리꽂기까지 걸리는 시간
    dur: f32,
    /// 폭탄에서 제 차례를 기다리는 동안 들고 있을 자리
    ready: Option<Sprite>,
}
/// 뺏겨서 끌려가는 중인 피
struct Drag {
    card: Card,
    from: Sprite,
    t: f32, // 음수면 아직 제 차례가 아니다
}
/// 버티며 떠는 시간과, 그것을 포함해 다 끌려가기까지의 시간
const TUG: f32 = 0.2;
const DRAG: f32 = 1.1;
/// 끌려가는 동안 잡아당기는 횟수
const PULLS: usize = 3;
/// 한 사람이 여러 장을 뺏길 때의 시간차
const DRAG_GAP: f32 = 0.15;
/// 내리꽂는 데 걸리는 시간
const SLAM: f32 = 0.24;
const BOMB_SLAM: f32 = 0.24;

/// 폭탄 패를 한 장씩 내리치는 때(초)와 세기. 갈수록 세지고, 마지막 한 방은 뜸을 들였다가 터진다
fn bomb_beats(n: usize) -> Vec<(f32, f32)> {
    (0..n)
        .map(|k| if k + 1 == n { (0.42 + 0.27 * k as f32 + 0.08, 1.6) } else { (0.42 + 0.27 * k as f32, 1.15 + 0.15 * k as f32) })
        .collect()
}

/// 시간차를 두고 일어나는 일
enum Cue {
    Sound(Sfx),
    Shake(f32),
    /// 폭발 지점과 세기: 주변 패가 튕겨 나간다
    Explode(f32, f32, f32),
    Splat(f32, f32),
    /// 11월의 거대한 똥이 떨어졌다
    DungBlast(f32, f32),
    /// 고의 횟수가 찍힌다: 횟수, 세기
    GoHit(u32, f32),
    /// 고박을 쓴 사람의 불이 치익 꺼진다
    Douse(usize),
    Hearts(f32, f32),
    Sparks(f32, f32),
    Say(usize, &'static str),
    /// 폭탄이 터진 자리에서 폭탄 패가 솟아 손으로 들어온다: 사람, 그전까지의 장수, 자리
    Arm(usize, usize, f32, f32),
    /// 가운데서 기다리던 보너스 패 한 장을 가져간다. 모두 몇 장 가운데 몇 번째인지도 함께
    Fetch(Card, usize, usize),
    /// 보너스 패를 낸 뒤 더미에서 보충한 패가 이때 손으로 들어온다
    Draw(Card),
    /// 판을 시작할 때 더미에 엎어져 있던 패를 이때 바닥에 가볍게 깐다
    Lay(Card),
    /// 선이 바닥의 보너스 패를 가져간 뒤, 더미에 엎어져 있던 패를 이때 바닥에 깐다
    Refill(Card),
    /// 보너스 패를 얻은 사람의 환호. 말이 끝날 때까지 다음 패를 미룬다
    Cheer(usize),
    /// 첫 뻑이나 연뻑으로 상대마다 돈을 받는다: 사람, 점수, 이름
    PpeokPay(usize, u32, &'static str),
    /// 총통으로 이긴 잔치. 그전까지는 상대의 손패를 펼치지 않는다
    Chongtong(usize),
    /// 세 번 뻑으로 이긴 잔치
    TriplePpeok(usize),
    /// 피를 끌고 가기 시작한다. 그전까지는 뺏긴 사람 자리에 보인다: 가져간 쪽, 뺏긴 쪽, 피
    Steal(usize, usize, Vec<Card>),
}
/// 보너스 패가 바닥에 닿은 뒤 환호하기까지의 시간
const CHEER: f32 = 0.3;
/// 가져간 보너스 패 대신 바닥에 여러 장을 깔 때의 시간차
const REFILL_GAP: f32 = 0.4;
/// 판을 시작할 때 손패를 나눈 뒤 바닥에 깔기 시작하는 때와, 한 장씩 까는 시간차
const LAY_AT: f32 = 0.6;
const LAY_GAP: f32 = 0.24;

/// 이름판. 고를 부르면 둘레에 불이 붙는다
fn plates(view: Rect) -> [Rect; PLAYERS] {
    let [a, b] = cams(view).map(|c| Rect::new(c.x, c.y + c.h + 6, c.w, 66));
    [my_plate(view), a, b]
}
/// 고박을 쓴 사람의 불이 꺼지기 시작하는 때와 다 꺼지는 데 걸리는 시간
const DOUSE_AT: f32 = 0.8;
const DOUSE: f32 = 0.7;

/// 돈과 동전이 오가는 각자의 자리
fn seats(view: Rect) -> [(f32, f32); PLAYERS] {
    let (l, t, r, b) = (view.x as f32, view.y as f32, (view.x + view.w) as f32, (view.y + view.h) as f32);
    [(l + 450.0, b - 120.0), (l + 152.0, t + 340.0), (r - 152.0, t + 340.0)]
}
/// 똥이라 부르는 11월 오동. 싸거나 싼 것을 먹을 때 더 요란하다
const DUNG: usize = 10;
/// 판 한가운데
const MID: (f32, f32) = (640.0, 360.0);

pub struct App {
    pub game: Game,
    rng: Rng,
    fx: Rng,
    money: [i64; PLAYERS],
    first: usize,
    sprites: [Sprite; SPRITES],
    pub effects: Effects,
    cues: Vec<(f32, Cue)>,
    slams: Vec<Slam>,
    drags: Vec<Drag>,
    /// 각자의 자리에 다 들어온 먹은 패. 피 장수와 점수는 이것으로 센다
    arrived: [Vec<Card>; PLAYERS],
    /// 먹은 패를 먹은 순서대로. 엔진은 번호순으로 가지고 있어 화면에서 따로 기억한다
    eaten: [Vec<Card>; PLAYERS],
    /// 더미로 던져져 날아가는 폭탄 패
    thrown: Option<Card>,
    /// 화상 창 속의 촐랑이와 영감님
    cast: [Actor; 2],
    /// 타격 순간 화면을 잠깐 붙잡아 두는 시간
    freeze: f32,
    hovered: Option<Card>,
    was_my_turn: bool,
    banners: Vec<(String, Color, f32)>,
    bubbles: [(String, f32); PLAYERS],
    shake: f32,
    wait: f32,
    pub audio: Audio,
    lines: Vec<Line>,
    time: f32,
    pub mouse: (i32, i32),
    /// 내 차례에 단추를 누른 채로 패를 고르는 중인지
    holding: bool,
    /// 지금 하는 말이 끝나기까지 남은 시간과, 그 뒤에 차례로 할 말 (lines 의 번호)
    talk: f32,
    speech: std::collections::VecDeque<usize>,
    /// 다음 판부터 쓸 규칙과, 그것을 남겨 둘 파일
    pub rules: Rules,
    pub rules_file: Option<std::path::PathBuf>,
    /// 규칙 창이 열려 있는 동안 게임은 멈춘다
    pub settings: bool,
    /// 흔들지 말지 묻고 있는 패
    pub asking: Option<Card>,
    /// 고를 부를지 묻는 창이 열린 뒤 지난 시간. 닫혀 있으면 0
    go_open: f32,
    /// 판이 달아오른 정도. 이번 판에서 가장 많이 부른 고의 횟수를 천천히 따라간다
    warmth: f32,
    /// 내 자리의 불빛 (0~1). 내가 고를 차례면 켜진다
    lamp: f32,
    /// 고박으로 불이 꺼진 사람과 그 뒤 지난 시간
    doused: Option<(usize, f32)>,
    pub updater: update::Updater,
}

/// 화면에서 카드가 있어야 할 곳
struct Slot {
    card: Card,
    x: i32,
    y: i32,
    scale: f32,
    face_up: bool,
    /// 손으로 놓은 듯한 기울기(도)
    tilt: f32,
}

/// 패마다 정해진 -1~1 의 값. 놓인 모양을 조금씩 다르게 한다
fn quirk(c: Card) -> f32 {
    ((c as f32 * 12.9898).sin() * 43758.547).rem_euclid(2.0) - 1.0
}

/// 여러 묶음을 한 줄에 늘어놓는다. 넘치면 겹침을 늘려 폭 안에 맞춘다.
/// most 는 자리가 넉넉할 때의 간격이다. 묶음마다 첫 패의 x 와, 공통 간격, 전체 폭을 돌려준다
fn flow(sizes: &[i32], card: i32, room: i32, most: i32) -> (Vec<i32>, i32, i32) {
    let used: Vec<i32> = sizes.iter().copied().filter(|&n| n > 0).collect();
    let gaps = (used.len() as i32 - 1).max(0) * 18;
    let overlaps: i32 = used.iter().map(|n| n - 1).sum();
    let step = ((room - gaps - used.len() as i32 * card) / overlaps.max(1)).clamp(4, most);
    let (mut x, mut left) = (0, vec![]);
    for &n in sizes {
        left.push(x);
        if n > 0 {
            x += card + (n - 1) * step + 18;
        }
    }
    (left, step, (x - 18).max(0))
}

/// 넓은 창에서 바닥 패의 줄 사이를 더 벌리는 폭
fn floor_gap(view: Rect) -> i32 {
    ((view.w - W) / 10).clamp(0, 30)
}

/// 바닥의 12개 월 자리 (가운데 더미 둘레)
fn floor_spot(view: Rect, m: usize) -> (i32, i32) {
    let col = [340, 440, 540, 678, 778, 878];
    let out = [-3, -2, -1, 1, 2, 3];
    let (c, r) = (m % 6, m / 6);
    (col[c] + out[c] * floor_gap(view), if r == 0 { 195 } else { 425 })
}

/// 1234567 → 1,234,567
fn won(n: i64) -> String {
    let digits = n.abs().to_string();
    let mut out = String::from(if n < 0 { "-" } else { "" });
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    out
}

/// 먹은 패를 놓을 줄: 광, 열, 띠, 피
fn group(c: Card, gukjin_pi: bool) -> usize {
    use game::Kind::*;
    match game::kind(c) {
        _ if c == game::GUKJIN && gukjin_pi => 3,
        Gwang => 0,
        Yeol => 1,
        Tti => 2,
        _ => 3,
    }
}

impl App {
    pub fn new(seed: u64) -> App {
        let mut rng = Rng::new(seed);
        let (game, _) = Game::new(&mut rng, 0, 1, Rules::default());
        App {
            game,
            rng,
            fx: Rng::new(seed.rotate_left(17)),
            money: [START_MONEY; PLAYERS],
            first: 0,
            sprites: [Sprite { x: 0.0, y: 0.0, scale: 1.0, spin: 0.0 }; SPRITES],
            effects: Effects::new(seed.rotate_left(31) | 1),
            cues: vec![],
            slams: vec![],
            drags: vec![],
            arrived: Default::default(),
            eaten: Default::default(),
            thrown: None,
            cast: [Actor::new(0.0), Actor::new(1.7)],
            freeze: 0.0,
            hovered: None,
            was_my_turn: false,
            banners: vec![],
            bubbles: Default::default(),
            shake: 0.0,
            wait: 0.0,
            audio: Audio::new(),
            lines: audio::lines(),
            time: 0.0,
            mouse: (-1, -1),
            holding: false,
            talk: 0.0,
            speech: Default::default(),
            rules: Rules::default(),
            rules_file: None,
            settings: false,
            asking: None,
            go_open: 0.0,
            warmth: 0.0,
            lamp: 0.0,
            doused: None,
            updater: update::Updater::new(),
        }
    }

    /// 새 버전 단추에 적을 말. 같은 자리에 묻는 창이나 규칙 창이 떠 있으면 숨긴다
    fn update_label(&self) -> Option<String> {
        let picking = self.game.turn == 0 && matches!(self.game.phase, Phase::PickHand | Phase::PickFlip);
        if self.settings || self.asking.is_some() || self.go_open > 0.0 || picking {
            return None;
        }
        self.updater.label()
    }

    /// 화면에 보이는 범위. 사람마다의 자리는 이 가장자리에 붙인다
    fn view(&self) -> Rect {
        self.effects.view
    }

    /// 창의 모양이 바뀌면 놓인 패도 새 자리로 곧바로 옮긴다. 규칙 창이 열려 멈춘 동안에도 어긋나지 않는다
    pub fn set_view(&mut self, view: Rect) {
        if view == self.view() {
            return;
        }
        let before = self.layout();
        self.effects.view = view;
        for (old, new) in before.iter().zip(self.layout()) {
            let sp = &mut self.sprites[new.card as usize];
            sp.x += (new.x - old.x) as f32;
            sp.y += (new.y - old.y) as f32;
        }
    }

    /// 그 달 패가 놓이는 자리의 가운데
    fn spot(&self, m: usize) -> (f32, f32) {
        let (x, y) = floor_spot(self.view(), m);
        (x as f32 + 38.0, y as f32 + 55.0)
    }

    /// 가운데에 놓인 채 가져가기를 기다리는 보너스 패인가
    fn waiting(&self, c: Card) -> bool {
        self.cues.iter().any(|(_, q)| matches!(*q, Cue::Fetch(w, ..) if w == c))
    }

    /// 환호가 끝나기를 기다리며 아직 더미에 있는 보충 패
    fn drawing(&self) -> Option<Card> {
        self.cues.iter().find_map(|(_, q)| if let Cue::Draw(c) = *q { Some(c) } else { None })
    }

    /// 화면에서도 판이 끝났는가. 총통은 바닥패가 다 깔리고 축하가 시작될 때까지 숨긴다
    fn over(&self) -> bool {
        self.game.phase == Phase::Over && !self.cues.iter().any(|(_, q)| matches!(q, Cue::Chongtong(_)))
    }

    /// 바닥에 깔리기를 기다리며 아직 더미에 있는 패
    fn refilling(&self) -> Vec<Card> {
        self.cues.iter().filter_map(|(_, q)| if let Cue::Lay(c) | Cue::Refill(c) = *q { Some(c) } else { None }).collect()
    }

    /// 화면에서 이미 손에 넣은 먹은 패. 먹은 순서대로이고, 한꺼번에 먹은 것끼리는 번호순이다
    fn taken(&self, p: usize) -> Vec<Card> {
        let mut v: Vec<Card> = self.game.players[p].taken.iter().copied().filter(|&c| !self.waiting(c)).collect();
        for (_, q) in &self.cues {
            match q {
                Cue::Steal(to, _, cards) if *to == p => v.retain(|c| !cards.contains(c)),
                Cue::Steal(_, from, cards) if *from == p => v.extend(cards),
                _ => {}
            }
        }
        // 방금 먹어 아직 적어 두지 않은 패는 맨 뒤에 온다
        v.sort_by_key(|&c| (self.eaten[p].iter().position(|&e| e == c).unwrap_or(usize::MAX), c));
        v
    }

    /// 먹은 패 가운데 제자리에 다다른 것을 arrived 에 넣는다.
    /// 한번 들어온 패는 줄이 다시 맞춰지느라 움직여도 빼지 않는다
    fn note_arrivals(&mut self) {
        let taken: [Vec<Card>; PLAYERS] = std::array::from_fn(|p| self.taken(p));
        self.eaten.clone_from(&taken);
        for (seen, cards) in self.arrived.iter_mut().zip(&taken) {
            seen.retain(|c| cards.contains(c));
        }
        if self.arrived.iter().zip(&taken).all(|(seen, cards)| seen.len() == cards.len()) {
            return;
        }
        for s in self.layout() {
            let sp = &self.sprites[s.card as usize];
            if self.moving(s.card) || (sp.x - s.x as f32).hypot(sp.y - s.y as f32) > 12.0 {
                continue;
            }
            if let Some(p) = (0..PLAYERS).find(|&p| taken[p].contains(&s.card) && !self.arrived[p].contains(&s.card)) {
                self.arrived[p].push(s.card);
            }
        }
    }

    /// 내리꽂거나 끌고 가는 중이라 스스로 움직이는 패인가
    fn moving(&self, c: Card) -> bool {
        self.slams.iter().any(|m| m.card == c) || self.drags.iter().any(|d| d.card == c)
    }

    /// 손에 쥔 패: 화투 다음에 폭탄 패
    fn held(&self, p: usize) -> Vec<Card> {
        let me = &self.game.players[p];
        // 폭탄이 아직 터지기 전이면 새 폭탄 패는 보이지 않는다
        let arming = self.cues.iter().find_map(|(_, c)| match *c {
            Cue::Arm(q, before, ..) if q == p => Some(before),
            _ => None,
        });
        let bombs = arming.unwrap_or(me.dummies as usize).min(BOMBS);
        let drawing = self.drawing();
        me.hand.iter().copied().filter(|&c| Some(c) != drawing).chain((0..bombs).map(|i| bomb_card(p, i))).collect()
    }

    /// 폭탄 패 한 장을 더미에 던지고 뒤집기로 넘어간다
    fn throw_bomb(&mut self, card: Card) {
        let p = self.game.turn;
        self.game.play_dummy();
        // 남은 패의 번호가 이어지도록 마지막 패와 자리를 바꿔 던진다
        let last = bomb_card(p, (self.game.players[p].dummies as usize).min(BOMBS - 1));
        self.sprites.swap(card as usize, last as usize);
        self.thrown = Some(last);
        self.slam(&[last]);
        self.wait = 0.55;
    }

    fn layout(&self) -> Vec<Slot> {
        let g = &self.game;
        let view = self.view();
        let bottom = view.y + view.h;
        let mut v = Vec::with_capacity(CARDS);
        let mut put = |card, x, y, scale, face_up| v.push(Slot { card, x, y, scale, face_up, tilt: 0.0 });
        let refilling = self.refilling();
        for c in g.deck.iter().copied().chain(self.drawing()).chain(refilling.iter().copied()) {
            put(c, DECK_POS.0, DECK_POS.1, 1.0, false);
        }
        if let Some(c) = self.thrown {
            put(c, DECK_POS.0, DECK_POS.1, 1.0, true);
        }
        let mut n = [0; 12];
        let table = g.floor.iter().filter(|c| !refilling.contains(c)).chain(&g.played).chain(g.flipped.iter());
        for &c in table {
            let m = month(c);
            let (x, y) = floor_spot(self.view(), m);
            put(c, x + n[m] * 15, y + n[m] * 13, 1.0, true);
            n[m] += 1;
        }
        // 방금 뒤집힌 보너스 패는 더미 위, 뻑에 묶인 것은 그 달 자리
        for (i, &c) in g.bonus_flipped.iter().enumerate() {
            put(c, DECK_POS.0 + i as i32 * 15, DECK_POS.1 - 108, 1.0, true);
        }
        for (mm, stash) in g.ppeok_bonus.iter().enumerate() {
            let (x, y) = floor_spot(view, mm);
            for (i, &c) in stash.iter().enumerate() {
                put(c, x + (n[mm] + i as i32) * 15, y + (n[mm] + i as i32) * 13, 1.0, true);
            }
        }
        let over = self.over();
        for p in 0..PLAYERS {
            let hand = self.held(p);
            for (i, &c) in hand.iter().enumerate() {
                let i = i as i32;
                match p {
                    0 => {
                        let x = hand_right(self.view()) - (hand.len() as i32 - i) * HAND_STEP;
                        let raised = self.raised() == Some(c);
                        // 부채처럼 살짝 휘게 들고, 낼 수 있는 패는 조금 올라온다
                        let off = i as f32 - (hand.len() as f32 - 1.0) / 2.0;
                        let ready = self.my_turn() && g.floor.iter().any(|&f| month(f) == month(c));
                        let lift = if raised { 24 } else if ready { 12 } else { 0 };
                        put(c, x, bottom - 136 + (off * off * 1.1) as i32 - lift, 1.22, true);
                    }
                    // 상대는 창 안에서 패를 들고 있다가, 판이 끝나면 크게 펼쳐 보인다
                    _ => {
                        let (step, scale, y) = if over { (27, 0.72, 104) } else { (20, 0.5, 123) };
                        let cam = cams(view)[p - 1];
                        let width = (hand.len() as i32 - 1) * step + (CW as f32 * scale) as i32;
                        put(c, cam.x + (cam.w - width) / 2 + i * step, cam.y + y, scale, over || is_bomb_card(c));
                    }
                }
            }
            // 먹은 패: 광, 열, 띠, 피끼리 모아 바닥에 겹쳐 놓는다
            for (_, q) in &self.cues {
                // 보너스 패는 더미 위에 나란히 놓여 차례를 기다린다
                if let Cue::Fetch(c, i, n) = *q {
                    if g.players[p].taken.contains(&c) && !refilling.contains(&c) {
                        let step = if n > 3 { 50 } else { 76 };
                        put(c, DECK_POS.0 + (2 * i as i32 - (n as i32 - 1)) * step / 2, DECK_POS.1 - 108, 1.0, true);
                    }
                }
            }
            let taken = self.taken(p);
            let as_pi = score(&taken).gukjin_pi;
            let of = |k: usize| -> Vec<Card> { taken.iter().copied().filter(|&c| group(c, as_pi) == k).collect() };
            let pi = of(3);
            let half = pi.len().div_ceil(2).max(9).min(pi.len());
            // 내 것은 두 줄, 상대 것은 창 아래 네 줄
            let rows: Vec<(i32, Vec<Vec<Card>>)> = if p == 0 {
                vec![(bottom - 210, vec![of(0), of(1), of(2)]), (bottom - 108, vec![pi])]
            } else {
                vec![(view.y + 276, vec![of(0), of(1)]), (view.y + 354, vec![of(2)]), (view.y + 432, vec![pi[..half].to_vec()]), (view.y + 508, vec![pi[half..].to_vec()])]
            };
            // 내 것은 손패가 많으면 더 겹쳐서 손패에 가리지 않게 한다
            let hand_left = hand_right(self.view()) - self.held(0).len() as i32 * HAND_STEP;
            let mine = view.x + MY_TAKEN_X;
            let extra = view.w - W;
            // 상대 것은 바닥 패에 닿지 않는 데까지 벌려 놓는다
            let (scale, room) = if p == 0 { (0.95, hand_left - 20 - mine) } else { (0.75, 270 + extra / 2 - 3 * floor_gap(view)) };
            let card = (CW as f32 * scale) as i32;
            // 넉넉히 벌려 놓다가 패가 늘어 자리가 모자라면 좁힌다
            let most = card * 3 / 5;
            for (k, (y, groups)) in rows.into_iter().enumerate() {
                // 내 윗줄은 말풍선에 가리지 않는 데까지만 쓴다
                let room = if p == 0 && k == 0 { room.min(484 + extra) } else { room };
                let sizes: Vec<i32> = groups.iter().map(|v| v.len() as i32).collect();
                let (left, step, width) = flow(&sizes, card, room, most);
                // 오른쪽 사람은 오른쪽 끝에 맞춘다
                let x0 = [mine, view.x + 18, view.x + view.w - 18 - width][p];
                for (cards, x) in groups.iter().zip(left) {
                    for (i, &c) in cards.iter().enumerate() {
                        put(c, x0 + x + i as i32 * step, y + (quirk(c) * 3.0) as i32, scale, true);
                    }
                }
            }
        }
        let hand = self.held(0);
        for s in &mut v {
            if let Some(i) = hand.iter().position(|&c| c == s.card) {
                s.tilt = (i as f32 - (hand.len() as f32 - 1.0) / 2.0) * 1.5;
            } else if s.face_up {
                s.tilt = quirk(s.card) * 3.2;
            }
        }
        v
    }

    fn my_turn(&self) -> bool {
        self.game.turn == 0 && self.game.phase == Phase::Play && self.wait <= 0.0 && self.asking.is_none()
    }

    fn hand_rect(&self, i: usize) -> Rect {
        let n = self.held(0).len() as i32;
        Rect::new(hand_right(self.view()) - (n - i as i32) * HAND_STEP, self.view().y + self.view().h - 152, 76, 137)
    }

    fn hovered_hand(&self) -> Option<Card> {
        let (x, y) = self.mouse;
        self.held(0).into_iter().enumerate().find(|(i, _)| self.hand_rect(*i).has(x, y)).map(|(_, c)| c)
    }

    /// 단추를 누른 채 가리켜 들어 올린 손패. 단추를 떼면 이 패가 나간다
    fn raised(&self) -> Option<Card> {
        self.hovered_hand().filter(|_| self.holding && self.my_turn() && !self.settings)
    }

    /// 가운데 선택 창 속에서 고를 패의 자리
    fn pick_rect(&self, c: Card) -> Rect {
        let n = self.game.choices.len() as i32;
        let i = self.game.choices.iter().position(|&x| x == c).unwrap_or(0) as i32;
        let (w, h, gap) = (94, 146, 40);
        Rect::new(810 - (n * w + (n - 1) * gap) / 2 + i * (w + gap), 25, w, h)
    }
}

#[cfg(test)]
mod tests;
