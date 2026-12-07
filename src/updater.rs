//! Download and atomically install the latest official packager executable.

use std::fs::{self, File};
use std::io::{BufWriter, Read, Write};
use std::path::{Component as PathComponent, Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc::Sender;
use std::time::{Duration, Instant};

use anyhow::{bail, Context, Result};
use rune::Waker;
use zip::ZipArchive;

use crate::market;
use crate::settings::{self, GithubAccelerationSettings};

pub const PACKAGER_REPOSITORY: &str = "Anyinstaller/packager";
pub const PACKAGER_ASSET: &str = "packager-windows-x64.zip";
pub const PACKAGER_CHECKSUM_ASSET: &str = "SHA256SUMS.txt";
const MAX_ZIP_BYTES: u64 = 64 * 1024 * 1024;
const MAX_EXE_BYTES: u64 = 128 * 1024 * 1024;
const MAX_CHECKSUM_BYTES: u64 = 64 * 1024;

#[derive(Clone, Debug)]
pub enum UpdateEvent {
    Message(String),
    Progress { received: u64, total: Option<u64> },
    UpToDate { version: String },
    Installed { path: PathBuf, version: String },
    Failed(String),
}

#[derive(Debug)]
enum Outcome {
    UpToDate { version: String },
    Installed { path: PathBuf, version: String },
}

pub fn start_update(
    target: PathBuf,
    acceleration: GithubAccelerationSettings,
    sender: Sender<UpdateEvent>,
    wake: Waker,
) {
    std::thread::spawn(move || {
        let event = match update(&target, &acceleration, &sender, &wake) {
            Ok(Outcome::UpToDate { version }) => UpdateEvent::UpToDate { version },
            Ok(Outcome::Installed { path, version }) => UpdateEvent::Installed { path, version },
            Err(error) => UpdateEvent::Failed(format!("{error:#}")),
        };
        let _ = sender.send(event);
        wake();
    });
}

fn update(
    target: &Path,
    acceleration: &GithubAccelerationSettings,
    sender: &Sender<UpdateEvent>,
    wake: &Waker,
) -> Result<Outcome> {
    if !cfg!(windows) {
        bail!("packager 自更新只支持 Windows");
    }
    let target = std::path::absolute(target)
        .with_context(|| format!("无法解析 packager 路径：{}", target.display()))?;
    if !target
        .file_name()
        .and_then(|name| name.to_str())
        .is_some_and(|name| name.eq_ignore_ascii_case("packager.exe"))
    {
        bail!("请选择文件名严格为 packager.exe 的路径");
    }
    let parent = target
        .parent()
        .ok_or_else(|| anyhow::anyhow!("packager 路径缺少父目录"))?;
    fs::create_dir_all(parent)
        .with_context(|| format!("无法创建 packager 目录：{}", parent.display()))?;

    let stamp = stamp();
    let cache = settings::data_root().join("packager-update");
    fs::create_dir_all(&cache)
        .with_context(|| format!("无法创建更新缓存目录：{}", cache.display()))?;
    let zip_path = cache.join(format!(".packager-{stamp}.zip"));
    let extract_dir = cache.join(format!(".packager-extract-{stamp}"));

    let result = update_inner(
        &target,
        acceleration,
        sender,
        wake,
        &zip_path,
        &extract_dir,
        &stamp,
    );
    let _ = fs::remove_file(&zip_path);
    let _ = fs::remove_dir_all(&extract_dir);
    result
}

#[allow(clippy::too_many_arguments)]
fn update_inner(
    target: &Path,
    acceleration: &GithubAccelerationSettings,
    sender: &Sender<UpdateEvent>,
    wake: &Waker,
    zip_path: &Path,
    extract_dir: &Path,
    stamp: &str,
) -> Result<Outcome> {
    let current_version = packager_version(target).ok();
    let agent = market::http_agent(Duration::from_secs(60));

    send(
        sender,
        wake,
        UpdateEvent::Message("正在读取最新 Release 的 SHA-256...".into()),
    );
    let release_tag = market::fetch_latest_release_tag(&agent, PACKAGER_REPOSITORY)?;
    let expected = fetch_checksum(acceleration, &agent, &release_tag)?;

    let agent = market::http_agent(Duration::from_secs(300));
    let mut last_error = None;
    for (accelerated, url) in
        release_urls(PACKAGER_ASSET, acceleration, Some(&expected), &release_tag)?
    {
        send(
            sender,
            wake,
            UpdateEvent::Message(
                if accelerated {
                    "正在通过 GitHub 加速下载 packager..."
                } else {
                    "正在从 GitHub 直接下载 packager..."
                }
                .into(),
            ),
        );
        match download_zip(&agent, &url, zip_path, sender, wake) {
            Ok(()) => match market::verify_sha256(zip_path, &expected) {
                Ok(()) => {
                    last_error = None;
                    break;
                }
                Err(error) => {
                    let _ = fs::remove_file(zip_path);
                    last_error = Some(error);
                }
            },
            Err(error) => {
                last_error = Some(error);
            }
        }
    }
    if let Some(error) = last_error {
        return Err(error);
    }

    send(
        sender,
        wake,
        UpdateEvent::Message("正在校验并解压 packager...".into()),
    );
    let extracted = extract_packager(zip_path, extract_dir)?;
    let downloaded_version =
        packager_version(&extracted).context("下载的 packager.exe 无法运行或没有有效版本号")?;
    if current_version
        .as_deref()
        .is_some_and(|current| same_version(current, &downloaded_version))
    {
        return Ok(Outcome::UpToDate {
            version: downloaded_version,
        });
    }

    send(
        sender,
        wake,
        UpdateEvent::Message("正在安装 packager...".into()),
    );
    install_packager(target, &extracted, stamp)?;
    let installed_version =
        packager_version(target).context("新 packager.exe 安装后无法验证版本")?;
    Ok(Outcome::Installed {
        path: target.to_path_buf(),
        version: installed_version,
    })
}

fn fetch_checksum(
    acceleration: &GithubAccelerationSettings,
    agent: &ureq::Agent,
    release_tag: &str,
) -> Result<String> {
    let mut last_error = None;
    for (_, url) in release_urls(PACKAGER_CHECKSUM_ASSET, acceleration, None, release_tag)? {
        let result = (|| -> Result<String> {
            let mut response = agent
                .get(&url)
                .header("Accept", "text/plain,application/octet-stream")
                .call()
                .with_context(|| format!("无法读取最新 packager SHA-256：{url}"))?;
            let text = response
                .body_mut()
                .with_config()
                .limit(MAX_CHECKSUM_BYTES)
                .read_to_string()
                .context("读取 packager SHA256SUMS.txt 失败")?;
            market::parse_checksum_asset(&text, PACKAGER_ASSET)
        })();
        match result {
            Ok(hash) => return Ok(hash),
            Err(error) => last_error = Some(error),
        }
    }
    Err(last_error.unwrap_or_else(|| anyhow::anyhow!("无法获取 packager SHA-256")))
}

fn download_zip(
    agent: &ureq::Agent,
    url: &str,
    path: &Path,
    sender: &Sender<UpdateEvent>,
    wake: &Waker,
) -> Result<()> {
    let response = agent
        .get(url)
        .header("Accept", "application/zip,application/octet-stream")
        .call()
        .with_context(|| format!("下载 packager 失败：{url}"))?;
    let total = response
        .headers()
        .get("content-length")
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.parse::<u64>().ok());
    if total.is_some_and(|total| total > MAX_ZIP_BYTES) {
        bail!("packager ZIP 超过 64 MiB");
    }
    let mut reader = response
        .into_body()
        .into_with_config()
        .limit(MAX_ZIP_BYTES + 1)
        .reader();
    let mut writer = BufWriter::new(
        File::create(path).with_context(|| format!("无法创建更新临时文件：{}", path.display()))?,
    );
    let mut buffer = [0u8; 64 * 1024];
    let mut received = 0u64;
    let mut last_emit = Instant::now();
    loop {
        let count = reader
            .read(&mut buffer)
            .context("读取 packager 下载流失败")?;
        if count == 0 {
            break;
        }
        received += count as u64;
        if received > MAX_ZIP_BYTES {
            bail!("packager ZIP 超过 64 MiB");
        }
        writer
            .write_all(&buffer[..count])
            .context("写入 packager 临时文件失败")?;
        if last_emit.elapsed() >= Duration::from_millis(120) {
            send(sender, wake, UpdateEvent::Progress { received, total });
            last_emit = Instant::now();
        }
    }
    writer.flush().context("刷新 packager 临时文件失败")?;
    send(sender, wake, UpdateEvent::Progress { received, total });
    Ok(())
}

