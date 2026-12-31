#!/usr/bin/env bash
# 우분투/데비안 패키지 dist/sarangbang-gostop_<버전>_<아키텍처>.deb 를 만든다.
# 필요: rustup, dpkg-dev, libsdl2-dev, libfreetype-dev
# 빌드한 배포판보다 오래된 배포판에는 설치되지 않을 수 있다.
set -euo pipefail
cd "$(dirname "$0")/.."
VERSION=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml)
ARCH=$(dpkg --print-architecture)
D=$PWD/target/deb
P=$D/root
rm -rf "$D"
mkdir -p "$D/debian" "$P/DEBIAN" dist

cargo build --release
install -Dsm755 target/release/sarangbang-gostop "$P/usr/games/sarangbang-gostop"
install -Dm644 packaging/sarangbang-gostop.desktop "$P/usr/share/applications/sarangbang-gostop.desktop"
install -Dm644 packaging/sarangbang-gostop.png "$P/usr/share/icons/hicolor/256x256/apps/sarangbang-gostop.png"
sed -n '/^## 이용 조건/,$p' README.md > "$D/copyright"
install -Dm644 "$D/copyright" "$P/usr/share/doc/sarangbang-gostop/copyright"
find "$P" -type d -exec chmod 755 {} +

# 실행 파일이 쓰는 라이브러리에서 의존성을 알아낸다
echo "Source: sarangbang-gostop" > "$D/debian/control"
LIBS=$(cd "$D" && dpkg-shlibdeps -O root/usr/games/sarangbang-gostop | sed -n 's/^shlibs:Depends=//p')
cat > "$P/DEBIAN/control" <<EOF
Package: sarangbang-gostop
Version: $VERSION
Architecture: $ARCH
Maintainer: p4sjlee
Installed-Size: $(du -sk "$P/usr" | cut -f1)
Depends: $LIBS, fonts-noto-cjk | fonts-nanum, curl
Recommends: pkexec | policykit-1, xdg-utils
Section: games
Priority: optional
Description: Korean Go-Stop card game against two computer players
 촐랑이, 영감님과 함께 치는 3인 고스톱.
EOF
dpkg-deb --root-owner-group --build "$P" "dist/sarangbang-gostop_${VERSION}_$ARCH.deb"
