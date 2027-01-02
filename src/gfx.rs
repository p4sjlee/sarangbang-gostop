//! SDL2 + FreeType 최소 FFI 와 그리기 도구
use std::collections::HashMap;
use std::ffi::{c_char, c_int, c_long, c_short, c_uint, c_void, CStr, CString};
use std::ptr::{null, null_mut};
use std::sync::atomic::{AtomicUsize, Ordering};

pub type Ptr = *mut c_void;

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct Rect {
    pub x: c_int,
    pub y: c_int,
    pub w: c_int,
    pub h: c_int,
}

impl Rect {
    pub fn new(x: i32, y: i32, w: i32, h: i32) -> Self {
        Rect { x, y, w, h }
    }
    pub fn has(&self, x: i32, y: i32) -> bool {
        x >= self.x && x < self.x + self.w && y >= self.y && y < self.y + self.h
    }
}

#[repr(C, align(8))]
pub struct Event {
    pub raw: [u8; 56],
}

impl Event {
    pub fn kind(&self) -> u32 {
        self.u32_at(0)
    }
    pub fn u32_at(&self, o: usize) -> u32 {
        u32::from_ne_bytes(self.raw[o..o + 4].try_into().unwrap())
    }
}

#[repr(C)]
pub struct AudioSpec {
    pub freq: c_int,
    pub format: u16,
    pub channels: u8,
    pub silence: u8,
    pub samples: u16,
    pub padding: u16,
    pub size: u32,
    pub callback: Ptr,
    pub userdata: Ptr,
}

#[link(name = "SDL2")]
extern "C" {
    pub fn SDL_Init(flags: u32) -> c_int;
    pub fn SDL_InitSubSystem(flags: u32) -> c_int;
    pub fn SDL_Quit();
    fn SDL_ShowSimpleMessageBox(flags: u32, title: *const c_char, text: *const c_char, win: Ptr) -> c_int;
    pub fn SDL_GetError() -> *const c_char;
    pub fn SDL_SetHint(name: *const c_char, value: *const c_char) -> c_int;
    pub fn SDL_CreateWindow(t: *const c_char, x: c_int, y: c_int, w: c_int, h: c_int, f: u32) -> Ptr;
    fn SDL_ShowWindow(w: Ptr);
    fn SDL_SetWindowSize(win: Ptr, w: c_int, h: c_int);
    fn SDL_SetWindowPosition(win: Ptr, x: c_int, y: c_int);
    fn SDL_SetWindowFullscreen(w: Ptr, flags: u32) -> c_int;
    fn SDL_MinimizeWindow(w: Ptr);
    fn SDL_PushEvent(e: *mut Event) -> c_int;
    fn SDL_GetWindowFlags(w: Ptr) -> u32;
    fn SDL_GetWindowSize(win: Ptr, w: *mut c_int, h: *mut c_int);
    pub fn SDL_CreateRenderer(w: Ptr, index: c_int, flags: u32) -> Ptr;
    fn SDL_GetRendererOutputSize(r: Ptr, w: *mut c_int, h: *mut c_int) -> c_int;
    fn SDL_RenderSetScale(r: Ptr, x: f32, y: f32) -> c_int;
    pub fn SDL_SetRenderDrawColor(r: Ptr, cr: u8, g: u8, b: u8, a: u8) -> c_int;
    pub fn SDL_SetRenderDrawBlendMode(r: Ptr, mode: c_int) -> c_int;
    fn SDL_RenderSetClipRect(r: Ptr, rect: *const Rect) -> c_int;
    pub fn SDL_RenderClear(r: Ptr) -> c_int;
    pub fn SDL_RenderPresent(r: Ptr);
    pub fn SDL_RenderFillRect(r: Ptr, rect: *const Rect) -> c_int;
    pub fn SDL_CreateTexture(r: Ptr, format: u32, access: c_int, w: c_int, h: c_int) -> Ptr;
    fn SDL_DestroyTexture(t: Ptr);
    pub fn SDL_UpdateTexture(t: Ptr, rect: *const Rect, px: *const c_void, pitch: c_int) -> c_int;
    pub fn SDL_SetTextureBlendMode(t: Ptr, mode: c_int) -> c_int;
    pub fn SDL_SetTextureColorMod(t: Ptr, r: u8, g: u8, b: u8) -> c_int;
    pub fn SDL_SetTextureAlphaMod(t: Ptr, a: u8) -> c_int;
    pub fn SDL_SetRenderTarget(r: Ptr, t: Ptr) -> c_int;
    pub fn SDL_RenderCopyEx(r: Ptr, t: Ptr, src: *const Rect, dst: *const Rect, angle: f64, center: Ptr, flip: c_int) -> c_int;
    fn SDL_RenderCopyExF(r: Ptr, t: Ptr, src: *const Rect, dst: *const [f32; 4], angle: f64, center: Ptr, flip: c_int) -> c_int;
    fn SDL_RenderGeometry(r: Ptr, t: Ptr, v: *const Vertex, n: c_int, idx: *const c_int, ni: c_int) -> c_int;
    fn SDL_RenderGetScale(r: Ptr, x: *mut f32, y: *mut f32);
    pub fn SDL_RenderReadPixels(r: Ptr, rect: *const Rect, format: u32, px: *mut c_void, pitch: c_int) -> c_int;
    pub fn SDL_PollEvent(e: *mut Event) -> c_int;
    pub fn SDL_GetTicks() -> u32;
    pub fn SDL_Delay(ms: u32);
    pub fn SDL_OpenAudioDevice(dev: *const c_char, capture: c_int, want: *const AudioSpec, got: *mut AudioSpec, allow: c_int) -> u32;
    pub fn SDL_CloseAudioDevice(dev: u32);
    pub fn SDL_GetAudioDeviceStatus(dev: u32) -> c_int;
    pub fn SDL_PauseAudioDevice(dev: u32, pause: c_int);
    pub fn SDL_QueueAudio(dev: u32, data: *const c_void, len: u32) -> c_int;
    pub fn SDL_ClearQueuedAudio(dev: u32);
    pub fn SDL_GetQueuedAudioSize(dev: u32) -> u32;
}

