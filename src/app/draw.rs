// 화면 그리기
use super::*;

/// 끝이 (x, y) 를 가리키는 노란 화살표
fn arrow(gfx: &Gfx, x: f32, y: f32, size: f32) {
    for (grow, c) in [(3.0, BLACK), (0.0, YELLOW)] {
        // 테두리는 세 변에서 고르게 grow 만큼 넓힌다 (45도 변이라 √2 배)
        let (top, tip) = (y - size - grow, y + grow * 1.414);
        let half = tip - top;
        gfx.poly(&[(x - half, top), (x + half, top), (x, tip)], c, false);
    }
}

impl App {
    fn button(&self, gfx: &mut Gfx, r: Rect, label: &str, color: Color) {
        let hover = r.has(self.mouse.0, self.mouse.1);
        let up = if hover { 3 } else { 0 };
        gfx.round(r.x, r.y + 5, r.w, r.h, r.h / 2, Color(0, 0, 0, 90));
        gfx.round(r.x, r.y - up, r.w, r.h, r.h / 2, if hover { scenery::mix(color, WHITE, 0.14) } else { color });
        gfx.text_center(r.x + r.w / 2, r.y + r.h / 2 - up, (r.h * 3 / 5).min(36) as u32, PAPER, label);
    }

    /// 고를 부를지 묻는 창. 위에서 떨어져 출렁이고, 부를 횟수가 늘수록 더 뜨겁게 타오르며 떤다
    fn draw_go_panel(&self, gfx: &mut Gfx, art: &Art, scene: &Scenery) {
        let me = &self.game.players[0];
        let (n, t) = (me.go + 1, self.go_open);
        let k = n.min(6) as f32;
        let hot = heat(n);
        let p = (t / GO_DROP).min(1.0);
        gfx.cover(Color(0, 0, 0, (95.0 * p) as u8));
        // 끝에서 살짝 지나쳤다가 돌아온다
        let ease = 1.0 + 2.2 * (p - 1.0).powi(3) + 1.2 * (p - 1.0).powi(2);
        let beat = (t * (4.0 + k)).sin() * 0.5 + 0.5;
        let jolt = (k - 1.0) * 0.5;
        let dx = ((t * 61.0).sin() * jolt) as i32;
        let dy = ((GO_PANEL.h as f32 + 60.0 - gfx.view().y as f32) * (ease - 1.0) + (t * 53.0).cos() * jolt) as i32;
        let at = |r: Rect| Rect::new(r.x + dx, r.y + dy, r.w, r.h);

        let r = at(GO_PANEL);
        scene.halo(gfx, r, 26.0 + 6.0 * k, alpha(hot, 0.45 + 0.5 * beat), true);
        gfx.round(r.x - 5, r.y - 5, r.w + 10, r.h + 10, 28, scenery::mix(hot, WHITE, beat * 0.35));
        gfx.round(r.x, r.y, r.w, r.h, 24, scenery::mix(scenery::PANEL_FILL, rgb(96, 18, 14), 0.1 * k));
        // 창 바닥에서 이글이글 타오른다. 글자를 가리지 않게 조금 어둡게 깐다
        art.blaze(gfx, r.x as f32 + 6.0, (r.y + r.h) as f32, r.w as f32 - 12.0, 84.0 + 9.0 * k, t, 0.5 + 0.05 * k);

        // 점수는 한지색, 횟수는 뜨거운 색으로 두근거리게
        let (left, right) = (format!("{}점!", score(&me.taken).total), " 할까요?");
        let go = format!("{n}고");
        let big = 50 + (k + 3.0 * beat) as u32 * 2;
        let (a, b, c) = (gfx.text_width(&left, 44) + 24, gfx.text_width(&go, big), gfx.text_width(right, 44));
        let (x, y) = (640 - (a + b + c) / 2 + dx, 55 + dy);
        gfx.text(x, y - 26, 44, PAPER, &left);
        gfx.outlined(x + a + b / 2, y - 2, big, hot, &go);
        gfx.text(x + a + b, y - 26, 44, PAPER, right);

        let grow = (beat * (2.0 + k)) as i32;
        let b = at(Self::go_button());
        let b = Rect::new(b.x - grow, b.y - grow / 2, b.w + grow * 2, b.h + grow / 2 * 2);
        scene.halo(gfx, b, 20.0, alpha(hot, 0.3 + 0.5 * beat), true);
        self.button(gfx, b, &format!("{n}고!"), rgb(204, 52, 40));
        self.button(gfx, at(Self::stop_button()), "스톱", rgb(66, 92, 104));
    }

