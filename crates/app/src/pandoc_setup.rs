//! Pandoc for the EPUB, LaTeX, OpenDocument and RTF exports, set up from
//! inside the app: the official build for this system from Pandoc's GitHub
//! releases is downloaded and unpacked into Washi's data folder. No
//! Homebrew, no installer, no password; Settings and the export ask before
//! downloading.

use std::path::{Path, PathBuf};
use std::time::Duration;

/// Where Washi keeps its own Pandoc.
pub fn dir() -> PathBuf {
    crate::data_dir().join("pandoc")
}

/// Tell the exporter about our copy (if there is one).
pub fn register() {
    note_export::pandoc::set_extra_dir(dir());
}

/// The `pandoc` binary inside an unpacked release.
pub fn installed_binary(dir: &Path) -> Option<PathBuf> {
    note_export::pandoc::binary_in(dir)
}

/// The release file for this system: (name ending, archive name).
fn asset_suffix() -> Option<(&'static str, &'static str)> {
    let arm = cfg!(target_arch = "aarch64");
    if cfg!(target_os = "macos") {
        Some((if arm { "-arm64-macOS.zip" } else { "-x86_64-macOS.zip" }, "pandoc.zip"))
    } else if cfg!(target_os = "linux") {
        Some((if arm { "-linux-arm64.tar.gz" } else { "-linux-amd64.tar.gz" }, "pandoc.tar.gz"))
    } else if cfg!(windows) && !arm {
        Some(("-windows-x86_64.zip", "pandoc.zip"))
    } else {
        None
    }
}

/// Unpack `archive` into `into`: `ditto` on macOS (it keeps the binary's
/// permissions and signature), the system's `tar` elsewhere (Windows'
/// own tar.exe reads zip files too).
fn unpack(archive: &Path, into: &Path) -> Result<(), String> {
    let mut command = if cfg!(target_os = "macos") {
        let mut c = std::process::Command::new("/usr/bin/ditto");
        c.args(["-x", "-k"]).arg(archive).arg(into);
        c
    } else {
        let tar = if cfg!(windows) {
            std::env::var_os("SystemRoot").map_or_else(|| "tar.exe".into(), |root| PathBuf::from(root).join("System32").join("tar.exe"))
        } else {
            PathBuf::from("tar")
        };
        let mut c = std::process::Command::new(tar);
        c.arg("-xf").arg(archive).arg("-C").arg(into);
        c
    };
    let status = quiet(&mut command).status().map_err(|e| e.to_string())?;
    if status.success() { Ok(()) } else { Err(format!("could not unpack {}", archive.display())) }
}

/// No console window flashing up on Windows for a command-line program.
fn quiet(command: &mut std::process::Command) -> &mut std::process::Command {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt as _;
        command.creation_flags(0x0800_0000);
    }
    command
}