#[repr(C)]
struct Generic {
    data: Ptr,
    finalizer: Ptr,
}
#[repr(C)]
struct Metrics {
    width: c_long,
    height: c_long,
    hbx: c_long,
    hby: c_long,
    hadv: c_long,
    vbx: c_long,
    vby: c_long,
    vadv: c_long,
}
#[repr(C)]
struct Bitmap {
    rows: c_uint,
    width: c_uint,
    pitch: c_int,
    buffer: *const u8,
    num_grays: u16,
    pixel_mode: u8,
    palette_mode: u8,
    palette: Ptr,
}
#[repr(C)]
struct GlyphSlot {
    library: Ptr,
    face: Ptr,
    next: Ptr,
    glyph_index: c_uint,
    generic: Generic,
    metrics: Metrics,
    linear_h: c_long,
    linear_v: c_long,
    advance: [c_long; 2],
    format: c_uint,
    bitmap: Bitmap,
    bitmap_left: c_int,
    bitmap_top: c_int,
}
#[repr(C)]
struct Face {
    num_faces: c_long,
    face_index: c_long,
    face_flags: c_long,
    style_flags: c_long,
    num_glyphs: c_long,
    family_name: Ptr,
    style_name: Ptr,
    num_fixed_sizes: c_int,
    available_sizes: Ptr,
    num_charmaps: c_int,
    charmaps: Ptr,
    generic: Generic,
    bbox: [c_long; 4],
    units_per_em: u16,
    ascender: c_short,
    descender: c_short,
    height: c_short,
    max_advance_width: c_short,
    max_advance_height: c_short,
    underline_position: c_short,
    underline_thickness: c_short,
    glyph: *mut GlyphSlot,
}

#[link(name = "freetype")]
extern "C" {
    fn FT_Init_FreeType(lib: *mut Ptr) -> c_int;
    fn FT_New_Face(lib: Ptr, path: *const c_char, index: c_long, face: *mut *mut Face) -> c_int;
    fn FT_Set_Pixel_Sizes(face: *mut Face, w: c_uint, h: c_uint) -> c_int;
    fn FT_Load_Char(face: *mut Face, code: std::ffi::c_ulong, flags: i32) -> c_int;
}

const CENTER: c_int = 0x2FFF_0000; // 화면 중앙
/// 테두리 없이 화면 전체를 덮는 창 (SDL_WINDOW_FULLSCREEN_DESKTOP)
const FULLSCREEN: u32 = 0x1001;
/// 작업표시줄로 내려간 창 (SDL_WINDOW_MINIMIZED)
const MINIMIZED: u32 = 0x40;
/// 프로그램을 끝내라는 이벤트 (SDL_QUIT)
pub const QUIT: u32 = 0x100;
const ARGB8888: u32 = 0x1636_2004;
const ACCESS_STATIC: c_int = 0;
const ACCESS_TARGET: c_int = 2;
const BLEND: c_int = 1;
const ADD: c_int = 2;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Color(pub u8, pub u8, pub u8, pub u8);

pub const fn rgb(r: u8, g: u8, b: u8) -> Color {
    Color(r, g, b, 255)
}
pub const WHITE: Color = rgb(255, 255, 255);
pub const BLACK: Color = rgb(20, 18, 16);
pub const RED: Color = rgb(205, 35, 45);
pub const YELLOW: Color = rgb(255, 215, 60);

#[repr(C)]
struct Vertex {
    at: [f32; 2],
    color: Color,
    uv: [f32; 2],
}

