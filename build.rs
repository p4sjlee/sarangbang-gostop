// 외부 crate 없이 시스템 SDL2 / FreeType 를 링크한다.
// 라이브러리가 표준 경로에 없으면 GOSTOP_LIB_DIR 로 지정. 윈도우(MSVC)에서는 lib 폴더를 먼저 찾는다.
fn main() {
    println!("cargo:rerun-if-env-changed=GOSTOP_LIB_DIR");
    let is = |key: &str, value: &str| std::env::var(key).as_deref() == Ok(value);
    if let Ok(dir) = std::env::var("GOSTOP_LIB_DIR") {
        println!("cargo:rustc-link-search=native={dir}");
    } else if is("CARGO_CFG_TARGET_OS", "windows") && is("CARGO_CFG_TARGET_ENV", "msvc") {
        use_local_libs();
    }
    if is("CARGO_CFG_TARGET_OS", "macos") {
        for dir in ["/opt/homebrew/lib", "/usr/local/lib"] {
            println!("cargo:rustc-link-search=native={dir}");
        }
    }
    println!("cargo:rerun-if-changed=packaging/sarangbang-gostop.ico");
    if is("CARGO_CFG_TARGET_OS", "windows") && is("CARGO_CFG_TARGET_ARCH", "x86_64") {
        let ico = std::fs::read("packaging/sarangbang-gostop.ico").expect("packaging/sarangbang-gostop.ico");
        let obj = std::path::Path::new(&std::env::var("OUT_DIR").unwrap()).join("icon.o");
        std::fs::write(&obj, icon_object(&ico)).unwrap();
        println!("cargo:rustc-link-arg-bins={}", obj.display());
    }
}

/// lib 폴더의 SDL2, freetype 을 링크하고, 바로 실행되도록 DLL 을 실행 파일 옆에 복사한다
fn use_local_libs() {
    let lib = std::path::Path::new(&std::env::var("CARGO_MANIFEST_DIR").unwrap()).join("lib");
    println!("cargo:rerun-if-changed={}", lib.display());
    if !lib.join("SDL2.lib").exists() || !lib.join("freetype.lib").exists() {
        println!("cargo:warning=lib 폴더에 SDL2.lib, freetype.lib 과 DLL 을 넣거나 GOSTOP_LIB_DIR 을 지정하세요");
        return;
    }
    println!("cargo:rustc-link-search=native={}", lib.display());
    // OUT_DIR 은 target/<프로필>/build/... 아래에 있다
    let out = std::path::PathBuf::from(std::env::var("OUT_DIR").unwrap());
    let profile = out.ancestors().find(|p| p.ends_with("build")).and_then(|p| p.parent()).expect("OUT_DIR");
    for dll in ["SDL2.dll", "freetype.dll"] {
        if let Err(e) = std::fs::copy(lib.join(dll), profile.join(dll)) {
            println!("cargo:warning={dll} 을 복사하지 못함: {e}");
        }
    }
}

/// 실행 파일에 아이콘을 넣는 COFF 목적 파일. rc.exe 나 windres 없이 MSVC 와 MinGW 링커 모두에서 쓴다.
/// SDL 은 실행 파일의 첫 아이콘을 창 아이콘으로도 쓴다.
fn icon_object(ico: &[u8]) -> Vec<u8> {
    const RT_ICON: u32 = 3;
    const RT_GROUP_ICON: u32 = 14;
    const SUBDIR: u32 = 0x8000_0000;
    let u16_at = |o: usize| u16::from_le_bytes(ico[o..o + 2].try_into().unwrap());
    let u32_at = |o: usize| u32::from_le_bytes(ico[o..o + 4].try_into().unwrap()) as usize;
    let n = u16_at(4) as usize;

    // 크기별 그림들과, 마지막에 그 목록. 목록은 .ico 머리와 같되 파일 위치 대신 번호를 쓴다
    let mut group = ico[..6].to_vec();
    let mut data: Vec<Vec<u8>> = Vec::new();
    for i in 0..n {
        let e = 6 + i * 16;
        group.extend(&ico[e..e + 12]);
        group.extend((i as u16 + 1).to_le_bytes());
        data.push(ico[u32_at(e + 12)..][..u32_at(e + 8)].to_vec());
    }
    data.push(group);

    // 종류 → 번호 → 언어 → 자료 순서의 디렉터리
    let dir = |out: &mut Vec<u8>, entries: &[(u32, u32)]| {
        out.extend([0; 14]);
        out.extend((entries.len() as u16).to_le_bytes());
        for (id, to) in entries {
            out.extend(id.to_le_bytes());
            out.extend(to.to_le_bytes());
        }
    };
    let size = |entries: usize| (16 + 8 * entries) as u32;
    let icons = size(2);
    let groups = icons + size(n);
    let langs = groups + size(1);
    let descs = langs + size(1) * (n as u32 + 1);
    let mut sec = Vec::new();
    dir(&mut sec, &[(RT_ICON, SUBDIR | icons), (RT_GROUP_ICON, SUBDIR | groups)]);
    let lang = |i: usize| SUBDIR | (langs + size(1) * i as u32);
    dir(&mut sec, &(0..n).map(|i| (i as u32 + 1, lang(i))).collect::<Vec<_>>());
    dir(&mut sec, &[(1, lang(n))]);
    for i in 0..=n as u32 {
        dir(&mut sec, &[(0x409, descs + 16 * i)]);
    }
    let mut at = descs + 16 * (n as u32 + 1);
    for d in &data {
        for v in [at, d.len() as u32, 0, 0] {
            sec.extend(v.to_le_bytes());
        }
        at += (d.len() as u32).next_multiple_of(8);
    }
    for d in &data {
        sec.extend(d);
        sec.resize(sec.len().next_multiple_of(8), 0);
    }

    // 파일 머리(20) + 섹션 머리(40) + 섹션 + 재배치 + 심볼 하나 + 빈 문자열 표
    let relocs = 60 + sec.len() as u32;
    let mut out = Vec::new();
    out.extend(0x8664u16.to_le_bytes());
    out.extend(1u16.to_le_bytes());
    out.extend(0u32.to_le_bytes());
    out.extend((relocs + 10 * data.len() as u32).to_le_bytes());
    out.extend(1u32.to_le_bytes());
    out.extend([0; 4]);
    out.extend(b".rsrc\0\0\0");
    for v in [0, 0, sec.len() as u32, 60, relocs, 0] {
        out.extend(v.to_le_bytes());
    }
    out.extend((data.len() as u16).to_le_bytes());
    out.extend(0u16.to_le_bytes());
    out.extend(0x4030_0040u32.to_le_bytes()); // 초기화된 자료, 4바이트 정렬, 읽기 전용
    out.extend(sec);
    for i in 0..data.len() as u32 {
        out.extend((descs + 16 * i).to_le_bytes());
        out.extend(0u32.to_le_bytes());
        out.extend(3u16.to_le_bytes()); // IMAGE_REL_AMD64_ADDR32NB
    }
    out.extend(b".rsrc\0\0\0");
    out.extend(0u32.to_le_bytes());
    out.extend(1u16.to_le_bytes());
    out.extend([0, 0, 3, 0]); // 형 없음, static, 보조 기록 없음
    out.extend(4u32.to_le_bytes());
    out
}
