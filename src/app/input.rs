// 누른 자리를 가려 처리한다
use super::*;

impl App {
    pub(super) fn go_button() -> Rect {
        Rect::new(388, 97, 270, 78)
    }
    pub(super) fn stop_button() -> Rect {
        Rect::new(698, 103, 194, 66)
    }
    pub(super) fn next_button() -> Rect {
        Rect::new(520, 488, 240, 62)
    }

    pub(super) fn shake_button() -> Rect {
        Rect::new(594, 92, 180, 66)
    }
    pub(super) fn no_shake_button() -> Rect {
        Rect::new(788, 92, 180, 66)
    }

    fn click_settings(&mut self, x: i32, y: i32) {
        if settings::close_button().has(x, y) {
            self.audio.play(Sfx::Click);
            self.settings = false;
        } else if settings::click(&mut self.rules, x, y) {
            self.audio.play(Sfx::Click);
            // 남기지 못해도 이번에 켜 둔 동안은 고른 대로 친다
            if let Some(Err(e)) = self.rules_file.as_ref().map(|f| settings::save(f, &self.rules)) {
                eprintln!("규칙을 저장하지 못했습니다: {e}");
            }
        }
    }

    pub fn click(&mut self, x: i32, y: i32) {
        self.mouse = (x, y);
        self.holding = false;
        if self.settings {
            return self.click_settings(x, y);
        }
        if my_plate(self.view()).has(x, y) {
            self.audio.play(Sfx::Click);
            self.settings = true;
            return;
        }
        if let Some(c) = self.asking {
            let shake = Self::shake_button().has(x, y);
            if shake || Self::no_shake_button().has(x, y) {
                self.asking = None;
                self.wait = 0.55;
                self.play_card(c, shake);
            } else if !ASK_PANEL.has(x, y) {
                // 창 밖을 누르면 다른 패를 고를 수 있게 물린다
                self.asking = None;
            }
            return;
        }
        if self.game.phase == Phase::Over {
            if self.wait <= 0.0 && Self::next_button().has(x, y) {
                self.audio.play(Sfx::Click);
                self.new_round();
            }
            return;
        }
        if self.game.turn != 0 || self.wait > 0.0 {
            return;
        }
        match self.game.phase {
            Phase::Play => self.holding = true,
            Phase::PickHand | Phase::PickFlip => {
                if let Some(c) = self.game.choices.iter().copied().find(|&c| self.pick_rect(c).has(x, y)) {
                    self.audio.play(Sfx::Click);
                    self.game.pick(c);
                    self.wait = 0.25;
                }
            }
            Phase::GoStop => {
                let go = Self::go_button().has(x, y);
                if go || Self::stop_button().has(x, y) {
                    let ev = self.game.decide(go);
                    self.wait = 1.4;
                    self.react(ev);
                }
            }
            _ => {}
        }
    }

    /// 단추를 떼면 커서 아래에 들려 있던 손패를 낸다. 손패 밖에서 떼면 내지 않는다
    pub fn release(&mut self, x: i32, y: i32) {
        self.mouse = (x, y);
        let raised = self.raised();
        self.holding = false;
        let Some(c) = raised else { return };
        if is_bomb_card(c) {
            return self.throw_bomb(c);
        }
        if self.game.must_ask_shake(c) {
            self.audio.play(Sfx::Click);
            self.asking = Some(c);
            return;
        }
        self.wait = 0.55;
        self.play_card(c, true);
    }
}

/// 새 버전, 음소거, 최소화, 최대화면, 닫기 단추를 눌렀으면 처리하고 참을 돌려준다
pub fn click_tools(app: &mut App, gfx: &Gfx, x: i32, y: i32) -> bool {
    if mute_button(gfx.view()).has(x, y) {
        app.audio.toggle_mute();
    } else if min_button(gfx.view()).has(x, y) {
        // 누르는 소리를 내면 창이 돌아올 때 뒤늦게 들린다
        gfx.minimize();
        return true;
    } else if quit_button(gfx.view()).has(x, y) {
        gfx.close();
    } else if full_button(gfx.view()).has(x, y) {
        gfx.toggle_fullscreen();
    } else if UPDATE_BUTTON.has(x, y) && app.update_label().is_some() {
        if !app.updater.clickable() {
            return true;
        }
        // 브라우저가 게임 뒤에 가려지지 않게 한다
        if app.updater.opens_page() && gfx.fullscreen() {
            gfx.toggle_fullscreen();
        }
        app.updater.click();
    } else {
        return false;
    }
    app.audio.play(Sfx::Click);
    true
}
