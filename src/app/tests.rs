use super::*;
use crate::draw_intro;

extern "C" {
    fn SDL_RenderFlush(r: Ptr) -> i32;
}

/// who 가 첫 차례에 n 장짜리 폭탄을 낼 수 있는 판을 깐다
fn deal_bomb(app: &mut App, who: usize, n: usize) {
    app.first = who;
    let game = Game::with_bomb(&mut app.rng, who, n, app.rules);
    app.deal(game, vec![]);
}

fn save(gfx: &Gfx, dir: &str, name: &str) {
    let (w, h) = gfx.output();
    let mut px = vec![0u8; (w * h * 3) as usize];
    // 0x17101803 = RGB24
    let ok = unsafe { SDL_RenderReadPixels(gfx.r, std::ptr::null(), 0x1710_1803, px.as_mut_ptr().cast(), w * 3) };
    assert_eq!(ok, 0, "{}", sdl_error());
    let mut out = format!("P6 {w} {h} 255\n").into_bytes();
    out.extend(px);
    std::fs::write(format!("{dir}/{name}.ppm"), out).unwrap();
}

/// 한자리에서 눌렀다 뗀다
fn tap(app: &mut App, x: i32, y: i32) {
    app.click(x, y);
    app.release(x, y);
}

#[test]
#[ignore]
fn render_intro() {
    let mut gfx = Gfx::new("test", W, H).unwrap();
    let tex = cards::bake_all(&mut gfx);
    let scene = Scenery::new(&gfx);
    std::fs::create_dir_all("target/effects").unwrap();
    for (name, t) in [("intro0", 0.4), ("intro1", 2.0)] {
        scene.draw(&gfx, t, 1.0, (0, 0));
        draw_intro(&mut gfx, &tex, t);
        save(&gfx, "target/effects", name);
    }
}

/// 먹은 패는 갈래마다 먹은 순서대로 놓이고, 뺏은 피는 맨 뒤에 붙는다
#[test]
fn taken_cards_keep_their_order() {
    let mut app = App::new(5);
    app.new_round();
    let row = |app: &App, p: usize| -> Vec<Card> {
        let taken = app.taken(p);
        let mut v: Vec<(i32, Card)> = app.layout().iter().filter(|s| taken.contains(&s.card)).map(|s| (s.x, s.card)).collect();
        v.sort();
        v.into_iter().map(|s| s.1).collect()
    };
    // 같은 패가 두 곳에 있지 않게 판을 비운다
    for p in &mut app.game.players {
        p.taken.clear();
        p.hand.clear();
    }
    app.game.deck.clear();
    app.game.floor.clear();
    app.cues.clear();
    app.note_arrivals();
    // 모두 피. 엔진처럼 번호순으로 넣는다
    for (new, want) in [(vec![30, 31], vec![30, 31]), (vec![6, 7], vec![30, 31, 6, 7]), (vec![18], vec![30, 31, 6, 7, 18])] {
        app.game.players[0].taken.extend(new);
        app.game.players[0].taken.sort();
        assert_eq!(row(&app, 0), want);
        app.note_arrivals();
        assert_eq!(row(&app, 0), want);
    }
    // 뺏길 피는 끌려가기 전까지 제자리에 있다
    app.game.players[0].taken.retain(|&c| c != 31);
    app.game.players[1].taken = vec![31];
    app.cues.push((1.0, Cue::Steal(1, 0, vec![31])));
    app.note_arrivals();
    assert_eq!(row(&app, 0), [30, 31, 6, 7, 18]);
    assert!(app.taken(1).is_empty());
    app.cues.clear();
    app.note_arrivals();
    assert_eq!(row(&app, 0), [30, 6, 7, 18]);
    assert_eq!(app.taken(1), [31]);
}

/// 내가 고를 차례에만 내 자리가 밝아진다
#[test]
#[ignore]
fn my_side_lights_up() {
    let mut gfx = Gfx::new("test", W, H).unwrap();
    let tex = cards::bake_all(&mut gfx);
    let art = Art::new(&gfx);
    let scene = Scenery::new(&gfx);
    let faces = FaceArt::new(&gfx);
    std::fs::create_dir_all("target/effects").unwrap();
    for (w, h) in [(1280, 800), (1920, 1080), (700, 1000)] {
        gfx.resize(w, h);
        let mut app = App::new(5);
        app.set_view(gfx.view());
        app.new_round();
        assert_eq!(app.lamp, 0.0);
        for _ in 0..600 {
            app.update(1.0 / 60.0);
        }
        assert!(app.my_turn() && app.lamp > 0.98);
        // 먹은 패와 낼 수 있는 패의 테두리도 잘 보이는지 함께 본다
        let c = app.game.players[0].hand[2];
        app.game.floor.push(app.game.deck.iter().copied().find(|&d| month(d) == month(c)).unwrap_or(c ^ 1));
        app.game.deck.retain(|d| !app.game.floor.contains(d));
        app.game.players[0].taken = app.game.deck.drain(..12).collect();
        for _ in 0..90 {
            app.update(1.0 / 60.0);
        }
        app.draw(&mut gfx, &tex, &art, &scene, &faces);
        draw_tools(&gfx, false, app.mouse);
        save(&gfx, "target/effects", &format!("mine{w}x{h}_on"));
        app.game.turn = 1;
        app.wait = 5.0;
        for _ in 0..90 {
            app.update(1.0 / 60.0);
        }
        assert!(app.lamp < 0.02);
        app.draw(&mut gfx, &tex, &art, &scene, &faces);
        draw_tools(&gfx, false, app.mouse);
        save(&gfx, "target/effects", &format!("mine{w}x{h}_off"));
    }
}

/// 새 버전 단추는 판 위에 보이고, 묻는 창이나 규칙 창과는 겹치지 않는다
#[test]
#[ignore]
fn render_update_button() {
    let mut gfx = Gfx::new("test", W, H).unwrap();
    let tex = cards::bake_all(&mut gfx);
    let art = Art::new(&gfx);
    let scene = Scenery::new(&gfx);
    let faces = FaceArt::new(&gfx);
    std::fs::create_dir_all("target/effects").unwrap();
    let mut app = App::new(5);
    let (x, y) = (UPDATE_BUTTON.x + 50, UPDATE_BUTTON.y + 20);
    assert!(!click_tools(&mut app, &gfx, x, y), "새 버전이 없는데 단추가 눌림");
    app.updater.pretend_found();
    app.new_round();
    for _ in 0..90 {
        app.update(1.0 / 60.0);
    }
    app.draw(&mut gfx, &tex, &art, &scene, &faces);
    draw_tools(&gfx, false, app.mouse);
    draw_update(&mut gfx, &app);
    save(&gfx, "target/effects", "update_table");
    app.settings = true;
    assert!(app.update_label().is_none() && !click_tools(&mut app, &gfx, x, y));
    app.settings = false;
    app.asking = Some(0);
    assert!(app.update_label().is_none() && !click_tools(&mut app, &gfx, x, y));
    app.asking = None;
    assert!(app.update_label().is_some());
    app.game.turn = 0;
    app.game.phase = Phase::PickHand;
    assert!(app.update_label().is_none() && !click_tools(&mut app, &gfx, x, y));
}