    pub fn draw(&self, gfx: &mut Gfx, tex: &[Tex], art: &Art, scene: &Scenery, faces: &FaceArt) {
        let g = &self.game;
        gfx.clear(BLACK);
        let t = self.time;
        let amp = self.shake.min(1.0) * 14.0;
        let (sx, sy) = (((t * 77.0).sin() * amp) as i32, ((t * 91.0).cos() * amp) as i32);
        scene.draw(gfx, t, self.effects.quality, (sx, sy));
        scene.my_side(gfx, MY_SIDE_H, self.lamp, t);
        art.simmer(gfx, self.warmth, t, self.effects.quality);

        self.effects.draw_under(gfx, art);

        for (who, actor) in self.cast.iter().enumerate() {
            faces.draw(gfx, who, actor);
        }
        // 이름판
        for p in 0..PLAYERS {
            let active = g.turn == p && !self.over();
            let r = plates(self.view())[p];
            let go = g.players[p].go;
            // 바가지를 쓰면 사그라져 꺼진다
            let left = self.doused.filter(|d| d.0 == p).map_or(1.0, |d| 1.0 - d.1 / DOUSE);
            if go > 0 && left > 0.0 {
                let base = if p == 0 { r.y + 32 } else { r.y + r.h - 6 };
                art.fire_strip(gfx, r.x as f32 + 14.0, base as f32, r.w as f32 - 28.0, go, t, left);
            }
            let points = score(&self.arrived[p]).total;
            let note = if go > 0 { format!("{points}점 {go}고") } else { format!("{points}점") };
            let money = format!("{}원", won(self.money[p]));
            if p == 0 {
                if r.has(self.mouse.0, self.mouse.1) {
                    // 누를 수 있다는 표시
                    scene.halo(gfx, r, 18.0, alpha(PAPER, 0.7), true);
                }
                scene.tall_plate(gfx, r, active, NAMES[p], &note, &money);
            } else {
                scene.plate(gfx, r, active, NAMES[p], &note, &money);
            }
            if p == self.first {
                // 상대는 화상 창의, 창이 없는 나는 이름판의 왼쪽 위
                let c = if p == 0 { r } else { cams(self.view())[p - 1] };
                scene.lead(gfx, c.x + 32, c.y + 32);
            }
        }

        // 카드
        let layout = self.layout();
        let choosing = g.turn == 0 && self.wait <= 0.0 && matches!(g.phase, Phase::PickHand | Phase::PickFlip);
        let mut order: Vec<&Slot> = layout.iter().collect();
        // 이동 중인 카드는 맨 위에
        order.sort_by_key(|s| {
            let sp = &self.sprites[s.card as usize];
            let far = (sp.x - s.x as f32).abs() + (sp.y - s.y as f32).abs() > 12.0;
            (self.moving(s.card), far)
        });
        // 내 차례면 손패로 먹을 수 있는 바닥 패를 밝힌다. 손패를 가리키면 그 패의 짝만 짚어 준다
        let aim = self.hovered_hand().filter(|_| self.my_turn()).map(month);
        let edible = |c: Card| {
            self.my_turn() && g.floor.contains(&c) && g.players[0].hand.iter().any(|&h| month(h) == month(c)) && aim.is_none_or(|m| m == month(c))
        };
        for s in order {
            let sp = &self.sprites[s.card as usize];
            let shaking = if sp.y > 170.0 && sp.y < 540.0 { (sx, sy) } else { (0, 0) };
            let dst = Rect::new(sp.x as i32 + shaking.0, sp.y as i32 + shaking.1, (CW as f32 * sp.scale) as i32, (CH as f32 * sp.scale) as i32);
            let moving = (sp.x - s.x as f32).hypot(sp.y - s.y as f32);
            let angle = if self.moving(s.card) { 0.0 } else { (moving as f64 / 12.0).min(28.0) } + (sp.spin + s.tilt) as f64;
            let img = tex[if is_bomb_card(s.card) { cards::BOMB } else if s.face_up { s.card as usize } else { CARDS }];
            // 높이 뜬 패일수록 그림자가 멀리 떨어진다
            let height = ((sp.scale - s.scale) * 40.0).max(0.0) as i32;
            let playable = self.my_turn() && g.players[0].hand.contains(&s.card);
            if playable && g.floor.iter().any(|&f| month(f) == month(s.card)) {
                let a = 0.62 + 0.2 * (t * 4.0).sin();
                scene.halo_tilted(gfx, dst, 15.0, angle as f32, alpha(BRASS, a), true);
            } else if edible(s.card) {
                let a = if aim.is_some() { 1.0 } else { 0.72 + 0.22 * (t * 4.0).sin() };
                scene.halo_tilted(gfx, dst, 20.0, angle as f32, alpha(YELLOW, a), true);
            } else if s.face_up {
                let shadow = Rect::new(dst.x + 4 + height, dst.y + 6 + height * 2, dst.w, dst.h);
                scene.halo_tilted(gfx, shadow, 8.0, angle as f32, Color(0, 0, 0, 105), false);
            } else {
                gfx.rect(dst.x + 2, dst.y + 2, dst.w, dst.h, Color(0, 0, 0, 40));
            }
            let (w, h) = (CW as f32 * sp.scale, CH as f32 * sp.scale);
            gfx.blit(img, sp.x + shaking.0 as f32 + w / 2.0, sp.y + shaking.1 as f32 + h / 2.0, w, h, angle as f32, WHITE, false);
        }
        // 피는 세기 어려우니 마지막 피의 오른쪽 위 귀퉁이에 장수를 적는다.
        // 오른쪽 끝에 맞춰 놓는 영감님 것은 첫 피의 왼쪽 위에 적는다
        for p in 0..PLAYERS {
            // 날아오는 피는 자리에 들어온 뒤에 센다
            let arrived = &self.arrived[p];
            let s = score(arrived);
            let as_pi = score(&self.taken(p)).gukjin_pi;
            let mut pi = layout.iter().filter(|l| arrived.contains(&l.card) && group(l.card, as_pi) == 3);
            let marked = if p == 2 { pi.next() } else { pi.next_back() };
            if let Some(l) = marked {
                let size = if p == 0 { 50.0 } else { 44.0 };
                let x = l.x as f32 + if p == 2 { size * 0.3 } else { CW as f32 * l.scale - size * 0.3 };
                // 점수가 나기 시작하면 금빛으로 바뀐다
                scene.count(gfx, x, l.y as f32 + 4.0, size, s.pi > 0, s.pi_count);
            }
        }
        if let Some(m) = aim.filter(|&m| g.floor.iter().any(|&c| month(c) == m)) {
            // 짝이 놓인 자리 위에서 까딱이는 화살표
            let (x, y) = floor_spot(self.view(), m);
            arrow(gfx, (x + CW / 2) as f32, y as f32 - 14.0 + (t * 9.0).sin() * 4.0, 14.0);
        }
        if self.my_turn() {
            // 바닥에 짝이 있는 손패
            for &c in g.players[0].hand.iter().filter(|&&c| g.floor.iter().any(|&f| month(f) == month(c))) {
                let sp = &self.sprites[c as usize];
                arrow(gfx, sp.x + CW as f32 * sp.scale / 2.0, sp.y - 8.0 + (t * 5.0).sin() * 2.0, 9.0);
            }
        }
        for m in g.ppeok_months() {
            let (x, y) = self.spot(m);
            if !self.effects.dropping(x, y) {
                art.stink(gfx, x, y, t);
            }
        }
        // 말풍선. 묻는 창을 가리지 않게 먼저 그린다
        let view = self.view();
        let [left, right] = cams(view);
        let mouth = view.x + view.w - 430;
        for p in 0..PLAYERS {
            let (text, life) = &self.bubbles[p];
            if *life > 0.0 {
                let w = gfx.text_width(text, 30) + 36;
                let bob = ((t * 10.0).sin() * 3.0) as i32;
                // 상대의 말풍선은 화상 창 옆에 붙어 꼬리가 얼굴을 가리킨다
                let (x, y) = match p {
                    0 => (mouth - w / 2, view.y + view.h - 222 + bob),
                    1 => (left.x + left.w + 16, left.y + 74 + bob),
                    _ => (right.x - 16 - w, right.y + 74 + bob),
                };
                gfx.round(x, y, w, 52, 22, WHITE);
                let (l, r, m, top) = (x as f32, (x + w) as f32, (y + 26) as f32, y as f32);
                // 꼬리는 몸통과 조금 겹쳐 이음매를 감춘다
                let tail = match p {
                    0 => [(mouth as f32 - 10.0, top + 1.0), (mouth as f32 + 10.0, top + 1.0), (mouth as f32, top - 10.0)],
                    1 => [(l + 1.0, m - 10.0), (l + 1.0, m + 10.0), (l - 10.0, m)],
                    _ => [(r - 1.0, m - 10.0), (r - 1.0, m + 10.0), (r + 10.0, m)],
                };
                gfx.poly(&tail, WHITE, false);
                gfx.text_center(x + w / 2, y + 26, 30, BLACK, text);
            }
        }

        if choosing {
            scene.strip(gfx, ASK_PANEL);
            gfx.text_center(492, 96, 32, PAPER, "가져갈 패를 고르세요");
            for &c in &g.choices {
                let mut r = self.pick_rect(c);
                let hover = r.has(self.mouse.0, self.mouse.1);
                if hover {
                    r.y -= 8;
                    scene.halo(gfx, r, 26.0, alpha(YELLOW, 0.9), true);
                }
                gfx.round(r.x - 4, r.y - 4, r.w + 8, r.h + 8, 10, if hover { YELLOW } else { BRASS });
                gfx.sprite(tex[c as usize], r, 0.0, 255);
            }
        }

        if let Some(c) = self.asking {
            scene.strip(gfx, ASK_PANEL);
            gfx.text_center(781, 52, 34, PAPER, "흔들까요? 이기면 2배!");
            for (i, &s) in g.players[0].hand.iter().filter(|&&s| month(s) == month(c)).enumerate() {
                gfx.sprite(tex[s as usize], Rect::new(320 + i as i32 * 84, 38, 74, 115), 0.0, 255);
            }
            self.button(gfx, Self::shake_button(), "흔들기", rgb(182, 58, 50));
            self.button(gfx, Self::no_shake_button(), "그냥 내기", rgb(66, 92, 104));
        }
        if g.phase == Phase::GoStop && g.turn == 0 && self.wait <= 0.0 {
            self.draw_go_panel(gfx, art, scene);
        }

        if g.phase == Phase::Over && self.wait <= 0.0 {
            if let Some(o) = &g.outcome {
                scene.strip(gfx, OVER_PANEL);
                let title = match o.winner {
                    Some(w) => format!("{} 승리! {}점", NAMES[w], o.points),
                    None => "나가리".to_string(),
                };
                gfx.text_center(640, 158, 50, BRASS, &title);
                for (i, row) in o.notes.chunks(2).take(5).enumerate() {
                    gfx.text_center(640, 212 + i as i32 * 36, 28, WHITE, &row.join("  ·  "));
                }
                for p in 0..PLAYERS {
                    let c = if o.pay[p] > 0 { rgb(150, 214, 170) } else { rgb(222, 146, 138) };
let x = 640 + (p as i32 - 1) * 226;
                    gfx.text_center(x, 398, 26, PAPER, NAMES[p]);
                    gfx.text_center(x, 432, 34, c, &format!("{}{}원", if o.pay[p] > 0 { "+" } else { "" }, won(o.pay[p])));
                }
                let broke = self.money.iter().any(|&m| m <= 0);
                if broke {
                    gfx.text_center(640, 467, 25, BRASS, "파산자 발생! 다음 판은 처음부터");
                }
                self.button(gfx, Self::next_button(), "다음 판", rgb(182, 58, 50));
            }
        }

        self.effects.draw(gfx, art, tex);
        for (i, (text, c, age)) in self.banners.iter().enumerate().filter(|(_, b)| b.2 >= 0.0) {
            // 튀어오르듯 커졌다가 사라진다
            let pop = if *age < 0.25 { age / 0.25 * 1.35 } else { 1.0 + 0.35 * (-(age - 0.25) * 9.0).exp() };
            let size = ((110.0 * pop) as u32).max(8) / 4 * 4;
            let alpha = ((1.4 - age) * 700.0).clamp(0.0, 255.0) as u8;
            let wob = ((age * 30.0).sin() * 10.0 * (1.4 - age)) as i32;
            gfx.outlined(640 + wob, 300 + i as i32 * 110, size.max(8), Color(c.0, c.1, c.2, alpha), text);
        }
        if self.settings {
            gfx.cover(Color(0, 0, 0, 150));
            settings::draw(gfx, scene, &self.rules, self.mouse);
            self.button(gfx, settings::reset_button(), "처음 규칙으로", rgb(66, 92, 104));
            self.button(gfx, settings::close_button(), "닫기", rgb(182, 58, 50));
        }
    }
}

