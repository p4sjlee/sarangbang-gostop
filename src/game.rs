//! 3인 고스톱 규칙 엔진 + 컴퓨터 AI (GUI 와 무관)

pub const PLAYERS: usize = 3;
pub const WIN_SCORE: u32 = 3;
pub const WON_PER_POINT: i64 = 100;
pub const CHONGTONG_POINTS: u32 = 7;

/// 집마다 다른 규칙. 점수가 0 이면 그 규칙은 쓰지 않는다
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Rules {
    /// 첫 차례에 싸면 그 자리에서 상대마다 받는 점수
    pub first_ppeok: u32,
    /// 둘째 차례에도 이어서 싸면 첫 뻑의 2배를 받는다
    pub double_ppeok: bool,
    /// 한 판에 세 번 싸면 바로 이기는 점수
    pub triple_ppeok: u32,
    /// 제가 싼 것을 먹을 때 상대마다 뺏는 피
    pub self_ppeok: u32,
    /// 보너스 쌍피와 쓰리피의 장수
    pub ssangpi: usize,
    pub threepi: usize,
    /// 흔들지 말지 사람에게 물어본다
    pub ask_shake: bool,
}

impl Default for Rules {
    fn default() -> Rules {
        Rules { first_ppeok: 3, double_ppeok: false, triple_ppeok: 3, self_ppeok: 2, ssangpi: 2, threepi: 1, ask_shake: true }
    }
}

impl Rules {
    /// 이 규칙으로 치는 패 한 벌
    fn cards(&self) -> Vec<Card> {
        let bonus = |from: Card, n: usize| from..from + n as Card;
        (0..48).chain(bonus(48, self.ssangpi.min(MAX_SSANGPI))).chain(bonus(THREEPI, self.threepi.min(MAX_THREEPI))).collect()
    }
}

pub type Card = u8; // 0..48, 월 = id / 4. 48 부터 보너스 쌍피, 그다음 보너스 쓰리피
pub const MAX_SSANGPI: usize = 3;
pub const MAX_THREEPI: usize = 2;
const THREEPI: Card = 48 + MAX_SSANGPI as Card;
/// 보너스 패를 가장 많이 넣었을 때의 번호 수. 규칙에 따라 일부는 쓰이지 않는다
pub const CARDS: usize = 48 + MAX_SSANGPI + MAX_THREEPI;

pub fn is_bonus(c: Card) -> bool {
    c >= 48
}

pub fn month(c: Card) -> usize {
    (c / 4) as usize
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Gwang,
    Yeol,
    Tti,
    Pi,
    SsangPi,
    ThreePi,
}

pub fn kind(c: Card) -> Kind {
    use Kind::*;
    if is_bonus(c) {
        return if c >= THREEPI { ThreePi } else { SsangPi };
    }
    let i = (c % 4) as usize;
    match month(c) {
        0 | 2 => [Gwang, Tti, Pi, Pi][i],
        7 => [Gwang, Yeol, Pi, Pi][i],
        10 => [Gwang, SsangPi, Pi, Pi][i],
        11 => [Gwang, Yeol, Tti, SsangPi][i],
        _ => [Yeol, Tti, Pi, Pi][i],
    }
}

pub const GUKJIN: Card = 32;
pub const BIGWANG: Card = 44;

pub fn is_godori(c: Card) -> bool {
    matches!(month(c), 1 | 3 | 7) && kind(c) == Kind::Yeol
}

/// 0 홍단, 1 청단, 2 초단
pub fn dan(c: Card) -> Option<usize> {
    if kind(c) != Kind::Tti {
        return None;
    }
    match month(c) {
        0..=2 => Some(0),
        5 | 8 | 9 => Some(1),
        3 | 4 | 6 => Some(2),
        _ => None,
    }
}

#[derive(Clone, Copy, Default, Debug)]
pub struct Score {
    pub total: u32,
    pub gwang: u32,
    pub pi: u32,
    pub gwang_count: usize,
    pub yeol_count: usize,
    pub tti_count: usize,
    pub pi_count: u32,
    pub godori: bool,
    pub dans: [bool; 3],
    /// 9월 국진(멍텅구리)을 쌍피로 쓰는 중
    pub gukjin_pi: bool,
}

fn score_as(cards: &[Card], gukjin_as_pi: bool) -> Score {
    let mut s = Score::default();
    let (mut birds, mut dans, mut bi) = (0, [0; 3], false);
    for &c in cards {
        match kind(c) {
            Kind::Gwang => {
                s.gwang_count += 1;
                bi |= c == BIGWANG;
            }
            Kind::Yeol if c == GUKJIN && gukjin_as_pi => {
                s.pi_count += 2;
                s.gukjin_pi = true;
            }
            Kind::Yeol => s.yeol_count += 1,
            Kind::Tti => s.tti_count += 1,
            Kind::Pi => s.pi_count += 1,
            Kind::SsangPi => s.pi_count += 2,
            Kind::ThreePi => s.pi_count += 3,
        }
        birds += is_godori(c) as u32;
        if let Some(d) = dan(c) {
            dans[d] += 1;
        }
    }
    s.gwang = match s.gwang_count {
        3 if bi => 2,
        3 => 3,
        4 => 4,
        5 => 15,
        _ => 0,
    };
    s.godori = birds == 3;
    s.dans = [dans[0] == 3, dans[1] == 3, dans[2] == 3];
    s.pi = s.pi_count.saturating_sub(9);
    s.total = s.gwang
        + (s.yeol_count as u32).saturating_sub(4)
        + (s.tti_count as u32).saturating_sub(4)
        + s.pi
        + if s.godori { 5 } else { 0 }
        + 3 * s.dans.iter().filter(|&&d| d).count() as u32;
    s
}

/// 국진(9월 열끗)은 유리한 쪽으로 계산한다. 점수가 같으면 열끗이 모일 때만 열끗으로 둔다
pub fn score(cards: &[Card]) -> Score {
    let a = score_as(cards, false);
    let b = score_as(cards, true);
    if b.total > a.total || (b.total == a.total && a.yeol_count < 4) {
        b
    } else {
        a
    }
}

pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        Rng(seed | 1)
    }
    pub fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    pub fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
    pub fn unit(&mut self) -> f32 {
        (self.next() % 10_000) as f32 / 10_000.0
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Phase {
    Play,
    PickHand,
    Flip,
    PickFlip,
    Resolve,
    GoStop,
    Over,
}

/// 이번 턴에 새로 완성한 족보
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Combo {
    Gwang(usize), // 광 장수
    Godori,
    Dan(usize), // 0 홍단, 1 청단, 2 초단
}

#[derive(Clone, PartialEq, Debug)]
pub enum Event {
    Shake(usize, [Card; 3]), // 흔들어 보인 패
    Bonus(usize, Vec<Card>), // 플레이어, 얻은 보너스 패
    Refill(Vec<Card>),       // 선이 바닥의 보너스 패를 가져간 자리에 더미에서 새로 까는 패
    BonusFlip(usize, Card),  // 플레이어, 더미에서 뒤집혀 나온 보너스 패
    Bomb(usize, usize, usize), // 플레이어, 월, 낸 장수 (2 또는 3)
    Ppeok(usize, usize),       // 플레이어, 월
    FirstPpeok(usize, u32),    // 첫 차례에 싸서 상대마다 이 점수만큼 돈을 받는다
    DoublePpeok(usize, u32),   // 둘째 차례에도 이어서 쌌다
    TriplePpeok(usize),        // 세 번 싸서 이겼다
    Jjok(usize, usize),
    Ttadak(usize, usize),
    Sseul(usize),
    TakePpeok(usize, usize, bool), // 플레이어, 월, true = 자뻑
    Combo(usize, Combo),
    Take(usize, usize),     // 플레이어, 장수
    Miss(usize),
    Steal(usize, usize, Vec<Card>), // 가져간 쪽, 뺏긴 쪽, 뺏은 피
    Go(usize, u32),
    Stop(usize),
    Chongtong(usize),
    Nagari,
}

pub struct Player {
    pub hand: Vec<Card>,
    pub taken: Vec<Card>,
    pub dummies: u32,
    pub go: u32,
    pub go_score: u32,
    pub shakes: u32,
    shaken: [bool; 12],
    /// 마친 차례와 이번 판에 싼 횟수
    turns: u32,
    ppeoks: u32,
}

pub struct Outcome {
    pub winner: Option<usize>,
    pub points: u32,
    pub pay: [i64; PLAYERS], // 승자는 +, 패자는 -
    pub notes: Vec<String>,
    /// 고를 부르고 져서 바가지를 쓴 사람
    pub go_bak: Option<usize>,
}

pub struct Game {
    pub players: [Player; PLAYERS],
    pub floor: Vec<Card>,
    pub deck: Vec<Card>,
    pub turn: usize,
    pub phase: Phase,
    /// 이번 턴에 낸 패 (폭탄이면 2장 또는 3장)
    pub played: Vec<Card>,
    pub flipped: Option<Card>,
    /// 이번 턴에 뒤집혀 나온 보너스 패
    pub bonus_flipped: Vec<Card>,
    /// 뻑 더미에 묶인 보너스 패 (월별)
    pub ppeok_bonus: [Vec<Card>; 12],
    pub choices: Vec<Card>,
    pub outcome: Option<Outcome>,
    hand_pick: Option<Card>,
    flip_pick: Option<Card>,
    ppeok_owner: [Option<usize>; 12],
    multiplier: u32,
    rules: Rules,
}

/// 박 없이 상대마다 points 점어치씩 받을 때 오가는 돈
pub fn flat_pay(p: usize, points: u32) -> [i64; PLAYERS] {
    let each = points as i64 * WON_PER_POINT;
    let mut pay = [-each; PLAYERS];
    pay[p] = each * (PLAYERS as i64 - 1);
    pay
}

/// 두 후보가 점수상 동일하면 물어볼 필요 없음
fn same_value(a: Card, b: Card) -> bool {
    kind(a) == kind(b) && kind(a) == Kind::Pi
}

/// 피 owed 장 몫으로 내줄 피, 쌍피, 쓰리피의 장수. 거스름이 없으니 가장 덜 넘치게 고르고,
/// 넘치는 값이 같으면 값싼 패로 낸다. 모자라면 모두 내준다
fn cheapest(taken: &[Card], owed: usize) -> [usize; 3] {
    let [a, b, c] = [Kind::Pi, Kind::SsangPi, Kind::ThreePi].map(|k| taken.iter().filter(|&&t| kind(t) == k).count());
    let worth = |n: &[usize; 3]| n[0] + 2 * n[1] + 3 * n[2];
    let owed = owed.min(worth(&[a, b, c]));
    (0..=c)
        .flat_map(|z| (0..=b).flat_map(move |y| (0..=a).map(move |x| [x, y, z])))
        .filter(|n| worth(n) >= owed)
        .min_by_key(|n| (worth(n), n[2], n[1]))
        .unwrap()
}

impl Game {
    pub fn new(rng: &mut Rng, first: usize, multiplier: u32, rules: Rules) -> (Game, Vec<Event>) {
        let (deck, floor, hands, refills) = loop {
            let mut deck = rules.cards();
            for i in (1..deck.len()).rev() {
                deck.swap(i, rng.below(i + 1));
            }
            let mut floor = deck.split_off(deck.len() - 6);
            let mut hands = Vec::new();
            for _ in 0..PLAYERS {
                hands.push(deck.split_off(deck.len() - 7));
            }
            // 바닥의 보너스 패는 선이 가져가고 그만큼 더미에서 다시 깐다. 또 보너스 패가 나오면 되풀이한다
            let mut refills = vec![];
            loop {
                let bonus: Vec<Card> = floor.iter().copied().filter(|&c| is_bonus(c)).collect();
                if bonus.is_empty() {
                    break;
                }
                floor.retain(|&c| !is_bonus(c));
                let drawn: Vec<Card> = bonus.iter().filter_map(|_| deck.pop()).collect();
                floor.extend(&drawn);
                refills.push((bonus, drawn));
            }
            if (0..12).any(|m| floor.iter().filter(|&&c| month(c) == m).count() == 4) {
                continue;
            }
            break (deck, floor, hands, refills);
        };
        let mut hands = hands.into_iter();
        let players = std::array::from_fn(|_| {
            let mut hand = hands.next().unwrap_or_default();
            hand.sort();
            Player { hand, taken: vec![], dummies: 0, go: 0, go_score: 0, shakes: 0, shaken: [false; 12], turns: 0, ppeoks: 0 }
        });
        let mut g = Game {
            players,
            floor,
            deck,
            turn: first,
            phase: Phase::Play,
            played: vec![],
            flipped: None,
            bonus_flipped: vec![],
            ppeok_bonus: Default::default(),
            choices: vec![],
            outcome: None,
            hand_pick: None,
            flip_pick: None,
            ppeok_owner: [None; 12],
            multiplier,
            rules,
        };
        let mut ev = vec![];
        for (bonus, drawn) in refills {
            g.players[first].taken.extend(&bonus);
            ev.extend([Event::Bonus(first, bonus), Event::Refill(drawn)]);
        }
        for k in 0..PLAYERS {
            let p = (first + PLAYERS - k) % PLAYERS;
            let h = &g.players[p].hand;
            if (0..12).any(|m| h.iter().filter(|&&c| month(c) == m).count() == 4) {
                ev.push(Event::Chongtong(p));
                g.finish_flat(p, CHONGTONG_POINTS, "총통");
                break;
            }
        }
        (g, ev)
    }

    fn floor_of(&self, m: usize) -> Vec<Card> {
        self.floor.iter().copied().filter(|&c| month(c) == m).collect()
    }

    /// 이 패를 내면 흔들 수 있는가: 같은 달 세 장을 들었고 바닥에는 그 달이 없다
    pub fn can_shake(&self, card: Card) -> bool {
        let me = &self.players[self.turn];
        !is_bonus(card)
            && !me.shaken[month(card)]
            && me.hand.contains(&card)
            && me.hand.iter().filter(|&&c| month(c) == month(card)).count() == 3
            && self.floor_of(month(card)).is_empty()
    }

    /// 낼 때 흔들지 말지 사람에게 물어야 하는가
    pub fn must_ask_shake(&self, card: Card) -> bool {
        self.rules.ask_shake && self.can_shake(card)
    }

    /// 패를 낸다. 흔들 수 있으면 shake 에 따라 흔든다
    pub fn play(&mut self, card: Card, shake: bool) -> Vec<Event> {
        let p = self.turn;
        let mut ev = vec![];
        if self.phase != Phase::Play || !self.players[p].hand.contains(&card) {
            return ev;
        }
        if is_bonus(card) {
            // 먹은 패로 보내고 한 장 보충한 뒤 같은 차례를 계속한다
            self.players[p].hand.retain(|&c| c != card);
            self.players[p].taken.push(card);
            self.players[p].taken.sort();
            let drawn = self.deck.pop();
            self.players[p].hand.extend(drawn);
            self.players[p].hand.sort();
            ev.push(Event::Bonus(p, vec![card]));
            return ev;
        }
        let m = month(card);
        let same: Vec<Card> = self.players[p].hand.iter().copied().filter(|&c| month(c) == m).collect();
        let on_floor = self.floor_of(m);
        // 폭탄: 손패와 바닥을 합쳐 네 장. 3장 폭탄만 흔들기처럼 점수가 2배가 된다.
        if same.len() >= 2 && same.len() + on_floor.len() == 4 {
            self.players[p].hand.retain(|&c| month(c) != m);
            self.players[p].dummies += same.len() as u32 - 1;
            if same.len() == 3 {
                self.players[p].shakes += 1;
            }
            ev.push(Event::Bomb(p, m, same.len()));
            self.played = same;
            self.phase = Phase::Flip;
            return ev;
        }
        if shake && self.can_shake(card) {
            self.players[p].shaken[m] = true;
            self.players[p].shakes += 1;
            ev.push(Event::Shake(p, [same[0], same[1], same[2]]));
        }
        self.players[p].hand.retain(|&c| c != card);
        self.played = vec![card];
        if on_floor.len() == 2 && !same_value(on_floor[0], on_floor[1]) {
            self.choices = on_floor;
            self.phase = Phase::PickHand;
        } else {
            self.phase = Phase::Flip;
        }
        ev
    }

    /// 폭탄 뒤에 남는 "패 없이 뒤집기"
    pub fn play_dummy(&mut self) {
        let p = self.turn;
        if self.phase == Phase::Play && self.players[p].dummies > 0 {
            self.players[p].dummies -= 1;
            self.played.clear();
            self.phase = Phase::Flip;
        }
    }

    pub fn pick(&mut self, card: Card) {
        if !self.choices.contains(&card) {
            return;
        }
        match self.phase {
            Phase::PickHand => {
                self.hand_pick = Some(card);
                self.phase = Phase::Flip;
            }
            Phase::PickFlip => {
                self.flip_pick = Some(card);
                self.phase = Phase::Resolve;
            }
            _ => return,
        }
        self.choices.clear();
    }

    /// 더미에서 한 장을 뒤집는다. 보너스 패가 나오면 Flip 단계에 머물러 한 장 더 뒤집게 한다
    pub fn flip(&mut self) -> Vec<Event> {
        if self.phase != Phase::Flip {
            return vec![];
        }
        let top = self.deck.pop();
        if let Some(b) = top.filter(|&c| is_bonus(c)) {
            self.bonus_flipped.push(b);
            return vec![Event::BonusFlip(self.turn, b)];
        }
        self.flipped = top;
        self.phase = Phase::Resolve;
        if let Some(f) = self.flipped {
            let m = month(f);
            let on_floor = self.floor_of(m);
            let collides = self.played.first().is_some_and(|&h| month(h) == m);
            if !collides && on_floor.len() == 2 && !same_value(on_floor[0], on_floor[1]) {
                self.choices = on_floor;
                self.phase = Phase::PickFlip;
            }
        }
        vec![]
    }

    /// 바닥에 뻑으로 쌓여 있는 월
    pub fn ppeok_months(&self) -> impl Iterator<Item = usize> + '_ {
        (0..12).filter(|&m| self.ppeok_owner[m].is_some())
    }

    fn turns_left(&self, p: usize) -> usize {
        self.players[p].hand.len() + self.players[p].dummies as usize
    }

    fn remove_floor(&mut self, cards: &[Card]) {
        self.floor.retain(|c| !cards.contains(c));
    }

    /// 낸 패/뒤집은 패 한 장을 바닥과 맞춘다. 피를 뺏어야 하면 장수를 반환.
    fn match_one(&mut self, c: Card, pick: Option<Card>, got: &mut Vec<Card>, ev: &mut Vec<Event>) -> u32 {
        let p = self.turn;
        let m = month(c);
        let on = self.floor_of(m);
        match on.len() {
            0 => {
                self.floor.push(c);
                0
            }
            1 | 2 => {
                let t = pick.filter(|t| on.contains(t)).unwrap_or(on[0]);
                self.remove_floor(&[t]);
                got.extend([c, t]);
                0
            }
            _ => {
                self.remove_floor(&on);
                got.push(c);
                got.extend(on);
                got.append(&mut self.ppeok_bonus[m]);
                match self.ppeok_owner[m].take() {
                    Some(o) => {
                        ev.push(Event::TakePpeok(p, m, o == p));
                        if o == p { self.rules.self_ppeok } else { 1 }
                    }
                    None => 1,
                }
            }
        }
    }

    pub fn resolve(&mut self) -> Vec<Event> {
        let mut ev = vec![];
        if self.phase != Phase::Resolve {
            return ev;
        }
        let p = self.turn;
        let played = std::mem::take(&mut self.played);
        let flipped = self.flipped.take();
        let (hp, fp) = (self.hand_pick.take(), self.flip_pick.take());
        let before = score(&self.players[p].taken);
        let mut got = vec![];
        let mut steal = 0;
        match (played.as_slice(), flipped) {
            ([h], Some(f)) if month(*h) == month(f) => {
                let h = *h;
                let on = self.floor_of(month(h));
                match on.len() {
                    1 => {
                        self.floor.extend([h, f]);
                        self.ppeok_owner[month(h)] = Some(p);
                        ev.push(Event::Ppeok(p, month(h)));
                    }
                    n => {
                        self.remove_floor(&on);
                        got.extend([h, f]);
                        got.extend(on);
                        ev.push(if n == 0 { Event::Jjok(p, month(h)) } else { Event::Ttadak(p, month(h)) });
                        steal += 1;
                    }
                }
            }
            _ => {
                if played.len() >= 2 {
                    let on = self.floor_of(month(played[0]));
                    self.remove_floor(&on);
                    got.extend(&played);
                    got.extend(on);
                    steal += 1;
                } else if let Some(&h) = played.first() {
                    steal += self.match_one(h, hp, &mut got, &mut ev);
                }
                if let Some(f) = flipped {
                    steal += self.match_one(f, fp, &mut got, &mut ev);
                }
            }
        }

        // 보너스 패: 뻑이면 더미에 묶이고, 아니면 가져간다. 뒤집힐 때 이미 알렸으므로 사건은 남기지 않는다
        let ppeok = ev.iter().any(|e| matches!(e, Event::Ppeok(..)));
        let bonus = std::mem::take(&mut self.bonus_flipped);
        if !bonus.is_empty() {
            match flipped {
                Some(f) if ppeok => self.ppeok_bonus[month(f)].extend(bonus),
                _ => got.extend(&bonus),
            }
        }

        self.players[p].turns += 1;
        if ppeok {
            self.players[p].ppeoks += 1;
            let first = self.rules.first_ppeok;
            match (self.players[p].turns, self.players[p].ppeoks) {
                (1, _) if first > 0 => ev.push(Event::FirstPpeok(p, first)),
                (2, 2) if first > 0 && self.rules.double_ppeok => ev.push(Event::DoublePpeok(p, first * 2)),
                _ => {}
            }
            if self.players[p].ppeoks == 3 && self.rules.triple_ppeok > 0 {
                ev.push(Event::TriplePpeok(p));
                self.finish_flat(p, self.rules.triple_ppeok, "세 번 뻑");
                return ev;
            }
        }

        let last_turn = (0..PLAYERS).all(|q| self.turns_left(q) == 0);
        if got.is_empty() {
            if !ppeok {
                ev.push(Event::Miss(p));
            }
        } else {
            ev.push(Event::Take(p, got.len()));
            self.players[p].taken.extend(&got);
            self.players[p].taken.sort();
            if self.floor.is_empty() && !last_turn {
                ev.push(Event::Sseul(p));
                steal += 1;
            }
        }
        if !last_turn && steal > 0 {
            self.steal(p, steal, &mut ev);
        }

        let s = score(&self.players[p].taken);
        if s.gwang > before.gwang {
            ev.push(Event::Combo(p, Combo::Gwang(s.gwang_count)));
        }
        if s.godori && !before.godori {
            ev.push(Event::Combo(p, Combo::Godori));
        }
        for d in (0..3).filter(|&d| s.dans[d] && !before.dans[d]) {
            ev.push(Event::Combo(p, Combo::Dan(d)));
        }
        if s.total >= WIN_SCORE && s.total > self.players[p].go_score {
            if self.turns_left(p) == 0 {
                ev.push(Event::Stop(p));
                self.finish(p);
            } else {
                self.phase = Phase::GoStop;
            }
        } else {
            self.advance(&mut ev);
        }
        ev
    }

    fn steal(&mut self, to: usize, count: u32, ev: &mut Vec<Event>) {
        for k in 1..PLAYERS {
            let mut cards = vec![];
            let from = (to + k) % PLAYERS;
            let taken = &mut self.players[from].taken;
            for (k, n) in [Kind::Pi, Kind::SsangPi, Kind::ThreePi].into_iter().zip(cheapest(taken, count as usize)) {
                for _ in 0..n {
                    let i = taken.iter().position(|&c| kind(c) == k).unwrap();
                    cards.push(taken.remove(i));
                }
            }
            self.players[to].taken.extend(&cards);
            if !cards.is_empty() {
                ev.push(Event::Steal(to, from, cards));
            }
        }
        self.players[to].taken.sort();
    }

    pub fn decide(&mut self, go: bool) -> Vec<Event> {
        let mut ev = vec![];
        if self.phase != Phase::GoStop {
            return ev;
        }
        let p = self.turn;
        if go {
            self.players[p].go += 1;
            self.players[p].go_score = score(&self.players[p].taken).total;
            ev.push(Event::Go(p, self.players[p].go));
            self.advance(&mut ev);
        } else {
            ev.push(Event::Stop(p));
            self.finish(p);
        }
        ev
    }

    fn advance(&mut self, ev: &mut Vec<Event>) {
        for k in 1..=PLAYERS {
            let q = (self.turn + PLAYERS - k) % PLAYERS; // 나 → 영감님 → 촐랑이
            if self.turns_left(q) > 0 {
                self.turn = q;
                self.phase = Phase::Play;
                return;
            }
        }
        self.phase = Phase::Over;
        self.outcome = Some(Outcome {
            winner: None,
            points: 0,
            pay: [0; PLAYERS],
            notes: vec!["나가리! 다음 판 2배".into()],
            go_bak: None,
        });
        ev.push(Event::Nagari);
    }

    /// 총통이나 세 번 뻑처럼 먹은 패와 상관없이 정해진 점수로 이긴다. 나가리 배수만 붙는다
    fn finish_flat(&mut self, w: usize, points: u32, why: &str) {
        let points = points * self.multiplier;
        let mut notes = vec![why.to_string()];
        if self.multiplier > 1 {
            notes.push(format!("나가리 x{}", self.multiplier));
        }
        self.outcome = Some(Outcome { winner: Some(w), points, pay: flat_pay(w, points), notes, go_bak: None });
        self.phase = Phase::Over;
    }

    /// 승자의 국진은 더 많이 받는 쪽으로 쓴다
    fn finish(&mut self, w: usize) {
        let (yeol, pi) = (self.settle(w, false), self.settle(w, true));
        self.outcome = Some(if pi.pay[w] > yeol.pay[w] { pi } else { yeol });
        self.phase = Phase::Over;
    }

    fn settle(&self, w: usize, gukjin_as_pi: bool) -> Outcome {
        let s = score_as(&self.players[w].taken, gukjin_as_pi);
        let go = self.players[w].go;
        let mut notes = vec![format!("기본 {}점", s.total)];
        let mut pts = s.total + go.min(2);
        if go >= 3 {
            pts = (s.total + go) << (go - 2);
        }
        if s.gukjin_pi {
            notes.push("9월 열끗을 쌍피로".into());
        }
        if go > 0 {
            notes.push(format!("{go}고"));
        }
        let mut mult = self.multiplier;
        if self.multiplier > 1 {
            notes.push(format!("나가리 x{}", self.multiplier));
        }
        if self.players[w].shakes > 0 {
            mult <<= self.players[w].shakes;
            notes.push(format!("흔들기/폭탄 x{}", 1u32 << self.players[w].shakes));
        }
        if s.yeol_count >= 7 {
            mult *= 2;
            notes.push("멍따 x2".into());
        }
        pts *= mult;

        let names = ["나", "촐랑이", "영감님"];
        let mut due = [0i64; PLAYERS];
        for l in (0..PLAYERS).filter(|&l| l != w) {
            // 패자의 국진은 피박을 면하는 쪽으로 친다
            let taken = &self.players[l].taken;
            let ls = score_as(taken, false);
            let pi_bak = [false, true].iter().all(|&g| (1..=5).contains(&score_as(taken, g).pi_count));
            let mut amount = pts as i64 * WON_PER_POINT;
            if s.pi > 0 && pi_bak {
                amount *= 2;
                notes.push(format!("{} 피박", names[l]));
            }
            if s.gwang > 0 && ls.gwang_count == 0 {
                amount *= 2;
                notes.push(format!("{} 광박", names[l]));
            }
            due[l] = amount;
        }
        // 고박: 고를 부른 패자가 (혼자면) 다른 패자 몫까지 부담
        let goers: Vec<usize> = (0..PLAYERS).filter(|&l| l != w && self.players[l].go > 0).collect();
        let mut go_bak = None;
        if let [g] = goers[..] {
            go_bak = Some(g);
            let sum: i64 = due.iter().sum();
            due = [0; PLAYERS];
            due[g] = sum;
            notes.push(format!("{} 고박", names[g]));
        }
        let mut pay = [0i64; PLAYERS];
        for l in 0..PLAYERS {
            pay[l] -= due[l];
            pay[w] += due[l];
        }
        Outcome { winner: Some(w), points: pts, pay, notes, go_bak }
    }

    // ───────── 컴퓨터 AI (상대 손패는 보지 않는다) ─────────

    fn worth(&self, p: usize, c: Card) -> f32 {
        let mine = &self.players[p].taken;
        let base = match kind(c) {
            Kind::Gwang => if c == BIGWANG { 8.0 } else { 10.0 },
            Kind::Yeol if c == GUKJIN => 6.5, // 쌍피로도 쓴다
            Kind::Yeol => if is_godori(c) { 7.0 } else { 3.5 },
            Kind::Tti => if dan(c).is_some() { 5.0 } else { 2.5 },
            Kind::SsangPi => 6.0,
            Kind::ThreePi => 8.0,
            Kind::Pi => 2.5,
        };
        let progress = if is_godori(c) {
            mine.iter().filter(|&&x| is_godori(x)).count()
        } else if let Some(d) = dan(c) {
            mine.iter().filter(|&&x| dan(x) == Some(d)).count()
        } else if kind(c) == Kind::Gwang {
            mine.iter().filter(|&&x| kind(x) == Kind::Gwang).count()
        } else {
            0
        };
        base + progress as f32 * 3.0
    }

    pub fn ai_card(&self, rng: &mut Rng) -> Option<Card> {
        let p = self.turn;
        let hand = &self.players[p].hand;
        if let Some(&b) = hand.iter().find(|&&c| is_bonus(c)) {
            return Some(b);
        }
        let mut best: Option<(f32, Card)> = None;
        for &c in hand {
            let on = self.floor_of(month(c));
            let mine = hand.iter().filter(|&&x| month(x) == month(c)).count();
            let mut v = match on.len() {
                0 => -self.worth(p, c) * if mine > 1 { 0.4 } else { 1.0 },
                3 => 30.0,
                _ => self.worth(p, c) + on.iter().map(|&x| self.worth(p, x)).fold(0.0, f32::max),
            };
            match (mine, on.len()) {
                (3, 1) => v += 20.0,
                (2, 2) => v += 12.0,
                _ => {}
            }
            v += rng.unit();
            if best.is_none_or(|(b, _)| v > b) {
                best = Some((v, c));
            }
        }
        best.map(|(_, c)| c)
    }

    pub fn ai_pick(&self) -> Option<Card> {
        let p = self.turn;
        self.choices.iter().copied().max_by(|&a, &b| self.worth(p, a).total_cmp(&self.worth(p, b)))
    }

    /// bold: 0 소심 ~ 1 대담
    pub fn ai_go(&self, rng: &mut Rng, bold: f32) -> bool {
        let p = self.turn;
        let threat = (0..PLAYERS)
            .filter(|&q| q != p)
            .map(|q| score(&self.players[q].taken).total)
            .max()
            .unwrap_or(0);
        let chance = match (self.turns_left(p), threat) {
            (0..=1, _) => 0.05,
            (_, 0) => 0.55 + bold * 0.4,
            (_, 1..=2) => 0.2 + bold * 0.4,
            _ => bold * 0.15,
        };
        rng.unit() < chance
    }
}

