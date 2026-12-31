//! 새 버전 알림과 설치. 외부 crate 없이 시스템의 curl 로 깃허브 릴리스를 확인하고 내려받는다.
//! 오래 걸리는 일은 모두 다른 스레드에서 하므로 게임은 멈추지 않는다. 인터넷이 안 되면 조용히 넘어간다
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};

const RELEASES: &str = "https://github.com/p4sjlee/sarangbang-gostop/releases";
/// 우분투 패키지가 설치하는 자리. 여기서 실행했을 때만 패키지로 업데이트한다
const DEB_EXE: &str = "/usr/games/sarangbang-gostop";

type Version = [u32; 3];

#[derive(Clone, PartialEq, Debug)]
enum State {
    /// 새 버전이 없거나 아직 모른다
    Idle,
    Found(Version),
    Loading,
    /// 받아 두었지만 비밀번호 창을 닫아 설치하지 않은 파일
    Ready(PathBuf),
    /// 설치하는 중. 우분투에서는 비밀번호부터 묻는다
    Installing,
    /// 여기서는 설치할 수 없어 릴리스 페이지를 열어 준다
    Page,
    /// 설치 프로그램이나 새 버전을 띄웠으니 게임을 끝낼 차례
    Quit,
}

#[derive(Clone)]
pub struct Updater {
    state: Arc<Mutex<State>>,
}

impl Updater {
    pub fn new() -> Updater {
        Updater { state: Arc::new(Mutex::new(State::Idle)) }
    }

    fn get(&self) -> State {
        self.state.lock().unwrap().clone()
    }

    fn set(&self, s: State) {
        *self.state.lock().unwrap() = s;
    }

    /// 새 버전이 있는지 뒤에서 알아본다. 지난번에 받아 둔 설치 파일은 지운다
    pub fn check(&self) {
        let me = self.clone();
        std::thread::spawn(move || {
            if let Some(dir) = folder() {
                let _ = std::fs::remove_dir_all(dir);
            }
            if let Some(v) = latest().filter(|&v| Some(v) > parse(env!("CARGO_PKG_VERSION"))) {
                me.set(State::Found(v));
            }
        });
    }

    /// 단추에 적을 말. 알릴 것이 없으면 None
    pub fn label(&self) -> Option<String> {
        Some(match self.get() {
            State::Idle | State::Quit => return None,
            State::Found(v) => format!("새 버전 {} 설치 후 다시 시작", dotted(v)),
            State::Loading => "새 버전을 받는 중...".into(),
            State::Ready(_) => "새 버전 설치 후 다시 시작".into(),
            State::Installing => "새 버전을 설치하는 중...".into(),
            State::Page => "새 버전 받는 곳 열기".into(),
        })
    }

    /// 누를 수 있는가. 받거나 설치하는 동안에는 기다리기만 한다
    pub fn clickable(&self) -> bool {
        matches!(self.get(), State::Found(_) | State::Ready(_) | State::Page)
    }

    /// 누르면 브라우저가 뜨는가. 그때는 최대화면을 풀어야 가려지지 않는다
    pub fn opens_page(&self) -> bool {
        self.get() == State::Page
    }

    /// 설치하는 중인가. 비밀번호 창이 뜨므로 이때도 최대화면을 풀어야 한다
    pub fn installing(&self) -> bool {
        self.get() == State::Installing
    }

    pub fn should_quit(&self) -> bool {
        self.get() == State::Quit
    }

    /// 새 버전을 받아 바로 설치까지 한다
    pub fn click(&self) {
        let me = self.clone();
        match self.get() {
            State::Found(v) => {
                let Some(name) = asset(v) else {
                    self.set(State::Page);
                    return;
                };
                self.set(State::Loading);
                std::thread::spawn(move || {
                    let Some(file) = download(v, &name) else {
                        me.set(State::Page);
                        return;
                    };
                    me.set(State::Installing);
                    me.set(install(file));
                });
            }
            State::Ready(file) => {
                self.set(State::Installing);
                std::thread::spawn(move || me.set(install(file)));
            }
            State::Page => open_page(),
            _ => {}
        }
    }

    #[cfg(test)]
    pub fn pretend_found(&self) {
        self.set(State::Found([9, 8, 7]));
    }
}

fn dotted(v: Version) -> String {
    v.map(|n| n.to_string()).join(".")
}

/// "0.3.0" 처럼 숫자 셋인 것만 받는다. 이 값으로 주소와 파일 이름을 만든다
fn parse(s: &str) -> Option<Version> {
    let v: Vec<u32> = s.split('.').map(|n| n.parse().ok()).collect::<Option<_>>()?;
    v.try_into().ok()
}

/// releases/latest 가 넘겨주는 주소 .../releases/tag/v0.3.0 에서 버전을 읽는다
fn version_in(url: &str) -> Option<Version> {
    parse(url.trim().strip_prefix(RELEASES)?.strip_prefix("/tag/v")?)
}

fn latest() -> Option<Version> {
    // 알림일 뿐이니 내려받을 때보다 일찍 포기한다. 뒤에 준 연결 제한 시간이 curl() 의 것을 대신한다
    let out = curl()
        .args(["--connect-timeout", "3", "--max-time", "5", "-o", if cfg!(windows) { "NUL" } else { "/dev/null" }, "-w", "%{redirect_url}"])
        .arg(format!("{RELEASES}/latest"))
        .output()
        .ok()?;
    version_in(std::str::from_utf8(&out.stdout).ok()?)
}