/// 음소거, 최소화, 최대화면, 닫기 단추. 규칙 창에서도 맨 위에 보이고, 시작 화면에서는 숨긴다
pub fn draw_tools(gfx: &Gfx, muted: bool, mouse: (i32, i32)) {
    let full = gfx.fullscreen();
    let (red, gray) = (rgb(182, 58, 50), rgb(48, 63, 69));
    let light = |c| scenery::mix(c, WHITE, 0.2);
    let v = gfx.view();
    // 닫기는 마우스를 올리면 붉어진다
    for (r, base, hover) in [
        (mute_button(v), if muted { red } else { gray }, light(if muted { red } else { gray })),
        (min_button(v), gray, light(gray)),
        (full_button(v), gray, light(gray)),
        (quit_button(v), gray, red),
    ] {
        gfx.round(r.x, r.y, r.w, r.h, 18, if r.has(mouse.0, mouse.1) { hover } else { base });
    }
    let mid = |r: Rect| (r.x as f32 + r.w as f32 / 2.0, r.y as f32 + r.h as f32 / 2.0);
    // 확성기
    let (x, y) = mid(mute_button(v));
    gfx.poly(&[(x - 19.0, y - 6.0), (x - 11.0, y - 6.0), (x - 11.0, y + 6.0), (x - 19.0, y + 6.0)], PAPER, false);
    gfx.poly(&[(x - 11.0, y - 6.0), (x - 1.0, y - 15.0), (x - 1.0, y + 15.0), (x - 11.0, y + 6.0)], PAPER, false);
    if muted {
        for a in [45.0, -45.0] {
            gfx.slab(x + 12.0, y, 20.0, 3.5, a, PAPER, false);
        }
    } else {
        for rad in [9.0, 17.0] {
            let arc: Vec<_> = (-6..=6)
                .map(|i| {
                    let (s, c) = (i as f32 * 0.14).sin_cos();
                    ((x + c * (rad - 1.7), y + s * (rad - 1.7)), (x + c * (rad + 1.7), y + s * (rad + 1.7)), PAPER)
                })
                .collect();
            gfx.band(&arc);
        }
    }
    // 최소화: 아래쪽의 가로줄
    let (x, y) = mid(min_button(v));
    gfx.slab(x, y + 11.0, 30.0, 3.5, 0.0, PAPER, false);
    // 닫기: 가위표
    let (x, y) = mid(quit_button(v));
    for a in [45.0, -45.0] {
        gfx.slab(x, y, 36.0, 3.5, a, PAPER, false);
    }
    // 네 귀퉁이의 꺾쇠. 최대화면이면 안쪽을 향한다
    let (x, y) = mid(full_button(v));
    for (sx, sy) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
        let (corner, dir) = if full { (6.0, 1.0) } else { (17.0, -1.0) };
        let (cx, cy) = (x + sx * corner, y + sy * corner);
        gfx.slab(cx + sx * dir * 4.5, cy, 12.5, 3.5, 0.0, PAPER, false);
        gfx.slab(cx, cy + sy * dir * 4.5, 3.5, 12.5, 0.0, PAPER, false);
    }
}

/// 새 버전이 있으면 알리는 단추. 시작 화면에서는 숨긴다
pub fn draw_update(gfx: &mut Gfx, app: &App) {
    let Some(label) = app.update_label() else { return };
    let r = UPDATE_BUTTON;
    let on = app.updater.clickable();
    let base = if on { rgb(182, 58, 50) } else { rgb(48, 63, 69) };
    let hover = on && r.has(app.mouse.0, app.mouse.1);
    gfx.round(r.x, r.y, r.w, r.h, r.h / 2, if hover { scenery::mix(base, WHITE, 0.14) } else { base });
    gfx.text_center(r.x + r.w / 2, r.y + r.h / 2, 24, PAPER, &label);
}
