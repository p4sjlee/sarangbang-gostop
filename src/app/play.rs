// 판의 진행: 말과 표정, 시간차로 일어나는 일, 패의 움직임, 차례
use super::*;

impl App {
    /// 상황에 맞는 그 사람의 대사를 하나 골라 말하고, 다 말하기까지 걸릴 시간(초)을 돌려준다.
    /// 누가 말하는 중이면 끊지 않고 그 말이 끝난 뒤에 한다
    pub fn say(&mut self, p: usize, cue: &str) -> f32 {
        let fit: Vec<usize> = (0..self.lines.len()).filter(|&i| self.lines[i].who == p && self.lines[i].cue == cue).collect();
        if fit.is_empty() {
            return 0.0;
        }
        let i = fit[self.fx.below(fit.len())];
        if self.talking() > 0.0 {
            self.speech.push_back(i);
            return self.talking();
        }
        self.speak(i);
        self.lines[i].secs()
    }

    fn speak(&mut self, i: usize) {
        let line = &self.lines[i];
        self.bubbles[line.who] = (line.text.to_string(), 2.2);
        self.audio.say(line);
        if !self.audio.muted {
            self.talk = line.secs() + 0.1; // 소리 장치가 늦게 내는 만큼 여유를 둔다
        }
    }

    /// 하는 말과 줄 서 있는 말이 모두 끝나기까지 남은 시간
    fn talking(&self) -> f32 {
        self.talk.max(0.0) + self.speech.iter().map(|&i| self.lines[i].secs() + 0.1).sum::<f32>()
    }

    /// 말이 끝나면 다음 말을 잇고, 모두 끝날 때까지 게임을 기다리게 한다
    fn update_speech(&mut self, dt: f32) {
        if self.audio.muted {
            self.talk = 0.0;
            self.speech.clear();
            return;
        }
        self.talk -= dt;
        if self.talk <= 0.0 {
            if let Some(i) = self.speech.pop_front() {
                self.speak(i);
            }
        }
        self.wait = self.wait.max(self.talking());
    }

    fn banner(&mut self, text: &str, c: Color) {
        self.banner_after(text, c, 0.0);
    }

    fn banner_after(&mut self, text: &str, c: Color, delay: f32) {
        self.banners.push((text.to_string(), c, -delay));
    }

    fn cue(&mut self, delay: f32, c: Cue) {
        self.cues.push((delay, c));
    }

