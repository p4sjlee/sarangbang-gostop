//! 소리 출력: 겹쳐 나는 효과음과 미리 녹음해 실행 파일에 넣은 음성.
//! 대사는 assets/lines.tsv, 녹음은 tools/make_voices.py 가 만든 assets/voices.bin
use crate::game::Rng;
use crate::gfx::*;
use crate::sfx::{self, Sfx, RATE};
use std::ptr::{null, null_mut};

const VOICE_RATE: f32 = 24000.0;
/// 소리 장치가 없을 때 다시 열어 보는 간격(초)
const RETRY: f32 = 2.0;
const LINES: &str = include_str!("../assets/lines.tsv");
const VOICES: &[u8] = include_bytes!("../assets/voices.bin");

pub struct Line {
    pub who: usize,
    pub cue: &'static str,
    pub text: &'static str,
    pcm: &'static [u8], // 16비트 리틀 엔디언
}

impl Line {
    /// 녹음 길이(초)
    pub fn secs(&self) -> f32 {
        self.pcm.len() as f32 / 2.0 / VOICE_RATE
    }
}

pub fn lines() -> Vec<Line> {
    let mut rest = VOICES;
    let rows = LINES.lines().filter(|l| !l.is_empty() && !l.starts_with('#'));
    rows.map(|l| {
        let mut f = l.split('\t');
        let (who, cue, text) = (f.next().unwrap(), f.next().unwrap(), f.next().unwrap());
        let (len, tail) = rest.split_first_chunk::<4>().expect("voices.bin 이 lines.tsv 와 맞지 않음");
        let (pcm, tail) = tail.split_at(u32::from_le_bytes(*len) as usize * 2);
        rest = tail;
        Line { who: who.parse().unwrap(), cue, text, pcm }
    })
    .collect()
}

pub struct Audio {
    /// SDL 소리 기능이 켜졌는지
    ready: bool,
    /// 다음에 장치를 살펴볼 때까지 남은 시간(초)
    retry: f32,
    sfx: u32,
    voice: u32,
    /// 말하는 사람과 재생 중인 녹음
    speech: Option<(usize, &'static [u8])>,
    pub muted: bool,
    /// 창을 내려 둔 동안 소리를 멈췄는지. 사용자가 고른 muted 와는 따로다
    paused: bool,
    /// 지금 나고 있는 효과음과 재생 위치
    playing: Vec<(Vec<f32>, usize)>,
    /// 미리 채워 두는 효과음 분량(초). 화면이 느리면 늘려서 끊기지 않게 한다
    ahead: f32,
    rng: Rng,
}

/// 시스템 기본 출력 장치를 연다. 못 열면 0
fn open(rate: f32, paused: bool) -> u32 {
    let want = AudioSpec {
        freq: rate as i32,
        format: 0x8010, // S16LSB
        channels: 1,
        silence: 0,
        samples: 512,
        padding: 0,
        size: 0,
        callback: null_mut(),
        userdata: null_mut(),
    };
    unsafe {
        let d = SDL_OpenAudioDevice(null(), 0, &want, null_mut(), 0);
        if d != 0 {
            SDL_PauseAudioDevice(d, paused as i32);
        }
        d
    }
}

impl Audio {
    pub fn new() -> Audio {
        let mut audio = Audio {
            ready: false,
            retry: 0.0,
            sfx: 0,
            voice: 0,
            speech: None,
            muted: false,
            paused: false,
            playing: vec![],
            ahead: 0.06,
            rng: Rng::new(99),
        };
        audio.connect();
        if audio.sfx == 0 || audio.voice == 0 {
            eprintln!("소리 장치를 열 수 없음: {}", sdl_error());
        }
        audio
    }

