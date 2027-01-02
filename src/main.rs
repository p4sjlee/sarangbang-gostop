// 윈도우에서 검은 콘솔 창이 함께 뜨지 않게 한다
#![cfg_attr(not(test), windows_subsystem = "windows")]

mod app;
mod audio;
mod cards;
mod effects;
mod faces;
mod game;
mod gfx;
mod scenery;
mod settings;
mod sfx;
mod update;

use app::{click_tools, draw_tools, draw_update, App, H, W};
use effects::{alpha, Art};
use faces::FaceArt;
use game::Rules;
use gfx::*;
use scenery::{Scenery, BRASS, PAPER};

/// 시작 화면을 보여 주는 시간(초). 누르면 바로 넘어간다
const INTRO: f32 = 4.0;
const INTRO_FADE: f32 = 0.4;
const EMAIL: &str = "p4sjlee@gmail.com";

/// 시작 화면: 부채꼴로 편 오광, 게임 소개, 제작자 이메일. 오른쪽 아래 구석에는 버전
fn draw_intro(gfx: &mut Gfx, tex: &[Tex], t: f32) {
    let a = (t / INTRO_FADE).min((INTRO - t) / INTRO_FADE).clamp(0.0, 1.0);
    for (i, c) in [0, 8, 28, 40, 44].into_iter().enumerate() {
        // 한 장씩 펼쳐진다
        let open = 1.0 - (1.0 - ((t - 0.15 - i as f32 * 0.07) / 0.45).clamp(0.0, 1.0)).powi(3);
        let k = (i as f32 - 2.0) * open;
        gfx.blit(tex[c], 640.0 + k * 104.0, 192.0 + k * k * 11.0, 126.0, 196.0, k * 8.0, alpha(WHITE, a), false);
    }
    gfx.outlined(640, 398, 84, alpha(YELLOW, a), "사랑방 고스톱");
    gfx.text_center(640, 496, 28, alpha(PAPER, a), "촐랑이, 영감님과 함께 치는 3인 고스톱");
    gfx.text_center(640, 556, 22, alpha(PAPER, a * 0.8), "어르신들 심심풀이용으로 만든 무료 게임입니다");
    gfx.text_center(640, 594, 22, alpha(PAPER, a * 0.8), "인터넷 없이도 실행되며 마음껏 퍼다 쓰셔도 됩니다");
    gfx.text_center(640, 672, 24, alpha(BRASS, a), &format!("만든이: 네시에({EMAIL})"));
    gfx.text_center(640, 750, 18, alpha(PAPER, a * 0.55), "아무 곳이나 누르면 바로 시작합니다");
    let version = concat!("v", env!("CARGO_PKG_VERSION"));
    let (view, w) = (gfx.view(), gfx.text_width(version, 16));
    gfx.text(view.x + view.w - w - 16, view.y + view.h - 32, 16, alpha(PAPER, a * 0.55), version);
}

/// 한 프레임을 적어도 8ms 로 맞춘다. 수직동기로 이미 그만큼 기다렸으면 더 쉬지 않는다
fn rest(start: u32) {
    let spent = unsafe { SDL_GetTicks() }.wrapping_sub(start);
    if spent < 8 {
        unsafe { SDL_Delay(8 - spent) };
    }
}

fn main() {
    let mut gfx = match Gfx::new("사랑방 고스톱", W, H) {
        Ok(g) => g,
        Err(e) => {
            error_box(&format!("시작 실패: {e}"));
            std::process::exit(1);
        }
    };
    let tex = cards::bake_all(&mut gfx);
    let art = Art::new(&gfx);
    let scene = Scenery::new(&gfx);
    let faces = FaceArt::new(&gfx);
    let seed = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(1, |d| d.as_nanos() as u64);
    let mut app = App::new(seed);
    app.game.outcome = None;
    app.rules_file = settings::path();
    app.rules = app.rules_file.as_deref().map_or_else(Rules::default, settings::load);
    let mut intro = Some(0.0f32);
    app.updater.check();
    let mut installing = false;
    gfx.show(800, 600);
    let mut last = unsafe { SDL_GetTicks() };
    let mut ev = gfx::Event { raw: [0; 56] };
    'run: loop {
        while unsafe { SDL_PollEvent(&mut ev) } != 0 {
            let at = |e: &gfx::Event| gfx.locate(e.u32_at(20) as i32, e.u32_at(24) as i32);
            match ev.kind() {
                QUIT => break 'run,
                0x400 => app.mouse = at(&ev),
                // 시작 화면에는 단추가 없으니 어디를 눌러도 넘어간다
                0x401 if intro.is_some() => intro = Some(INTRO),
                0x401 if ev.raw[16] == 1 && {
                    let (x, y) = at(&ev);
                    click_tools(&mut app, &gfx, x, y)
                } => {}
                0x401 if ev.raw[16] == 1 => {
                    let (x, y) = at(&ev);
                    app.click(x, y);
                }
                0x402 if ev.raw[16] == 1 => {
                    let (x, y) = at(&ev);
                    app.release(x, y);
                }
                0x300 => match ev.u32_at(20) as u8 {
                    b'm' => app.audio.toggle_mute(),
                    27 if app.settings => app.settings = false,
                    27 if app.asking.is_some() => app.asking = None,
                    27 => gfx.minimize(),
                    _ if intro.is_some() => intro = Some(INTRO),
                    b'r' => app.settings = !app.settings,
                    _ => {}
                },
                _ => {}
            }
        }
        if app.updater.should_quit() {
            break;
        }
        // 다 받아 설치를 시작하면 비밀번호 창이 게임 뒤에 가려지지 않게 한다
        if app.updater.installing() != installing {
            installing = !installing;
            if installing && gfx.fullscreen() {
                gfx.toggle_fullscreen();
            }
        }
        // 내려 둔 동안에는 판과 소리를 멈추고 기다린다
        let minimized = gfx.minimized();
        app.audio.pause(minimized);
        if minimized {
            unsafe { SDL_Delay(50) };
            last = unsafe { SDL_GetTicks() };
            continue;
        }
        gfx.fit();
        app.set_view(gfx.view());
        let now = unsafe { SDL_GetTicks() };
        let dt = (now - last).min(50) as f32 / 1000.0;
        if let Some(t) = &mut intro {
            last = now;
            *t += dt;
            if *t < INTRO {
                scene.draw(&gfx, *t, 1.0, (0, 0));
                draw_intro(&mut gfx, &tex, *t);
                gfx.present();
                rest(now);
                continue;
            }
            intro = None;
            app.new_round();
            app.say(1, "hello");
        }
        app.effects.adapt((now - last) as f32 / 1000.0);
        app.update(dt);
        last = now;
        app.draw(&mut gfx, &tex, &art, &scene, &faces);
        draw_tools(&gfx, app.audio.muted, app.mouse);
        draw_update(&mut gfx, &app);
        gfx.present();
        rest(now);
    }
    drop(app);
    unsafe { SDL_Quit() };
}
