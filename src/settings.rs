//! 집마다 다른 규칙을 고르는 창. 고른 규칙은 파일에 남겨 다음에 켤 때도 쓴다
use crate::game::Rules;
use crate::gfx::{Color, Gfx, Rect, BLACK, WHITE};
use crate::scenery::{mix, Scenery, BRASS, FAINT, PANEL_FILL, PAPER};
use crate::app::W;
use crate::effects::alpha;
use std::path::{Path, PathBuf};

pub struct Row {
    label: &'static str,
    note: &'static str,
    /// 보기와, 그것을 골랐을 때 바뀌는 규칙
    options: &'static [(&'static str, fn(&mut Rules))],
}

pub const ROWS: [Row; 7] = [
    Row {
        label: "첫 뻑",
        note: "첫 차례에 싸면 상대마다 받는 점수",
        options: &[("없음", |r| r.first_ppeok = 0), ("3점", |r| r.first_ppeok = 3), ("5점", |r| r.first_ppeok = 5), ("7점", |r| r.first_ppeok = 7)],
    },
    Row {
        label: "연뻑",
        note: "첫 뻑에 이어 둘째 차례에도 쌌을 때",
        options: &[("없음", |r| r.double_ppeok = false), ("첫 뻑의 2배", |r| r.double_ppeok = true)],
    },
    Row {
        label: "세 번 뻑",
        note: "한 판에 세 번 싸면 이기는 점수",
        options: &[
            ("없음", |r| r.triple_ppeok = 0),
            ("3점", |r| r.triple_ppeok = 3),
            ("5점", |r| r.triple_ppeok = 5),
            ("7점", |r| r.triple_ppeok = 7),
            ("10점", |r| r.triple_ppeok = 10),
        ],
    },
    Row {
        label: "자뻑",
        note: "내가 싼 것을 내가 먹을 때 뺏는 피",
        options: &[("1장씩", |r| r.self_ppeok = 1), ("2장씩", |r| r.self_ppeok = 2)],
    },
    Row {
        label: "보너스 쌍피",
        note: "피 두 장으로 치는 보너스 패",
        options: &[("없음", |r| r.ssangpi = 0), ("1장", |r| r.ssangpi = 1), ("2장", |r| r.ssangpi = 2), ("3장", |r| r.ssangpi = 3)],
    },
    Row {
        label: "보너스 쓰리피",
        note: "피 세 장으로 치는 보너스 패",
        options: &[("없음", |r| r.threepi = 0), ("1장", |r| r.threepi = 1), ("2장", |r| r.threepi = 2)],
    },
    Row {
        label: "흔들기",
        note: "같은 달 세 장을 들고 한 장을 낼 때",
        options: &[("자동으로 흔들기", |r| r.ask_shake = false), ("물어보기", |r| r.ask_shake = true)],
    },
];

impl Row {
    fn chosen(&self, rules: &Rules) -> Option<usize> {
        self.options.iter().position(|(_, set)| {
            let mut r = *rules;
            set(&mut r);
            r == *rules
        })
    }
}

/// 규칙을 남겨 둘 파일
pub fn path() -> Option<PathBuf> {
    let var = |k| std::env::var_os(k).filter(|v| !v.is_empty()).map(PathBuf::from);
    let dir = if cfg!(windows) { var("APPDATA") } else { var("XDG_CONFIG_HOME").or_else(|| Some(var("HOME")?.join(".config"))) };
    Some(dir?.join("sarangbang-gostop").join("rules.txt"))
}

/// 파일이 없거나 모르는 줄이 있으면 그 규칙은 기본값으로 둔다
pub fn load(path: &Path) -> Rules {
    let mut rules = Rules::default();
    for line in std::fs::read_to_string(path).unwrap_or_default().lines() {
        let Some((label, value)) = line.split_once('=') else { continue };
        let row = ROWS.iter().find(|r| r.label == label.trim());
        if let Some((_, set)) = row.and_then(|r| r.options.iter().find(|o| o.0 == value.trim())) {
            set(&mut rules);
        }
    }
    rules
}