/// 그림 하나. 작게 그려도 계단이 지지 않게 1/√2 배씩 줄인 것들을 함께 갖고 있고,
/// 돌려 그려도 가장자리가 매끈하도록 저마다 투명한 테두리 한 점을 둘렀다
pub struct Image {
    /// 텍스처와 테두리를 뺀 크기. 큰 것부터
    levels: Vec<(Ptr, i32, i32)>,
}
pub type Tex = &'static Image;

/// 0..n 의 일을 여러 스레드가 나누어 하고 결과를 차례대로 돌려준다
pub fn share<T: Send>(n: usize, f: impl Fn(usize) -> T + Sync) -> Vec<T> {
    let cores = std::thread::available_parallelism().map_or(2, |n| n.get()).min(16).min(n);
    if cores < 2 {
        return (0..n).map(f).collect();
    }
    let next = AtomicUsize::new(0);
    let work = || {
        let mut done = vec![];
        loop {
            let i = next.fetch_add(1, Ordering::Relaxed);
            if i >= n {
                return done;
            }
            done.push((i, f(i)));
        }
    };
    let mut all: Vec<(usize, T)> = std::thread::scope(|s| {
        let jobs: Vec<_> = (0..cores).map(|_| s.spawn(work)).collect();
        jobs.into_iter().flat_map(|j| j.join().unwrap()).collect()
    });
    all.sort_unstable_by_key(|d| d.0);
    all.into_iter().map(|d| d.1).collect()
}

/// 높이 h 인 그림을 가로로 잘라 만들어 잇는다. row 는 y 번째 줄을 덧붙인다.
/// 일의 양(점의 수 x 점마다의 계산)이 적으면 스레드를 만드는 값이 더 드니 혼자 한다
pub fn by_rows<T: Send + Clone>(h: i32, work: i32, row: impl Fn(i32, &mut Vec<T>) + Sync) -> Vec<T> {
    let band = |from: i32, to: i32| {
        let mut out = vec![];
        (from..to).for_each(|y| row(y, &mut out));
        out
    };
    if work < 100_000 {
        return band(0, h);
    }
    const BANDS: i32 = 32;
    share(BANDS as usize, |k| band(h * k as i32 / BANDS, h * (k as i32 + 1) / BANDS)).concat()
}

/// 색에 불투명도를 곱해 둔 픽셀. 섞어도 투명한 곳의 색이 번지지 않는다
struct Pixels {
    w: i32,
    h: i32,
    px: Vec<[f32; 4]>,
}

impl Pixels {
    fn new(w: i32, h: i32, px: &[u32]) -> Pixels {
        assert_eq!(px.len(), (w * h) as usize);
        let w1 = w as usize;
        let px = by_rows(h, w * h, |y, out| {
            out.extend(px[y as usize * w1..][..w1].iter().map(|&p| {
                let a = (p >> 24) as f32;
                let ch = |s: u32| (p >> s & 255) as f32 / 255.0 * a;
                [a, ch(16), ch(8), ch(0)]
            }))
        });
        Pixels { w, h, px }
    }

    /// 1/√2 배씩 줄여 가며 테두리를 두른 그림들. 큰 것부터
    fn levels(self) -> Vec<(Vec<u32>, i32, i32)> {
        let (w, h) = (self.w, self.h);
        // 두 단계 앞의 것을 반으로 줄여 만든다
        let mut all = vec![self];
        for k in 1.. {
            let size = |v: i32| (v as f32 / 2f32.powf(k as f32 / 2.0)).round() as i32;
            if size(w).min(size(h)) < 6 {
                break;
            }
            let next = all[(k as usize).saturating_sub(2)].shrink(size(w), size(h));
            all.push(next);
        }
        all.iter().map(|p| (p.framed(), p.w, p.h)).collect()
    }

    /// 넓이 평균으로 줄인다
    fn shrink(&self, w: i32, h: i32) -> Pixels {
        // 새 점 하나가 덮는 원래 점들과 그 비율
        let spans = |from: i32, to: i32| -> Vec<Vec<(usize, f32)>> {
            let k = from as f32 / to as f32;
            (0..to)
                .map(|i| {
                    let (a, b) = (i as f32 * k, (i + 1) as f32 * k);
                    (a as i32..(b.ceil() as i32).min(from)).map(|j| (j as usize, (b.min(j as f32 + 1.0) - a.max(j as f32)).max(0.0) / k)).collect()
                })
                .collect()
        };
        let (xs, ys) = (spans(self.w, w), spans(self.h, h));
        let px = by_rows(h, self.w * self.h, |y, out| {
            for col in &xs {
                let mut sum = [0.0; 4];
                for &(y, ky) in &ys[y as usize] {
                    for &(x, kx) in col {
                        let p = self.px[y * self.w as usize + x];
                        (0..4).for_each(|i| sum[i] += p[i] * kx * ky);
                    }
                }
                out.push(sum);
            }
        });
        Pixels { w, h, px }
    }