/// Download the latest release for this system and unpack it into [`dir`].
/// Runs for a while (≈ 40 MB): call it off the main thread. `progress` gets
/// the megabytes downloaded so far.
pub fn install(progress: impl Fn(u64)) -> Result<PathBuf, String> {
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_connect(Some(Duration::from_secs(15)))
        .user_agent(concat!("Washi/", env!("CARGO_PKG_VERSION")))
        .build()
        .into();
    let text = agent
        .get("https://api.github.com/repos/jgm/pandoc/releases/latest")
        .header("Accept", "application/vnd.github+json")
        .call()
        .map_err(|e| e.to_string())?
        .body_mut()
        .read_to_string()
        .map_err(|e| e.to_string())?;
    let release: serde_json::Value = serde_json::from_str(&text).map_err(|e| e.to_string())?;
    let (suffix, archive_name) = asset_suffix().ok_or("Pandoc has no build for this system")?;
    let url = release["assets"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|a| a["name"].as_str().is_some_and(|n| n.ends_with(suffix)))
        .and_then(|a| a["browser_download_url"].as_str())
        .ok_or_else(|| format!("no Pandoc build for this system ({suffix})"))?
        .to_string();

    let target = dir();
    let staging = target.with_extension("download");
    let _ = std::fs::remove_dir_all(&staging);
    std::fs::create_dir_all(&staging).map_err(|e| e.to_string())?;
    let zip = staging.join(archive_name);
    let mut response = agent.get(&url).call().map_err(|e| e.to_string())?;
    let mut reader = response.body_mut().with_config().limit(400 << 20).reader();
    let mut file = std::fs::File::create(&zip).map_err(|e| e.to_string())?;
    let mut buffer = vec![0u8; 1 << 16];
    let mut total = 0u64;
    loop {
        let n = std::io::Read::read(&mut reader, &mut buffer).map_err(|e| e.to_string())?;
        if n == 0 {
            break;
        }
        std::io::Write::write_all(&mut file, &buffer[..n]).map_err(|e| e.to_string())?;
        let before = total >> 20;
        total += n as u64;
        if total >> 20 != before {
            progress(total >> 20);
        }
    }
    drop(file);
    unpack(&zip, &staging)?;
    let _ = std::fs::remove_file(&zip);
    let binary = installed_binary(&staging).ok_or("the download has no pandoc binary")?;
    let check = quiet(std::process::Command::new(&binary).arg("--version")).output().map_err(|e| e.to_string())?;
    if !check.status.success() {
        return Err(String::from_utf8_lossy(&check.stderr).trim().to_string());
    }
    let _ = std::fs::remove_dir_all(&target);
    std::fs::rename(&staging, &target).map_err(|e| e.to_string())?;
    installed_binary(&target).ok_or_else(|| "pandoc went missing".to_string())
}

/// `pandoc --version`'s first line, for Settings.
pub fn version() -> Option<String> {
    let binary = note_export::pandoc::find()?;
    let out = quiet(std::process::Command::new(binary).arg("--version")).output().ok()?;
    String::from_utf8_lossy(&out.stdout).lines().next().map(str::to_string)
}

/// What Settings shows about Pandoc while a download runs.
#[derive(Default)]
pub struct PandocState {
    pub busy: bool,
    pub progress_mb: u64,
    pub error: Option<String>,
    /// `pandoc --version`, looked up once and after an install.
    pub version: Option<Option<String>>,
}

impl gpui_kit::Global for PandocState {}

pub fn state(cx: &mut gpui_kit::App) -> &PandocState {
    if !cx.has_global::<PandocState>() {
        cx.set_global(PandocState::default());
    }
    if cx.global::<PandocState>().version.is_none() {
        let found = version();
        cx.global_mut::<PandocState>().version = Some(found);
    }
    cx.global::<PandocState>()
}

/// Download from Settings, with progress shown there.
pub fn install_from_settings(cx: &mut gpui_kit::App) {
    use gpui_kit::AppContext as _;
    if state(cx).busy {
        return;
    }
    {
        let s = cx.global_mut::<PandocState>();
        s.busy = true;
        s.error = None;
        s.progress_mb = 0;
    }
    cx.refresh_windows();
    let (tx, mut rx) = futures::channel::mpsc::unbounded::<u64>();
    let task = cx.background_spawn(async move { install(move |mb| { let _ = tx.unbounded_send(mb); }) });
    cx.spawn(async move |cx| {
        use futures::StreamExt as _;
        let progress = async {
            while let Some(mb) = rx.next().await {
                cx.update(|cx| {
                    cx.global_mut::<PandocState>().progress_mb = mb;
                    cx.refresh_windows();
                });
            }
        };
        let (result, _) = futures::join!(task, progress);
        cx.update(|cx| {
            let s = cx.global_mut::<PandocState>();
            s.busy = false;
            match result {
                Ok(_) => s.version = Some(version()),
                Err(e) => s.error = Some(e),
            }
            cx.refresh_windows();
        });
    })
    .detach();
}
