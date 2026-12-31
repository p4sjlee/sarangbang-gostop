#!/usr/bin/env python3
"""assets/lines.tsv 의 대사를 연기 지시가 가능한 음성 모델로 녹음해 assets/voices.bin 으로 묶는다.
개발용 컴퓨터(NVIDIA GPU)에서 한 번만 돌린다. 게임은 완성된 소리만 재생한다.

  python3 -m venv venv && venv/bin/pip install qwen-tts librosa
  venv/bin/python tools/make_voices.py [작업폴더]

대사마다 여러 번 녹음해 발음이 맞고, 그 인물의 목소리에 가깝고, 억양이 살아 있는 것을 고른다.
작업폴더에 wav/<번호>.wav 가 이미 있는 대사는 건너뛴다. 대사를 고쳤으면 그 번호만 지우고 돌리면 된다.
직접 녹음한 소리(24kHz 모노)를 그 이름으로 넣어도 된다.
"""
import concurrent.futures
import difflib
import json
import multiprocessing
import pathlib
import struct
import sys

import librosa
import numpy as np
import soundfile as sf

RATE = 24000
TAKES = 40
BATCH = 40
PERSONA = [
    "20대 후반 한국인 여성. 밝고 생기 있는 또렷한 목소리. 친한 친구들과 화투를 치며 자연스럽게 말하는 일상 대화체이고 억양 변화가 크다.",
    "20대 초반 한국인 남성. 가늘고 높은 톤의 까불까불한 개구쟁이 목소리. 말이 빠르고 과장된 코미디 연기이며 억양이 매우 크게 오르내린다.",
    "성별: 남성. 나이: 75세 노인. 매우 낮고 굵은 저음의 걸걸하고 쉰 남자 할아버지 목소리. 절대 높은 음으로 올라가지 않고 가슴에서 울리는 저음을 유지하며 느긋하고 능청스럽게 말한다.",
]

# 목소리 높이(Hz)의 상한. 할아버지가 여자 목소리로 녹음된 것을 걸러 낸다
TOP_PITCH = [600, 600, 170]
# 높이 상한이 있는 인물은 가장 좋은 녹음 하나를 본보기로 삼아, 대사마다 그 목소리로 이만큼 더 녹음한다
COPIES = 24

# 흥분해서 외치는 상황. 그 대사의 녹음들 가운데 목소리가 높이 올라간 것을 더 쳐준다
# 나와 촐랑이의 go6 은 PERSONA 를 빼고 비명만 지르게 해서 따로 녹음했다. PERSONA 의 말투가 비명을 막기 때문이다.
# 이 스크립트로 다시 만들면 얌전해지니 그 wav 를 지우지 말 것
HOT = ("go3", "go4", "go5", "go6")
# 높이 상한이 있는 인물의 흥분한 대사는 이 상황의 녹음이 이미 있으면 그것을 본보기로 삼아 같은 소리로 만든다
MODEL_CUE = "go3"

ROOT = pathlib.Path(__file__).resolve().parent.parent
WORK = pathlib.Path(sys.argv[1] if len(sys.argv) > 1 else ROOT / "target/voices")


def read_lines():
    for row in (ROOT / "assets/lines.tsv").read_text(encoding="utf-8").splitlines():
        if row and not row.startswith("#"):
            who, cue, text, acting = row.split("\t")
            yield int(who), text, acting, cue in HOT, cue


def split_rumble(y):
    """귀에 들리지 않는 낮은 울림을 뺀 소리와, 울림이 차지하던 몫(0~1)"""
    f = np.fft.rfft(y)
    hz = np.fft.rfftfreq(len(y), 1 / RATE)
    power = np.abs(f) ** 2
    clean = np.fft.irfft(f * np.clip((hz - 60) / 40, 0, 1), len(y)).astype(np.float32)
    return clean, float(power[hz < 60].sum() / (power.sum() + 1e-9))