pub fn save(path: &Path, rules: &Rules) -> std::io::Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let lines: String = ROWS.iter().filter_map(|r| Some(format!("{}={}\n", r.label, r.options[r.chosen(rules)?].0))).collect();
    std::fs::write(path, lines)
}

const PANEL: Rect = Rect { x: 176, y: 56, w: 928, h: 700 };
const TOP: i32 = 142;
const STEP: i32 = 66;

pub fn option_rect(row: usize, i: usize) -> Rect {
    let (n, gap, room) = (ROWS[row].options.len() as i32, 8, 492);
    let w = (room - gap * (n - 1)) / n;
    Rect::new(576 + i as i32 * (w + gap), TOP + row as i32 * STEP, w, 48)
}

pub fn reset_button() -> Rect {
    Rect::new(336, 670, 290, 60)
}

pub fn close_button() -> Rect {
    Rect::new(654, 670, 290, 60)
}

/// 보기를 눌렀으면 규칙을 바꾸고 참을 돌려준다
pub fn click(rules: &mut Rules, x: i32, y: i32) -> bool {
    for (k, row) in ROWS.iter().enumerate() {
        for (i, (_, set)) in row.options.iter().enumerate() {
            if option_rect(k, i).has(x, y) {
                set(rules);
                return true;
            }
        }
    }
    if reset_button().has(x, y) {
        *rules = Rules::default();
        return true;
    }
    false
}

pub fn draw(gfx: &mut Gfx, scene: &Scenery, rules: &Rules, mouse: (i32, i32)) {
    scene.panel(gfx, PANEL.x, PANEL.y, PANEL.w, PANEL.h);
    gfx.text_center(W / 2, 100, 38, BRASS, "규칙 정하기");
    for (k, row) in ROWS.iter().enumerate() {
        let y = TOP + k as i32 * STEP;
        // 첫 뻑이 없으면 그 2배인 연뻑도 뜻이 없다
        let dim = if row.label == "연뻑" && rules.first_ppeok == 0 { 0.4 } else { 1.0 };
        gfx.text(212, y - 5, 26, alpha(PAPER, dim), row.label);
        gfx.text(212, y + 28, 17, alpha(FAINT, dim * 0.7), row.note);
        let chosen = row.chosen(rules);
        for (i, (text, _)) in row.options.iter().enumerate() {
            let r = option_rect(k, i);
            let on = chosen == Some(i);
            let base = if on { BRASS } else { Color(48, 63, 69, 255) };
            let fill = if r.has(mouse.0, mouse.1) { mix(base, WHITE, 0.14) } else { base };
            // 반투명하게 칠하면 조각의 이음매가 비치므로 바탕색과 섞는다
            gfx.round(r.x, r.y, r.w, r.h, 12, mix(PANEL_FILL, fill, dim));
            gfx.text_center(r.x + r.w / 2, r.y + r.h / 2, 23, alpha(if on { BLACK } else { PAPER }, dim), text);
        }
    }
    gfx.text_center(W / 2, 630, 20, FAINT, "바꾼 규칙은 다음 판부터 적용됩니다");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rules_survive_a_restart() {
        let dir = std::env::temp_dir().join(format!("sarangbang-gostop-rules-{}", std::process::id()));
        let file = dir.join("deep").join("rules.txt");
        assert_eq!(load(&file), Rules::default());
        for (k, row) in ROWS.iter().enumerate() {
            for i in 0..row.options.len() {
                let mut rules = Rules::default();
                let r = option_rect(k, i);
                assert!(click(&mut rules, r.x + 3, r.y + 3));
                assert_eq!(row.chosen(&rules), Some(i));
                save(&file, &rules).unwrap();
                assert_eq!(load(&file), rules);
            }
            assert!(row.chosen(&Rules::default()).is_some(), "{} 의 기본값이 보기에 없음", row.label);
        }
        std::fs::write(&file, "첫 뻑=99점\n엉뚱한 줄\n자뻑 = 1장씩\n").unwrap();
        assert_eq!(load(&file), Rules { self_ppeok: 1, ..Rules::default() });
        std::fs::remove_dir_all(dir).unwrap();
    }
}
