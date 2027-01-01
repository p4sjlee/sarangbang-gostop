# 사랑방 고스톱

컴퓨터 두 명(촐랑이, 영감님)과 치는 3인 고스톱입니다. Rust로 만들었고, 외부 crate 없이 SDL2와 FreeType만 씁니다.

어르신들이 심심풀이로 편하게 즐기실 수 있도록 화면을 단순하고 큼직하게 만들었습니다. 인터넷이 없어도 되고, 사양이 낮은 컴퓨터에서도 잘 돌아갑니다.

## 내려받기

[릴리스 페이지](https://github.com/p4sjlee/sarangbang-gostop/releases/latest)에서 받습니다.

- **윈도우 (64비트)**: `sarangbang-gostop-<버전>-setup.exe`를 실행해 설치합니다. 설치할 때 시작프로그램에 포함할지 고를 수 있습니다(기본은 꺼짐). 관리자 권한은 필요 없고, 제거는 윈도우 설정의 앱 목록에서 "사랑방 고스톱"을 찾아 합니다. 서명하지 않은 프로그램이라 SmartScreen 경고가 뜰 수 있습니다.
- **우분투 22.04 이상 (64비트)**: `sarangbang-gostop_<버전>_amd64.deb`를 내려받은 폴더에서 `sudo apt install ./sarangbang-gostop_*_amd64.deb`로 설치합니다. 필요한 라이브러리와 한글 글꼴도 함께 설치됩니다. 제거는 `sudo apt remove sarangbang-gostop`입니다.

게임을 켤 때 새 버전이 있는지 확인해 화면 위에 "새 버전 설치 후 다시 시작" 단추로 알려 줍니다. 누르면 내려받아 바로 설치합니다. 윈도우에서는 게임이 끝나고 설치 중임을 알리는 창만 잠깐 떴다가 새 버전으로 다시 켜지며, 우분투에서는 비밀번호를 넣으면 설치한 뒤 게임을 다시 켭니다. 인터넷이 없으면 확인하지 않고 그대로 실행됩니다.

한글 글꼴을 찾지 못하면 `GOSTOP_FONT=/경로/글꼴.ttf`로 지정합니다. 조작은 마우스로 합니다. 왼쪽 아래 내 이름판을 누르면 뻑 규칙, 보너스 패 장수, 흔들기를 물어볼지 고를 수 있습니다. 게임은 최대화면으로 시작하며, 오른쪽 아래 단추로 소리를 끄거나, 최소화하거나, 창으로 바꾸거나, 게임을 끝낼 수 있습니다. Esc를 눌러도 최소화되며, 최소화한 동안에는 게임과 소리가 멈춥니다.

## 직접 빌드하기

```sh
sudo apt install libsdl2-dev libfreetype-dev   # 우분투/데비안
cargo run --release
```

윈도우(MSVC)에서는 `lib` 폴더를 만들어 `SDL2.lib`, `SDL2.dll`, `freetype.lib`, `freetype.dll`을 넣고 `cargo run --release`를 실행합니다.

라이브러리가 표준 경로에 없으면 `GOSTOP_LIB_DIR`로 지정합니다. 우분투 패키지는 `tools/build_deb.sh`, 윈도우 설치 파일은 리눅스에서 `tools/build_windows.sh`로 만들며 결과는 `dist/`에 생깁니다.

## 버그 신고와 요청

버그를 찾았거나 바라는 기능이 있으면 [이슈](https://github.com/p4sjlee/sarangbang-gostop/issues)에 남겨 주세요.

## 이용 조건

제작: 네시에

마음껏 퍼다 쓰셔도 됩니다. 고쳐 써도 되고, 주변에 나눠 주셔도 됩니다. 고쳐서 배포하더라도 제작자 정보는 그대로 두세요. 다만 다른 분이 만든 그림, 소리, 글꼴, 라이브러리는 아래 자료 출처에 적힌 각각의 조건을 따릅니다.

## 자료 출처

- 화투 그림: Spenĉjo, [SVG Hwatu](https://commons.wikimedia.org/wiki/Category:SVG_Hwatu) (위키미디어 공용), [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/deed.ko). 48장을 골라 144x224 크기의 팔레트 이미지로 변환했습니다(`tools/make_cards.py`). 변환한 그림(`assets/cards.bin`)도 같은 라이선스를 따릅니다. 보너스 패, 폭탄 패, 뒷면, 아이콘(`tools/make_icon.py`)은 직접 그린 것입니다.
- 음성: Qwen3-TTS로 생성 (`tools/make_voices.py`)
- 피 개수 숫자: League Spartan (SIL OFL 1.1)
- 윈도우용에 포함된 라이브러리: SDL2 (zlib), FreeType. Portions of this software are copyright © 2024 The FreeType Project (https://freetype.org). All rights reserved.