/// 선의 화상 창이나 내 이름판에 딱지가 붙는다
#[test]
#[ignore]
fn render_lead() {
    let mut gfx = Gfx::new("test", W, H).unwrap();
    let tex = cards::bake_all(&mut gfx);
    let art = Art::new(&gfx);
    let scene = Scenery::new(&gfx);
    let faces = FaceArt::new(&gfx);
    std::fs::create_dir_all("target/effects").unwrap();
    for who in 0..PLAYERS {
        let mut app = App::new(5);
        app.first = who;
        app.new_round();
        assert_eq!(app.game.turn, who);
        app.draw(&mut gfx, &tex, &art, &scene, &faces);
        save(&gfx, "target/effects", &format!("lead{who}"));
        // 남의 차례에도 남아 있고, 돈이 많아도 겹치지 않는지 본다
        app.game.turn = (who + 1) % PLAYERS;
        app.money = [123_456_700; PLAYERS];
        app.draw(&mut gfx, &tex, &art, &scene, &faces);
        save(&gfx, "target/effects", &format!("lead{who}_rich"));
    }
}

/// 내가 먹은 패는 넉넉히 벌려 놓다가 늘어날수록 좁히고, 손패에는 닿지 않는다
#[test]
#[ignore]
fn my_pile_tightens_as_it_grows() {
    let mut app = App::new(5);
    let pi: Vec<Card> = (0..CARDS as Card).filter(|&c| group(c, false) == 3).collect();
    let bright: Vec<Card> = (0..CARDS as Card).filter(|&c| group(c, false) != 3).collect();
    app.game.floor.clear();
    app.game.deck.clear();
    app.game.players.iter_mut().for_each(|p| p.hand.clear());
    for held in [0, 3, 6, 8] {
        let mut last = i32::MAX;
        for n in 2..=16 {
            app.game.players[0].hand = bright[..held].to_vec();
            app.game.players[0].taken = pi[..n].to_vec();
            let slots = app.layout();
            let mut xs: Vec<i32> = slots.iter().filter(|s| pi[..n].contains(&s.card)).map(|s| s.x).collect();
            xs.sort();
            assert_eq!(xs.len(), n);
            let step = xs[1] - xs[0];
            println!("손패 {held}장, 피 {n}장: 간격 {step}");
            assert!(step <= last, "패가 늘었는데 간격이 넓어짐");
            assert!(n > 2 || step == (CW as f32 * 0.95) as i32 * 3 / 5);
            assert!(xs[n - 1] + (CW as f32 * 0.95) as i32 <= hand_right(app.view()) - held as i32 * HAND_STEP);
            last = step;
        }
    }
}

/// 화면 비율이 달라도 여백 없이 채우고, 누른 자리가 그린 자리와 맞는지 본다
#[test]
#[ignore]
fn fills_any_window() {
    let mut gfx = Gfx::new("test", W, H).unwrap();
    let tex = cards::bake_all(&mut gfx);
    let art = Art::new(&gfx);
    let scene = Scenery::new(&gfx);
    let faces = FaceArt::new(&gfx);
    std::fs::create_dir_all("target/effects").unwrap();
    for (w, h) in [(1280, 800), (1920, 1080), (800, 600), (2560, 1080), (700, 1000)] {
        gfx.resize(w, h);
        assert_eq!(gfx.output(), (w, h));
        let v = gfx.view();
        assert!(v.x <= 0 && v.y <= 0 && v.x + v.w >= W && v.y + v.h >= H);
        // 판의 가운데는 창의 가운데, 창의 모서리는 보이는 범위의 모서리
        let (x, y) = gfx.locate(w / 2, h / 2);
        assert!((x - W / 2).abs() <= 1 && (y - H / 2).abs() <= 1, "{w}x{h}: {x},{y}");
        assert_eq!(gfx.locate(0, 0), (v.x, v.y));

        let mut app = App::new(5);
        app.set_view(v);
        app.new_round();
        app.audio.muted = false;
        assert!(click_tools(&mut app, &gfx, mute_button(v).x + 5, mute_button(v).y + 5) && app.audio.muted);
        assert!(!click_tools(&mut app, &gfx, mute_button(v).x - 5, mute_button(v).y));
        for _ in 0..90 {
            app.update(1.0 / 60.0);
        }
        for (name, event) in [("table", None), ("dan", Some(Event::Combo(1, Combo::Dan(1)))), ("go", Some(Event::Go(0, 3)))] {
            app.react(event.into_iter().collect());
            for _ in 0..40 {
                app.update(1.0 / 60.0);
            }
            app.draw(&mut gfx, &tex, &art, &scene, &faces);
            draw_tools(&gfx, name == "table", app.mouse);
            save(&gfx, "target/effects", &format!("fit{w}x{h}_{name}"));
            app.effects.clear();
        }
        // 먹은 패가 많고 바닥에 석 장씩 쌓여도 서로 닿지 않고, 모두 창 안에 있다
        let all: Vec<Card> = (0..CARDS as Card).collect();
        let (floor, rest): (Vec<Card>, Vec<Card>) = all.into_iter().partition(|&c| (c as usize) < CARDS - 5 && [0, 5, 6, 11].contains(&month(c)) && c % 4 != 3);
        app.game.floor = floor;
        app.game.deck.clear();
        for (p, player) in app.game.players.iter_mut().enumerate() {
            player.hand.clear();
            player.taken = rest.iter().copied().skip(p).step_by(PLAYERS).collect();
        }
        for _ in 0..90 {
            app.wait = 9.0;
            app.update(1.0 / 60.0);
        }
        let slots = app.layout();
        let wide = |s: &Slot| (s.x, s.x + (CW as f32 * s.scale) as i32);
        let floor: Vec<_> = slots.iter().filter(|s| app.game.floor.contains(&s.card)).map(wide).collect();
        let (l, r) = (floor.iter().map(|f| f.0).min().unwrap(), floor.iter().map(|f| f.1).max().unwrap());
        for s in &slots {
            let (x0, x1) = wide(s);
            assert!(x0 >= v.x && x1 <= v.x + v.w && s.y >= v.y && s.y + (CH as f32 * s.scale) as i32 <= v.y + v.h);
            assert!(!app.game.players[1].taken.contains(&s.card) || x1 < l, "{w}x{h}: 촐랑이 패가 바닥에 닿음");
            assert!(!app.game.players[2].taken.contains(&s.card) || x0 > r, "{w}x{h}: 영감님 패가 바닥에 닿음");
        }
        app.draw(&mut gfx, &tex, &art, &scene, &faces);
        draw_tools(&gfx, false, app.mouse);
        save(&gfx, "target/effects", &format!("fit{w}x{h}_piles"));

        app.settings = true;
        // 규칙 창이 열린 채 창 모양이 바뀌어도 패가 제자리를 따라간다
        app.set_view(Rect::new(-200, -50, 1680, 900));
        app.set_view(Rect::new(0, 0, W, H));
        app.set_view(v);
        for s in app.layout() {
            let sp = app.sprites[s.card as usize];
            assert!((sp.x - s.x as f32).hypot(sp.y - s.y as f32) < 3.0, "창 크기를 바꾼 뒤 패가 어긋남");
        }
        app.draw(&mut gfx, &tex, &art, &scene, &faces);
        draw_tools(&gfx, false, app.mouse);
        save(&gfx, "target/effects", &format!("fit{w}x{h}_rules"));
    }
}

/// 구석의 단추들은 서로 겹치지 않고, 닫기를 누르면 끝내라는 이벤트가, 최소화를 누르면 창이 내려간다
#[test]
#[ignore]
fn corner_buttons() {
    let gfx = Gfx::new("test", W, H).unwrap();
    let mut app = App::new(5);
    let v = gfx.view();
    let all = [mute_button(v), min_button(v), full_button(v), quit_button(v)];
    for (i, a) in all.iter().enumerate() {
        assert!(a.x > hand_right(v) && a.x + a.w <= v.x + v.w && a.y + a.h <= v.y + v.h);
        assert!(all[..i].iter().all(|b| a.x + a.w <= b.x || b.x + b.w <= a.x || a.y + a.h <= b.y || b.y + b.h <= a.y));
    }
    let quits = || {
        let mut ev = crate::gfx::Event { raw: [0; 56] };
        let mut n = 0;
        while unsafe { SDL_PollEvent(&mut ev) } != 0 {
            n += (ev.kind() == QUIT) as i32;
        }
        n
    };
    // 숨긴 창은 내려가지 않으니 먼저 보인다
    gfx.show(800, 600);
    quits();
    assert!(!gfx.minimized());
    assert!(click_tools(&mut app, &gfx, min_button(v).x + 5, min_button(v).y + 5));
    assert_eq!(quits(), 0);
    // 창을 내리지 못하는 dummy 드라이버에서는 상태가 바뀌지 않는다
    println!("최소화됨: {}", gfx.minimized());
    assert!(click_tools(&mut app, &gfx, quit_button(v).x + 5, quit_button(v).y + 5));
    assert_eq!(quits(), 1);
}