/// 테스트에서 원하는 상황을 바로 보려고 판을 짜 맞춘다
#[cfg(test)]
impl Game {
    /// 차례인 사람이 폭탄으로 낼 수 있는 달
    pub fn bomb_month(&self) -> Option<usize> {
        let hand = &self.players[self.turn].hand;
        (0..12).find(|&m| {
            let n = hand.iter().filter(|&&c| month(c) == m).count();
            n >= 2 && n + self.floor_of(m).len() == 4
        })
    }

    /// who 가 첫 차례에 n 장(2 또는 3) 폭탄을 내게 될 판이 나올 때까지 섞는다
    pub fn with_bomb(rng: &mut Rng, who: usize, n: usize, rules: Rules) -> Game {
        loop {
            let (g, ev) = Game::new(rng, who, 1, rules);
            let Some(m) = g.bomb_month() else { continue };
            let right = g.players[who].hand.iter().filter(|&&c| month(c) == m).count() == n;
            // 컴퓨터도 반드시 그 패를 고르는 판이어야 한다
            if right && ev.is_empty() && g.phase == Phase::Play && (0..8).all(|_| g.ai_card(rng).is_some_and(|c| month(c) == m)) {
                return g;
            }
        }
    }

    /// 사람(0)이 첫 차례에 m 월을 싸고, 다음 차례에 그 더미를 먹을 수 있는 판을 만든다
    pub fn with_ppeok(rng: &mut Rng, m: usize, rules: Rules) -> Game {
        let first = m as Card * 4;
        loop {
            let (mut g, _) = Game::new(rng, 0, 1, rules);
            // 두 장은 손에, 한 장은 바닥에, 한 장은 더미 맨 위에 오도록 자리를 맞바꾼다
            let top = g.deck.len() - 1;
            let [a, b, c] = &mut g.players;
            let zones = [&mut a.hand, &mut b.hand, &mut c.hand, &mut g.floor, &mut g.deck];
            for (card, (zone, slot)) in (first..first + 4).zip([(0, 0), (0, 1), (3, 0), (4, top)]) {
                let Some((z, k)) = zones.iter().enumerate().find_map(|(z, v)| Some((z, v.iter().position(|&c| c == card)?))) else { break };
                let old = std::mem::replace(&mut zones[zone][slot], card);
                zones[z][k] = old;
            }
            g.players.iter_mut().for_each(|p| p.hand.sort());
            let four = |p: &Player| (0..12).any(|m| p.hand.iter().filter(|&&c| month(c) == m).count() == 4);
            let of = |v: &[Card]| v.iter().filter(|&&c| month(c) == m && !is_bonus(c)).count();
            let ready = of(&g.players[0].hand) == 2 && of(&g.floor) == 1 && g.deck.last().is_some_and(|&c| month(c) == m);
            if ready && g.phase == Phase::Play && !g.floor.iter().any(|&c| is_bonus(c)) && !g.players.iter().any(four) {
                return g;
            }
        }
    }