    fn run_cue(&mut self, c: Cue) {
        match c {
            Cue::Sound(s) => self.audio.play(s),
            Cue::Shake(v) => self.shake = self.shake.max(v),
            Cue::Explode(x, y, power) => {
                self.effects.explode(x, y, power);
                self.cast.iter_mut().for_each(Actor::jolt);
                self.audio.play(Sfx::Boom);
                self.shake = 1.3 * power;
                self.scatter(x, y, power);
            }
            Cue::Splat(x, y) => {
                self.effects.splat(x, y);
                self.audio.play(Sfx::Splat);
                self.shake = self.shake.max(0.7);
            }
            Cue::DungBlast(x, y) => {
                self.effects.dung_blast(x, y);
                self.scatter(x, y, 0.9);
                self.cast.iter_mut().for_each(Actor::jolt);
                self.audio.play(Sfx::Dung);
                self.shake = self.shake.max(1.4);
            }
            Cue::Arm(p, before, x, y) => {
                for i in before..(self.game.players[p].dummies as usize).min(BOMBS) {
                    let side = (i - before) as f32 * 80.0 - 40.0;
                    self.sprites[bomb_card(p, i) as usize] = Sprite { x: x - 31.0 + side, y: y - 110.0, scale: 1.7, spin: 540.0 };
                }
                self.audio.play(Sfx::Swish);
            }
            Cue::Fetch(_, nth, _) => {
                self.audio.play(Sfx::Coin);
                if nth > 0 {
                    self.banner("하나 더!", MINT);
                }
            }
            Cue::Draw(_) => self.audio.play(Sfx::Swish),
            Cue::Refill(c) => self.slam(&[c]),
            Cue::Lay(card) => {
                self.audio.play(Sfx::Swish);
                let from = self.sprites[card as usize];
                self.slams.push(Slam { card, from, t: 0.0, power: 0.3, dur: SLAM, ready: None });
            }
            Cue::Cheer(p) => {
                self.audio.play(Sfx::Coin);
                self.banner("보너스!", MINT);
                let secs = self.say(p, "bonus");
                // 말이 길면 패를 가져가고 보충하는 일과 그다음 환호도 그만큼 늦춘다
                let next = |c: &Cue| matches!(c, Cue::Fetch(..) | Cue::Draw(_) | Cue::Refill(_) | Cue::Cheer(_) | Cue::Chongtong(_));
                let first = self.cues.iter().filter(|(_, c)| next(c)).map(|(t, _)| *t).fold(f32::MAX, f32::min);
                let late = (secs - first).max(0.0);
                for (t, _) in self.cues.iter_mut().filter(|(_, c)| next(c)) {
                    *t += late;
                }
                self.wait = (self.wait + late).max(secs + 0.2);
            }
            Cue::Say(p, cue) => {
                self.say(p, cue);
            }
            Cue::PpeokPay(p, points, name) => {
                for (q, won) in game::flat_pay(p, points).into_iter().enumerate() {
                    self.money[q] += won;
                    if q != p {
                        self.effects.add(Scene::Loot { from: seats(self.view())[q] }, seats(self.view())[p].0, seats(self.view())[p].1, 0.0, 0.9);
                    }
                }
                self.effects.coins(seats(self.view())[p].0, seats(self.view())[p].1, 24);
                self.audio.play(Sfx::Cash);
                self.banner(&format!("{name}!"), YELLOW);
                self.bubbles[p] = (format!("{name}이다! {points}점씩!"), 2.0);
            }
            Cue::Chongtong(p) => {
                self.banner("총통!", YELLOW);
                self.say(p, "chongtong");
                self.settle();
                self.audio.play(Sfx::Gong);
                self.celebrate();
            }
            Cue::TriplePpeok(p) => {
                self.banner("세 번 뻑!", YELLOW);
                self.bubbles[p] = ("세 번 쌌으니 내가 이겼다!".into(), 2.2);
                self.settle();
                self.celebrate();
            }
            Cue::Steal(to, from, cards) => {
                for (k, &card) in cards.iter().enumerate() {
                    let late = k as f32 * DRAG_GAP;
                    self.drags.push(Drag { card, from: self.sprites[card as usize], t: -late });
                    self.cue(late + DRAG, Cue::Sound(Sfx::Coin));
                }
                for k in 0..PULLS {
                    self.cue(TUG + (DRAG - TUG) * k as f32 / PULLS as f32, Cue::Sound(Sfx::Swish));
                }
                self.bubbles[from] = ("내 피 돌려줘!".into(), 1.6);
                self.effects.stars(seats(self.view())[to].0, seats(self.view())[to].1, 8);
            }
            Cue::GoHit(n, power) => {
                self.effects.go_hit(MID.0, 300.0, n, power);
                self.shake = self.shake.max((0.35 + 0.17 * n.min(6) as f32) * power);
                if n >= 3 {
                    self.cast.iter_mut().for_each(Actor::jolt);
                    self.freeze = 0.02 * n.min(6) as f32 * power;
                }
                if n >= 4 {
                    self.scatter(MID.0, 330.0, 0.13 * n.min(6) as f32 * power);
                }
            }
            Cue::Douse(p) => {
                self.doused = Some((p, 0.0));
                self.effects.douse(plates(self.view())[p]);
                self.audio.play(Sfx::Sizzle);
            }
            Cue::Hearts(x, y) => self.effects.hearts(x, y),
            Cue::Sparks(x, y) => self.effects.sparks(x, y, SKY),
        }
    }

    /// 충격으로 주변 패가 튕겨 나간다
    fn scatter(&mut self, x: f32, y: f32, power: f32) {
        for s in &mut self.sprites {
            let (dx, dy) = (s.x + 31.0 - x, s.y + 48.0 - y);
            let d = dx.hypot(dy);
            if d < 420.0 * power {
                // 한 점에 겹친 패는 아무 방향으로나 튄다
                let a = if d < 30.0 { self.fx.unit() * std::f32::consts::TAU } else { dy.atan2(dx) };
                let push = (420.0 * power - d) * 0.75;
                s.x += a.cos() * push;
                s.y += a.sin() * push - 40.0;
                s.spin = (self.fx.unit() - 0.5) * 1400.0 * power;
            }
        }
    }

    /// 낸 패나 뒤집은 패를 치켜들어 내리친다
    pub(super) fn slam(&mut self, cards: &[Card]) {
        if cards.is_empty() {
            return;
        }
        if cards.len() > 1 {
            return self.slam_bomb(cards);
        }
        self.audio.play(Sfx::Swish);
        let refilling = self.refilling();
        for &card in cards {
            // 바닥이나 방금 낸 패에 같은 달이 있으면 더 세게
            let table = self.game.floor.iter().chain(&self.game.played);
            let hit = table.filter(|&&c| c != card && month(c) == month(card) && !refilling.contains(&c)).count() > 0;
            let from = self.sprites[card as usize];
            self.slams.push(Slam { card, from, t: 0.0, power: if hit { 1.0 } else { 0.6 }, dur: SLAM, ready: None });
        }
    }

    /// 폭탄: 패를 모두 뽑아 들고 한 장씩 차례로 내리친다
    fn slam_bomb(&mut self, cards: &[Card]) {
        let p = self.game.turn;
        for (k, (&card, (at, power))) in cards.iter().zip(bomb_beats(cards.len())).enumerate() {
            let from = self.sprites[card as usize];
            let ready = if p == 0 {
                Sprite { x: from.x, y: from.y - 60.0, scale: 1.3, spin: 0.0 }
            } else {
                let cam = cams(self.view())[p - 1];
                let off = k as f32 - (cards.len() as f32 - 1.0) / 2.0;
                Sprite { x: (cam.x + cam.w / 2 - CW / 2) as f32 + off * 70.0, y: cam.y as f32 + 260.0, scale: 1.0, spin: 0.0 }
            };
            self.slams.push(Slam { card, from, t: BOMB_SLAM - at, power, dur: BOMB_SLAM, ready: Some(ready) });
            self.cue(at - BOMB_SLAM, Cue::Sound(Sfx::Swish));
        }
    }