    /// 투명한 테두리를 두른 ARGB. 투명한 점에는 이웃의 색을 채워 가장자리가 거뭇해지지 않게 한다
    fn framed(&self) -> Vec<u32> {
        let at = |x: i32, y: i32| if (0..self.w).contains(&x) && (0..self.h).contains(&y) { self.px[(y * self.w + x) as usize] } else { [0.0; 4] };
        by_rows(self.h + 2, self.w * self.h, |row, out| {
            let y = row - 1;
            for x in -1..=self.w {
                let p = at(x, y);
                let mut c = p;
                if p[0] < 0.5 {
                    c = [0.0; 4];
                    for (dx, dy) in [(-1, -1), (0, -1), (1, -1), (-1, 0), (1, 0), (-1, 1), (0, 1), (1, 1)] {
                        let q = at(x + dx, y + dy);
                        (0..4).for_each(|i| c[i] += q[i]);
                    }
                }
                let a = c[0].max(0.001);
                let ch = |v: f32| (v / a * 255.0 + 0.5).min(255.0) as u32;
                out.push(((p[0] + 0.5) as u32) << 24 | ch(c[1]) << 16 | ch(c[2]) << 8 | ch(c[3]));
            }
        })
    }
}

struct Glyph {
    tex: Ptr,
    w: i32,
    h: i32,
    left: i32,
    top: i32,
    adv: i32,
}

pub struct Gfx {
    win: Ptr,
    pub r: Ptr,
    face: *mut Face,
    glyphs: HashMap<(char, u32), Glyph>,
    /// 어떤 창에서도 다 보여야 하는 판의 크기
    size: (i32, i32),
    /// 판의 왼쪽 위가 창에서 놓이는 자리 (그리기 좌표)
    origin: (i32, i32),
    /// 여백까지 창에 보이는 범위
    view: Rect,
}

pub fn sdl_error() -> String {
    unsafe { CStr::from_ptr(SDL_GetError()).to_string_lossy().into_owned() }
}

/// 콘솔 없이 실행해도 보이는 오류 창
pub fn error_box(text: &str) {
    eprintln!("{text}");
    if let Ok(t) = CString::new(text) {
        unsafe { SDL_ShowSimpleMessageBox(0x10, c"사랑방 고스톱".as_ptr(), t.as_ptr(), null_mut()) };
    }
}

fn find_font() -> Vec<String> {
    let mut v: Vec<String> = std::env::var("GOSTOP_FONT").into_iter().collect();
    v.extend(
        [
            "/usr/share/fonts/opentype/noto/NotoSansCJK-Bold.ttc",
            "/usr/share/fonts/noto-cjk/NotoSansCJK-Bold.ttc",
            "/usr/share/fonts/google-noto-cjk/NotoSansCJK-Bold.ttc",
            "/usr/share/fonts/truetype/nanum/NanumGothicBold.ttf",
            "/System/Library/Fonts/AppleSDGothicNeo.ttc",
            "C:\\Windows\\Fonts\\malgunbd.ttf",
            "C:\\Windows\\Fonts\\malgun.ttf",
        ]
        .map(String::from),
    );
    v
}

impl Gfx {
    pub fn new(title: &str, w: i32, h: i32) -> Result<Gfx, String> {
        unsafe {
            // 윈도우: 작업표시줄이 16px 아이콘을 늘려 흐려지지 않게, 작은 아이콘도 build.rs 가 넣은 1번에서 32px 로 읽게 한다.
            // SDL_Init 이 창 클래스를 등록하므로 그 전에 정한다
            SDL_SetHint(c"SDL_WINDOWS_INTRESOURCE_ICON".as_ptr(), c"1".as_ptr());
            SDL_SetHint(c"SDL_WINDOWS_INTRESOURCE_ICON_SMALL".as_ptr(), c"1".as_ptr());
            if SDL_Init(0x20) != 0 {
                return Err(sdl_error());
            }
            SDL_SetHint(c"SDL_RENDER_SCALE_QUALITY".as_ptr(), c"1".as_ptr());
            let t = CString::new(title).unwrap();
            // 렌더러를 만들 때 SDL 이 창을 없앴다가 다시 만들 수 있어, 숨겨 두고 준비가 끝나면 show 로 보인다
            let win = SDL_CreateWindow(t.as_ptr(), CENTER, CENTER, w, h, 0x20 | 0x8); // resizable, hidden
            if win.is_null() {
                return Err(sdl_error());
            }
            let mut r = SDL_CreateRenderer(win, -1, 2 | 4 | 8); // accel, vsync, target
            if r.is_null() {
                r = SDL_CreateRenderer(win, -1, 1 | 8);
            }
            if r.is_null() {
                return Err(sdl_error());
            }
            SDL_SetRenderDrawBlendMode(r, BLEND);

            let mut lib = null_mut();
            if FT_Init_FreeType(&mut lib) != 0 {
                return Err("FreeType 초기화 실패".into());
            }
            let mut face = null_mut();
            let found = find_font().iter().any(|p| {
                CString::new(p.as_str()).is_ok_and(|p| FT_New_Face(lib, p.as_ptr(), 0, &mut face) == 0)
            });
            if !found {
                return Err("한글 글꼴이 없습니다. GOSTOP_FONT=/경로/글꼴.ttf 를 지정하세요".into());
            }
            let mut g = Gfx { win, r, face, glyphs: HashMap::new(), size: (w, h), origin: (0, 0), view: Rect::new(0, 0, w, h) };
            g.fit();
            Ok(g)
        }
    }