    /// who 가 이미 2고를 부른 판. 1~5월 패를 한 장 낼 때마다 점수가 올라 6고까지 부를 수 있다
    pub fn with_go(rng: &mut Rng, who: usize, rules: Rules) -> Game {
        loop {
            let seed = rng.next();
            // 상대가 피를 뺏거나 먼저 이겨 고가 끊기는 판은 거른다
            if (0..40).all(|_| Game::go_ladder(seed, who, rules).climbs(rng, who)) {
                return Game::go_ladder(seed, who, rules);
            }
        }
    }

    fn go_ladder(seed: u64, who: usize, rules: Rules) -> Game {
        let mut rng = Rng::new(seed);
        // 점수를 채우려고 이 판만 보너스 패를 모두 넣어 who 에게 준다
        let rules = Rules { ssangpi: MAX_SSANGPI, threepi: MAX_THREEPI, ..rules };
        let (mut g, _) = Game::new(&mut rng, who, 1, rules);
        let mine: Vec<Card> = (0..5).collect();
        let mut taken: Vec<Card> = mine.iter().flat_map(|m| [m * 4, m * 4 + 1]).chain(48..CARDS as Card).collect();
        // 상대가 비광이 낀 삼광이나 청단으로 나지 못하게 한 장씩 빼 둔다
        taken.extend([BIGWANG, (20..24).find(|&c| dan(c) == Some(1)).unwrap()]);
        taken.sort();
        let mut rest: Vec<Card> = (20..48).filter(|c| !taken.contains(c)).collect();
        for i in (1..rest.len()).rev() {
            rest.swap(i, rng.below(i + 1));
        }
        g.floor = mine.iter().map(|m| m * 4 + 3).chain(rest.pop()).collect();
        for p in &mut g.players {
            p.turns = 2;
            p.taken.clear();
        }
        g.players[who].hand = mine.iter().map(|m| m * 4 + 2).collect();
        for q in (0..PLAYERS).filter(|&q| q != who) {
            g.players[q].hand = rest.split_off(rest.len() - 5);
            g.players[q].hand.sort();
        }
        g.deck = rest;
        let me = &mut g.players[who];
        (me.go, me.go_score) = (2, score(&taken).total);
        me.taken = taken;
        (g.turn, g.phase, g.outcome) = (who, Phase::Play, None);
        g
    }