    /// 열지 못했거나 도중에 끊긴 장치를 다시 연다. 시작할 때 장치가 잠깐 안 열려도 내내 무음이 되지 않게 한다
    fn connect(&mut self) {
        self.retry = RETRY;
        self.ready = self.ready || unsafe { SDL_InitSubSystem(0x10) == 0 };
        if !self.ready {
            return;
        }
        for (d, rate) in [(&mut self.sfx, RATE), (&mut self.voice, VOICE_RATE)] {
            // 0(SDL_AUDIO_STOPPED)은 장치가 없거나 끊겼다는 뜻이다. 멈춰 둔 장치는 2
            if unsafe { SDL_GetAudioDeviceStatus(*d) } == 0 {
                if *d != 0 {
                    unsafe { SDL_CloseAudioDevice(*d) };
                }
                *d = open(rate, self.paused);
            }
        }
    }

    pub fn play(&mut self, s: Sfx) {
        if !self.muted && self.sfx != 0 {
            self.playing.push((sfx::render(s, &mut self.rng), 0));
        }
    }

    pub fn toggle_mute(&mut self) {
        self.muted = !self.muted;
        if self.muted {
            self.playing.clear();
            unsafe { SDL_ClearQueuedAudio(self.voice) };
        }
    }

    /// 나던 소리를 그 자리에서 멈추거나, 멈춘 데서부터 다시 낸다
    pub fn pause(&mut self, on: bool) {
        if self.paused == on {
            return;
        }
        self.paused = on;
        for d in [self.sfx, self.voice] {
            if d != 0 {
                unsafe { SDL_PauseAudioDevice(d, on as i32) };
            }
        }
    }

    /// 나고 있는 효과음을 섞어 장치에 채운다. 매 프레임 부른다
    pub fn pump(&mut self, dt: f32) {
        self.retry -= dt;
        if self.retry <= 0.0 {
            self.connect();
        }
        self.ahead = (dt * 2.5).clamp(0.06, 0.2).max(self.ahead - dt * 0.05);
        if self.sfx == 0 || self.playing.is_empty() {
            return;
        }
        let queued = unsafe { SDL_GetQueuedAudioSize(self.sfx) } as usize / 2;
        let need = ((self.ahead * RATE) as usize).saturating_sub(queued);
        let mut mix = vec![0.0f32; need];
        for (pcm, pos) in &mut self.playing {
            for (m, v) in mix.iter_mut().zip(&pcm[*pos..]) {
                *m += v;
            }
            *pos = (*pos + need).min(pcm.len());
        }
        self.playing.retain(|(pcm, pos)| *pos < pcm.len());
        // 말하는 동안에는 효과음을 낮춰 대사가 들리게 한다
        let talking = self.voice != 0 && unsafe { SDL_GetQueuedAudioSize(self.voice) } > 0;
        let gain = if talking { 0.6 } else { 0.8 };
        // 여러 소리가 겹쳐도 깨지지 않게 부드럽게 누른다
        let out: Vec<i16> = mix.iter().map(|v| ((v * gain).tanh() * 30000.0) as i16).collect();
        unsafe {
            SDL_QueueAudio(self.sfx, out.as_ptr().cast(), (out.len() * 2) as u32);
        }
    }

    /// 지금 말하는 사람과 그 순간의 말소리 크기(0~1). 입 모양에 쓴다
    pub fn speaking(&self) -> Option<(usize, f32)> {
        let (who, pcm) = self.speech?;
        let left = unsafe { SDL_GetQueuedAudioSize(self.voice) } as usize;
        if self.muted || left == 0 {
            return None;
        }
        let at = pcm.len().saturating_sub(left) & !1;
        let near = &pcm[at..(at + 1600).min(pcm.len())]; // 약 0.03초
        let sum: f32 = near.chunks_exact(2).map(|b| (i16::from_le_bytes([b[0], b[1]]) as f32 / 32768.0).powi(2)).sum();
        Some((who, ((sum / 800.0).sqrt() * 4.5).min(1.0)))
    }