    /// 최대화면으로 보인다. w, h 는 최대화면을 풀었을 때의 창 크기
    pub fn show(&self, w: i32, h: i32) {
        unsafe {
            SDL_SetWindowSize(self.win, w, h);
            SDL_SetWindowPosition(self.win, CENTER, CENTER);
            SDL_ShowWindow(self.win);
        }
        self.toggle_fullscreen();
    }

    pub fn fullscreen(&self) -> bool {
        unsafe { SDL_GetWindowFlags(self.win) & FULLSCREEN == FULLSCREEN }
    }

    pub fn toggle_fullscreen(&self) {
        let flags = if self.fullscreen() { 0 } else { FULLSCREEN };
        if unsafe { SDL_SetWindowFullscreen(self.win, flags) } != 0 {
            eprintln!("최대화면을 바꾸지 못했습니다: {}", sdl_error());
        }
    }

    pub fn minimize(&self) {
        unsafe { SDL_MinimizeWindow(self.win) };
    }

    pub fn minimized(&self) -> bool {
        unsafe { SDL_GetWindowFlags(self.win) & MINIMIZED != 0 }
    }

    /// 창의 닫기를 누른 것처럼 QUIT 이벤트를 보낸다
    pub fn close(&self) {
        let mut ev = Event { raw: [0; 56] };
        ev.raw[..4].copy_from_slice(&QUIT.to_ne_bytes());
        unsafe { SDL_PushEvent(&mut ev) };
    }

    #[cfg(test)]
    pub fn resize(&mut self, w: i32, h: i32) {
        unsafe { SDL_SetWindowSize(self.win, w, h) };
        self.fit();
    }

    /// 창에 그려지는 실제 점의 수
    pub fn output(&self) -> (i32, i32) {
        let (mut w, mut h) = (0, 0);
        unsafe { SDL_GetRendererOutputSize(self.r, &mut w, &mut h) };
        (w.max(1), h.max(1))
    }

    /// 판이 다 보이는 가장 큰 배율로 창 가운데에 맞춘다. 남는 곳은 view 로 알 수 있다. 매 프레임 그리기 전에 부른다
    pub fn fit(&mut self) {
        let ((w, h), (bw, bh)) = (self.output(), self.size);
        let k = (w as f32 / bw as f32).min(h as f32 / bh as f32);
        unsafe { SDL_RenderSetScale(self.r, k, k) };
        let (vw, vh) = ((w as f32 / k).ceil() as i32, (h as f32 / k).ceil() as i32);
        self.origin = ((vw - bw) / 2, (vh - bh) / 2);
        self.view = Rect::new(-self.origin.0, -self.origin.1, vw, vh);
    }

    pub fn view(&self) -> Rect {
        self.view
    }

    /// 마우스 사건의 창 좌표를 그리기 좌표로
    pub fn locate(&self, x: i32, y: i32) -> (i32, i32) {
        let (mut w, mut h) = (0, 0);
        unsafe { SDL_GetWindowSize(self.win, &mut w, &mut h) };
        let (ow, oh) = self.output();
        let k = self.pixel();
        let f = |v: i32, win: i32, out: i32| (v as f32 * out as f32 / win.max(1) as f32 * k).floor() as i32;
        (f(x, w, ow) - self.origin.0, f(y, h, oh) - self.origin.1)
    }

    /// 여백까지 창 전체를 칠한다
    pub fn cover(&self, c: Color) {
        self.rect(self.view.x, self.view.y, self.view.w, self.view.h, c);
    }

    fn color(&self, c: Color) {
        unsafe {
            SDL_SetRenderDrawColor(self.r, c.0, c.1, c.2, c.3);
        }
    }
    pub fn clear(&self, c: Color) {
        self.color(c);
        unsafe {
            SDL_RenderClear(self.r);
        }
    }
    /// 이 네모 안에만 그린다
    pub fn clip(&self, area: Option<Rect>) {
        let area = area.map(|a| Rect::new(a.x + self.origin.0, a.y + self.origin.1, a.w, a.h));
        unsafe { SDL_RenderSetClipRect(self.r, area.as_ref().map_or(null(), |a| a)) };
    }
    pub fn rect(&self, x: i32, y: i32, w: i32, h: i32, c: Color) {
        if w <= 0 || h <= 0 {
            return; // SDL 은 높이 0 도 한 줄로 그릴 때가 있다
        }
        self.color(c);
        let r = Rect::new(x + self.origin.0, y + self.origin.1, w, h);
        unsafe {
            SDL_RenderFillRect(self.r, &r);
        }
    }
    /// 화면의 한 점이 그리기 좌표로 얼마인가
    fn pixel(&self) -> f32 {
        let (mut x, mut y) = (1.0, 1.0);
        unsafe { SDL_RenderGetScale(self.r, &mut x, &mut y) };
        1.0 / x.max(0.05)
    }