/// 창 없이 모든 효과를 그려 target/effects/*.ppm 으로 남긴다.
/// SDL_VIDEODRIVER=dummy SDL_AUDIODRIVER=dummy cargo test --release -- --include-ignored --test-threads=1
#[test]
#[ignore]
fn render_effects() {
    let mut gfx = Gfx::new("test", W, H).unwrap();
    let tex = cards::bake_all(&mut gfx);
    let start = std::time::Instant::now();
    let art = Art::new(&gfx);
    println!("효과 그림 준비 {:.0}ms", start.elapsed().as_secs_f32() * 1000.0);
    let start = std::time::Instant::now();
    let scene = Scenery::new(&gfx);
    let faces = FaceArt::new(&gfx);
    println!("배경 준비 {:.0}ms", start.elapsed().as_secs_f32() * 1000.0);
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/target/effects");
    std::fs::create_dir_all(dir).unwrap();
    let scenes: [(&str, Event, &[f32]); 18] = [
        ("shake", Event::Shake(0, [0, 1, 2]), &[0.7]),
        ("bonus", Event::Bonus(0, vec![48]), &[0.4]),
        ("ppeok", Event::Ppeok(0, 1), &[0.25, 0.5, 1.2]),
        ("dung", Event::Ppeok(0, DUNG), &[0.45, 0.65, 1.3, 2.7]),
        ("dung_gold", Event::TakePpeok(0, DUNG, true), &[0.3, 1.2]),
        ("jjok", Event::Jjok(2, 8), &[0.2, 0.6]),
        ("ttadak", Event::Ttadak(0, 10), &[0.1, 0.4]),
        ("sseul", Event::Sseul(0), &[0.7]),
        ("gold", Event::TakePpeok(0, 3, true), &[0.6]),
        ("godori", Event::Combo(0, Combo::Godori), &[1.0]),
        ("dan", Event::Combo(1, Combo::Dan(1)), &[0.8]),
        ("gwang", Event::Combo(2, Combo::Gwang(3)), &[0.6]),
        ("go1", Event::Go(0, 1), &[0.15, 0.4, 0.9]),
        ("go3", Event::Go(0, 3), &[0.15, 0.4, 0.9]),
        ("go5", Event::Go(0, 5), &[0.4, 0.9, 1.6]),
        ("go6", Event::Go(0, 6), &[0.4, 0.9, 1.6]),
        ("stop", Event::Chongtong(0), &[0.5, 1.6]),
        ("nagari", Event::Nagari, &[1.1]),
    ];
    // 패를 내리치는 과정을 시간 순서대로
    let mut app = App::new(20);
    app.audio.muted = true;
    app.game.phase = Phase::Play;
    app.game.turn = 0;
    app.wait = 0.0;
    for _ in 0..60 {
        app.was_my_turn = true;
        app.update(1.0 / 60.0);
    }
    app.draw(&mut gfx, &tex, &art, &scene, &faces);
    save(&gfx, dir, "slam0");
    let c = app.game.players[0].hand.iter().copied().find(|&c| app.game.floor.iter().any(|&f| month(f) == month(c))).unwrap();
    app.game.play(c, true);
    app.wait = 9.0;
    app.slam(&[c]);
    for k in 1..=5 {
        for _ in 0..5 {
            app.update(1.0 / 60.0);
        }
        app.draw(&mut gfx, &tex, &art, &scene, &faces);
        save(&gfx, dir, &format!("slam{k}"));
    }
    // 먹은 패가 아주 많을 때의 배치
    let taken: [Vec<Card>; 3] = [
        vec![0, 1, 2, 3, 5, 6, 7, 8, 9, 10, 11, 13, 14, 15, 18, 19, 22, 23, game::GUKJIN, 48, 49],
        vec![4, 12, 16, 20, 24, 17, 21, 25, 26, 27, 28, 30, 31, 34, 35],
        vec![36, 37, 38, 39, 40, 41, 42, 43],
    ];
    let used = taken.concat();
    app.game.floor.retain(|c| !used.contains(c));
    app.game.deck.retain(|c| !used.contains(c));
    app.game.played.clear();
    for (p, t) in app.game.players.iter_mut().zip(taken) {
        p.hand.retain(|c| !used.contains(c));
        p.taken = t;
    }
    app.game.players[0].hand = app.game.deck.drain(..).chain(std::mem::take(&mut app.game.players[0].hand)).take(7).collect();
    app.game.players[0].hand.sort();
    app.game.players[1].go = 3;
    for _ in 0..90 {
        app.update(1.0 / 60.0);
    }
    app.draw(&mut gfx, &tex, &art, &scene, &faces);
    save(&gfx, dir, "gukjin");
    app.wait = 0.0;
    app.game.phase = Phase::GoStop;
    // 묻는 창은 바닥 열두 자리 어디도 가리지 않는다
    for panel in [ASK_PANEL, GO_PANEL] {
        assert!((0..12).all(|m| panel.y + panel.h < floor_spot(gfx.view(), m).1));
    }
    for go in [0, 2, 5] {
        app.game.players[0].go = go;
        app.go_open = 0.0;
        for frame in 0..60 {
            app.update(1.0 / 60.0);
            if [7, 59].contains(&frame) {
                app.draw(&mut gfx, &tex, &art, &scene, &faces);
                save(&gfx, dir, &format!("panel_go{}_{frame:02}", go + 1));
            }
        }
    }
    app.game.players[0].go = 0;
    app.game.decide(false);
    app.draw(&mut gfx, &tex, &art, &scene, &faces);
    save(&gfx, dir, "panel_over");
    // 결과 창은 내 먹은 패와 손패를 가리지 않는다. 내용이 가장 많을 때도 그려 둔다
    let view = gfx.view();
    assert!(OVER_PANEL.y + OVER_PANEL.h < view.y + view.h - MY_SIDE_H);
    let next = App::next_button();
    assert!(next.y + next.h < OVER_PANEL.y + OVER_PANEL.h);
    let notes = &mut app.game.outcome.as_mut().unwrap().notes;
    while notes.len() < 10 {
        notes.push(notes[0].clone());
    }
    app.money[1] = 0;
    app.draw(&mut gfx, &tex, &art, &scene, &faces);
    save(&gfx, dir, "panel_over_full");
    for (name, event, times) in scenes {
        let mut app = App::new(20);
        app.game.phase = Phase::Play;
        app.game.turn = 0;
        app.audio.muted = true;
        app.wait = 99.0;
        for _ in 0..60 {
            app.update(1.0 / 60.0);
        }
        if name == "go3" {
            app.game.players[0].go = 3;
            app.game.players[1].go = 1;
        }
        app.react(vec![event]);
        let mut now = 0.0;
        for (k, &at) in times.iter().enumerate() {
            while now < at {
                app.update(1.0 / 60.0);
                now += 1.0 / 60.0;
            }
            let start = std::time::Instant::now();
            app.draw(&mut gfx, &tex, &art, &scene, &faces);
            unsafe { SDL_RenderFlush(gfx.r) };
            println!("{name}{k}: {:.1}ms", start.elapsed().as_secs_f32() * 1000.0);
            save(&gfx, dir, &format!("{name}{k}"));
        }
        // 효과는 저절로 끝나야 한다
        for _ in 0..600 {
            app.update(1.0 / 60.0);
        }
        assert!(app.effects.idle() && app.cues.is_empty(), "{name} 효과가 끝나지 않음");
    }
}