fn extract_packager(zip_path: &Path, destination: &Path) -> Result<PathBuf> {
    fs::create_dir_all(destination)
        .with_context(|| format!("无法创建解压目录：{}", destination.display()))?;
    let file = File::open(zip_path).context("无法打开 packager ZIP")?;
    let mut archive = ZipArchive::new(file).context("packager ZIP 格式无效")?;
    let mut found = None;
    for index in 0..archive.len() {
        let mut entry = archive
            .by_index(index)
            .context("读取 packager ZIP 条目失败")?;
        let entry_name = entry
            .name()
            .map(|name| name.into_owned())
            .unwrap_or_else(|_| "<invalid-name>".into());
        if entry.encrypted() {
            bail!("packager ZIP 不能包含加密条目");
        }
        if entry
            .unix_mode()
            .is_some_and(|mode| mode & 0o170000 == 0o120000)
        {
            bail!("packager ZIP 不能包含符号链接");
        }
        let enclosed = entry
            .enclosed_name()
            .with_context(|| format!("packager ZIP 路径不安全：{entry_name}"))?;
        if enclosed
            .components()
            .any(|component| !matches!(component, PathComponent::Normal(_)))
        {
            bail!("packager ZIP 路径包含非普通组件：{}", enclosed.display());
        }
        if entry.is_dir() || enclosed != Path::new("packager.exe") {
            bail!("packager ZIP 只能包含根目录的 packager.exe");
        }
        if found.is_some() {
            bail!("packager ZIP 包含重复的 packager.exe");
        }
        if entry.size() > MAX_EXE_BYTES {
            bail!("packager.exe 超过 128 MiB");
        }
        let target = destination.join("packager.exe");
        let mut output =
            File::create(&target).with_context(|| format!("无法创建：{}", target.display()))?;
        let copied = std::io::copy(&mut entry, &mut output).context("解压 packager.exe 失败")?;
        if copied != entry.size() {
            bail!("packager.exe 解压后大小与 ZIP 声明不一致");
        }
        found = Some(target);
    }
    found.ok_or_else(|| anyhow::anyhow!("packager ZIP 缺少 packager.exe"))
}