    fn mesh(&self, mut v: Vec<Vertex>, idx: &[c_int], add: bool) {
        for p in &mut v {
            p.at = [p.at[0] + self.origin.0 as f32, p.at[1] + self.origin.1 as f32];
        }
        unsafe {
            SDL_SetRenderDrawBlendMode(self.r, if add { ADD } else { BLEND });
            SDL_RenderGeometry(self.r, null_mut(), v.as_ptr(), v.len() as c_int, idx.as_ptr(), idx.len() as c_int);
            SDL_SetRenderDrawBlendMode(self.r, BLEND);
        }
    }

    /// 볼록한 다각형. 가장자리 한 점 폭을 서서히 옅어지게 해 계단이 보이지 않는다
    pub fn poly(&self, p: &[(f32, f32)], c: Color, add: bool) {
        let n = p.len();
        let f = self.pixel() / 2.0;
        let area: f32 = (0..n).map(|i| p[i].0 * p[(i + 1) % n].1 - p[(i + 1) % n].0 * p[i].1).sum();
        let side = area.signum();
        // 변의 바깥쪽 방향
        let normal = |a: (f32, f32), b: (f32, f32)| {
            let (dx, dy) = (b.0 - a.0, b.1 - a.1);
            let d = dx.hypot(dy).max(1e-4) * side;
            (dy / d, -dx / d)
        };
        let clear = Color(c.0, c.1, c.2, 0);
        let mut v = Vec::with_capacity(n * 2);
        for i in 0..n {
            let (a, b) = (normal(p[(i + n - 1) % n], p[i]), normal(p[i], p[(i + 1) % n]));
            let k = f / (1.0 + a.0 * b.0 + a.1 * b.1).max(0.25);
            let (mx, my) = ((a.0 + b.0) * k, (a.1 + b.1) * k);
            v.push(Vertex { at: [p[i].0 - mx, p[i].1 - my], color: c, uv: [0.0; 2] });
            v.push(Vertex { at: [p[i].0 + mx, p[i].1 + my], color: clear, uv: [0.0; 2] });
        }
        let mut idx = Vec::with_capacity(n * 9);
        for i in 0..n as c_int {
            let j = (i + 1) % n as c_int;
            idx.extend([i * 2, i * 2 + 1, j * 2 + 1, i * 2, j * 2 + 1, j * 2]);
            if i > 0 && j > 0 {
                idx.extend([0, i * 2, j * 2]);
            }
        }
        self.mesh(v, &idx, add);
    }

    /// 위아래 점의 짝을 이은 띠. 위아래 가장자리가 매끈하다
    pub fn band(&self, p: &[((f32, f32), (f32, f32), Color)]) {
        let f = self.pixel() / 2.0;
        let mut v = Vec::with_capacity(p.len() * 4);
        for &(a, b, c) in p {
            let d = (b.0 - a.0).hypot(b.1 - a.1).max(1e-4);
            let (ux, uy) = ((b.0 - a.0) / d, (b.1 - a.1) / d);
            // 한 점보다 얇으면 그만큼 옅게 그린다
            let inner = f.min(d / 2.0);
            let solid = Color(c.0, c.1, c.2, (c.3 as f32 * (d / (f * 2.0)).min(1.0)) as u8);
            let clear = Color(c.0, c.1, c.2, 0);
            for (o, k, color) in [(a, -f, clear), (a, inner, solid), (b, -inner, solid), (b, f, clear)] {
                v.push(Vertex { at: [o.0 + ux * k, o.1 + uy * k], color, uv: [0.0; 2] });
            }
        }
        let mut idx = Vec::with_capacity(p.len() * 18);
        for i in 1..p.len() as c_int {
            for k in 0..3 {
                let (a, b) = ((i - 1) * 4 + k, i * 4 + k);
                idx.extend([a, b, b + 1, a, b + 1, a + 1]);
            }
        }
        self.mesh(v, &idx, false);
    }

    /// 가운데 좌표와 기울기로 놓은 단색 네모
    #[allow(clippy::too_many_arguments)]
    pub fn slab(&self, cx: f32, cy: f32, w: f32, h: f32, angle: f32, c: Color, add: bool) {
        if w <= 0.0 || h <= 0.0 || c.3 == 0 {
            return;
        }
        // 한 점보다 가늘면 한 점 폭으로 옅게
        let px = self.pixel();
        let thin = (w / px).min(1.0) * (h / px).min(1.0);
        let c = Color(c.0, c.1, c.2, (c.3 as f32 * thin) as u8);
        let (w, h) = (w.max(px) / 2.0, h.max(px) / 2.0);
        let (s, k) = angle.to_radians().sin_cos();
        let p = [(-w, -h), (w, -h), (w, h), (-w, h)].map(|(x, y)| (cx + x * k - y * s, cy + x * s + y * k));
        self.poly(&p, c, add);
    }