    /// 패가 바닥에 닿는 순간
    fn land(&mut self, card: Card, power: f32) {
        let me = self.sprites[card as usize];
        let (x, y) = (me.x + 31.0, me.y + 48.0);
        if self.thrown == Some(card) {
            // 폭탄 패는 더미를 때리며 펑 하고 사라진다
            self.thrown = None;
            self.effects.slam(x, y, 0.9);
            self.effects.explode(x, y, 0.35);
            self.audio.play(Sfx::Smash);
            self.shake = self.shake.max(0.55);
            self.freeze = 0.05;
            return;
        }
        self.effects.slam(x, y, power);
        let bomb = power > 1.0;
        self.audio.play(if bomb { Sfx::Smash } else if power > 0.8 { Sfx::Hit } else { Sfx::Blanket });
        self.shake = self.shake.max(if bomb { 0.62 } else { 0.42 } * power);
        self.freeze = if bomb { 0.075 } else { 0.05 } * power;
        if bomb {
            self.effects.smash(x, y, power);
            self.cast.iter_mut().for_each(Actor::jolt);
        }
        let flying: Vec<Card> = self.slams.iter().map(|m| m.card).collect();
        // 같은 판의 다른 패가 충격으로 들썩인다
        for (c, s) in self.sprites.iter_mut().enumerate() {
            let (dx, dy) = (s.x + 31.0 - x, s.y + 48.0 - y);
            let d = dx.hypot(dy);
            let c = c as Card;
            let lying = self.game.floor.contains(&c) || bomb && self.game.played.contains(&c) && !flying.contains(&c);
            if c != card && lying && d < 330.0 {
                let near = power * (1.0 - d / 330.0);
                s.y -= 26.0 * near;
                s.x += dx / d.max(20.0) * 16.0 * near;
                s.spin += (self.fx.unit() - 0.5) * 50.0 * near;
            }
        }
    }

    fn flip(&mut self) {
        let ev = self.game.flip();
        let up = match ev[..] {
            [Event::BonusFlip(_, b)] => Some(b),
            _ => self.game.flipped,
        };
        self.slam(up.as_slice());
        self.wait = 0.7;
        self.react(ev);
    }

    /// 손에서 고른 패를 내리친다. 보너스 패도 다른 패처럼 낸다
    pub(super) fn play_card(&mut self, c: Card, shake: bool) {
        let p = self.game.turn;
        let before = self.game.players[p].hand.clone();
        let ev = self.game.play(c, shake);
        if game::is_bonus(c) {
            self.slam(&[c]);
        } else {
            self.slam(&self.game.played.clone());
        }
        self.react(ev);
        if let Some(&new) = self.game.players[p].hand.iter().find(|c| !before.contains(c)) {
            // 보충한 패는 보너스 패를 가져갈 때 함께 들어온다
            let at = self.cues.iter().find(|(_, q)| matches!(*q, Cue::Fetch(b, ..) if b == c)).map_or(0.0, |q| q.0);
            self.cue(at, Cue::Draw(new));
        }
    }

    /// 이긴 판의 축하 잔치
    fn celebrate(&mut self) {
        let shots = 9;
        self.effects.add(Scene::Halo { color: YELLOW }, MID.0, MID.1, 0.0, 3.5);
        self.effects.fireworks(shots);
        for i in 0..shots {
            self.cue(i as f32 * 0.28 + 0.6, Cue::Sound(Sfx::Firework));
        }
        self.effects.burst(640.0, 300.0, 140, Look::Confetti);
        self.effects.burst(640.0, 200.0, 25, Look::Text("￦"));
        self.effects.coins(640.0, 330.0, 45);
        self.audio.play(Sfx::Fanfare);
        self.cue(0.9, Cue::Sound(Sfx::Cash));
    }

    /// 사건마다 효과를 띄운다. 끝날 때까지 다음 진행을 미루므로 wait 를 정한 뒤에 부른다.
    /// 피를 뺏는 일은 다른 장면이 모두 끝난 뒤에, 두 사람 것을 한꺼번에 보여 준다
    pub(super) fn react(&mut self, events: Vec<Event>) {
        self.react_after(events, 0.0);
    }

    /// hold 초 뒤부터 사건을 보여 준다
    fn react_after(&mut self, mut events: Vec<Event>, mut hold: f32) {
        let mut pull = None;
        events.sort_by_key(|e| matches!(e, Event::Steal(..)));
        // 족보를 한꺼번에 여럿 완성해도 대사는 한 번만 한다
        let mut combo = events.iter().find_map(|e| if let Event::Combo(p, _) = e { Some(*p) } else { None });
        for e in events {
            let after = if matches!(e, Event::Steal(..)) { *pull.get_or_insert(hold) } else { hold };
            self.act(&e, after);
            if matches!(e, Event::Combo(..)) {
                if let Some(p) = combo.take() {
                    self.say(p, "combo");
                }
            }
            hold = hold.max(self.react_one(e, after));
        }
        self.wait = self.wait.max(hold);
    }