    /// 앞의 말이 아직 남아 있으면 지우지 않고 그 뒤에 잇는다
    pub fn say(&mut self, line: &Line) {
        if !self.muted && self.voice != 0 {
            self.speech = Some((line.who, line.pcm));
            unsafe {
                SDL_QueueAudio(self.voice, line.pcm.as_ptr().cast(), line.pcm.len() as u32);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 말이 끝났는데 녹음이 남아 있으면 그동안 게임이 멈춰 보인다
    #[test]
    fn lines_end_with_the_voice() {
        for l in lines() {
            // 이웃한 표본의 차이만 보면 들리지 않는 낮은 울림은 사라진다
            let y: Vec<f32> = l.pcm.chunks_exact(2).map(|b| i16::from_le_bytes([b[0], b[1]]) as f32).collect();
            let d: Vec<f32> = y.windows(2).map(|w| w[1] - w[0]).collect();
            let loud: Vec<f32> = d.chunks_exact(240).map(|f| (f.iter().map(|v| v * v).sum::<f32>() / 240.0).sqrt()).collect();
            let mut sorted = loud.clone();
            sorted.sort_by(f32::total_cmp);
            let top = sorted[sorted.len() * 95 / 100];
            let quiet = loud.iter().rev().take_while(|&&v| v < top * 0.05).count() as f32 / 100.0;
            assert!(quiet < 0.25, "{} 끝에 조용한 부분이 {quiet:.2}초", l.text);
        }
    }

    /// 창을 내리면 하던 말이 멈췄다가 창이 돌아오면 이어지고, 음소거는 고른 대로 남는다
    #[test]
    #[ignore]
    fn pausing_holds_the_voice() {
        let mut audio = Audio::new();
        if audio.voice == 0 {
            // dummy 드라이버는 장치를 하나만 열어 준다
            audio.voice = audio.sfx;
        }
        assert!(audio.voice != 0, "{}", sdl_error());
        let left = |a: &Audio| unsafe { SDL_GetQueuedAudioSize(a.voice) };
        let all = lines();
        audio.say(all.iter().max_by_key(|l| l.pcm.len()).unwrap());
        audio.pause(true);
        let held = left(&audio);
        assert!(held > 0);
        unsafe { SDL_Delay(300) };
        assert_eq!(left(&audio), held, "멈췄는데 말이 계속됨");
        assert!(!audio.muted);
        audio.pause(false);
        unsafe { SDL_Delay(300) };
        assert!(left(&audio) < held, "창이 돌아왔는데 말이 이어지지 않음");
        audio.toggle_mute();
        audio.pause(true);
        audio.pause(false);
        assert!(audio.muted, "음소거가 풀림");
    }

    /// 장치가 시작할 때 안 열렸거나 도중에 끊겨도 잠시 뒤 다시 연다
    #[test]
    #[ignore]
    fn a_lost_device_is_reopened() {
        let mut audio = Audio::new();
        let alive = |a: &Audio| unsafe { SDL_GetAudioDeviceStatus(a.sfx) } != 0;
        assert!(alive(&audio), "{}", sdl_error());
        for forget in [false, true] {
            unsafe { SDL_CloseAudioDevice(audio.sfx) };
            if forget {
                audio.sfx = 0;
            }
            assert!(!alive(&audio));
            audio.pump(RETRY / 2.0);
            assert!(!alive(&audio), "너무 일찍 다시 열음");
            audio.pump(RETRY);
            assert!(alive(&audio), "{}", sdl_error());
            let same = audio.sfx;
            audio.pump(RETRY * 2.0);
            assert_eq!(audio.sfx, same, "멀쩡한 장치를 다시 열음");
        }
    }

    #[test]
    fn every_line_is_recorded() {
        let all = lines();
        assert_eq!(all.iter().map(|l| l.pcm.len() + 4).sum::<usize>(), VOICES.len());
        for l in &all {
            let secs = l.secs();
            assert!((0.3..4.5).contains(&secs), "{} {secs}초", l.text);
        }
        let shared = [
            "shake", "bonus", "bomb", "ppeok", "jjok", "ttadak", "sseul", "gold", "take", "miss", "combo", "go1", "go2",
            "go3", "go4", "go5", "go6", "chongtong",
        ];
        for who in 0..3 {
            for cue in shared {
                assert!(all.iter().any(|l| l.who == who && l.cue == cue), "{who} {cue}");
            }
        }
        assert!(all.iter().any(|l| (l.who, l.cue) == (1, "hello")) && all.iter().any(|l| (l.who, l.cue) == (2, "nagari")));
    }
}