    pub fn round(&self, x: i32, y: i32, w: i32, h: i32, rad: i32, c: Color) {
        self.round_f([x as f32, y as f32, w as f32, h as f32], rad as f32, c);
    }

    fn round_f(&self, [x, y, w, h]: [f32; 4], rad: f32, c: Color) {
        let rad = rad.min(w / 2.0).min(h / 2.0);
        let n = (rad * 0.7) as i32 + 4;
        let mut p = Vec::with_capacity(4 * (n as usize + 1));
        for (k, (cx, cy)) in [(x + w - rad, y + h - rad), (x + rad, y + h - rad), (x + rad, y + rad), (x + w - rad, y + rad)].into_iter().enumerate() {
            for i in 0..=n {
                let (s, co) = ((k as f32 + i as f32 / n as f32) * std::f32::consts::FRAC_PI_2).sin_cos();
                let q = (cx + co * rad, cy + s * rad);
                // 모서리가 맞닿으면 같은 점이 겹친다
                if p.last().is_none_or(|&(a, b): &(f32, f32)| (a - q.0).hypot(b - q.1) > 0.01) {
                    p.push(q);
                }
            }
        }
        if p.len() > 3 && (p[0].0 - p[p.len() - 1].0).hypot(p[0].1 - p[p.len() - 1].1) < 0.01 {
            p.pop();
        }
        self.poly(&p, c, false);
    }

    pub fn circle(&self, cx: i32, cy: i32, r: i32, c: Color) {
        let d = (2 * r + 1) as f32;
        self.round_f([(cx - r) as f32, (cy - r) as f32, d, d], d / 2.0, c);
    }

    /// ARGB 픽셀로 그림 생성
    pub fn image(&self, w: i32, h: i32, px: &[u32]) -> Tex {
        self.upload(Pixels::new(w, h, px).levels())
    }

    /// 크기가 같은 그림 n 장. 픽셀은 여러 스레드가 나누어 만든다
    pub fn images<P: AsRef<[u32]>>(&self, w: i32, h: i32, n: usize, px: impl Fn(usize) -> P + Sync) -> Vec<Tex> {
        let all = share(n, |i| Pixels::new(w, h, px(i).as_ref()).levels());
        all.into_iter().map(|l| self.upload(l)).collect()
    }

    /// SDL 은 렌더러를 만든 스레드에서만 불러야 한다
    fn upload(&self, levels: Vec<(Vec<u32>, i32, i32)>) -> Tex {
        let levels = levels.into_iter().map(|(px, w, h)| unsafe {
            let (tw, th) = (w + 2, h + 2);
            let t = SDL_CreateTexture(self.r, ARGB8888, ACCESS_STATIC, tw, th);
            SDL_UpdateTexture(t, null(), px.as_ptr().cast(), tw * 4);
            SDL_SetTextureBlendMode(t, BLEND);
            (t, w, h)
        });
        // 그림은 프로그램이 끝날 때까지 쓴다
        Box::leak(Box::new(Image { levels: levels.collect() }))
    }

    fn glyph(&mut self, ch: char, size: u32) -> &Glyph {
        let (r, face) = (self.r, self.face);
        self.glyphs.entry((ch, size)).or_insert_with(|| unsafe {
            let mut g = Glyph { tex: null_mut(), w: 0, h: 0, left: 0, top: 0, adv: size as i32 / 2 };
            FT_Set_Pixel_Sizes(face, 0, size);
            if FT_Load_Char(face, ch as _, 4) != 0 {
                return g; // 4 = FT_LOAD_RENDER
            }
            let s = &*(*face).glyph;
            let bm = &s.bitmap;
            g = Glyph {
                tex: null_mut(),
                w: bm.width as i32,
                h: bm.rows as i32,
                left: s.bitmap_left,
                top: s.bitmap_top,
                adv: (s.advance[0] >> 6) as i32,
            };
            if g.w > 0 && g.h > 0 {
                let mut px = vec![0u32; (g.w * g.h) as usize];
                for y in 0..g.h {
                    for x in 0..g.w {
                        let a = *bm.buffer.offset((y * bm.pitch + x) as isize);
                        px[(y * g.w + x) as usize] = (a as u32) << 24 | 0xFF_FFFF;
                    }
                }
                g.tex = SDL_CreateTexture(r, ARGB8888, ACCESS_STATIC, g.w, g.h);
                SDL_UpdateTexture(g.tex, null(), px.as_ptr().cast(), g.w * 4);
                SDL_SetTextureBlendMode(g.tex, BLEND);
            }
            g
        })
    }

    pub fn text_width(&mut self, s: &str, size: u32) -> i32 {
        s.chars().map(|c| self.glyph(c, size).adv).sum()
    }