    /// 일을 낸 사람과 나머지 사람들의 표정
    fn feel(&mut self, p: usize, me: Mood, others: Mood, delay: f32) {
        for q in 1..PLAYERS {
            self.cast[q - 1].feel(if q == p { me } else { others }, delay, 2.4);
        }
    }

    fn act(&mut self, e: &Event, after: f32) {
        use Mood::*;
        match *e {
            Event::Shake(p, _) => self.feel(p, Smug, Tense, 0.2),
            Event::Bonus(p, _) | Event::BonusFlip(p, _) => self.feel(p, Laugh, Angry, after + CHEER),
            Event::Bomb(p, _, n) => {
                self.feel(p, Smug, Shock, 0.0);
                self.feel(p, Laugh, Shock, bomb_beats(n).last().map_or(0.0, |b| b.0));
            }
            Event::Ppeok(p, _) => {
                self.feel(p, Shock, Tense, 0.0);
                self.feel(p, Sad, Laugh, 0.6);
            }
            Event::FirstPpeok(p, _) | Event::DoublePpeok(p, _) | Event::TriplePpeok(p) => self.feel(p, Laugh, Angry, after),
            Event::Refill(_) => {}
            Event::Jjok(p, _) => self.feel(p, Happy, Angry, 0.35),
            Event::Ttadak(p, _) | Event::Sseul(p) => self.feel(p, Laugh, Shock, 0.2),
            Event::TakePpeok(p, ..) => self.feel(p, Laugh, Sad, 0.2),
            Event::Combo(p, _) => self.feel(p, Laugh, Shock, 0.1),
            Event::Take(p, n) if n >= 3 => self.feel(p, Happy, Calm, 0.0),
            Event::Take(p, _) => self.feel(p, Smug, Calm, 0.0),
            Event::Miss(p) => self.feel(p, Sad, Smug, 0.0),
            Event::Steal(_, from, _) if from > 0 => self.cast[from - 1].feel(Angry, after, 2.0),
            Event::Steal(..) => {}
            Event::Go(p, n) if n >= 3 => self.feel(p, Laugh, Shock, STAMP_FALL),
            Event::Go(p, _) => self.feel(p, Smug, Tense, 0.0),
            Event::Stop(p) => self.feel(p, Laugh, Sad, 0.0),
            Event::Chongtong(p) => self.feel(p, Laugh, Sad, after),
            Event::Nagari => self.feel(0, Sad, Sad, 0.0),
        }
    }

    /// 표정, 시선, 입 모양
    fn update_cast(&mut self, dt: f32) {
        let over = self.over();
        let g = &self.game;
        let won = g.outcome.as_ref().and_then(|o| o.winner);
        let voice = self.audio.speaking();
        for q in 1..PLAYERS {
            let threatened = (0..PLAYERS).any(|k| k != q && g.players[k].go > 0);
            let base = match over {
                true if won == Some(q) => Mood::Laugh,
                true => Mood::Sad,
                _ if g.turn == q => Mood::Think,
                _ if threatened => Mood::Tense,
                _ => Mood::Calm,
            };
            // 자기 차례면 손에 든 패를, 아니면 차례인 사람을 본다
            let inward = if q == 1 { 1.0 } else { -1.0 };
            let gaze = match g.turn {
                t if t == q => ((self.time * 2.3).sin() * 0.7, 0.9),
                0 => (inward * 0.7, 0.8),
                _ => (inward, 0.05),
            };
            // 소리를 끈 때는 말풍선이 떠 있는 동안 입만 벙긋거린다
            let talk = match voice {
                Some((who, level)) if who == q => level,
                None if self.audio.muted && self.bubbles[q].1 > 1.0 => (self.time * 13.0).sin().abs() * 0.7,
                _ => 0.0,
            };
            self.cast[q - 1].update(dt, base, gaze, talk);
        }
    }