/// 고 횟수마다 판에 도는 열기를 그려 두고, 판이 끝나면 식는지 본다
#[test]
#[ignore]
fn render_simmer() {
    let mut gfx = Gfx::new("test", W, H).unwrap();
    let tex = cards::bake_all(&mut gfx);
    let art = Art::new(&gfx);
    let scene = Scenery::new(&gfx);
    let faces = FaceArt::new(&gfx);
    std::fs::create_dir_all("target/effects").unwrap();
    let mut app = App::new(20);
    app.audio.muted = true;
    app.game.phase = Phase::Play;
    app.game.turn = 0;
    let run = |app: &mut App| {
        for _ in 0..300 {
            app.wait = 9.0;
            app.update(1.0 / 60.0);
        }
    };
    for go in 0..=6 {
        app.game.players[1].go = go;
        run(&mut app);
        assert!((app.warmth - go as f32).abs() < 0.05);
        let start = std::time::Instant::now();
        app.draw(&mut gfx, &tex, &art, &scene, &faces);
        unsafe { SDL_RenderFlush(gfx.r) };
        println!("{go}고: {:.1}ms", start.elapsed().as_secs_f32() * 1000.0);
        save(&gfx, "target/effects", &format!("simmer{go}"));
    }
    app.game.phase = Phase::Over;
    run(&mut app);
    assert!(app.warmth < 0.02);
}

/// 고를 부르고 바가지를 쓴 사람의 불만 꺼지고, 새 판에서는 다시 붙을 수 있다
#[test]
#[ignore]
fn go_bak_puts_the_fire_out() {
    let mut gfx = Gfx::new("test", W, H).unwrap();
    let tex = cards::bake_all(&mut gfx);
    let art = Art::new(&gfx);
    let scene = Scenery::new(&gfx);
    let faces = FaceArt::new(&gfx);
    std::fs::create_dir_all("target/effects").unwrap();
    // 고를 부른 횟수와 바가지를 쓸 사람. 이기는 사람은 늘 나다
    for (goes, bak) in [([1, 3, 0], Some(1)), ([0, 0, 2], Some(2)), ([2, 0, 0], None), ([0, 1, 1], None)] {
        let mut app = App::new(20);
        app.audio.muted = true;
        app.game.turn = 0;
        app.game.phase = Phase::GoStop;
        app.game.players[0].taken = vec![0, 8, 28];
        for (p, n) in app.game.players.iter_mut().zip(goes) {
            p.go = n;
        }
        let ev = app.game.decide(false);
        assert_eq!(app.game.outcome.as_ref().unwrap().go_bak, bak);
        app.react(ev);
        for frame in 0..180 {
            if bak == Some(1) && [40, 60, 75, 150].contains(&frame) {
                app.draw(&mut gfx, &tex, &art, &scene, &faces);
                save(&gfx, "target/effects", &format!("douse{frame:03}"));
            }
            app.update(1.0 / 60.0);
        }
        assert_eq!(app.doused.map(|d| d.0), bak);
        assert!(app.doused.is_none_or(|d| d.1 > DOUSE));
        app.new_round();
        assert!(app.doused.is_none());
    }
}

/// 한 차례에 족보를 둘 완성해도 같은 대사를 되풀이하지 않는다
#[test]
#[ignore]
fn two_combos_are_cheered_once() {
    for p in 0..PLAYERS {
        let mut app = App::new(7);
        app.audio.muted = false;
        app.react(vec![Event::Combo(p, Combo::Godori), Event::Combo(p, Combo::Dan(0))]);
        assert!(app.talk > 0.0);
        assert!(app.speech.is_empty());
    }
}

/// 소리를 켠 채 여러 판을 쳐서, 말이 끝나기 전에 다른 말이나 다음 차례가 시작되지 않는지 본다
#[test]
#[ignore]
fn nobody_is_interrupted() {
    let dt = 1.0 / 60.0;
    let mut app = App::new(123);
    app.audio.muted = false;
    app.new_round();
    let (mut rounds, mut lines, mut queued, mut stuck, mut frames) = (0, 0, 0, 0, 0u32);
    let mut state = (Phase::Over, 9, 0);
    while rounds < 60 {
        let (talk, line, waiting) = (app.talk, app.speech.front().copied(), app.speech.len());
        app.update(dt);
        frames += 1;
        if app.talk > talk {
            assert!(talk <= dt + 0.001, "{talk:.2}초 남은 말을 끊음");
            assert!(line.is_none() || app.speech.len() < waiting || waiting == 0, "줄을 건너뜀");
            lines += 1;
        }
        queued = queued.max(app.speech.len());
        let now = (app.game.phase, app.game.turn, app.game.deck.len());
        if now != state {
            assert!(talk <= dt + 0.001, "말하는 중에 {state:?} 에서 {now:?} 로 넘어감");
            (state, stuck) = (now, 0);
        }
        stuck += 1;
        assert!(stuck < 60 * 14, "{now:?} 에서 멈춤");
        if app.wait > 0.0 {
            continue;
        }
        let r = match app.game.phase {
            Phase::Over => {
                rounds += 1;
                App::next_button()
            }
            _ if app.game.turn != 0 => continue,
            Phase::Play => app.hand_rect(0),
            Phase::PickHand | Phase::PickFlip => app.pick_rect(app.game.choices[0]),
            Phase::GoStop => App::go_button(),
            _ => continue,
        };
        tap(&mut app, r.x + 5, r.y + 5);
        if app.asking.is_some() {
            let r = App::shake_button();
            tap(&mut app, r.x + 5, r.y + 5);
        }
        // 누른 순간 바뀐 단계는 말이 끝난 뒤의 일이다
        state = (app.game.phase, app.game.turn, app.game.deck.len());
    }
    println!("판마다 {:.0}초, 대사 {lines}, 가장 긴 줄 {queued}", frames as f32 * dt / rounds as f32);
    assert!(lines > 200);
}

/// 짜 맞춘 판에서 컴퓨터가 화면 진행 속에서도 3고부터 6고까지 부른다
#[test]
#[ignore]
fn computers_climb_to_six_go() {
    for who in 1..PLAYERS {
        let mut app = App::new(40 + who as u64);
        app.audio.muted = true;
        app.first = who;
        let game = Game::with_go(&mut app.rng, who, app.rules);
        app.deal(game, vec![]);
        let mut frames = 0;
        while app.game.players[who].go < 6 {
            if app.my_turn() && app.wait <= 0.0 {
                let c = app.game.players[0].hand[0];
                app.play_card(c, false);
            }
            if !app.game.choices.is_empty() && app.game.turn == 0 {
                app.game.pick(app.game.choices[0]);
            }
            if app.game.phase == Phase::GoStop && app.game.turn == who && app.wait <= 0.0 {
                // 스스로 고르면 멈출 수도 있으니 반드시 고를 부르게 한다
                let ev = app.game.decide(true);
                app.wait = 1.6;
                app.react(ev);
            }
            app.update(1.0 / 60.0);
            frames += 1;
            assert!(frames < 60 * 180 && app.game.phase != Phase::Over, "{who}: {}고에서 멈춤", app.game.players[who].go);
        }
    }
}