    /// y 는 글자 상단
    pub fn text(&mut self, x: i32, y: i32, size: u32, c: Color, s: &str) {
        let r = self.r;
        let (mut pen, y) = (x + self.origin.0, y + self.origin.1);
        for ch in s.chars() {
            let g = self.glyph(ch, size);
            if !g.tex.is_null() {
                let dst = Rect::new(pen + g.left, y + size as i32 - g.top, g.w, g.h);
                unsafe {
                    SDL_SetTextureColorMod(g.tex, c.0, c.1, c.2);
                    SDL_SetTextureAlphaMod(g.tex, c.3);
                    SDL_RenderCopyEx(r, g.tex, null(), &dst, 0.0, null_mut(), 0);
                }
            }
            pen += g.adv;
        }
    }

    pub fn text_center(&mut self, cx: i32, cy: i32, size: u32, c: Color, s: &str) {
        let w = self.text_width(s, size);
        self.text(cx - w / 2, cy - size as i32 * 6 / 10, size, c, s);
    }

    pub fn outlined(&mut self, cx: i32, cy: i32, size: u32, c: Color, s: &str) {
        let d = (size as i32 / 18).max(2);
        // 굵은 외곽선은 촘촘히 돌려 찍어야 모서리가 톱니처럼 보이지 않는다
        let n = if d < 4 { 8 } else { 20 };
        for k in 0..n {
            let (sin, cos) = (k as f32 * std::f32::consts::TAU / n as f32).sin_cos();
            let off = |v: f32| (v * d as f32 * 1.15).round() as i32;
            self.text_center(cx + off(cos), cy + off(sin), size, Color(20, 10, 10, c.3), s);
        }
        self.text_center(cx, cy, size, c, s);
    }

    /// 그리기 결과를 그림으로 만든다
    pub fn bake(&mut self, w: i32, h: i32, draw: impl FnOnce(&mut Gfx)) -> Tex {
        let mut px = vec![0u32; (w * h) as usize];
        let origin = std::mem::replace(&mut self.origin, (0, 0));
        unsafe {
            let t = SDL_CreateTexture(self.r, ARGB8888, ACCESS_TARGET, w, h);
            SDL_SetRenderTarget(self.r, t);
            self.clear(Color(0, 0, 0, 0));
            draw(self);
            if SDL_RenderReadPixels(self.r, null(), ARGB8888, px.as_mut_ptr().cast(), w * 4) != 0 {
                eprintln!("그림을 읽을 수 없음: {}", sdl_error());
            }
            SDL_SetRenderTarget(self.r, null_mut());
            SDL_DestroyTexture(t);
        }
        self.origin = origin;
        // 투명한 바탕에 그린 색에는 불투명도가 곱해져 있으므로 되돌린다
        for p in &mut px {
            let a = (*p >> 24).max(1);
            let ch = |s: u32| ((*p >> s & 255) * 255 / a).min(255) << s;
            *p = *p & 0xFF00_0000 | ch(16) | ch(8) | ch(0);
        }
        self.image(w, h, &px)
    }

    pub fn sprite(&self, t: Tex, dst: Rect, angle: f64, shade: u8) {
        let (w, h) = (dst.w as f32, dst.h as f32);
        self.blit(t, dst.x as f32 + w / 2.0, dst.y as f32 + h / 2.0, w, h, angle as f32, rgb(shade, shade, shade), false);
    }

    /// 가운데 좌표 기준으로 색을 입혀 그린다. add = 빛처럼 더하기
    #[allow(clippy::too_many_arguments)]
    pub fn blit(&self, t: Tex, cx: f32, cy: f32, w: f32, h: f32, angle: f32, c: Color, add: bool) {
        if w < 0.5 || h < 0.5 || c.3 == 0 {
            return;
        }
        // 그릴 크기보다 작지 않은 것 가운데 가장 작은 그림을 쓴다
        let px = self.pixel();
        let fits = |&&(_, tw, th): &&(Ptr, i32, i32)| tw as f32 >= w / px * 0.98 && th as f32 >= h / px * 0.98;
        let &(t, tw, th) = t.levels.iter().rfind(fits).unwrap_or(&t.levels[0]);
        // 투명한 테두리만큼 크게
        let (w, h) = (w * (tw + 2) as f32 / tw as f32, h * (th + 2) as f32 / th as f32);
        let dst = [cx - w / 2.0 + self.origin.0 as f32, cy - h / 2.0 + self.origin.1 as f32, w, h];
        unsafe {
            SDL_SetTextureBlendMode(t, if add { ADD } else { BLEND });
            SDL_SetTextureColorMod(t, c.0, c.1, c.2);
            SDL_SetTextureAlphaMod(t, c.3);
            SDL_RenderCopyExF(self.r, t, null(), &dst, angle as f64, null_mut(), 0);
        }
    }

    pub fn present(&self) {
        unsafe { SDL_RenderPresent(self.r) }
    }
}
