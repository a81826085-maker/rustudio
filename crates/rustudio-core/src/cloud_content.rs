//! ListStudio's remote, data-only content bootstrapper.
//!
//! The feed may deliver catalogs, templates and media; it must never deliver
//! executable native code or dynamically evaluated scripts. Native changes
//! continue to ship through the APK updater.
#[cfg(not(target_arch = "wasm32"))]
use std::io::Read;
#[cfg(not(target_arch = "wasm32"))]
use sha2::Digest;
#[cfg(not(target_arch = "wasm32"))]
use std::path::{Component, Path, PathBuf};

const MANIFEST_URL: &str = "https://raw.githubusercontent.com/a81826085-maker/rustudio/main/cloud/manifest.json";
const MAX_MANIFEST_BYTES: u64 = 256 * 1024;
const MAX_FILE_BYTES: u64 = 32 * 1024 * 1024;
const MAX_TOTAL_BYTES: u64 = 128 * 1024 * 1024;
const REQUIRED_API_BYTES: u64 = 8_070_042;
const REQUIRED_API_SHA256: &str = "f1e6720679690320687757706e57989f71fb5e1b3714142dda85da6bf399b68d";

#[cfg(not(target_arch = "wasm32"))]
#[derive(serde::Deserialize)]
struct Manifest {
    schema: u32,
    product: String,
    channel: String,
    version: String,
    #[serde(default)]
    min_app_version: Option<String>,
    #[serde(default)]
    files: Vec<ManifestFile>,
}

#[cfg(not(target_arch = "wasm32"))]
#[derive(serde::Deserialize)]
struct ManifestFile {
    path: String,
    url: String,
    sha256: String,
    bytes: u64,
}

/// Prepare the minimum data required by the editor before Android opens its UI.
/// The native engine remains inside the APK; only versioned, non-executable
/// content (API metadata, catalogs and declarative add-ons) is fetched here.
/// A verified cache is accepted offline. A first install needs a connection.
#[cfg(not(target_arch = "wasm32"))]
pub fn bootstrap_required(resource_root: &Path) -> Result<(), String> {
    let api = resource_root.join("cloud/api-dump.json");
    let valid_cached = std::fs::read(&api).ok().is_some_and(|bytes| {
        bytes.len() as u64 == REQUIRED_API_BYTES
            && format!("{:x}", sha2::Sha256::digest(&bytes)).eq_ignore_ascii_case(REQUIRED_API_SHA256)
    });
    if !valid_cached {
        sync(resource_root)?;
    } else {
        // Refresh in place only after the existing verified file is usable.
        // If the network is unavailable, the current cache remains intact.
        let _ = sync(resource_root);
    }
    let valid_after_sync = std::fs::read(&api).ok().is_some_and(|bytes| {
        bytes.len() as u64 == REQUIRED_API_BYTES
            && format!("{:x}", sha2::Sha256::digest(&bytes)).eq_ignore_ascii_case(REQUIRED_API_SHA256)
    });
    if !valid_after_sync {
        return Err("ListStudio could not download its required editor data. Connect to the internet and try again.".into());
    }
    Ok(())
}

#[cfg(target_arch = "wasm32")]
pub fn bootstrap_required(_resource_root: &std::path::Path) -> Result<(), String> {
    Ok(())
}

/// Start a non-blocking cloud content check. Failure is deliberately non-fatal:
/// bundled resources and the last verified cache remain available offline.
#[cfg(not(target_arch = "wasm32"))]
pub fn start_background_sync(resource_root: PathBuf) -> Option<std::thread::JoinHandle<()>> {
    std::thread::Builder::new()
        .name("liststudio-cloud-sync".into())
        .spawn(move || {
            if let Err(error) = sync(&resource_root) {
                log::warn!(target: "liststudio::cloud", "Cloud content sync skipped: {error}");
            }
        })
        .ok()
}

#[cfg(target_arch = "wasm32")]
pub fn start_background_sync(_resource_root: std::path::PathBuf) -> Option<std::thread::JoinHandle<()>> {
    None
}