/// 실제 판에서 폭탄을 내어 한 장씩 차례로 떨어지는지 보고, 그 과정을 그림으로 남긴다
#[test]
#[ignore]
fn bombs_land_one_by_one() {
    let mut gfx = Gfx::new("test", W, H).unwrap();
    let tex = cards::bake_all(&mut gfx);
    let art = Art::new(&gfx);
    let scene = Scenery::new(&gfx);
    let faces = FaceArt::new(&gfx);
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/target/effects");
    std::fs::create_dir_all(dir).unwrap();
    for (who, n) in [(0, 3), (0, 2), (1, 3), (2, 2)] {
        let mut app = App::new(31);
        app.audio.muted = true;
        deal_bomb(&mut app, who, n);
        let m = app.game.bomb_month().unwrap();
        while app.game.phase == Phase::Play {
            if app.my_turn() {
                let i = app.game.players[0].hand.iter().position(|&c| month(c) == m).unwrap();
                let r = app.hand_rect(i);
                app.draw(&mut gfx, &tex, &art, &scene, &faces);
                save(&gfx, dir, &format!("bomb{who}{n}_ready"));
                app.mouse = (r.x + 5, r.y + 9);
                app.update(1.0 / 60.0);
                app.draw(&mut gfx, &tex, &art, &scene, &faces);
                save(&gfx, dir, &format!("bomb{who}{n}_aim"));
                tap(&mut app, r.x + 5, r.y + 9);
            } else {
                app.update(1.0 / 60.0);
            }
        }
        assert_eq!((app.game.played.len(), app.slams.len()), (n, n));
        let mut hits = vec![];
        let mut left = n;
        for frame in 0..400 {
            app.update(1.0 / 60.0);
            if app.slams.len() < left {
                assert_eq!(app.slams.len(), left - 1, "두 장이 한꺼번에 떨어짐");
                left -= 1;
                hits.push(frame);
            }
            if app.game.phase != Phase::Flip {
                break;
            }
            if frame % 9 == 0 && frame < 150 {
                app.draw(&mut gfx, &tex, &art, &scene, &faces);
                save(&gfx, dir, &format!("bomb{who}{n}_{frame:03}"));
            }
        }
        println!("{who} {n}장: {hits:?} 프레임에 타격");
        assert_eq!(hits.len(), n);
        assert!(hits.windows(2).all(|w| w[1] - w[0] > 12), "타격 사이가 너무 짧음");
    }
}

/// 폭탄 뒤에 모자란 장수만큼 폭탄 패를 쥐고, 누르면 던지고 더미를 뒤집는다
#[test]
#[ignore]
fn bomb_cards_fill_the_hand() {
    let mut gfx = Gfx::new("test", W, H).unwrap();
    let tex = cards::bake_all(&mut gfx);
    let art = Art::new(&gfx);
    let scene = Scenery::new(&gfx);
    let faces = FaceArt::new(&gfx);
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/target/effects");
    std::fs::create_dir_all(dir).unwrap();
    for (who, n) in [(0, 3), (0, 2), (1, 3), (2, 2)] {
        let mut app = App::new(31);
        app.audio.muted = true;
        deal_bomb(&mut app, who, n);
        app.wait = 0.0;
        let m = app.game.bomb_month().unwrap();
        let c = app.game.players[who].hand.iter().copied().find(|&c| month(c) == m).unwrap();
        let ev = app.game.play(c, true);
        app.slam(&app.game.played.clone());
        app.react(ev);
        assert_eq!(app.held(who).len(), 7 - n, "터지기 전에는 보이지 않는다");
        let mut shot = |app: &App, name: &str| {
            app.draw(&mut gfx, &tex, &art, &scene, &faces);
            save(&gfx, dir, &format!("card{who}{n}_{name}"));
        };
        while app.held(who).len() < 6 {
            app.update(1.0 / 60.0);
        }
        for _ in 0..6 {
            app.update(1.0 / 60.0);
        }
        shot(&app, "arm");
        for _ in 0..45 {
            app.update(1.0 / 60.0);
        }
        // 이번 차례를 건너뛰어 다시 그 사람 차례로 만든다
        app.game.phase = Phase::Play;
        app.game.turn = who;
        app.wait = 0.0;
        if who == 0 {
            let first = app.game.players[0].hand.len();
            let r = app.hand_rect(first);
            app.mouse = (r.x + 9, r.y + 30);
            app.update(1.0 / 60.0);
            shot(&app, "held");
            tap(&mut app, r.x + 9, r.y + 30);
        } else {
            shot(&app, "held");
            app.throw_bomb(bomb_card(who, 0));
        }
        assert_eq!((app.game.phase, app.game.players[who].dummies as usize), (Phase::Flip, n - 2));
        assert_eq!(app.held(who).len(), 5);
        for k in 0..60 {
            if k == 9 || k == 18 {
                shot(&app, &format!("throw{k}"));
            }
            app.update(1.0 / 60.0);
        }
        assert!(app.thrown.is_none() && app.game.flipped.is_some() || app.game.phase != Phase::Flip);
    }
}

/// 더미에서 나온 보너스 패도 내리꽂히고, 환호가 끝난 뒤에야 다음 패가 나온다
#[test]
#[ignore]
fn bonus_flips_wait_for_the_cheer() {
    let mut gfx = Gfx::new("test", W, H).unwrap();
    let tex = cards::bake_all(&mut gfx);
    let art = Art::new(&gfx);
    let scene = Scenery::new(&gfx);
    let faces = FaceArt::new(&gfx);
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/target/effects");
    std::fs::create_dir_all(dir).unwrap();
    for who in 0..PLAYERS {
        let mut app = App::new(5);
        app.audio.muted = true;
        app.game.turn = who;
        app.game.phase = Phase::Play;
        for (p, hand) in [vec![4, 20], vec![21, 33], vec![22, 34]].into_iter().enumerate() {
            app.game.players[p].hand = hand;
            app.game.players[p].taken.clear();
        }
        app.game.floor = vec![8, 40];
        // 끝에서부터 뒤집는다: 보너스, 보너스, 짝 없는 12월
        app.game.deck = vec![24, 28, 45, 49, 48];
        let c = app.game.players[who].hand[0];
        app.game.play(c, true);
        app.wait = 0.0;
        let (mut slams, mut cheers) = (vec![], vec![]);
        let mut talking = 0.0;
        for frame in 0..900 {
            let quiet = app.bubbles[who].1;
            app.update(1.0 / 60.0);
            if app.bubbles[who].1 > quiet {
                cheers.push(frame);
                let line = app.lines.iter().find(|l| l.who == who && l.text == app.bubbles[who].0).unwrap();
                talking = frame as f32 / 60.0 + line.secs();
            }
            if let Some(m) = app.slams.first().filter(|m| !slams.iter().any(|&(c, _)| c == m.card)) {
                assert!(frame as f32 / 60.0 >= talking, "환호가 끝나기 전에 다음 패가 나옴");
                slams.push((m.card, frame));
            }
            if frame == slams.last().map_or(0, |s| s.1) + 40 {
                app.draw(&mut gfx, &tex, &art, &scene, &faces);
                save(&gfx, dir, &format!("bonus{who}_{}", slams.len()));
            }
            if app.game.turn != who {
                break;
            }
        }
        println!("{who}: 내리친 때 {slams:?}, 환호 {cheers:?}");
        assert_eq!(slams.iter().map(|s| s.0).collect::<Vec<_>>(), [48, 49, 45]);
        assert_eq!(cheers.len(), 2);
        assert_eq!(app.game.players[who].taken, [48, 49]);
    }
}

