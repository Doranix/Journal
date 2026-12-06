use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;
use futures_util::StreamExt;
use semver::Version;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use tokio::io::AsyncWriteExt;

/// Static CDN-backed GitHub Releases download URL (bypasses api.github.com 60 req/hr limit).
pub const DEFAULT_MANIFEST_URL: &str =
    "https://github.com/Doranix/Journal/releases/latest/download/latest.json";

pub const RELEASES_PAGE_URL: &str = "https://github.com/Doranix/Journal/releases/latest";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ReleaseManifest {
    pub version: String,
    #[serde(default)]
    pub published_at: String,
    #[serde(default)]
    pub release_url: String,
    #[serde(default)]
    pub notes: String,
    #[serde(default)]
    pub assets: BTreeMap<String, ReleaseAsset>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ReleaseAsset {
    pub filename: String,
    pub url: String,
    pub sha256: String,
    #[serde(default)]
    pub size: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InstallKind {
    SelfReplaceBinary(PathBuf),
    SelfReplaceAppImage(PathBuf),
    RunInstaller,
    DownloadPackage,
    AndroidApk,
    OpenReleasePage,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UpdateTarget {
    LinuxSelfBinary(PathBuf),
    LinuxAppImage(PathBuf),
    LinuxDeb,
    LinuxRpm,
    LinuxArch,
    WindowsNsis,
    MacOsArm64,
    MacOsX86_64,
    AndroidArm64,
    Generic,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AvailableUpdate {
    pub current_version: String,
    pub latest_version: String,
    pub release_url: String,
    pub notes: String,
    pub asset: Option<ReleaseAsset>,
    pub install_kind: InstallKind,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UpdateCheckResult {
    UpToDate { current_version: String },
    UpdateAvailable(AvailableUpdate),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UpdateApplyOutcome {
    Restarting,
    InstallerLaunched(PathBuf),
    DownloadedTo(PathBuf),
    OpenReleaseUrl(String),
}

/// Parses a version string, stripping an optional leading `'v'` or `'V'`.
pub fn parse_semver(raw: &str) -> Result<Version, String> {
    let trimmed = raw.trim().trim_start_matches(['v', 'V']);
    Version::parse(trimmed).map_err(|e| format!("Invalid SemVer '{raw}': {e}"))
}

/// Evaluates whether `manifest` represents a newer **stable** release than `current_version`.
pub fn evaluate_manifest(
    current_version: &str,
    manifest: &ReleaseManifest,
    target: &UpdateTarget,
) -> Result<UpdateCheckResult, String> {
    let current = parse_semver(current_version)?;
    let remote = parse_semver(&manifest.version)?;

    // Stable channel only: ignore pre-releases (alpha/beta/rc/nightly).
    if !remote.pre.is_empty() || remote <= current {
        return Ok(UpdateCheckResult::UpToDate {
            current_version: current.to_string(),
        });
    }

    let (asset, install_kind) = select_asset_for_target(manifest, target);
    let release_url = if manifest.release_url.trim().is_empty() {
        RELEASES_PAGE_URL.to_string()
    } else {
        manifest.release_url.clone()
    };

    Ok(UpdateCheckResult::UpdateAvailable(AvailableUpdate {
        current_version: current.to_string(),
        latest_version: remote.to_string(),
        release_url,
        notes: manifest.notes.clone(),
        asset,
        install_kind,
    }))
}

fn select_asset_for_target(
    manifest: &ReleaseManifest,
    target: &UpdateTarget,
) -> (Option<ReleaseAsset>, InstallKind) {
    let lookup = |key: &str| manifest.assets.get(key).cloned();

    match target {
        UpdateTarget::LinuxAppImage(path) => {
            if let Some(a) = lookup("linux-x86_64-appimage") {
                return (Some(a), InstallKind::SelfReplaceAppImage(path.clone()));
            }
        }
        UpdateTarget::LinuxSelfBinary(path) => {
            if let Some(a) = lookup("linux-x86_64-binary") {
                return (Some(a), InstallKind::SelfReplaceBinary(path.clone()));
            }
        }
        UpdateTarget::LinuxDeb => {
            if let Some(a) = lookup("linux-x86_64-deb") {
                return (Some(a), InstallKind::DownloadPackage);
            }
        }
        UpdateTarget::LinuxRpm => {
            if let Some(a) = lookup("linux-x86_64-rpm") {
                return (Some(a), InstallKind::DownloadPackage);
            }
        }
        UpdateTarget::LinuxArch => {
            if let Some(a) = lookup("linux-x86_64-arch-tarball") {
                return (Some(a), InstallKind::DownloadPackage);
            }
        }
        UpdateTarget::WindowsNsis => {
            if let Some(a) = lookup("windows-x86_64-nsis") {
                return (Some(a), InstallKind::RunInstaller);
            }
            if let Some(a) = lookup("windows-x86_64-msi") {
                return (Some(a), InstallKind::RunInstaller);
            }
            if let Some(a) = lookup("windows-x86_64-zip") {
                return (Some(a), InstallKind::DownloadPackage);
            }
        }
        UpdateTarget::MacOsArm64 => {
            if let Some(a) = lookup("macos-arm64-dmg").or_else(|| lookup("macos-universal-dmg")) {
                return (Some(a), InstallKind::DownloadPackage);
            }
        }
        UpdateTarget::MacOsX86_64 => {
            if let Some(a) = lookup("macos-x86_64-dmg").or_else(|| lookup("macos-universal-dmg")) {
                return (Some(a), InstallKind::DownloadPackage);
            }
        }
        UpdateTarget::AndroidArm64 => {
            if let Some(a) = lookup("android-arm64-apk")
                .or_else(|| lookup("android-universal-apk"))
            {
                return (Some(a), InstallKind::AndroidApk);
            }
        }
        UpdateTarget::Generic => {}
    }

    (None, InstallKind::OpenReleasePage)
}

/// Automatically detects the best update target for the currently running desktop executable.
pub fn detect_desktop_target() -> UpdateTarget {
    #[cfg(target_os = "windows")]
    {
        UpdateTarget::WindowsNsis
    }

    #[cfg(target_os = "linux")]
    {
        if let Some(appimage) = std::env::var_os("APPIMAGE") {
            let p = PathBuf::from(appimage);
            if is_parent_writable(&p) {
                return UpdateTarget::LinuxAppImage(p);
            }
        }

        if let Ok(exe) = std::env::current_exe() {
            if is_parent_writable(&exe) {
                return UpdateTarget::LinuxSelfBinary(exe);
            }
        }

        if Path::new("/etc/arch-release").exists() {
            UpdateTarget::LinuxArch
        } else if Path::new("/etc/debian_version").exists() {
            UpdateTarget::LinuxDeb
        } else if Path::new("/etc/fedora-release").exists()
            || Path::new("/etc/redhat-release").exists()
        {
            UpdateTarget::LinuxRpm
        } else {
            UpdateTarget::Generic
        }
    }

    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    {
        UpdateTarget::MacOsArm64
    }

    #[cfg(all(target_os = "macos", target_arch = "x86_64"))]
    {
        UpdateTarget::MacOsX86_64
    }

    #[cfg(not(any(target_os = "linux", target_os = "windows", target_os = "macos")))]
    {
        UpdateTarget::Generic
    }
}

#[cfg(target_os = "linux")]
fn is_parent_writable(target: &Path) -> bool {
    let Some(parent) = target.parent() else {
        return false;
    };
    let probe = parent.join(format!(".journal_write_probe_{}", std::process::id()));
    match fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&probe)
    {
        Ok(_) => {
            let _ = fs::remove_file(&probe);
            true
        }
        Err(_) => false,
    }
}

/// Checks the static `latest.json` release manifest for a newer stable version.
pub async fn check_for_update(
    current_version: &str,
    manifest_url: &str,
    target: &UpdateTarget,
) -> Result<UpdateCheckResult, String> {
    let client = reqwest::Client::builder()
        .user_agent(format!("Journal/{current_version}"))
        .timeout(Duration::from_secs(10))
        .build()
        .map_err(|e| format!("HTTP client error: {e}"))?;

    let resp = client
        .get(manifest_url)
        .send()
        .await
        .map_err(|e| format!("Update check failed: {e}"))?;

    if !resp.status().is_success() {
        return Err(format!("Manifest server returned HTTP {}", resp.status()));
    }

    let manifest: ReleaseManifest = resp
        .json()
        .await
        .map_err(|e| format!("Failed to parse latest.json manifest: {e}"))?;

    evaluate_manifest(current_version, &manifest, target)
}

/// Computes the lowercase hex SHA-256 digest of a file on disk.
pub fn sha256_file(path: &Path) -> Result<String, String> {
    use std::io::Read;
    let mut file = fs::File::open(path).map_err(|e| format!("Cannot open file for SHA-256: {e}"))?;
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 64 * 1024];
    loop {
        let n = file
            .read(&mut buf)
            .map_err(|e| format!("Read error during SHA-256: {e}"))?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    Ok(hex::encode(hasher.finalize()))
}

/// Verifies that `computed_hex` matches `expected_hex` (strictly 64 hex chars).
pub fn verify_sha256_hex(computed_hex: &str, expected_hex: &str) -> Result<(), String> {
    let exp = expected_hex.trim().to_ascii_lowercase();
    let got = computed_hex.trim().to_ascii_lowercase();
    if exp.len() != 64 || !exp.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err("Invalid expected SHA-256 checksum in release manifest".to_string());
    }
    if got != exp {
        return Err(format!(
            "SHA-256 checksum mismatch (expected {exp}, got {got})"
        ));
    }
    Ok(())
}

/// Downloads a release asset into `dest_dir`, verifies its SHA-256 checksum on the fly,
/// and atomically finalizes the file. Deletes any partial/tampered file on error.
pub async fn download_and_verify_asset<F>(
    current_version: &str,
    asset: &ReleaseAsset,
    dest_dir: &Path,
    mut on_progress: F,
) -> Result<PathBuf, String>
where
    F: FnMut(u64, u64),
{
    fs::create_dir_all(dest_dir)
        .map_err(|e| format!("Failed to create updates directory: {e}"))?;

    let safe_name = Path::new(&asset.filename)
        .file_name()
        .and_then(|n| n.to_str())
        .filter(|n| !n.is_empty())
        .ok_or_else(|| "Invalid asset filename in release manifest".to_string())?;

    let part_path = dest_dir.join(format!("{safe_name}.part"));
    let final_path = dest_dir.join(safe_name);

    let client = reqwest::Client::builder()
        .user_agent(format!("Journal/{current_version}"))
        .timeout(Duration::from_secs(300))
        .build()
        .map_err(|e| format!("HTTP client error: {e}"))?;

    let response = client
        .get(&asset.url)
        .send()
        .await
        .map_err(|e| format!("Update download failed: {e}"))?;

    if !response.status().is_success() {
        return Err(format!(
            "Update download returned HTTP {}",
            response.status()
        ));
    }

    let total = response.content_length().unwrap_or(asset.size);
    let mut downloaded: u64 = 0;
    let mut hasher = Sha256::new();

    let mut file = tokio::fs::File::create(&part_path)
        .await
        .map_err(|e| format!("Cannot create temporary update file: {e}"))?;

    let mut stream = response.bytes_stream();
    while let Some(chunk) = stream.next().await {
        let bytes = match chunk {
            Ok(b) => b,
            Err(e) => {
                drop(file);
                let _ = fs::remove_file(&part_path);
                return Err(format!("Download interrupted: {e}"));
            }
        };
        if let Err(e) = file.write_all(&bytes).await {
            drop(file);
            let _ = fs::remove_file(&part_path);
            return Err(format!("Disk write error: {e}"));
        }
        hasher.update(&bytes);
        downloaded += bytes.len() as u64;
        on_progress(downloaded, total);
    }

    if let Err(e) = file.flush().await {
        drop(file);
        let _ = fs::remove_file(&part_path);
        return Err(format!("Failed to flush update file: {e}"));
    }
    drop(file);

    let digest = hex::encode(hasher.finalize());
    if let Err(err) = verify_sha256_hex(&digest, &asset.sha256) {
        let _ = fs::remove_file(&part_path);
        return Err(err);
    }

    tokio::fs::rename(&part_path, &final_path)
        .await
        .map_err(|e| {
            let _ = fs::remove_file(&part_path);
            format!("Failed to finalize verified update file: {e}")
        })?;

    Ok(final_path)
}

/// Applies a verified downloaded update according to the detected `InstallKind`.
pub fn apply_desktop_update(
    downloaded_file: &Path,
    kind: &InstallKind,
    release_url: &str,
) -> Result<UpdateApplyOutcome, String> {
    match kind {
        InstallKind::SelfReplaceBinary(target) | InstallKind::SelfReplaceAppImage(target) => {
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                let parent = target
                    .parent()
                    .ok_or_else(|| "Target executable has no parent directory".to_string())?;
                let file_name = target
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("Journal");
                let staged = parent.join(format!(".{file_name}.update.new"));

                fs::copy(downloaded_file, &staged)
                    .map_err(|e| format!("Failed to stage update binary: {e}"))?;
                fs::set_permissions(&staged, fs::Permissions::from_mode(0o755))
                    .map_err(|e| format!("Failed to mark update executable: {e}"))?;

                // Atomic same-filesystem replacement (safe while current binary inode is running on Linux)
                fs::rename(&staged, target).map_err(|e| {
                    let _ = fs::remove_file(&staged);
                    format!("Failed to replace executable atomically: {e}")
                })?;

                let _ = fs::remove_file(downloaded_file);

                std::process::Command::new(target)
                    .spawn()
                    .map_err(|e| format!("Updated binary saved, but relaunch failed: {e}"))?;

                Ok(UpdateApplyOutcome::Restarting)
            }
            #[cfg(not(unix))]
            {
                let _ = target;
                Ok(UpdateApplyOutcome::DownloadedTo(
                    downloaded_file.to_path_buf(),
                ))
            }
        }
        InstallKind::RunInstaller => {
            #[cfg(target_os = "windows")]
            {
                let ext = downloaded_file
                    .extension()
                    .and_then(|e| e.to_str())
                    .unwrap_or("")
                    .to_ascii_lowercase();
                if ext == "msi" {
                    std::process::Command::new("msiexec")
                        .arg("/i")
                        .arg(downloaded_file)
                        .spawn()
                        .map_err(|e| format!("Failed to launch MSI installer: {e}"))?;
                } else {
                    std::process::Command::new(downloaded_file)
                        .spawn()
                        .map_err(|e| format!("Failed to launch installer: {e}"))?;
                }
                Ok(UpdateApplyOutcome::InstallerLaunched(
                    downloaded_file.to_path_buf(),
                ))
            }
            #[cfg(not(target_os = "windows"))]
            {
                Ok(UpdateApplyOutcome::DownloadedTo(
                    downloaded_file.to_path_buf(),
                ))
            }
        }
        InstallKind::DownloadPackage | InstallKind::AndroidApk => Ok(
            UpdateApplyOutcome::DownloadedTo(downloaded_file.to_path_buf()),
        ),
        InstallKind::OpenReleasePage => {
            Ok(UpdateApplyOutcome::OpenReleaseUrl(release_url.to_string()))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_manifest(version: &str) -> ReleaseManifest {
        let mut assets = BTreeMap::new();
        assets.insert(
            "linux-x86_64-binary".to_string(),
            ReleaseAsset {
                filename: "Journal-linux-x86_64".to_string(),
                url: "https://example.com/Journal-linux-x86_64".to_string(),
                sha256: "a".repeat(64),
                size: 1024,
            },
        );
        assets.insert(
            "linux-x86_64-appimage".to_string(),
            ReleaseAsset {
                filename: "Journal_2.2.1_x86_64.AppImage".to_string(),
                url: "https://example.com/Journal.AppImage".to_string(),
                sha256: "b".repeat(64),
                size: 2048,
            },
        );
        assets.insert(
            "windows-x86_64-nsis".to_string(),
            ReleaseAsset {
                filename: "Journal_2.2.1_x64-setup.exe".to_string(),
                url: "https://example.com/setup.exe".to_string(),
                sha256: "c".repeat(64),
                size: 4096,
            },
        );
        assets.insert(
            "android-arm64-apk".to_string(),
            ReleaseAsset {
                filename: "Journal-2.2.1-arm64.apk".to_string(),
                url: "https://example.com/journal.apk".to_string(),
                sha256: "d".repeat(64),
                size: 8192,
            },
        );

        ReleaseManifest {
            version: version.to_string(),
            published_at: "2026-12-06T10:00:00Z".to_string(),
            release_url: "https://github.com/Doranix/Journal/releases/tag/v2.2.1".to_string(),
            notes: "Bugfixes and LAN sync improvements.".to_string(),
            assets,
        }
    }

    #[test]
    fn test_semver_stable_only_and_asset_selection() {
        let m_newer = sample_manifest("v2.2.1");
        let target = UpdateTarget::LinuxSelfBinary(PathBuf::from("/home/u/.local/bin/Journal"));
        let res = evaluate_manifest("2.2.0", &m_newer, &target).unwrap();
        match res {
            UpdateCheckResult::UpdateAvailable(upd) => {
                assert_eq!(upd.latest_version, "2.2.1");
                assert_eq!(upd.asset.unwrap().filename, "Journal-linux-x86_64");
                assert!(matches!(upd.install_kind, InstallKind::SelfReplaceBinary(_)));
            }
            _ => panic!("Expected UpdateAvailable"),
        }

        // Same version -> UpToDate
        let res_same = evaluate_manifest("2.2.1", &m_newer, &target).unwrap();
        assert!(matches!(res_same, UpdateCheckResult::UpToDate { .. }));

        // Pre-release must be ignored on stable channel
        let m_pre = sample_manifest("2.3.0-alpha.1");
        let res_pre = evaluate_manifest("2.2.0", &m_pre, &target).unwrap();
        assert!(matches!(res_pre, UpdateCheckResult::UpToDate { .. }));

        // Windows picks NSIS installer
        let res_win = evaluate_manifest("2.2.0", &m_newer, &UpdateTarget::WindowsNsis).unwrap();
        match res_win {
            UpdateCheckResult::UpdateAvailable(upd) => {
                assert_eq!(upd.asset.unwrap().filename, "Journal_2.2.1_x64-setup.exe");
                assert_eq!(upd.install_kind, InstallKind::RunInstaller);
            }
            _ => panic!("Expected Windows update"),
        }

        // Android picks APK
        let res_and = evaluate_manifest("2.2.0", &m_newer, &UpdateTarget::AndroidArm64).unwrap();
        match res_and {
            UpdateCheckResult::UpdateAvailable(upd) => {
                assert_eq!(upd.asset.unwrap().filename, "Journal-2.2.1-arm64.apk");
                assert_eq!(upd.install_kind, InstallKind::AndroidApk);
            }
            _ => panic!("Expected Android update"),
        }
    }

    #[test]
    fn test_sha256_file_and_verification() {
        let tmp = std::env::temp_dir().join(format!("journal_sha_test_{}.bin", uuid::Uuid::now_v7()));
        fs::write(&tmp, b"hello journal v2.2").unwrap();
        let digest = sha256_file(&tmp).unwrap();
        let _ = fs::remove_file(&tmp);

        assert!(verify_sha256_hex(&digest, &digest.to_uppercase()).is_ok());
        assert!(verify_sha256_hex(&digest, &"0".repeat(64)).is_err());
        assert!(verify_sha256_hex(&digest, "not-a-hash").is_err());
    }
}
