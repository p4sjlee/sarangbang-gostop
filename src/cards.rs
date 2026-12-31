//! 화투 앞면은 assets/cards.bin (tools/make_cards.py 가 SVG 원본을 144x224 로 변환한 팔레트 + RLE),
//! 뒷면은 코드로 그린다.
use crate::game::{CARDS, MAX_SSANGPI, MAX_THREEPI};
use crate::effects::{bomb, paint_with};
use crate::gfx::{rgb, Color, Gfx, Tex};
use crate::scenery::{card_back, mix, round_dist};

pub const TW: i32 = 144;
pub const TH: i32 = 224;

/// 형식: 색 수 n, RGBA 팔레트 n개, (반복 횟수, 색 번호) 쌍이 48장 순서대로
const DATA: &[u8] = include_bytes!("../assets/cards.bin");

fn decode() -> Vec<u32> {
    let n = DATA[0] as usize;
    let (pal, rle) = DATA[1..].split_at(n * 4);
    let pal: Vec<u32> = pal
        .chunks_exact(4)
        .map(|c| u32::from_be_bytes([c[3], c[0], c[1], c[2]]))
        .collect();
    let mut px = Vec::with_capacity((TW * TH * 48) as usize);
    for run in rle.chunks_exact(2) {
        px.extend(std::iter::repeat_n(pal[run[1] as usize], run[0] as usize));
    }
    px
}

/// 보너스 쌍피와 쓰리피 (원본 SVG 에 없어 같은 색감으로 그린다)
fn bonus(g: &mut Gfx, name: &str, variant: usize) {
    let (red, ink, white, yellow) = (rgb(239, 29, 30), rgb(0, 0, 0), rgb(255, 255, 255), rgb(253, 208, 0));
    g.round(0, 0, TW, TH, 12, red);
    g.round(8, 8, TW - 16, TH - 16, 10, white);
    let blue = rgb(24, 84, 190);
    let (top, bottom) = [(red, ink), (ink, red), (blue, red), (red, blue), (blue, ink)][variant];
    g.circle(TW / 2, 72, 48, top);
    g.circle(TW / 2, 72, 40, yellow);
    g.text_center(TW / 2, 72, if name.chars().count() > 2 { 27 } else { 36 }, ink, name);
    g.round(18, 138, TW - 36, 62, 10, bottom);
    g.text_center(TW / 2, 169, 34, white, "보너스");
}

/// 폭탄 패: 다른 패와 같은 붉은 테두리 안에 폭탄 그림
fn bomb_face(x: f32, y: f32) -> Option<Color> {
    let d = round_dist(x, y, TW as f32, TH as f32, 12.0);
    if d > 0.0 {
        return None;
    }
    if d > -8.0 {
        return Some(rgb(239, 29, 30));
    }
    let k = 1.32;
    let (cx, cy) = (x - TW as f32 / 2.0, y - TH as f32 / 2.0);
    bomb(cx / k + 47.0, cy / k + 50.0).or_else(|| {
        // 폭탄 뒤로 둥글게 번지는 불빛
        let far = cx.hypot(cy) / 130.0;
        Some(mix(rgb(255, 200, 52), rgb(232, 60, 24), far * far))
    })
}

/// 폭탄 패 그림의 번호
pub const BOMB: usize = CARDS + 1;

/// 0..48 앞면, CARDS 앞까지 보너스 쌍피와 쓰리피, CARDS 뒷면, BOMB 폭탄 패
pub fn bake_all(g: &mut Gfx) -> Vec<Tex> {
    let px = decode();
    let size = (TW * TH) as usize;
    assert_eq!(px.len(), size * 48, "cards.bin 손상");
    let mut v = g.images(TW, TH, 48, |i| &px[i * size..][..size]);
    for i in 0..MAX_SSANGPI + MAX_THREEPI {
        let name = if i < MAX_SSANGPI { "쌍피" } else { "쓰리피" };
        v.push(g.bake(TW, TH, |g| bonus(g, name, i)));
    }
    v.push(paint_with(g, TW, TH, 4, |x, y| card_back(x, y, TW as f32, TH as f32)));
    v.push(paint_with(g, TW, TH, 4, bomb_face));
    v
}
