#!/usr/bin/env bash
# 리눅스에서 윈도우(64비트)용 설치 파일 dist/sarangbang-gostop-<버전>-setup.exe 를 만든다.
# 필요: rustup, curl, unzip, python3, nsis (zig 링커, SDL2, FreeType 은 target/win 에 내려받는다)
set -euo pipefail
cd "$(dirname "$0")/.."
SDL=2.32.10
FT=2-13-3
W=$PWD/target/win
OUT=$PWD/target/win/files
VERSION=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml)
SETUP=$PWD/dist/sarangbang-gostop-$VERSION-setup.exe
mkdir -p "$W/lib" "$OUT" dist

[ -x "$W/zig/bin/cargo-zigbuild" ] || { python3 -m venv "$W/zig"; "$W/zig/bin/pip" install -q ziglang cargo-zigbuild; }
if [ ! -f "$W/lib/SDL2.dll" ]; then
    curl -fsSL -o "$W/sdl.zip" "https://github.com/libsdl-org/SDL/releases/download/release-$SDL/SDL2-devel-$SDL-mingw.zip"
    unzip -qoj "$W/sdl.zip" "*/x86_64-w64-mingw32/bin/SDL2.dll" "*/x86_64-w64-mingw32/lib/libSDL2.dll.a" -d "$W/lib"
fi
# FreeType 은 실행 파일 안에 넣는다 (배포된 DLL 은 Visual C++ 재배포 패키지를 요구한다)
if [ ! -f "$W/lib/libfreetype.a" ]; then
    curl -fsSL "https://github.com/freetype/freetype/archive/refs/tags/VER-$FT.tar.gz" | tar xz -C "$W"
    F="$W/freetype-VER-$FT"
    ZIG="$W/zig/bin/python-zig"
    mkdir -p "$W/obj"
    printf 'FT_USE_MODULE( %s )\n' "FT_Driver_ClassRec, tt_driver_class" "FT_Driver_ClassRec, cff_driver_class" \
        "FT_Module_Class, psaux_module_class" "FT_Module_Class, psnames_module_class" "FT_Module_Class, pshinter_module_class" \
        "FT_Module_Class, sfnt_module_class" "FT_Renderer_Class, ft_smooth_renderer_class" > "$W/obj/modules.h"
    for f in base/ftsystem base/ftinit base/ftdebug base/ftbase base/ftbitmap base/ftmm gzip/ftgzip truetype/truetype cff/cff \
        psaux/psaux psnames/psnames pshinter/pshinter sfnt/sfnt smooth/smooth; do
        "$ZIG" cc -target x86_64-windows-gnu -O2 -DFT2_BUILD_LIBRARY -DFT_CONFIG_MODULES_H="<$W/obj/modules.h>" \
            -I"$F/include" -c "$F/src/$f.c" -o "$W/obj/$(basename $f).o" &
    done
    wait
    "$ZIG" ar rcs "$W/lib/libfreetype.a" "$W"/obj/*.o
fi

rustup target add x86_64-pc-windows-gnu
PATH="$W/zig/bin:$PATH" GOSTOP_LIB_DIR="$W/lib" cargo zigbuild --release --target x86_64-pc-windows-gnu
cp target/x86_64-pc-windows-gnu/release/sarangbang-gostop.exe "$W/lib/SDL2.dll" "$OUT/"
# 함께 배포하는 라이브러리의 라이선스
unzip -qojp "$W/sdl.zip" "SDL2-$SDL/LICENSE.txt" > "$OUT/LICENSE-SDL2.txt"
cp "$W/freetype-VER-$FT/docs/FTL.TXT" "$OUT/LICENSE-FreeType.txt"
sed -n '/^## 이용 조건/,$p' README.md > "$OUT/CREDITS.txt"
cd packaging
makensis -V2 -INPUTCHARSET UTF8 "-DVERSION=$VERSION" "-DFILES=$OUT" "-DOUT=$SETUP" sarangbang-gostop.nsi
ls -la "$SETUP"