def cut_tail(y, rest=0.12):
    """말이 끝난 뒤의 숨소리나 잡음을 자른다. 게임은 녹음이 끝나야 다음 차례로 넘어간다"""
    hop = RATE // 100
    rms = np.sqrt(np.mean(y[: len(y) // hop * hop].reshape(-1, hop) ** 2, axis=1))
    end = (int(np.flatnonzero(rms > 0.1 * np.percentile(rms, 95))[-1]) + 1) * hop + int(rest * RATE)
    if len(y) - end < 0.05 * RATE:
        return y
    y = y[:end].copy()
    fade = int(rest * RATE)
    y[-fade:] *= np.linspace(1, 0, fade)
    return y


def trim(y):
    """앞뒤 침묵을 자르고 크기를 맞춘다"""
    if len(y) == 0:
        return y
    y, _ = split_rumble(y)
    y, _ = librosa.effects.trim(y, top_db=32, frame_length=1024, hop_length=128)
    if len(y) == 0:
        return y
    # 사람 귀에 비슷한 크기로: 소리 나는 구간의 평균 크기를 맞추고 꼭대기만 누른다
    loud = np.sqrt(np.mean(y**2)) + 1e-9
    y = np.tanh(y * 0.16 / loud)
    fade = min(len(y) // 4, 240)
    y[:fade] *= np.linspace(0, 1, fade)
    y[-fade * 3 :] *= np.linspace(1, 0, fade * 3)
    return y


def tighten(y, longest=0.2):
    """말 사이의 긴 침묵을 줄여 게임 속도에 맞춘다"""
    keep = int(longest / 2 * RATE)
    parts = librosa.effects.split(y, top_db=30, frame_length=1024, hop_length=128)
    out = []
    for i, (a, b) in enumerate(parts):
        lo = 0 if i == 0 else max(a - keep, (parts[i - 1][1] + a) // 2)
        hi = len(y) if i == len(parts) - 1 else min(b + keep, (b + parts[i + 1][0]) // 2)
        out.append(y[lo:hi])
    return np.concatenate(out) if out else y


def melody(y):
    """억양의 폭: 목소리 높이가 흔들리는 정도(반음)"""
    f0 = librosa.yin(y, fmin=65, fmax=700, sr=RATE, frame_length=1024)
    rms = librosa.feature.rms(y=y, frame_length=1024, hop_length=256)[0][: len(f0)]
    voiced = f0[: len(rms)][rms > 0.3 * rms.max()]
    return float(np.std(12 * np.log2(voiced))) if len(voiced) > 4 else 0.0


def pitch(y):
    """목소리 높이의 가운데값(Hz)"""
    f0, voiced, _ = librosa.pyin(y, fmin=60, fmax=600, sr=RATE, frame_length=2048)
    return float(np.median(f0[voiced])) if voiced.sum() > 4 else 999.0


def only_letters(s):
    return "".join(c for c in s if c.isalnum())


def record(every, wavs):
    import torch
    from qwen_tts import Qwen3TTSModel
    from transformers import pipeline

    def load(kind):
        return Qwen3TTSModel.from_pretrained(f"Qwen/Qwen3-TTS-12Hz-1.7B-{kind}", device_map="cuda:0", dtype=torch.bfloat16)

    todo = [n for n in range(len(every)) if not (wavs / f"{n:02}.wav").exists()]
    lines = [every[n] for n in todo]
    # 녹음만 끝나고 멈췄을 때 이어서 하기 위한 저장소. 대사가 바뀌면 쓰지 않는다
    store = WORK / "takes.npz"
    script = json.dumps([lines, TAKES], ensure_ascii=False)
    saved = np.load(store) if store.exists() else {}
    if "script" in saved and str(saved["script"]) == script:
        flat = [saved[f"arr_{k}"] for k in range(len(lines) * TAKES)]
    else:
        torch.manual_seed(2026)
        model = load("VoiceDesign")
        jobs = [line for line in lines for _ in range(TAKES)]
        flat = []
        for at in range(0, len(jobs), BATCH):
            part = jobs[at : at + BATCH]
            out, rate = model.generate_voice_design(
                text=[t for _, t, *_ in part], language=["Korean"] * len(part),
                instruct=[f"{PERSONA[who]} 지금은 {acting}." for who, _, acting, *_ in part], max_new_tokens=100,
            )
            assert rate == RATE
            flat += [trim(np.asarray(y, dtype=np.float32)) for y in out]
            print(f"녹음 {len(flat)}/{len(jobs)}", flush=True)
        np.savez(store, *flat, script=script)
        del model
        torch.cuda.empty_cache()
    takes = [flat[k : k + TAKES] for k in range(0, len(flat), TAKES)]

    ears = pipeline("automatic-speech-recognition", "openai/whisper-large-v3-turbo", device="cuda:0", dtype=torch.float16)
    base = load("Base")

    def print_of(y):
        e = base.model.extract_speaker_embedding(audio=y, sr=RATE).float().cpu().numpy().ravel()
        return e / np.linalg.norm(e)

    def judge(ns, takes):
        """대사마다 녹음들의 발음 점수, 목소리 특징(탈락이면 None), 억양, 높이"""
        flat = [y for ys in takes for y in ys]
        fits = [0.3 * RATE < len(y) < 4.5 * RATE for y in flat]
        clips = [{"raw": librosa.resample(y, orig_sr=RATE, target_sr=16000) if ok else np.zeros(16000, np.float32), "sampling_rate": 16000}
                 for y, ok in zip(flat, fits)]
        texts = [o["text"] for o in ears(clips, batch_size=32, generate_kwargs={"language": "korean", "task": "transcribe"})]
        with concurrent.futures.ProcessPoolExecutor(6, multiprocessing.get_context("spawn")) as pool:
            tunes, highs = (list(pool.map(f, flat, chunksize=8)) for f in (melody, pitch))
        at, out = 0, []
        for n, ys in zip(ns, takes):
            who, text, *_ = lines[n]
            part = range(at, at + len(ys))
            at += len(ys)
            h = [difflib.SequenceMatcher(None, only_letters(text), only_letters(texts[k])).ratio() if fits[k] else 0.0 for k in part]
            v = [print_of(flat[k]) if fits[k] and highs[k] <= TOP_PITCH[who] else None for k in part]
            print(f"검사 {text} {max(h):.2f} 통과 {sum(e is not None for e in v)}/{len(v)}", flush=True)
            out.append((h, v, [tunes[k] for k in part], [highs[k] for k in part]))
        return out

    def old_prints(who):
        """그 인물의 이미 골라 둔 녹음들의 목소리 특징"""
        return [
            print_of(sf.read(wavs / f"{n:02}.wav", dtype="float32")[0])
            for n, l in enumerate(every) if l[0] == who and n not in todo
        ]

    found = judge(range(len(lines)), takes)
    for who in range(3):
        mine = [n for n, l in enumerate(lines) if l[0] == who]
        if not mine or TOP_PITCH[who] >= 600:
            continue
        # 이미 녹음한 본보기가 있고 모두 흥분한 대사면, 그 목소리로 새로 녹음한 것만 쓴다
        given = [n for n, l in enumerate(every) if l[0] == who and l[4] == MODEL_CUE and n not in todo]
        copy = bool(given) and all(lines[n][3] for n in mine)
        # 본보기: 발음이 맞고, 낮고, 너무 짧지 않으며, 통과한 것들 가운데 가장 전형적인 목소리
        if copy:
            model_ref = (sf.read(wavs / f"{given[0]:02}.wav", dtype="float32")[0], RATE)
            model_text = every[given[0]][1]
            print(f"본보기 {who} {model_text} (이미 있는 녹음)", flush=True)
        else:
            center = np.mean(old_prints(who) or [e for n in mine for e in found[n][1] if e is not None], axis=0)
            best = max(
                ((float(e @ center) - abs(hz - 0.75 * TOP_PITCH[who]) / 200, n, k)
                 for n in mine for k, (h, e, hz) in enumerate(zip(found[n][0], found[n][1], found[n][3]))
                 if e is not None and h > 0.95 and len(takes[n][k]) > 1.2 * RATE),
            )
            _, n0, k0 = best
            model_ref = (takes[n0][k0], RATE)
            sf.write(WORK / f"model{who}.wav", takes[n0][k0], RATE)
            print(f"본보기 {who} {lines[n0][1]} {found[n0][3][k0]:.0f}Hz", flush=True)
            model_text = lines[n0][1]
        prompt = base.create_voice_clone_prompt(ref_audio=model_ref, ref_text=model_text)
        torch.manual_seed(2026)
        jobs, extra = [n for n in mine for _ in range(COPIES)], []
        for at in range(0, len(jobs), BATCH):
            part = jobs[at : at + BATCH]
            out, rate = base.generate_voice_clone(
                text=[lines[n][1] for n in part], language=["Korean"] * len(part), voice_clone_prompt=prompt * len(part), max_new_tokens=100,
            )
            assert rate == RATE
            extra += [trim(np.asarray(y, dtype=np.float32)) for y in out]
            print(f"본보기 목소리로 녹음 {len(extra)}/{len(jobs)}", flush=True)
        extra = [extra[k : k + COPIES] for k in range(0, len(extra), COPIES)]
        for n, ys, more in zip(mine, extra, judge(mine, extra)):
            takes[n] = ys if copy else takes[n] + ys
            found[n] = more if copy else tuple(a + b for a, b in zip(found[n], more))
    heard, voice, tune, high = (list(c) for c in zip(*found))
    for (_, text, *_), v in zip(lines, voice):
        assert any(e is not None for e in v), f"{text}: 알맞은 높이의 녹음이 없음. TAKES 를 늘려야 함"

    for who in range(3):
        mine = [n for n, l in enumerate(lines) if l[0] == who]
        done = old_prints(who)
        if not mine:
            continue
        # 고른 것들의 평균 목소리에 맞춰 다시 고르기를 되풀이해 한 사람 목소리로 모은다
        center = np.mean(done or [e for n in mine for e in voice[n] if e is not None], axis=0)
        for _ in range(6):
            pick = {}
            for n in mine:
                usual = np.median([hz for e, hz in zip(voice[n], high[n]) if e is not None])
                heat = 0.4 if lines[n][3] and TOP_PITCH[who] >= 600 else 0.0
                score = [
                    -9 if e is None else 1.5 * h + float(e @ center) / np.linalg.norm(center) + 0.03 * min(m, 6) + heat * np.log2(hz / usual)
                    for h, e, m, hz in zip(heard[n], voice[n], tune[n], high[n])
                ]
                pick[n] = int(np.argmax(score))
            center = np.mean(done + [voice[n][k] for n, k in pick.items()], axis=0)
        for n, k in pick.items():
            sf.write(wavs / f"{todo[n]:02}.wav", takes[n][k], RATE)
            like = float(voice[n][k] @ center) / np.linalg.norm(center)
            print(f"선택 {todo[n]:02} {who} {lines[n][1]}  발음 {heard[n][k]:.2f} 목소리 {like:.2f} 억양 {tune[n][k]:.1f} 높이 {high[n][k]:.0f}Hz {len(takes[n][k]) / RATE:.2f}초")


def main():
    lines = list(read_lines())
    wavs = WORK / "wav"
    wavs.mkdir(parents=True, exist_ok=True)
    if not all((wavs / f"{n:02}.wav").exists() for n in range(len(lines))):
        record(lines, wavs)
    # 대사 순서대로 [표본 수 u32][16비트 PCM]
    with open(ROOT / "assets/voices.bin", "wb") as f:
        for n in range(len(lines)):
            y, rate = sf.read(wavs / f"{n:02}.wav", dtype="float32")
            assert rate == RATE and y.ndim == 1, f"{n:02}.wav 는 24kHz 모노여야 함"
            # 울림이 섞인 녹음은 그 때문에 침묵이 잘리지 않았고 말소리도 작으니 다시 다듬는다
            if split_rumble(y)[1] > 0.05:
                y = trim(y)
            y = (cut_tail(tighten(y)) * 32000).astype("<i2")
            f.write(struct.pack("<I", len(y)) + y.tobytes())
    print("완료:", ROOT / "assets/voices.bin")


if __name__ == "__main__":
    main()