/// 이 컴퓨터에서 바로 설치할 수 있는 릴리스 파일의 이름
fn asset(v: Version) -> Option<String> {
    if !cfg!(target_arch = "x86_64") {
        None
    } else if cfg!(windows) {
        Some(format!("sarangbang-gostop-{}-setup.exe", dotted(v)))
    } else if cfg!(target_os = "linux") && std::env::current_exe().is_ok_and(|p| p == Path::new(DEB_EXE)) {
        Some(format!("sarangbang-gostop_{}_amd64.deb", dotted(v)))
    } else {
        None
    }
}

/// 설치 파일을 받아 둘 폴더. 이 게임만 쓰며 켤 때마다 비운다.
/// 윈도우 설치 프로그램(packaging/sarangbang-gostop.nsi)은 여기서 실행되면 묻지 않고 설치하므로 함께 바꿔야 한다
fn folder() -> Option<PathBuf> {
    let var = |k| std::env::var_os(k).filter(|v| !v.is_empty()).map(PathBuf::from);
    let dir = if cfg!(windows) { var("LOCALAPPDATA") } else { var("XDG_CACHE_HOME").or_else(|| Some(var("HOME")?.join(".cache"))) };
    Some(dir?.join("sarangbang-gostop").join("update"))
}

fn download(v: Version, name: &str) -> Option<PathBuf> {
    let dir = folder()?;
    std::fs::create_dir_all(&dir).ok()?;
    let (part, file) = (dir.join("part"), dir.join(name));
    // 30초 동안 거의 받지 못하면 그만둔다
    let done = curl()
        .args(["-L", "--speed-limit", "1000", "--speed-time", "30", "-o"])
        .arg(&part)
        .arg(format!("{RELEASES}/download/v{}/{name}", dotted(v)))
        .status()
        .ok()?;
    if !done.success() || !looks_right(&part) {
        return None;
    }
    std::fs::rename(&part, &file).ok()?;
    Some(file)
}

/// 안내 페이지 같은 엉뚱한 것이 아니라 설치 파일인지 첫머리로 확인한다
fn looks_right(file: &Path) -> bool {
    let magic: &[u8] = if cfg!(windows) { b"MZ" } else { b"!<arch>\n" };
    let mut head = vec![0; magic.len()];
    std::fs::File::open(file).and_then(|mut f| f.read_exact(&mut head)).is_ok() && head == magic
}

/// 설치하고 다음 상태를 돌려준다
fn install(file: PathBuf) -> State {
    if cfg!(windows) {
        // 실행 중인 파일은 덮어쓸 수 없으므로 설치 프로그램만 띄우고 게임을 끝낸다. 설치가 끝나면 게임을 다시 켜 준다
        return if Command::new(&file).spawn().is_ok() { State::Quit } else { State::Page };
    }
    // 비밀번호 창은 pkexec 가 띄운다
    let done = Command::new("pkexec")
        .args(["/usr/bin/apt-get", "install", "-y", "-o", "DPkg::Lock::Timeout=120"])
        .arg(&file)
        .stdin(Stdio::null())
        .status();
    match done.map(|s| s.code()) {
        Ok(Some(0)) if Command::new(DEB_EXE).spawn().is_ok() => State::Quit,
        // 비밀번호 창을 닫았으면 다시 누를 수 있게 둔다
        Ok(Some(126)) => State::Ready(file),
        _ => State::Page,
    }
}

fn open_page() {
    let opener = if cfg!(windows) {
        "explorer"
    } else if cfg!(target_os = "macos") {
        "open"
    } else {
        "xdg-open"
    };
    if let Err(e) = Command::new(opener).arg(format!("{RELEASES}/latest")).spawn() {
        eprintln!("릴리스 페이지를 열지 못했습니다: {e}");
    }
}

/// 사용자 설정 파일을 읽지 않고 https 로만 받는 curl. 윈도우 10 부터는 시스템에 들어 있다
fn curl() -> Command {
    #[cfg(windows)]
    let mut c = {
        use std::os::windows::process::CommandExt;
        let root = std::env::var_os("SystemRoot").unwrap_or_else(|| "C:\\Windows".into());
        let mut c = Command::new(Path::new(&root).join("System32").join("curl.exe"));
        c.creation_flags(0x0800_0000); // 콘솔 창을 띄우지 않는다
        c
    };
    #[cfg(not(windows))]
    let mut c = Command::new("curl");
    c.args(["-q", "-fsS", "--proto", "=https", "--connect-timeout", "10"]).stdin(Stdio::null()).stderr(Stdio::null());
    c
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_only_plain_versions() {
        assert_eq!(version_in("https://github.com/p4sjlee/sarangbang-gostop/releases/tag/v0.3.0\n"), Some([0, 3, 0]));
        assert!(parse("0.10.0") > parse("0.9.9"));
        assert!(parse(env!("CARGO_PKG_VERSION")).is_some());
        for bad in ["", "https://github.com/login", "https://example.com/releases/tag/v9.9.9"] {
            assert_eq!(version_in(bad), None);
        }
        for bad in ["1.2", "1.2.3.4", "1.2.3-beta", "1.2.x", "../1.2.3"] {
            assert_eq!(parse(bad), None);
        }
    }

    /// 인터넷이 필요하다. 지금 릴리스를 실제로 찾고 받아 본다 (설치는 하지 않는다)
    #[test]
    #[ignore]
    fn downloads_the_latest_release() {
        let v = latest().expect("최신 버전을 읽지 못함");
        let name = if cfg!(windows) { format!("sarangbang-gostop-{}-setup.exe", dotted(v)) } else { format!("sarangbang-gostop_{}_amd64.deb", dotted(v)) };
        let file = download(v, &name).expect("내려받지 못함");
        assert!(std::fs::metadata(&file).unwrap().len() > 1_000_000);
        std::fs::remove_file(file).unwrap();
        assert_eq!(download([0, 0, 0], "sarangbang-gostop-0.0.0-setup.exe"), None);
    }
}