fn install_packager(target: &Path, new_packager: &Path, stamp: &str) -> Result<()> {
    let parent = target
        .parent()
        .ok_or_else(|| anyhow::anyhow!("packager 路径缺少父目录"))?;
    let new_path = parent.join(format!(".packager-new-{stamp}.exe"));
    let backup = parent.join(format!(".packager-backup-{stamp}.exe"));
    fs::copy(new_packager, &new_path)
        .with_context(|| format!("无法准备新 packager：{}", new_path.display()))?;

    if target.exists() {
        fs::rename(target, &backup).with_context(|| {
            format!("无法替换 packager，文件可能正在使用：{}", target.display())
        })?;
    }
    if let Err(error) = fs::rename(&new_path, target) {
        if backup.exists() {
            let _ = fs::rename(&backup, target);
        }
        let _ = fs::remove_file(&new_path);
        return Err(error).context("无法安装新 packager.exe");
    }
    if let Err(error) = packager_version(target) {
        let _ = fs::remove_file(target);
        if backup.exists() {
            let _ = fs::rename(&backup, target);
        }
        return Err(error).context("新 packager.exe 验证失败，已恢复旧版本");
    }
    if backup.exists() {
        let _ = fs::remove_file(backup);
    }
    Ok(())
}

fn packager_version(path: &Path) -> Result<String> {
    if !path.is_file() {
        bail!("packager.exe 不存在：{}", path.display());
    }
    crate::authenticode::verify_file(path)
        .with_context(|| format!("packager.exe 未通过 Authenticode 验证：{}", path.display()))?;
    let mut command = Command::new(path);
    command
        .arg("--version")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }
    let output = command
        .output()
        .with_context(|| format!("无法运行 packager.exe：{}", path.display()))?;
    if !output.status.success() {
        bail!("packager.exe --version 返回失败状态");
    }
    let text = if output.stdout.iter().any(|byte| !byte.is_ascii_whitespace()) {
        String::from_utf8_lossy(&output.stdout)
    } else {
        String::from_utf8_lossy(&output.stderr)
    };
    let version = text
        .lines()
        .map(str::trim)
        .find(|line| !line.is_empty())
        .ok_or_else(|| anyhow::anyhow!("packager.exe 没有输出版本号"))?;
    Ok(version.to_owned())
}

fn same_version(left: &str, right: &str) -> bool {
    version_key(left).eq_ignore_ascii_case(&version_key(right))
}