/// 판을 시작하면 바닥패가 한 장씩 깔리고, 총통 축하와 정산은 다 깔린 뒤에 한다
#[test]
#[ignore]
fn floor_is_laid_one_by_one() {
    let mut gfx = Gfx::new("test", W, H).unwrap();
    let tex = cards::bake_all(&mut gfx);
    let art = Art::new(&gfx);
    let scene = Scenery::new(&gfx);
    let faces = FaceArt::new(&gfx);
    std::fs::create_dir_all("target/effects").unwrap();
    for chongtong in [false, true] {
        let mut app = App::new(5);
        app.audio.muted = true;
        let (game, ev) = loop {
            let (g, ev) = Game::new(&mut app.rng, 0, 1, app.rules);
            if ev.len() == chongtong as usize && (g.phase == Phase::Over) == chongtong {
                break (g, ev);
            }
        };
        app.deal(game, ev);
        let floor = app.game.floor.clone();
        let (mut frame, mut before, mut laid) = (0, 0, vec![]);
        while app.wait > 0.0 {
            app.update(1.0 / 60.0);
            frame += 1;
            let layout = app.layout();
            let up = floor.iter().filter(|&&c| layout.iter().any(|s| s.card == c && s.face_up)).count();
            assert!(up == before || up == before + 1, "한꺼번에 여러 장이 깔림");
            if up > before {
                laid.push(frame);
                app.draw(&mut gfx, &tex, &art, &scene, &faces);
                save(&gfx, "target/effects", &format!("lay{}", laid.len()));
            }
            before = up;
            if up < 6 || !app.slams.is_empty() {
                assert_eq!(app.money, [START_MONEY; PLAYERS], "다 깔리기 전에 정산함");
                assert!(!app.over(), "다 깔리기 전에 총통이 드러남");
            }
            assert!(frame < 900);
        }
        println!("깔린 때 {laid:?}, 끝 {frame}");
        assert_eq!(laid.len(), 6);
        assert_eq!(app.money != [START_MONEY; PLAYERS], chongtong);
    }
}

/// 바닥에 보너스 패가 깔리면 선이 가져간 뒤에야 더미에서 새 패를 깐다. 또 보너스 패가 나오면 되풀이한다
#[test]
#[ignore]
fn floor_bonus_is_taken_before_the_refill() {
    let mut gfx = Gfx::new("test", W, H).unwrap();
    let tex = cards::bake_all(&mut gfx);
    let art = Art::new(&gfx);
    let scene = Scenery::new(&gfx);
    let faces = FaceArt::new(&gfx);
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/target/effects");
    std::fs::create_dir_all(dir).unwrap();
    let rules = Rules { ssangpi: 3, threepi: 2, ..Rules::default() };
    for who in 0..PLAYERS {
        let mut app = App::new(5);
        app.audio.muted = true;
        app.first = who;
        // 두 장을 가져가고 새로 깐 패에서 또 보너스 패가 나오는 판
        let (game, ev) = loop {
            let (g, ev) = Game::new(&mut app.rng, who, 1, rules);
            if ev.len() == 4 && matches!(&ev[0], Event::Bonus(_, b) if b.len() == 2) && g.phase == Phase::Play {
                break (g, ev);
            }
        };
        let steps: Vec<Vec<Card>> = ev.iter().map(|e| match e {
            Event::Bonus(_, c) | Event::Refill(c) => c.clone(),
            e => panic!("{e:?}"),
        }).collect();
        app.deal(game, ev);
        let face_up = |app: &App, c: Card| {
            let at: Vec<_> = app.layout().into_iter().filter(|s| s.card == c).collect();
            assert_eq!(at.len(), 1, "패 {c} 가 한 곳에만 있어야 한다");
            at[0].face_up
        };
        let (mut frame, mut shot) = (0, 0);
        while app.wait > 0.0 {
            let taken = app.taken(who);
            for pair in steps.chunks(2) {
                let all_taken = pair[0].iter().all(|c| taken.contains(c));
                assert!(all_taken || pair[1].iter().all(|&c| !face_up(&app, c)), "가져가기 전에 새 패가 보임");
            }
            if frame % 40 == 39 {
                app.draw(&mut gfx, &tex, &art, &scene, &faces);
                save(&gfx, dir, &format!("refill{who}_{shot}"));
                shot += 1;
            }
            app.update(1.0 / 60.0);
            frame += 1;
            assert!(frame < 1200);
        }
        assert!(app.refilling().is_empty() && app.slams.is_empty());
        assert!(app.game.floor.iter().all(|&c| face_up(&app, c)));
        assert_eq!(app.taken(who).len(), 3);
        println!("{who}: {:.1}초", frame as f32 / 60.0);
    }
}

/// 손에서 낸 보너스 패도 내리꽂히고, 환호가 끝난 뒤에 가져가며 한 장을 보충한다
#[test]
#[ignore]
fn bonus_from_hand_is_slammed() {
    for who in 0..PLAYERS {
        let mut app = App::new(5);
        app.audio.muted = true;
        app.game.turn = who;
        app.game.phase = Phase::Play;
        app.game.players[who].hand = vec![4, 20, 48];
        app.game.players[who].taken.clear();
        app.game.floor = vec![8, 40];
        app.game.deck = vec![24, 28, 45];
        app.play_card(48, true);
        assert_eq!(app.slams.len(), 1);
        let (mut frame, mut end) = (0, f32::MAX);
        while app.wait > 0.0 {
            let pending = app.held(who).len() == 2 && app.taken(who).is_empty();
            assert!(pending || frame as f32 / 60.0 >= end, "환호가 끝나기 전에 보충함");
            let quiet = app.bubbles[who].1;
            app.update(1.0 / 60.0);
            frame += 1;
            if app.bubbles[who].1 > quiet {
                let line = app.lines.iter().find(|l| l.who == who && l.text == app.bubbles[who].0).unwrap();
                end = frame as f32 / 60.0 + line.secs() - 0.05;
            }
            assert!(frame < 600);
        }
        assert!(end < f32::MAX, "환호하지 않음");
        assert_eq!((app.held(who), app.taken(who)), (vec![4, 20, 45], vec![48]));
    }
}

/// 첫 뻑은 그 자리에서 돈이 오가고, 세 번 뻑은 판을 끝낸다. 돈은 똥 장면이 끝난 뒤 한 번만 움직인다
#[test]
#[ignore]
fn ppeok_rewards() {
    let mut gfx = Gfx::new("test", W, H).unwrap();
    let tex = cards::bake_all(&mut gfx);
    let art = Art::new(&gfx);
    let scene = Scenery::new(&gfx);
    let faces = FaceArt::new(&gfx);
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/target/effects");
    std::fs::create_dir_all(dir).unwrap();
    for who in 0..PLAYERS {
        let mut app = App::new(5);
        app.audio.muted = true;
        let mut money = app.money;
        for nth in 1..=3 {
            app.game.turn = who;
            app.game.phase = Phase::Play;
            app.game.players[who].hand = vec![12, 20, 33];
            app.game.floor = vec![13, 40];
            app.game.deck = vec![24, 28, 14];
            app.game.play(12, true);
            app.game.flip();
            let ev = app.game.resolve();
            app.wait = 0.55;
            app.react(ev);
            assert_eq!(app.money, money, "장면보다 돈이 먼저 움직임");
            let mut frame = 0;
            while app.wait > 0.0 {
                app.update(1.0 / 60.0);
                frame += 1;
                if nth != 2 && frame == 150 {
                    app.draw(&mut gfx, &tex, &art, &scene, &faces);
                    save(&gfx, dir, &format!("ppeok_reward{who}_{nth}"));
                }
                assert!(frame < 600);
            }
            if nth != 2 {
                for (m, won) in money.iter_mut().zip(game::flat_pay(who, 3)) {
                    *m += won;
                }
            }
            assert_eq!(app.money, money);
            assert_eq!(app.game.phase == Phase::Over, nth == 3);
        }
        app.draw(&mut gfx, &tex, &art, &scene, &faces);
        save(&gfx, dir, &format!("ppeok_over{who}"));
    }
}