    /// 효과를 보여 줄 시간을 돌려준다. after 는 앞선 효과가 끝나는 때
    fn react_one(&mut self, e: Event, after: f32) -> f32 {
        match e {
            Event::Shake(p, cards) => {
                self.banner("흔들었다!", YELLOW);
                self.effects.add(Scene::Reveal { cards }, MID.0, MID.1 + 110.0, 0.0, 1.6);
                self.audio.play(Sfx::Rattle);
                self.shake = 1.0;
                self.say(p, "shake");
                1.7
            }
            Event::Bonus(p, cards) => {
                // 가운데 놓인 채 환호한 뒤, 두 장이면 한 장씩 가져간다
                self.cue(after + CHEER, Cue::Cheer(p));
                let first = after + CHEER + 0.9;
                for (i, &c) in cards.iter().enumerate() {
                    self.cue(first + i as f32 * 0.8, Cue::Fetch(c, i, cards.len()));
                }
                first + (cards.len() - 1) as f32 * 0.8 + 0.5
            }
            Event::Refill(cards) => {
                for (i, &c) in cards.iter().enumerate() {
                    self.cue(after + i as f32 * REFILL_GAP, Cue::Refill(c));
                }
                after + cards.len().saturating_sub(1) as f32 * REFILL_GAP + SLAM + 0.3
            }
            Event::BonusFlip(p, _) => {
                self.cue(after + CHEER, Cue::Cheer(p));
                after + CHEER + 0.9
            }
            Event::Bomb(p, m, n) => {
                let (x, y) = self.spot(m);
                let v = self.view();
                // 한 장씩 내리치고, 날아온 폭탄은 마지막 한 방과 동시에 터진다
                let fuse = 0.7;
                let last = bomb_beats(n).last().map_or(fuse, |b| b.0);
                self.cue(last - fuse, Cue::Sound(Sfx::Fuse));
                self.cue((last - 1.0).max(0.1), Cue::Say(p, "bomb"));
                if n == 2 {
                    for (dx, from) in [(-26.0, ((v.x - 60) as f32, 420.0)), (26.0, ((v.x + v.w + 60) as f32, 420.0))] {
                        self.effects.add(Scene::Bomb { from }, x + dx, y, last - fuse, fuse);
                    }
                } else {
                    self.effects.add(Scene::Bomb { from: seats(self.view())[p] }, x, y, last - fuse, fuse);
                }
                self.cue(last - 0.01, Cue::Explode(x, y, if n == 2 { 0.95 } else { 1.1 }));
                let before = (self.game.players[p].dummies as usize).saturating_sub(n - 1);
                self.cue(last + 0.3, Cue::Arm(p, before, x, y));
                let (text, color) = if n == 2 { ("쌍폭탄!!", ORANGE) } else { ("폭탄!!", RED) };
                self.banner_after(text, color, last);
                last + 1.1
            }
            Event::Ppeok(p, DUNG) => {
                let (x, y) = self.spot(DUNG);
                self.effects.add(Scene::BigPoop, x, y, 0.0, 3.0);
                self.audio.play(Sfx::Drop);
                self.cue(BIG_FALL, Cue::DungBlast(x, y));
                self.cue(BIG_FALL + 0.35, Cue::Say(p, "ppeok"));
                self.cue(2.0, Cue::Sound(Sfx::Fly));
                self.banner_after("똥벼락!!", rgb(215, 150, 60), BIG_FALL);
                3.0
            }
            Event::Ppeok(p, m) => {
                let (x, y) = self.spot(m);
                self.effects.add(Scene::Poop, x, y, 0.0, 1.9);
                self.cue(0.35, Cue::Splat(x, y));
                self.cue(1.1, Cue::Sound(Sfx::Fly));
                self.banner_after("쌌다!", rgb(190, 135, 65), 0.35);
                self.say(p, "ppeok");
                1.9
            }
            // 똥이 떨어지는 장면이 끝난 뒤에 이어진다
            Event::FirstPpeok(p, points) => {
                self.cue(after, Cue::PpeokPay(p, points, "첫 뻑"));
                after + 1.6
            }
            Event::DoublePpeok(p, points) => {
                self.cue(after, Cue::PpeokPay(p, points, "연뻑"));
                after + 1.6
            }
            Event::TriplePpeok(p) => {
                self.cue(after, Cue::TriplePpeok(p));
                after + 2.2
            }
            Event::Jjok(p, m) => {
                let (x, y) = self.spot(m);
                self.effects.add(Scene::Kiss, x, y, 0.0, 1.5);
                self.cue(0.24, Cue::Sound(Sfx::Kiss));
                self.cue(0.35, Cue::Hearts(x, y));
                self.banner_after("쪽!", PINK, 0.35);
                self.say(p, "jjok");
                1.5
            }
            Event::Ttadak(p, m) => {
                let (x, y) = self.spot(m);
                for (k, dx) in [(0.0, -22.0), (0.3, 22.0)] {
                    self.effects.add(Scene::Bolt { seed: m as u32 + dx as u32 }, x + dx, y, k, 0.38);
                    self.cue(k, Cue::Sound(Sfx::Zap));
                    self.cue(k, Cue::Sparks(x + dx, y));
                    self.cue(k, Cue::Shake(0.7));
                }
                self.effects.flash(0.3, SKY);
                self.banner("따닥!", SKY);
                self.say(p, "ttadak");
                1.4
            }
            Event::Sseul(p) => {
                self.effects.add(Scene::Broom, 0.0, 0.0, 0.0, 1.5);
                self.audio.play(Sfx::Sweep);
                self.banner_after("싹쓸이!", MINT, 0.5);
                self.say(p, "sseul");
                2.0
            }
            Event::TakePpeok(p, DUNG, own) => {
                let (x, y) = self.spot(DUNG);
                self.effects.flash(0.5, YELLOW);
                self.effects.add(Scene::BigGold, x, y, 0.0, 2.8);
                self.effects.add(Scene::Rain { look: Look::Gold }, x, y, 0.3, 1.5);
                self.effects.coins(x, y, 50);
                self.effects.stars(seats(self.view())[p].0, seats(self.view())[p].1, 30);
                self.audio.play(Sfx::Gong);
                self.audio.play(Sfx::Sparkle);
                self.cue(0.4, Cue::Sound(Sfx::Cash));
                self.cue(1.3, Cue::Sound(Sfx::Cash));
                self.shake = self.shake.max(0.8);
                self.banner(if own { "황금똥 자뻑!!" } else { "황금똥 먹기!!" }, YELLOW);
                self.say(p, "gold").max(2.8)
            }
            Event::TakePpeok(p, m, own) => {
                let (x, y) = self.spot(m);
                self.effects.add(Scene::Gold, x, y, 0.0, 1.8);
                self.effects.coins(x, y, 24);
                self.audio.play(Sfx::Sparkle);
                self.cue(0.3, Cue::Sound(Sfx::Cash));
                self.banner(if own { "자뻑!" } else { "뻑 먹기!" }, YELLOW);
                self.say(p, "gold");
                1.8
            }
            Event::Combo(p, combo) => {
                let (x, y) = MID;
                match combo {
                    Combo::Godori => {
                        self.effects.add(Scene::Birds, x, y, 0.0, 2.2);
                        self.audio.play(Sfx::Birds);
                        self.banner("고도리!", ORANGE);
                    }
                    Combo::Dan(d) => {
                        let (name, color) = [("홍단!", rgb(215, 40, 50)), ("청단!", rgb(50, 90, 215)), ("초단!", rgb(200, 75, 45))][d];
                        self.effects.add(Scene::Ribbon { color }, x, y, 0.0, 2.0);
                        self.audio.play(Sfx::Strum);
                        self.banner(name, color);
                    }
                    Combo::Gwang(n) => {
                        self.effects.add(Scene::Halo { color: YELLOW }, x, y, 0.0, 2.2);
                        self.effects.burst(x, y, 14, Look::Text("光"));
                        self.audio.play(Sfx::Gong);
                        self.banner(["삼광!", "사광!", "오광!"][n.clamp(3, 5) - 3], YELLOW);
                    }
                }
                self.effects.stars(seats(self.view())[p].0, seats(self.view())[p].1, 30);
                2.0
            }
            Event::Take(p, n) => {
                self.audio.play(Sfx::Scoop);
                let (x, y) = seats(self.view())[p];
                self.effects.stars(x, y, n * 3);
                if self.talking() <= 0.0 && (n >= 4 || self.fx.unit() < 0.3) {
                    self.say(p, "take");
                }
                0.0
            }
            Event::Miss(p) => {
                self.audio.play(Sfx::Boing);
                if self.talking() <= 0.0 && self.fx.unit() < 0.3 {
                    self.say(p, "miss");
                }
                0.0
            }
            Event::Steal(to, from, cards) => {
                let last = cards.len().saturating_sub(1) as f32 * DRAG_GAP;
                self.cue(after, Cue::Steal(to, from, cards));
                after + last + DRAG + 0.15
            }
            Event::Go(p, n) => {
                // 온통 불이다. 부를수록 불길이 높아지고 양옆 불기둥, 불덩이, 거듭 터지는 불이 더해진다
                let secs = 1.5 + 0.2 * n.min(6) as f32;
                self.effects.add(Scene::Flames { level: n }, 0.0, 0.0, 0.0, secs);
                self.cue(STAMP_FALL, Cue::GoHit(n, 1.0));
                if n >= 6 {
                    for i in 1..3 {
                        self.cue(STAMP_FALL + 0.45 * i as f32, Cue::GoHit(n, 0.6));
                    }
                }
                for (i, at) in meteors(n).into_iter().enumerate() {
                    let x = [250.0, 1010.0, 470.0, 850.0, 640.0][i];
                    self.effects.add(Scene::Meteor, x, 470.0 + (i % 2) as f32 * 60.0, at - METEOR, METEOR);
                    self.cue(at, Cue::Shake(0.9));
                }
                // 글자는 다른 효과 위에 보이도록 마지막에 넣는다
                self.effects.add(Scene::Stamp { level: n }, MID.0, 300.0, 0.0, secs);
                self.audio.play(Sfx::Go(n));
                // 일곱 번째부터는 횟수를 말하지 않는 첫 고의 대사를 쓴다
                let cue = ["go1", "go2", "go3", "go4", "go5", "go6"].get(n as usize - 1).unwrap_or(&"go1");
                // 흥분한 대사는 길어서, 다음 대사에 끊기지 않게 끝까지 기다린다
                self.say(p, cue).max(secs)
            }
            Event::Stop(_) => {
                self.banner("스톱!", YELLOW);
                self.settle();
                self.celebrate();
                if let Some(p) = self.game.outcome.as_ref().and_then(|o| o.go_bak) {
                    self.cue(DOUSE_AT, Cue::Douse(p));
                }
                2.2
            }
            Event::Chongtong(p) => {
                self.cue(after, Cue::Chongtong(p));
                after + 2.2
            }
            Event::Nagari => {
                self.banner("나가리!", rgb(170, 170, 190));
                self.effects.add(Scene::Weed, 0.0, 440.0, 0.0, 2.4);
                self.audio.play(Sfx::Wind);
                self.cue(0.5, Cue::Sound(Sfx::Sad));
                self.say(2, "nagari");
                2.4
            }
        }
    }