#[cfg(not(target_arch = "wasm32"))]
fn sync(resource_root: &Path) -> Result<(), String> {
    let mut response = ureq::get(MANIFEST_URL)
        .call()
        .map_err(|e| format!("manifest request failed: {e}"))?;
    let mut bytes = Vec::new();
    response
        .body_mut()
        .with_config()
        .limit(MAX_MANIFEST_BYTES)
        .reader()
        .read_to_end(&mut bytes)
        .map_err(|e| format!("manifest read failed: {e}"))?;
    let manifest: Manifest = serde_json::from_slice(&bytes)
        .map_err(|e| format!("invalid manifest: {e}"))?;
    if manifest.schema != 1 || manifest.product != "ListStudio" {
        return Err("unsupported cloud manifest".into());
    }
    if let Some(minimum) = manifest.min_app_version.as_deref() {
        if !version_at_least(env!("CARGO_PKG_VERSION"), minimum) {
            return Err(format!("cloud content requires ListStudio {minimum} or newer"));
        }
    }
    log::info!(
        target: "liststudio::cloud",
        "Cloud feed {} / {} ({} files)",
        manifest.channel,
        manifest.version,
        manifest.files.len()
    );

    let mut total = 0_u64;
    let cloud_root = resource_root.join("cloud");
    for entry in manifest.files {
        if entry.bytes == 0 || entry.bytes > MAX_FILE_BYTES {
            return Err(format!("invalid size for {}", entry.path));
        }
        total = total.checked_add(entry.bytes).ok_or("cloud size overflow")?;
        if total > MAX_TOTAL_BYTES {
            return Err("cloud manifest exceeds total download limit".into());
        }
        if !entry.url.starts_with("https://") || entry.sha256.len() != 64
            || !entry.sha256.bytes().all(|b| b.is_ascii_hexdigit())
        {
            return Err(format!("invalid URL or SHA-256 digest for {}", entry.path));
        }
        let relative = Path::new(&entry.path);
        let extension = relative.extension().and_then(|e| e.to_str()).unwrap_or("");
        if relative.as_os_str().is_empty()
            || relative.components().any(|c| !matches!(c, Component::Normal(_)))
            || !matches!(
                extension,
                "json" | "toml" | "png" | "jpg" | "jpeg" | "webp" | "ogg" | "wav" | "ttf" | "otf"
            )
        {
            return Err(format!("blocked cloud asset path: {}", entry.path));
        }

        // Declarative addon packages are installed into the normal addon
        // directory and discovered by the editor on the next launch. The feed
        // deliberately excludes executable scripts and native libraries.
        let destination = if let Some(addon_relative) = entry.path.strip_prefix("addons/") {
            if addon_relative.is_empty()
                || addon_relative.split('/').any(|part| part.is_empty() || part == "." || part == "..")
            {
                return Err(format!("invalid cloud addon path: {}", entry.path));
            }
            if matches!(extension, "luau" | "lua" | "js" | "wasm" | "so" | "dll" | "dylib") {
                return Err(format!("executable cloud addon content is blocked: {}", entry.path));
            }
            crate::paths::addons().join(addon_relative)
        } else {
            cloud_root.join(relative)
        };
        if std::fs::read(&destination).ok().is_some_and(|existing| {
            existing.len() as u64 == entry.bytes
                && format!("{:x}", sha2::Sha256::digest(&existing)).eq_ignore_ascii_case(&entry.sha256)
        }) {
            continue;
        }

        let mut response = ureq::get(&entry.url)
            .call()
            .map_err(|e| format!("download failed for {}: {e}", entry.path))?;
        let mut data = Vec::with_capacity(entry.bytes.min(4 * 1024 * 1024) as usize);
        response
            .body_mut()
            .with_config()
            .limit(MAX_FILE_BYTES)
            .reader()
            .read_to_end(&mut data)
            .map_err(|e| format!("read failed for {}: {e}", entry.path))?;
        if data.len() as u64 != entry.bytes
            || !format!("{:x}", sha2::Sha256::digest(&data)).eq_ignore_ascii_case(&entry.sha256)
        {
            return Err(format!("SHA-256 integrity check failed for {}", entry.path));
        }
        let parent = destination.parent().ok_or("invalid cloud destination")?;
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        let temporary = destination.with_extension("download.part");
        std::fs::write(&temporary, &data).map_err(|e| e.to_string())?;
        std::fs::rename(&temporary, &destination).map_err(|e| {
            let _ = std::fs::remove_file(&temporary);
            e.to_string()
        })?;
        log::info!(target: "liststudio::cloud", "Installed verified asset {}", entry.path);
    }

    let marker = cloud_root.join("manifest.version");
    std::fs::create_dir_all(&cloud_root).map_err(|e| e.to_string())?;
    std::fs::write(marker, format!("{}\n", manifest.version)).map_err(|e| e.to_string())?;
    Ok(())
}