/// 뺏긴 피는 장면이 끝날 때까지 제자리에 있다가, 가져간 사람에게 끌려간다
#[test]
#[ignore]
fn stolen_pi_is_dragged() {
    let mut gfx = Gfx::new("test", W, H).unwrap();
    let tex = cards::bake_all(&mut gfx);
    let art = Art::new(&gfx);
    let scene = Scenery::new(&gfx);
    let faces = FaceArt::new(&gfx);
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/target/effects");
    std::fs::create_dir_all(dir).unwrap();
    for who in 0..PLAYERS {
        let mut app = App::new(5);
        app.audio.muted = true;
        app.game.turn = who;
        app.game.phase = Phase::Play;
        let piles: [Vec<Card>; PLAYERS] = [vec![2, 3, 6, 7], vec![18, 19, 22, 23], vec![26, 27, 30, 31]];
        for (p, pile) in piles.iter().enumerate() {
            app.game.players[p].taken = pile.clone();
            app.game.players[p].hand = vec![33 + p as Card, 36 + p as Card];
        }
        app.game.players[who].hand = vec![12, 20];
        app.game.floor = vec![8, 40];
        app.game.deck = vec![24, 28, 14];
        app.wait = 9.0;
        for _ in 0..90 {
            app.update(1.0 / 60.0);
        }
        app.game.play(12, true);
        app.game.flip();
        let ev = app.game.resolve();
        let stolen: Vec<(usize, Card)> =
            ev.iter().filter_map(|e| if let Event::Steal(_, from, cards) = e { Some((*from, cards[0])) } else { None }).collect();
        assert_eq!(stolen.len(), 2);
        let scene_ends = 1.5; // 쪽
        let homes: Vec<Sprite> = stolen.iter().map(|&(_, c)| app.sprites[c as usize]).collect();
        app.wait = 0.55;
        app.react(ev);
        let mut frame = 0;
        while app.wait > 0.0 {
            app.update(1.0 / 60.0);
            frame += 1;
            let t = frame as f32 / 60.0;
            for (&(from, c), home) in stolen.iter().zip(&homes) {
                let sp = app.sprites[c as usize];
                if app.drags.iter().any(|d| d.card == c) {
                    assert!(!app.arrived[who].contains(&c), "끌려가는 중인 피를 미리 셈");
                }
                if t < scene_ends - 0.05 {
                    assert!(app.arrived[from].contains(&c));
                    assert!(app.taken(from).contains(&c) && !app.taken(who).contains(&c));
                    assert!((sp.x - home.x).hypot(sp.y - home.y) < 6.0, "장면이 끝나기 전에 움직임");
                }
            }
            if [100, 125, 145].contains(&frame) {
                assert_eq!(app.drags.len(), 2);
                app.draw(&mut gfx, &tex, &art, &scene, &faces);
                save(&gfx, dir, &format!("steal{who}_{frame}"));
            }
            assert!(frame < 600);
        }
        assert!(app.drags.is_empty());
        let layout = app.layout();
        for &(_, c) in &stolen {
            assert!(app.taken(who).contains(&c) && app.arrived[who].contains(&c));
            let (s, sp) = (layout.iter().find(|s| s.card == c).unwrap(), app.sprites[c as usize]);
            assert!((sp.x - s.x as f32).hypot(sp.y - s.y as f32) < 2.0, "끌려간 피가 제자리에 놓이지 않음");
        }
    }
}

/// 규칙 창을 열어 바꾸고, 다음 판에 바꾼 규칙으로 흔들지 묻는지 본다
#[test]
#[ignore]
fn rules_window() {
    let mut gfx = Gfx::new("test", W, H).unwrap();
    let tex = cards::bake_all(&mut gfx);
    let art = Art::new(&gfx);
    let scene = Scenery::new(&gfx);
    let faces = FaceArt::new(&gfx);
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/target/effects");
    std::fs::create_dir_all(dir).unwrap();
    let mut app = App::new(5);
    app.audio.muted = true;
    app.new_round();
    let press = |app: &mut App, r: Rect| tap(app, r.x + 5, r.y + 5);
    let plate = my_plate(app.view());
    press(&mut app, plate);
    assert!(app.settings);
    app.draw(&mut gfx, &tex, &art, &scene, &faces);
    save(&gfx, dir, "rules0");
    let wait = app.wait;
    app.update(0.1);
    assert_eq!(app.wait, wait, "창이 열린 동안 게임이 멈추지 않음");
    for (row, i) in [(0, 0), (2, 4), (4, 3), (5, 2), (6, 1)] {
        press(&mut app, settings::option_rect(row, i));
    }
    let want = Rules { first_ppeok: 0, triple_ppeok: 10, ssangpi: 3, threepi: 2, ask_shake: true, ..Rules::default() };
    assert_eq!(app.rules, want);
    app.draw(&mut gfx, &tex, &art, &scene, &faces);
    save(&gfx, dir, "rules1");
    press(&mut app, settings::close_button());
    assert!(!app.settings);

    app.new_round();
    app.effects.clear();
    app.cues.clear();
    app.game.turn = 0;
    app.game.phase = Phase::Play;
    let used = [12, 13, 14, 20, 48, 49, 50, 51, 52, 8, 40];
    app.game.deck.retain(|c| !used.contains(c));
    for p in &mut app.game.players {
        p.hand.retain(|c| !used.contains(c));
        p.taken.clear();
    }
    app.game.players[0].hand = used[..4].to_vec();
    app.game.players[0].taken = used[4..9].to_vec();
    app.game.floor = used[9..].to_vec();
    app.wait = 0.0;
    for _ in 0..90 {
        app.update(1.0 / 60.0);
    }
    let r = app.hand_rect(0);
    press(&mut app, r);
    assert_eq!((app.asking, app.game.phase), (Some(12), Phase::Play));
    app.draw(&mut gfx, &tex, &art, &scene, &faces);
    save(&gfx, dir, "ask_shake");

    // 손패가 가득하고 먹은 패가 많아도 서로 겹치지 않는다
    let (hand, taken) = (app.game.players[0].hand.clone(), app.game.players[0].taken.clone());
    let all: Vec<Card> = (0..CARDS as Card).filter(|c| !app.game.floor.contains(c)).collect();
    app.game.players[0].hand = all[..7].to_vec();
    app.game.players[0].taken = all[7..34].to_vec();
    let deck = std::mem::take(&mut app.game.deck);
    for p in 1..PLAYERS {
        app.game.players[p].hand.clear();
    }
    app.asking = None;
    app.mouse = (plate.x + 5, plate.y + 5);
    let left = app.hand_rect(0).x;
    for s in app.layout().iter().filter(|s| app.game.players[0].taken.contains(&s.card)) {
        assert!(s.x + (CW as f32 * s.scale) as i32 <= left, "먹은 패가 손패에 가림");
    }
    for _ in 0..90 {
        app.update(1.0 / 60.0);
    }
    app.draw(&mut gfx, &tex, &art, &scene, &faces);
    save(&gfx, dir, "full_hand");
    app.game.players[0].hand = hand;
    app.game.players[0].taken = taken;
    app.game.deck = deck;
    app.asking = Some(12);
    tap(&mut app, 20, 400);
    assert_eq!((app.asking, app.game.phase), (None, Phase::Play));
    press(&mut app, r);
    press(&mut app, App::no_shake_button());
    assert_eq!((app.game.phase, app.game.players[0].shakes), (Phase::Flip, 0));
}