    fn settle(&mut self) {
        if let Some(o) = &self.game.outcome {
            for p in 0..PLAYERS {
                self.money[p] += o.pay[p];
            }
        }
    }

    pub fn new_round(&mut self) {
        let (mut mult, mut first) = (1, self.first);
        if let Some(o) = &self.game.outcome {
            match o.winner {
                Some(w) => first = w,
                None => mult = 2,
            }
        }
        if self.money.iter().any(|&m| m <= 0) {
            self.money = [START_MONEY; PLAYERS];
        }
        self.first = first;
        let (game, ev) = Game::new(&mut self.rng, first, mult, self.rules);
        self.deal(game, ev);
    }

    pub(super) fn deal(&mut self, game: Game, ev: Vec<Event>) {
        self.effects.clear();
        self.cues.clear();
        self.slams.clear();
        self.drags.clear();
        self.arrived = Default::default();
        self.eaten = Default::default();
        self.thrown = None;
        self.doused = None;
        self.asking = None;
        self.cast.iter_mut().for_each(Actor::reset);
        self.audio.play(Sfx::Deal);
        self.banners.clear();
        self.freeze = 0.0;
        self.game = game;
        self.sprites = [Sprite { x: DECK_POS.0 as f32, y: DECK_POS.1 as f32, scale: 1.0, spin: 0.0 }; SPRITES];
        // 처음 여섯 장을 한 장씩 깐다. 보너스 패를 가져간 뒤에 새로 깔 패는 아직 더미에 둔다
        let later: Vec<Card> = ev.iter().flat_map(|e| if let Event::Refill(c) = e { c.clone() } else { vec![] }).collect();
        let bonus = ev.iter().find_map(|e| if let Event::Bonus(_, c) = e { Some(c.clone()) } else { None }).unwrap_or_default();
        let first: Vec<Card> = self.game.floor.iter().copied().filter(|c| !later.contains(c)).chain(bonus).collect();
        for (i, &c) in first.iter().enumerate() {
            self.cue(LAY_AT + i as f32 * LAY_GAP, Cue::Lay(c));
        }
        self.wait = LAY_AT + first.len() as f32 * LAY_GAP + SLAM;
        self.react_after(ev, self.wait);
    }