/// A locally installed ListStudio cloud add-on. Only packages in the
/// ListStudio namespace are exposed here; user-created add-ons are untouched.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InstalledCloudAddon {
    pub id: String,
    pub directory: std::path::PathBuf,
    pub bytes: u64,
}

/// Enumerate installed ListStudio cloud add-ons without scanning or modifying
/// user-created add-ons. A package is recognized by its addon.toml manifest.
#[cfg(not(target_arch = "wasm32"))]
pub fn installed_cloud_addons() -> Vec<InstalledCloudAddon> {
    let root = crate::paths::addons();
    let Ok(entries) = std::fs::read_dir(&root) else { return Vec::new() };
    let mut found = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        let Some(id) = path.file_name().and_then(|v| v.to_str()).map(str::to_owned) else { continue };
        if !id.starts_with("liststudio-") || !path.is_dir() || !path.join("addon.toml").is_file() {
            continue;
        }
        let bytes = directory_bytes(&path);
        found.push(InstalledCloudAddon { id, directory: path, bytes });
    }
    found.sort_by(|a, b| a.id.cmp(&b.id));
    found
}

#[cfg(target_arch = "wasm32")]
pub fn installed_cloud_addons() -> Vec<InstalledCloudAddon> { Vec::new() }

/// Remove only a ListStudio-managed cloud add-on. Returns false when it is
/// absent; rejects paths and IDs outside the reserved namespace.
#[cfg(not(target_arch = "wasm32"))]
pub fn remove_cloud_addon(id: &str) -> Result<bool, String> {
    if !valid_cloud_addon_id(id) {
        return Err("invalid ListStudio cloud add-on ID".into());
    }
    let path = crate::paths::addons().join(id);
    if !path.exists() { return Ok(false); }
    if !path.is_dir() || !path.join("addon.toml").is_file() {
        return Err("refusing to remove a directory that is not a ListStudio cloud add-on".into());
    }
    std::fs::remove_dir_all(path).map_err(|e| format!("could not remove cloud add-on: {e}"))?;
    Ok(true)
}

#[cfg(target_arch = "wasm32")]
pub fn remove_cloud_addon(_id: &str) -> Result<bool, String> {
    Err("cloud add-on management is unavailable on this platform".into())
}

fn valid_cloud_addon_id(id: &str) -> bool {
    id.starts_with("liststudio-")
        && id.len() <= 80
        && id.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
        && !id.ends_with('-')
}

#[cfg(not(target_arch = "wasm32"))]
fn directory_bytes(path: &Path) -> u64 {
    let Ok(entries) = std::fs::read_dir(path) else { return 0 };
    entries.flatten().fold(0_u64, |sum, entry| {
        let p = entry.path();
        let size = if p.is_dir() {
            directory_bytes(&p)
        } else {
            std::fs::metadata(&p).map(|m| m.len()).unwrap_or(0)
        };
        sum.saturating_add(size)
    })
}

#[cfg(target_arch = "wasm32")]
fn directory_bytes(_path: &std::path::Path) -> u64 { 0 }

#[cfg(not(target_arch = "wasm32"))]
fn version_at_least(current: &str, minimum: &str) -> bool {
    fn parts(s: &str) -> Vec<u64> {
        s.split('.').map(|p| p.parse::<u64>().unwrap_or(0)).collect()
    }
    let mut a = parts(current);
    let mut b = parts(minimum);
    let n = a.len().max(b.len());
    a.resize(n, 0);
    b.resize(n, 0);
    a >= b
}