/// 누르고 있는 동안 커서 아래의 손패가 올라오고, 떼면 그 패가 나간다
#[test]
#[ignore]
fn a_card_is_played_on_release() {
    let mut app = App::new(5);
    app.audio.muted = true;
    app.game.turn = 0;
    app.game.phase = Phase::Play;
    app.game.players[0].hand = vec![0, 20, 30];
    app.game.floor = vec![8, 40];
    // 손에 쥔 패가 다른 곳에도 있으면 자리를 잘못 읽는다
    app.game.deck = vec![24, 28, 47];
    for p in 1..PLAYERS {
        app.game.players[p].hand = vec![];
    }
    app.wait = 0.0;
    let at = |app: &App, i| {
        let r = app.hand_rect(i);
        (r.x + 5, r.y + 9)
    };
    let y = |app: &App, c| app.layout().iter().find(|s| s.card == c).unwrap().y;
    let (a, b, out) = (at(&app, 0), at(&app, 1), (20, 400));
    let rest = (y(&app, 0), y(&app, 20));
    // 가리키기만 하면 올라오지 않고, 누르지 않고 떼면 나가지 않는다
    app.mouse = a;
    assert_eq!((y(&app, 0), y(&app, 20)), rest);
    app.release(a.0, a.1);
    // 손패 밖에서 떼거나 규칙 창이 열렸으면 그대로다
    app.click(a.0, a.1);
    assert_eq!((y(&app, 0), y(&app, 20)), (rest.0 - 24, rest.1));
    app.release(out.0, out.1);
    app.click(a.0, a.1);
    app.settings = true;
    app.release(a.0, a.1);
    app.settings = false;
    assert_eq!((app.game.phase, app.game.players[0].hand.len()), (Phase::Play, 3));
    assert_eq!((y(&app, 0), y(&app, 20)), rest);
    // 누른 채로 옮기면 옮겨 간 패가 대신 올라오고, 떼면 그 패가 나간다
    app.click(a.0, a.1);
    app.mouse = b;
    assert_eq!((y(&app, 0), y(&app, 20)), (rest.0, rest.1 - 24));
    app.release(b.0, b.1);
    assert_eq!((app.game.phase, app.game.players[0].hand.clone()), (Phase::Flip, vec![0, 30]));
}

/// 가운데 창에서 고른 패가 그대로 전해지는지 본다
#[test]
#[ignore]
fn pick_in_window() {
    let mut gfx = Gfx::new("test", W, H).unwrap();
    let tex = cards::bake_all(&mut gfx);
    let art = Art::new(&gfx);
    let scene = Scenery::new(&gfx);
    let faces = FaceArt::new(&gfx);
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/target/effects");
    std::fs::create_dir_all(dir).unwrap();
    for which in 0..2 {
        let mut app = App::new(5);
        app.audio.muted = true;
        // 1월 광을 내면 바닥의 홍단과 피 가운데 하나를 고른다
        app.game.turn = 0;
        app.game.phase = Phase::Play;
        app.game.players[0].hand = vec![0, 20, 30];
        app.game.floor = vec![1, 2, 8, 40];
        app.game.deck = vec![24, 28, 47];
        app.game.play(0, true);
        assert_eq!(app.game.phase, Phase::PickHand);
        for _ in 0..60 {
            app.update(1.0 / 60.0);
        }
        let c = app.game.choices[which];
        let r = app.pick_rect(c);
        app.mouse = (r.x + 9, r.y + 9);
        app.draw(&mut gfx, &tex, &art, &scene, &faces);
        save(&gfx, dir, &format!("pick{which}"));
        tap(&mut app, r.x + 9, r.y + 9);
        assert_eq!(app.game.phase, Phase::Flip);
        app.game.flip();
        app.game.resolve();
        assert_eq!(app.game.players[0].taken, [0, c]);
    }
}

/// 표정마다 한 장씩 모아 본다
#[test]
#[ignore]
fn render_faces() {
    let mut gfx = Gfx::new("test", W, H).unwrap();
    let faces = FaceArt::new(&gfx);
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/target/effects");
    std::fs::create_dir_all(dir).unwrap();
    use Mood::*;
    for mood in [Calm, Think, Happy, Laugh, Smug, Shock, Sad, Angry, Tense] {
        gfx.clear(BLACK);
        for who in 0..2 {
            let mut a = Actor::new(0.9);
            a.feel(mood, 0.0, 9.0);
            for _ in 0..70 {
                a.update(1.0 / 60.0, Calm, (0.6, 0.4), if mood == Calm { 0.8 } else { 0.0 });
            }
            assert_eq!(a.mood(), mood);
            faces.draw(&mut gfx, who, &a);
        }
        save(&gfx, dir, &format!("face_{mood:?}"));
    }
}

/// 화면 코드로 여러 판을 끝까지 진행해 효과 때문에 멈추는 곳이 없는지 본다
#[test]
#[ignore]
fn play_rounds() {
    let mut gfx = Gfx::new("test", W, H).unwrap();
    let tex = cards::bake_all(&mut gfx);
    let art = Art::new(&gfx);
    let scene = Scenery::new(&gfx);
    let faces = FaceArt::new(&gfx);
    let mut app = App::new(77);
    app.audio.muted = true;
    app.new_round();
    let (mut rounds, mut waited, mut pair_bombs, mut stinks) = (0, 0, 0, 0);
    let mut state = (Phase::Over, 9, 0, 0, 0, 0);
    let mut asked = 0;
    let (mut longest, mut frames) = (0, 0);
    while rounds < 300 {
        app.update(1.0 / 30.0);
        frames += 1;
        waited += 1;
        // 판이 한 단계라도 나아가면 다시 센다. 가장 긴 효과도 8초 안에는 끝나야 한다
        // 판을 시작할 때는 바닥패가 깔리고 보너스 패를 가져가는 것도 한 단계다
        let turn = app.game.turn;
        let now = (app.game.phase, turn, app.game.deck.len(), app.game.players[turn].hand.len(), app.refilling().len(), app.taken(turn).len());
        if now != state {
            state = now;
            longest = longest.max(waited);
            waited = 0;
        }
        assert!(waited < 30 * 8, "{now:?} 에서 멈춤");
        if frames % 40 == 0 {
            app.draw(&mut gfx, &tex, &art, &scene, &faces);
            stinks += app.game.ppeok_months().count();
        }
        if app.wait > 0.0 {
            continue;
        }
        let at = |r: Rect| (r.x + 5, r.y + 5);
        let (x, y) = match app.game.phase {
            Phase::Over => {
                rounds += 1;
                app.rules = Rules {
                    ssangpi: rounds % 4,
                    threepi: rounds / 4 % 3,
                    double_ppeok: rounds % 2 == 0,
                    ask_shake: rounds % 3 != 0,
                    ..Rules::default()
                };
                at(App::next_button())
            }
            _ if app.game.turn != 0 => continue,
            Phase::Play => match app.game.ai_card(&mut app.rng) {
                Some(c) => {
                    let i = app.game.players[0].hand.iter().position(|&h| h == c).unwrap();
                    at(app.hand_rect(i))
                }
                None => at(app.hand_rect(0)), // 폭탄 패만 남았다
            },
            Phase::PickHand | Phase::PickFlip => at(app.pick_rect(app.game.choices[0])),
            Phase::GoStop => at(App::go_button()),
            _ => continue,
        };
        tap(&mut app, x, y);
        if app.asking.is_some() {
            let r = if rounds % 2 == 0 { App::shake_button() } else { App::no_shake_button() };
            tap(&mut app, r.x + 5, r.y + 5);
            asked += 1;
        }
        pair_bombs += (app.game.played.len() == 2) as u32;
    }
    println!("longest {:.1}s, pair bombs {pair_bombs}, stinks {stinks}, asked {asked}", longest as f32 / 30.0);
    assert!(pair_bombs > 0 && stinks > 0 && asked > 0);
}