    /// 자동으로 진행되는 단계와 컴퓨터 차례
    fn advance(&mut self) {
        let p = self.game.turn;
        match self.game.phase {
            Phase::Play if p != 0 => {
                self.wait = 0.65;
                if self.game.players[p].hand.is_empty() {
                    if self.game.players[p].dummies > 0 {
                        self.throw_bomb(bomb_card(p, 0));
                    }
                } else if let Some(c) = self.game.ai_card(&mut self.rng) {
                    self.play_card(c, true);
                }
            }
            Phase::PickHand | Phase::PickFlip if p != 0 => {
                if let Some(c) = self.game.ai_pick() {
                    self.game.pick(c);
                }
                self.wait = 0.4;
            }
            Phase::Flip => {
                self.flip();
            }
            Phase::Resolve => {
                let ev = self.game.resolve();
                self.wait = 0.55;
                self.react(ev);
            }
            Phase::GoStop if p != 0 => {
                let go = self.game.ai_go(&mut self.rng, if p == 1 { 0.85 } else { 0.35 });
                let ev = self.game.decide(go);
                self.wait = 1.6;
                self.react(ev);
            }
            _ => {}
        }
    }

    pub fn update(&mut self, dt: f32) {
        if self.settings {
            self.audio.pump(dt);
            return;
        }
        if self.freeze > 0.0 {
            self.freeze -= dt;
            self.audio.pump(dt);
            return;
        }
        self.time += dt;
        self.shake = (self.shake - dt * 1.6).max(0.0);
        for b in &mut self.bubbles {
            b.1 -= dt;
        }
        for b in &mut self.banners {
            b.2 += dt;
        }
        self.banners.retain(|b| b.2 < 1.4);
        self.effects.update(dt);
        self.update_cast(dt);
        if let Some(d) = &mut self.doused {
            d.1 += dt;
        }
        // 판이 끝나면 식는다
        let most = self.game.players.iter().map(|p| p.go.min(6)).max().unwrap_or(0);
        let goal = if self.game.phase == Phase::Over { 0.0 } else { most as f32 };
        self.warmth += (goal - self.warmth) * (1.0 - (-dt * 1.8).exp());
        let mut due = vec![];
        self.cues.retain_mut(|(t, c)| {
            *t -= dt;
            if *t <= 0.0 {
                due.push(std::mem::replace(c, Cue::Shake(0.0)));
            }
            *t > 0.0
        });
        for c in due {
            self.run_cue(c);
        }
        let k = 1.0 - (-dt * 12.0).exp();
        for s in self.layout() {
            let sp = &mut self.sprites[s.card as usize];
            sp.x += (s.x as f32 - sp.x) * k;
            sp.y += (s.y as f32 - sp.y) * k;
            sp.scale += (s.scale - sp.scale) * k;
            sp.spin *= (-dt * 5.0).exp();
            if let Some(d) = self.drags.iter_mut().find(|d| d.card == s.card) {
                d.t += dt;
                let tug = (d.t / TUG).clamp(0.0, 1.0);
                let q = ((d.t - TUG) / (DRAG - TUG)).clamp(0.0, 1.0);
                // 잡아당길 때마다 성큼 끌려갔다가 멈칫한다
                let beat = q * PULLS as f32 * std::f32::consts::TAU;
                let go = q - beat.sin() * 0.9 / (PULLS as f32 * std::f32::consts::TAU);
                let shiver = if q > 0.0 { 0.0 } else { (d.t * 75.0).sin() * 4.0 * tug };
                sp.x = d.from.x + (s.x as f32 - d.from.x) * go + shiver;
                sp.y = d.from.y + (s.y as f32 - d.from.y) * go;
                sp.scale = d.from.scale + (s.scale - d.from.scale) * go + 0.25 * tug * (1.0 - q.powi(4));
                sp.spin = shiver * 2.0 + beat.sin() * 12.0 * (1.0 - q);
                continue;
            }
            if let Some(m) = self.slams.iter_mut().find(|m| m.card == s.card) {
                // 앞의 2/3 동안 높이 치켜들며 다가가고, 나머지 순간에 내리꽂는다
                m.t += dt;
                if let Some(r) = m.ready.filter(|_| m.t < 0.0) {
                    // 뽑아 든 채 부르르 떨며 차례를 기다린다
                    let k = 1.0 - (-dt * 16.0).exp();
                    let f = &mut m.from;
                    f.x += (r.x - f.x) * k;
                    f.y += (r.y - f.y) * k;
                    f.scale += (r.scale - f.scale) * k;
                    *sp = Sprite { x: f.x + (self.time * 70.0 + s.card as f32).sin() * 2.0, spin: 0.0, ..*f };
                    continue;
                }
                let high = m.power.max(1.0); // 셀수록 높이 치켜든다
                let p = (m.t / m.dur).clamp(0.0, 1.0);
                let go = 1.0 - (1.0 - p).powi(2);
                let lift = if p < 0.66 { (p / 0.66 * 1.571).sin() } else { 1.0 - ((p - 0.66) / 0.34).powi(2) };
                sp.x = m.from.x + (s.x as f32 - m.from.x) * go - 30.0 * lift;
                sp.y = m.from.y + (s.y as f32 - m.from.y) * go - 85.0 * high * lift;
                sp.scale = m.from.scale + (s.scale - m.from.scale) * go + 0.95 * high * lift;
                sp.spin = -24.0 * lift;
            }
        }
        self.drags.retain(|d| d.t < DRAG);
        let landed: Vec<_> = self.slams.iter().filter(|m| m.t >= m.dur).map(|m| (m.card, m.power)).collect();
        self.slams.retain(|m| m.t < m.dur);
        for (card, power) in landed {
            self.land(card, power);
        }
        self.note_arrivals();
        self.update_speech(dt);
        if self.wait > 0.0 {
            self.wait -= dt;
        } else {
            self.advance();
        }
        if self.game.phase == Phase::GoStop && self.game.turn == 0 && self.wait <= 0.0 {
            if self.go_open == 0.0 {
                self.audio.play(Sfx::GoAsk(self.game.players[0].go + 1));
            }
            // 창이 떠 있는 동안 타는 소리가 끊기지 않게 겹쳐 잇는다
            let turns = |t: f32| (t / 1.6) as u32;
            if turns(self.go_open + dt) > turns(self.go_open) || self.go_open == 0.0 {
                self.audio.play(Sfx::Burn(self.game.players[0].go + 1));
            }
            self.go_open += dt;
        } else {
            self.go_open = 0.0;
        }
        // 내 차례 알림과 패 위를 지날 때의 똑딱 소리
        let mine = self.my_turn() || self.asking.is_some();
        if mine && !self.was_my_turn {
            self.audio.play(Sfx::Turn);
        }
        self.was_my_turn = mine;
        let choosing = self.game.turn == 0 && self.wait <= 0.0 && matches!(self.game.phase, Phase::PickHand | Phase::PickFlip | Phase::GoStop);
        let goal = if mine || choosing { 1.0 } else { 0.0 };
        self.lamp += (goal - self.lamp) * (1.0 - (-dt * 7.0).exp());
        let hovered = self.hovered_hand().filter(|_| mine);
        if hovered.is_some() && hovered != self.hovered {
            self.audio.play(Sfx::Tick);
        }
        self.hovered = hovered;
        self.audio.pump(dt);
    }
}