    /// who 와 사람이 아무 순서로 내도 6고까지 이어지는지 끝까지 쳐 본다
    fn climbs(mut self, rng: &mut Rng, who: usize) -> bool {
        while self.phase != Phase::Over && self.players[who].go < 6 {
            match self.phase {
                Phase::Play => {
                    let hand = &self.players[self.turn].hand;
                    let c = if self.turn == who || self.turn == 0 { hand.get(rng.below(hand.len().max(1))).copied() } else { self.ai_card(rng) };
                    match c {
                        Some(c) => drop(self.play(c, true)),
                        None => drop(self.play_dummy()),
                    }
                }
                Phase::PickHand | Phase::PickFlip => {
                    let c = self.choices[rng.below(self.choices.len())];
                    self.pick(c);
                }
                Phase::Flip => drop(self.flip()),
                Phase::Resolve => {
                    let mine = self.turn == who;
                    self.resolve();
                    // who 의 차례가 고 없이 지나가면 실패다
                    if mine && self.phase != Phase::GoStop {
                        return false;
                    }
                }
                Phase::GoStop => {
                    let go = self.turn == who;
                    self.decide(go);
                }
                Phase::Over => {}
            }
        }
        self.players[who].go == 6
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn all_cards(g: &Game) -> Vec<Card> {
        let mut v = g.floor.clone();
        v.extend(&g.deck);
        v.extend(&g.played);
        v.extend(g.flipped);
        v.extend(&g.bonus_flipped);
        v.extend(g.ppeok_bonus.iter().flatten());
        for p in &g.players {
            v.extend(&p.hand);
            v.extend(&p.taken);
        }
        v.sort();
        v
    }

    #[test]
    fn scoring() {
        assert_eq!(score(&[0, 8, 28]).total, 3); // 3광
        assert_eq!(score(&[0, 8, BIGWANG]).total, 2); // 비삼광
        assert_eq!(score(&[0, 8, 28, 40, BIGWANG]).total, 15);
        assert_eq!(score(&[4, 12, 29]).total, 5); // 고도리
        assert_eq!(score(&[1, 5, 9]).total, 3); // 홍단
        assert_eq!(score(&[2, 3, 6, 7, 10, 11, 14, 15, GUKJIN]).total, 1); // 국진=쌍피
    }

    #[test]
    fn turn_order_and_bonus() {
        let mut rng = Rng::new(5);
        let (mut g, _) = Game::new(&mut rng, 0, 1, Rules::default());
        let mut order = vec![];
        for _ in 0..3 {
            order.push(g.turn);
            g.advance(&mut vec![]);
        }
        assert_eq!(order, [0, 2, 1]);
        g.turn = 0;
        g.players[0].hand[0] = 48;
        let (hand, deck) = (g.players[0].hand.len(), g.deck.len());
        g.play(48, true);
        assert_eq!((g.turn, g.phase), (0, Phase::Play));
        assert_eq!((g.players[0].hand.len(), g.deck.len()), (hand, deck - 1));
        assert!(g.players[0].taken.contains(&48));
    }

    /// 바닥의 보너스 패는 선이 가져가고, 그 장수만큼 새로 깐 패가 이어서 나온다
    #[test]
    fn floor_bonus_is_refilled() {
        let mut rng = Rng::new(9);
        let rules = Rules { ssangpi: MAX_SSANGPI, threepi: MAX_THREEPI, ..Rules::default() };
        let mut chained = 0;
        for _ in 0..2000 {
            let (g, ev) = Game::new(&mut rng, 1, 1, rules);
            let steps: Vec<_> = ev.iter().filter(|e| !matches!(e, Event::Chongtong(_))).collect();
            let mut taken = vec![];
            let mut due: Option<Vec<Card>> = None;
            for pair in steps.chunks(2) {
                let [Event::Bonus(1, bonus), Event::Refill(drawn)] = pair else { panic!("{ev:?}") };
                assert_eq!(bonus.len(), drawn.len());
                assert!(due.is_none_or(|d| d == *bonus));
                taken.extend(bonus);
                due = Some(drawn.iter().copied().filter(|&c| is_bonus(c)).collect());
                assert!(drawn.iter().all(|c| is_bonus(*c) || g.floor.contains(c)));
            }
            assert!(due.is_none_or(|d| d.is_empty()));
            assert_eq!(g.players[1].taken, taken);
            assert_eq!(g.floor.len(), 6);
            assert_eq!(all_cards(&g), rules.cards());
            chained += (steps.len() > 2) as u32;
        }
        assert!(chained > 0);
    }

    /// 보너스 패는 한 장씩 뒤집히고, 그때마다 다시 뒤집기를 기다린다
    #[test]
    fn bonus_flips_one_at_a_time() {
        let (mut g, _) = Game::new(&mut Rng::new(5), 0, 1, Rules::default());
        g.players[0].hand = vec![4, 20];
        g.floor = vec![8, 40];
        g.deck = vec![24, 45, 49, 48];
        g.play(4, true);
        assert_eq!(g.flip(), [Event::BonusFlip(0, 48)]);
        assert_eq!((g.phase, g.flipped), (Phase::Flip, None));
        assert_eq!(g.flip(), [Event::BonusFlip(0, 49)]);
        assert_eq!(g.flip(), []);
        assert_eq!((g.phase, g.flipped), (Phase::Resolve, Some(45)));
        g.resolve();
        assert_eq!(g.players[0].taken, [48, 49]);
        // 더미의 마지막 장이 보너스여도 멈추지 않는다
        g.turn = 0;
        g.phase = Phase::Flip;
        g.deck = vec![48];
        g.flip();
        g.flip();
        assert_eq!((g.phase, g.flipped), (Phase::Resolve, None));
    }

    #[test]
    fn gukjin_as_ssangpi() {
        assert!(score(&[GUKJIN, 2]).gukjin_pi);
        assert!(!score(&[2]).gukjin_pi);
        // 열끗 다섯 장이면 열끗으로 1점
        let yeol = score(&[4, 12, 16, 20, GUKJIN]);
        assert!(!yeol.gukjin_pi && yeol.total == 1);

        let (mut g, _) = Game::new(&mut Rng::new(5), 0, 1, Rules::default());
        g.players[0].taken = vec![2, 3, 6, 7, 10, 11, 14, 15, 18, 19, 22, 23]; // 피 12장 = 3점
        g.players[1].taken = vec![26, 27, 30, 31, GUKJIN]; // 피 4 + 쌍피 = 6: 피박 면제
        g.players[2].taken = vec![34, 35, 38, 39]; // 피 4: 피박
        g.finish(0);
        let o = g.outcome.unwrap();
        assert_eq!((o.points, o.pay), (3, [900, -300, -600]));
    }

    #[test]
    fn pair_bomb() {
        let (mut g, _) = Game::new(&mut Rng::new(5), 0, 1, Rules::default());
        // 손에 1월 두 장, 바닥에 1월 두 장. 더미에서는 짝이 없는 12월이 나온다.
        g.players[0].hand = vec![0, 2, 20];
        g.floor = vec![1, 3, 8];
        g.deck = vec![24, 28, 47];
        g.players[1].taken = vec![6, 7];
        g.players[2].taken = vec![10];
        assert_eq!(g.play(2, true), [Event::Bomb(0, 0, 2)]);
        let me = &g.players[0];
        assert_eq!((me.hand.as_slice(), me.dummies, me.shakes), (&[20][..], 1, 0));
        g.flip();
        let ev = g.resolve();
        assert!(ev.contains(&Event::Take(0, 4)));
        for q in 1..PLAYERS {
            assert!(ev.iter().any(|e| matches!(e, Event::Steal(0, from, cards) if *from == q && cards.iter().all(|c| g.players[0].taken.contains(c)))));
        }
        assert_eq!(g.players[0].taken, [0, 1, 2, 3, 6, 10]); // 상대마다 피 한 장
        assert_eq!(g.players[1].taken, [7]);
        assert_eq!(g.floor, [8, 47]);
    }

    /// p 가 손의 4월과 더미의 4월로 바닥의 4월에 싼다
    fn make_ppeok(g: &mut Game, p: usize) -> Vec<Event> {
        g.turn = p;
        g.phase = Phase::Play;
        g.ppeok_owner = [None; 12];
        g.players[p].hand = vec![12, 20];
        g.floor = vec![13, 40];
        g.deck = vec![24, 28, 14];
        g.play(12, true);
        g.flip();
        g.resolve()
    }

    #[test]
    fn first_ppeok() {
        let (mut g, _) = Game::new(&mut Rng::new(5), 0, 1, Rules::default());
        // 차례를 이어 가는 보너스 패를 먼저 내도 첫 차례다
        g.players[2].hand = vec![48, 20];
        g.turn = 2;
        g.play(48, true);
        assert_eq!(make_ppeok(&mut g, 2), [Event::Ppeok(2, 3), Event::FirstPpeok(2, 3)]);
        assert_eq!((g.phase, g.turn), (Phase::Play, 1));
        assert_eq!(make_ppeok(&mut g, 2), [Event::Ppeok(2, 3)]);
        assert_eq!(make_ppeok(&mut g, 0), [Event::Ppeok(0, 3), Event::FirstPpeok(0, 3)]);
        assert_eq!(flat_pay(2, 3), [-300, -300, 600]);
    }

    #[test]
    fn triple_ppeok_wins() {
        let (mut g, _) = Game::new(&mut Rng::new(5), 0, 2, Rules::default());
        for _ in 0..2 {
            make_ppeok(&mut g, 1);
            make_ppeok(&mut g, 0); // 남이 싼 것은 세지 않는다
            assert!(g.outcome.is_none());
        }
        assert_eq!(make_ppeok(&mut g, 1), [Event::Ppeok(1, 3), Event::TriplePpeok(1)]);
        assert_eq!(g.phase, Phase::Over);
        let o = g.outcome.unwrap();
        assert_eq!((o.winner, o.points, o.pay), (Some(1), 6, [-600, 1200, -600])); // 나가리 뒤라 2배
    }

    #[test]
    fn ppeok_rules_can_change() {
        let on = Rules { first_ppeok: 5, double_ppeok: true, triple_ppeok: 10, ..Rules::default() };
        let (mut g, _) = Game::new(&mut Rng::new(5), 0, 1, on);
        assert_eq!(make_ppeok(&mut g, 1), [Event::Ppeok(1, 3), Event::FirstPpeok(1, 5)]);
        assert_eq!(make_ppeok(&mut g, 1), [Event::Ppeok(1, 3), Event::DoublePpeok(1, 10)]);
        make_ppeok(&mut g, 1);
        assert_eq!(g.outcome.unwrap().points, 10);
        // 첫 차례를 그냥 넘겼으면 둘째 차례에 싸도 연뻑이 아니다
        let (mut g, _) = Game::new(&mut Rng::new(5), 0, 1, on);
        g.players[1].turns = 1;
        assert_eq!(make_ppeok(&mut g, 1), [Event::Ppeok(1, 3)]);

        let off = Rules { first_ppeok: 0, double_ppeok: true, triple_ppeok: 0, ..Rules::default() };
        let (mut g, _) = Game::new(&mut Rng::new(5), 0, 1, off);
        for _ in 0..4 {
            assert_eq!(make_ppeok(&mut g, 1), [Event::Ppeok(1, 3)]);
        }
        assert!(g.outcome.is_none());
    }

    #[test]
    fn self_ppeok_steals_by_the_rule() {
        for n in 1..=2 {
            let (mut g, _) = Game::new(&mut Rng::new(5), 0, 1, Rules { self_ppeok: n, ..Rules::default() });
            make_ppeok(&mut g, 0);
            g.turn = 0;
            g.phase = Phase::Play;
            g.players[0].hand = vec![15, 20];
            g.players[0].taken.clear();
            g.players[1].taken = vec![2, 3, 6];
            g.players[2].taken = vec![];
            g.deck = vec![24, 28, 45];
            g.play(15, true);
            g.flip();
            g.resolve();
            assert_eq!(g.players[1].taken.len(), 3 - n as usize);
        }
    }

    #[test]
    fn stealing_takes_no_more_than_needed() {
        let (pi, ssang, three) = (2, 48, THREEPI);
        for (taken, owed, want) in [
            (vec![pi, three], 2, [0, 0, 1]),
            (vec![pi, ssang], 2, [0, 1, 0]),
            (vec![pi, three], 1, [1, 0, 0]),
            (vec![pi, 3, ssang], 2, [2, 0, 0]),
            (vec![pi, ssang, three], 3, [1, 1, 0]),
            (vec![three], 1, [0, 0, 1]),
            (vec![pi], 2, [1, 0, 0]),
            (vec![], 2, [0, 0, 0]),
        ] {
            assert_eq!(cheapest(&taken, owed), want, "{taken:?} {owed}");
        }
        // 피와 쓰리피를 가진 사람에게서 자뻑으로 2장 몫을 뺏으면 쓰리피만 온다
        let (mut g, _) = Game::new(&mut Rng::new(5), 0, 1, Rules::default());
        g.players[0].taken.clear();
        g.players[1].taken = vec![pi, three];
        g.players[2].taken.clear();
        let mut ev = vec![];
        g.steal(0, 2, &mut ev);
        assert_eq!(ev, [Event::Steal(0, 1, vec![three])]);
        assert_eq!((&g.players[0].taken, &g.players[1].taken), (&vec![three], &vec![pi]));
    }

    #[test]
    fn bonus_cards_follow_the_rule() {
        assert_eq!(Rules::default().cards(), (0..50).chain([THREEPI]).collect::<Vec<_>>());
        let most = Rules { ssangpi: 3, threepi: 2, ..Rules::default() };
        assert_eq!(most.cards(), (0..CARDS as Card).collect::<Vec<_>>());
        assert_eq!(Rules { ssangpi: 0, threepi: 1, ..most }.cards()[48..], [THREEPI]);
        assert_eq!(score(&[48, 50, THREEPI, THREEPI + 1]).pi_count, 10);
    }

    #[test]
    fn dung_pile_is_made_and_taken() {
        let mut rng = Rng::new(3);
        for _ in 0..200 {
            let mut g = Game::with_ppeok(&mut rng, 10, Rules::default());
            let mut all: Vec<Card> = g.players.iter().flat_map(|p| p.hand.iter().chain(&p.taken)).chain(&g.floor).chain(&g.deck).copied().collect();
            all.sort();
            assert_eq!(all, Rules::default().cards());
            for want in [Event::Ppeok(0, 10), Event::TakePpeok(0, 10, true)] {
                (g.turn, g.phase) = (0, Phase::Play);
                let c = *g.players[0].hand.iter().find(|&&c| month(c) == 10).unwrap();
                g.play(c, true);
                while g.phase == Phase::Flip {
                    g.flip();
                }
                if g.phase == Phase::PickFlip {
                    g.pick(g.choices[0]);
                }
                assert!(g.resolve().contains(&want));
            }
        }
    }

    #[test]
    fn go_ladder_reaches_six() {
        let mut rng = Rng::new(9);
        let mut won = 0;
        for n in 0..150 {
            let who = n % PLAYERS;
            let g = Game::with_go(&mut rng, who, Rules::default());
            let mut all: Vec<Card> = g.players.iter().flat_map(|p| p.hand.iter().chain(&p.taken)).chain(&g.floor).chain(&g.deck).copied().collect();
            all.sort();
            assert_eq!(all, (0..CARDS as Card).collect::<Vec<_>>());
            won += g.climbs(&mut rng, who) as u32;
        }
        println!("6고 {won}/150");
        assert!(won >= 145, "{won}");
    }

    #[test]
    fn shaking_is_a_choice() {
        for shake in [true, false] {
            let (mut g, _) = Game::new(&mut Rng::new(5), 0, 1, Rules { ask_shake: true, ..Rules::default() });
            g.players[0].hand = vec![12, 13, 14, 20];
            g.floor = vec![8, 40];
            assert!(g.must_ask_shake(12) && !g.must_ask_shake(20));
            let ev = g.play(12, shake);
            assert_eq!(ev.len(), shake as usize);
            assert_eq!((g.players[0].shakes, g.played.as_slice()), (shake as u32, &[12][..]));
        }
    }

    #[test]
    fn many_games_keep_invariants() {
        let mut rng = Rng::new(12345);
        let (mut wins, mut nagari, mut bombs, mut pair_bombs, mut ppeok) = (0, 0, 0, 0, 0);
        let (mut first, mut triple) = (0, 0);
        for n in 0..50_000 {
            // 규칙을 고루 바꿔 가며 친다
            let rules = Rules {
                first_ppeok: [0, 3, 7][n / 3 % 3],
                double_ppeok: n % 2 == 0,
                triple_ppeok: [0, 3, 10][n / 9 % 3],
                self_ppeok: 1 + n as u32 % 2,
                ssangpi: n % 4,
                threepi: n / 4 % 3,
                ask_shake: n % 5 == 0,
            };
            let (mut g, _) = Game::new(&mut rng, n % 3, 1, rules);
            let mut steps = 0;
            while g.phase != Phase::Over {
                steps += 1;
                assert!(steps < 500, "stuck in {:?}", g.phase);
                let ev = match g.phase {
                    Phase::Play => {
                        let p = &g.players[g.turn];
                        if p.hand.is_empty() || (p.dummies > 0 && rng.below(3) == 0) {
                            g.play_dummy();
                            vec![]
                        } else {
                            let c = g.ai_card(&mut rng).unwrap();
                            g.play(c, rng.below(2) == 0)
                        }
                    }
                    Phase::PickHand | Phase::PickFlip => {
                        let c = g.ai_pick().unwrap();
                        g.pick(c);
                        vec![]
                    }
                    Phase::Flip => g.flip(),
                    Phase::Resolve => g.resolve(),
                    Phase::GoStop => {
                        let go = g.ai_go(&mut rng, 0.5);
                        g.decide(go)
                    }
                    Phase::Over => unreachable!(),
                };
                bombs += ev.iter().filter(|e| matches!(e, Event::Bomb(_, _, 3))).count();
                pair_bombs += ev.iter().filter(|e| matches!(e, Event::Bomb(_, _, 2))).count();
                ppeok += ev.iter().filter(|e| matches!(e, Event::Ppeok(..))).count();
                first += ev.iter().filter(|e| matches!(e, Event::FirstPpeok(..))).count();
                triple += ev.iter().filter(|e| matches!(e, Event::TriplePpeok(_))).count();
                assert_eq!(all_cards(&g), rules.cards());
            }
            let o = g.outcome.as_ref().unwrap();
            assert_eq!(o.pay.iter().sum::<i64>(), 0);
            if o.winner.is_some() {
                wins += 1;
            } else {
                nagari += 1;
                assert!(g.floor.len() <= CARDS);
                // 더미 맨 밑의 보너스 패만 남을 수 있다
                assert!(g.deck.iter().all(|&c| is_bonus(c)), "deck left {:?}", g.deck);
            }
        }
        println!("wins {wins} nagari {nagari} bombs {bombs} pair {pair_bombs} ppeok {ppeok} first {first} triple {triple}");
        assert!(wins > 0 && bombs > 0 && pair_bombs > 0 && ppeok > 0 && first > 0 && triple > 0);
    }
}