fn version_key(value: &str) -> String {
    value
        .split_whitespace()
        .last()
        .unwrap_or(value)
        .trim()
        .trim_start_matches('v')
        .to_ascii_lowercase()
}

fn release_urls(
    asset: &str,
    acceleration: &GithubAccelerationSettings,
    cache_token: Option<&str>,
    release_tag: &str,
) -> Result<Vec<(bool, String)>> {
    market::release_asset_urls(
        PACKAGER_REPOSITORY,
        asset,
        release_tag,
        acceleration,
        cache_token,
    )
}
fn stamp() -> String {
    format!(
        "{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis()
    )
}

fn send(sender: &Sender<UpdateEvent>, wake: &Waker, event: UpdateEvent) {
    if sender.send(event).is_ok() {
        wake();
    }
}

#[cfg(test)]
mod tests {
    use std::io::Write;

    use tempfile::tempdir;
    use zip::write::SimpleFileOptions;

    use super::*;

    #[test]
    fn version_comparison_ignores_name_and_v_prefix() {
        assert!(same_version("packager 0.1.2", "packager v0.1.2"));
        assert!(same_version("packager 0.1.2", "packager 0.1.2"));
        assert!(!same_version("packager 0.1.2", "packager 0.1.3"));
    }
    #[test]
    fn release_urls_use_acceleration_then_direct() {
        let acceleration = GithubAccelerationSettings {
            enabled: true,
            prefix: "https://gh.example/".into(),
        };
        let urls = release_urls(
            PACKAGER_ASSET,
            &acceleration,
            Some("abcdef1234567890"),
            "v0.1.2",
        )
        .unwrap();
        assert_eq!(urls.len(), 3);
        assert!(urls[0].0);
        assert_eq!(
            urls[0].1,
            "https://gh.example/github.com/Anyinstaller/packager/releases/download/v0.1.2/packager-windows-x64.zip?v=abcdef123456"
        );
        assert_eq!(
            urls[1].1,
            "https://gh.example/https://github.com/Anyinstaller/packager/releases/download/v0.1.2/packager-windows-x64.zip?v=abcdef123456"
        );
        assert!(!urls[2].0);
    }

    #[test]
    fn checksum_parser_finds_packager_asset() {
        let text = "aaa  other.zip\n\
                    b56e3e755cc3667ffe60c4c4bb4bd846ab0b97b09888b3b6568b03749cf4e031  packager-windows-x64.zip\n";
        assert_eq!(
            market::parse_checksum_asset(text, PACKAGER_ASSET).unwrap(),
            "b56e3e755cc3667ffe60c4c4bb4bd846ab0b97b09888b3b6568b03749cf4e031"
        );
    }

    #[test]
    #[ignore = "downloads the official packager release over the network"]
    fn installs_the_official_latest_packager_into_a_temp_directory() {
        let dir = tempdir().unwrap();
        let target = dir.path().join("packager.exe");
        let (sender, _receiver) = std::sync::mpsc::channel();
        let wake: Waker = std::sync::Arc::new(|| {});
        let outcome = update(
            &target,
            &GithubAccelerationSettings {
                enabled: true,
                prefix: market::DEFAULT_GITHUB_ACCELERATOR.into(),
            },
            &sender,
            &wake,
        )
        .unwrap();
        let version = match outcome {
            Outcome::Installed { version, .. } | Outcome::UpToDate { version } => version,
        };
        assert!(target.is_file());
        assert!(version.contains("packager"));
        assert!(!packager_version(&target).unwrap().is_empty());
    }
    #[test]
    fn unsigned_packager_is_rejected_before_execution() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("packager.exe");
        std::fs::write(&path, b"MZ").unwrap();
        let error = packager_version(&path).unwrap_err();
        assert!(format!("{error:#}").contains("Authenticode"));
    }

    #[test]
    fn extract_rejects_extra_zip_entries() {
        let dir = tempdir().unwrap();
        let zip_path = dir.path().join("extra.zip");
        let file = File::create(&zip_path).unwrap();
        let mut writer = zip::ZipWriter::new(file);
        let options = SimpleFileOptions::default();
        writer.start_file("packager.exe", options).unwrap();
        writer.write_all(b"MZ").unwrap();
        writer.start_file("other.txt", options).unwrap();
        writer.write_all(b"nope").unwrap();
        writer.finish().unwrap();

        let error = extract_packager(&zip_path, &dir.path().join("out")).unwrap_err();
        assert!(format!("{error:#}").contains("只能包含"));
    }
}
