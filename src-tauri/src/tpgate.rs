// D:/app/mfg_unlockedUI/src-tauri/src/tpgate.rs
// rust / tpgate.rs / tauri / TPGate base-DLL backup, deploy, build, and 1-click ACE setup

use serde::{Deserialize, Serialize};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use sysinfo::{ProcessRefreshKind, ProcessesToUpdate, System, UpdateKind};
use tauri::AppHandle;

use crate::util::{data_dir, hidden_command, is_safe_rel, now_iso, read_json, write_json, ErrStr, Res};

const TPGATE_META: &str = ".tpgate.json";
const TPGATE_BAK: &str = ".tpgate.bak";
const TPGATE_MAIN_ZIP: &str = "https://github.com/DynamiByte/TPGate/archive/refs/heads/main.zip";
const BUNDLED_TPGATE_DLL: &[u8] = include_bytes!("../resources/tpgate.dll");

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
struct TpgateMeta {
    base_dll: String,
    installed_at: String,
}

#[derive(Serialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct TpgateStatus {
    pub detected_base_dll: Option<String>,
    pub installed: bool,
    pub has_backup: bool,
    pub backup_file: Option<String>,
    pub dll_cached: bool,
    pub cached_dll_path: Option<String>,
    pub installed_at: Option<String>,
}

#[derive(Serialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct BatchAceResult {
    pub configured: Vec<String>,
    pub skipped: Vec<String>,
    pub errors: Vec<String>,
}

fn cache_dll_path(app: &AppHandle) -> Res<PathBuf> {
    let dir = data_dir(app)?.join("tpgate");
    std::fs::create_dir_all(&dir).es()?;
    Ok(dir.join("tpgate.dll"))
}

fn ensure_cached_dll(app: &AppHandle) -> Res<PathBuf> {
    let dest = cache_dll_path(app)?;
    if !dest.is_file() {
        std::fs::write(&dest, BUNDLED_TPGATE_DLL).es()?;
    }
    Ok(dest)
}

fn find_zig_exe() -> Option<PathBuf> {
    if let Ok(out) = hidden_command("where").arg("zig.exe").output() {
        if out.status.success() {
            if let Some(first) = String::from_utf8_lossy(&out.stdout).lines().next() {
                let p = PathBuf::from(first.trim());
                if p.is_file() {
                    return Some(p);
                }
            }
        }
    }
    if let Ok(profile) = std::env::var("USERPROFILE") {
        let candidates = [
            PathBuf::from(&profile).join(".local").join("zig").join("zig.exe"),
            PathBuf::from(&profile)
                .join("Downloads")
                .join("zig-x86_64-windows-0.17.0")
                .join("zig-x86_64-windows-0.17.0")
                .join("zig.exe"),
        ];
        for c in candidates {
            if c.is_file() {
                return Some(c);
            }
        }
    }
    None
}

fn running_in(dir: &Path) -> Vec<String> {
    let mut sys = System::new();
    sys.refresh_processes_specifics(
        ProcessesToUpdate::All,
        true,
        ProcessRefreshKind::nothing().with_exe(UpdateKind::OnlyIfNotSet),
    );
    let root = dir.to_string_lossy().to_lowercase();
    let mut out: Vec<String> = sys
        .processes()
        .values()
        .filter_map(|p| p.exe())
        .filter(|exe| exe.to_string_lossy().to_lowercase().starts_with(&root))
        .filter_map(|exe| exe.file_name().map(|s| s.to_string_lossy().to_string()))
        .collect();
    out.sort();
    out.dedup();
    out
}

pub fn detect_base_dll(dir: &Path) -> Option<String> {
    if let Some(meta) = read_json::<TpgateMeta>(&dir.join(TPGATE_META)) {
        if is_safe_rel(&meta.base_dll) {
            return Some(meta.base_dll);
        }
    }
    let Ok(entries) = std::fs::read_dir(dir) else {
        return None;
    };
    let mut base_match: Option<String> = None;
    let mut fallback: Option<String> = None;
    for entry in entries.flatten() {
        if !entry.file_type().map(|t| t.is_file()).unwrap_or(false) {
            continue;
        }
        let name = entry.file_name().to_string_lossy().to_string();
        let lower = name.to_lowercase();
        if lower.ends_with("shippingbase.dll") || lower == "tpshell.dll" || lower == "tpshell64.dll" {
            return Some(name);
        }
        if lower.ends_with("base.dll") && !lower.starts_with("ace-") && base_match.is_none() {
            base_match = Some(name);
        } else if lower.ends_with(TPGATE_BAK) && fallback.is_none() {
            fallback = Some(name.trim_end_matches(TPGATE_BAK).to_string());
        }
    }
    base_match.or(fallback)
}

pub fn build_status(dir: &Path, cached_dll: Option<&Path>) -> TpgateStatus {
    let meta: Option<TpgateMeta> = read_json(&dir.join(TPGATE_META));
    let base_dll = meta
        .as_ref()
        .map(|m| m.base_dll.clone())
        .or_else(|| detect_base_dll(dir));

    let (has_backup, backup_file) = match &base_dll {
        Some(base) => {
            let bak_name = format!("{base}{TPGATE_BAK}");
            let exists = dir.join(&bak_name).exists();
            (exists, exists.then_some(bak_name))
        }
        None => (false, None),
    };

    let dll_cached = cached_dll.map(|p| p.exists()).unwrap_or(false);
    TpgateStatus {
        detected_base_dll: base_dll,
        installed: meta.is_some(),
        has_backup,
        backup_file,
        dll_cached,
        cached_dll_path: dll_cached
            .then(|| cached_dll.map(|p| p.to_string_lossy().to_string()))
            .flatten(),
        installed_at: meta.map(|m| m.installed_at),
    }
}

pub fn install_to_dir(dir: &Path, cached_dll: &Path, base_dll: Option<String>) -> Res<TpgateStatus> {
    if !dir.is_dir() {
        return Err("Target directory does not exist".into());
    }
    if !cached_dll.is_file() {
        return Err("tpgate.dll is not cached yet".into());
    }
    let base = base_dll
        .filter(|s| is_safe_rel(s) && s.to_lowercase().ends_with(".dll"))
        .or_else(|| detect_base_dll(dir))
        .ok_or_else(|| "No *Base.dll or TPShell.dll found in target directory".to_string())?;

    let target = dir.join(&base);
    let backup = dir.join(format!("{base}{TPGATE_BAK}"));

    if target.exists() && !backup.exists() {
        std::fs::rename(&target, &backup).map_err(|e| format!("backup {base}: {e}"))?;
    }

    if let Err(e) = std::fs::copy(cached_dll, &target) {
        if backup.exists() && !target.exists() {
            let _ = std::fs::rename(&backup, &target);
        }
        return Err(format!("copy tpgate.dll to {base}: {e}"));
    }

    let meta = TpgateMeta {
        base_dll: base,
        installed_at: now_iso(),
    };
    write_json(&dir.join(TPGATE_META), &meta)?;
    Ok(build_status(dir, Some(cached_dll)))
}

pub fn restore_from_dir(dir: &Path, cached_dll: Option<&Path>) -> Res<TpgateStatus> {
    if !dir.is_dir() {
        return Err("Target directory does not exist".into());
    }
    let base = detect_base_dll(dir)
        .ok_or_else(|| "No TPGate installation or backup found in target directory".to_string())?;
    let target = dir.join(&base);
    let backup = dir.join(format!("{base}{TPGATE_BAK}"));

    if !backup.exists() {
        return Err(format!("Backup file {base}{TPGATE_BAK} not found"));
    }
    if target.exists() {
        std::fs::remove_file(&target).map_err(|e| format!("remove {base}: {e}"))?;
    }
    std::fs::rename(&backup, &target).map_err(|e| format!("restore {base}: {e}"))?;
    let meta_path = dir.join(TPGATE_META);
    if meta_path.exists() {
        let _ = std::fs::remove_file(&meta_path);
    }
    Ok(build_status(dir, cached_dll))
}

#[tauri::command]
pub fn tpgate_status(dir: String, app: AppHandle) -> Res<TpgateStatus> {
    let cached = ensure_cached_dll(&app)?;
    Ok(build_status(Path::new(&dir), Some(&cached)))
}

#[tauri::command]
pub fn import_tpgate_dll(path: String, app: AppHandle) -> Res<String> {
    let src = Path::new(&path);
    if !src.is_file() {
        return Err("Selected file does not exist".into());
    }
    let ext_ok = src
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.eq_ignore_ascii_case("dll"))
        .unwrap_or(false);
    if !ext_ok {
        return Err("Selected file must be a .dll".into());
    }
    let dest = cache_dll_path(&app)?;
    std::fs::copy(src, &dest).es()?;
    Ok(dest.to_string_lossy().to_string())
}

#[tauri::command]
pub async fn fetch_tpgate_release(app: AppHandle) -> Res<String> {
    let zig = find_zig_exe()
        .ok_or_else(|| "zig.exe not found in PATH (bundled tpgate.dll is already ready to use)".to_string())?;

    let client = reqwest::Client::builder()
        .user_agent("dlss-unlocked-manager/0.1")
        .build()
        .es()?;
    let bytes = client
        .get(TPGATE_MAIN_ZIP)
        .send()
        .await
        .es()?
        .error_for_status()
        .es()?
        .bytes()
        .await
        .es()?;

    let dest = cache_dll_path(&app)?;
    tauri::async_runtime::spawn_blocking(move || -> Res<String> {
        let tmp = std::env::temp_dir().join(format!("tpgate_build_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(&tmp).es()?;

        let mut archive = zip::ZipArchive::new(std::io::Cursor::new(bytes)).es()?;
        for i in 0..archive.len() {
            let mut file = archive.by_index(i).es()?;
            let Some(rel) = file.enclosed_name().map(|p| p.to_path_buf()) else {
                continue;
            };
            let out_path = tmp.join(rel);
            if file.is_dir() {
                std::fs::create_dir_all(&out_path).es()?;
            } else {
                if let Some(parent) = out_path.parent() {
                    std::fs::create_dir_all(parent).es()?;
                }
                let mut out = std::fs::File::create(&out_path).es()?;
                let mut buf = Vec::new();
                file.read_to_end(&mut buf).es()?;
                out.write_all(&buf).es()?;
            }
        }

        let src_dir = tmp.join("TPGate-main");
        let output = hidden_command(&zig.to_string_lossy())
            .args(["build", "-Doptimize=ReleaseFast"])
            .current_dir(&src_dir)
            .output()
            .es()?;
        if !output.status.success() {
            let err = String::from_utf8_lossy(&output.stderr);
            let _ = std::fs::remove_dir_all(&tmp);
            return Err(format!("zig build failed: {err}"));
        }

        let built = src_dir.join("zig-out").join("bin").join("tpgate.dll");
        if !built.is_file() {
            let _ = std::fs::remove_dir_all(&tmp);
            return Err("tpgate.dll was not produced by zig build".into());
        }
        std::fs::copy(&built, &dest).es()?;
        let _ = std::fs::remove_dir_all(&tmp);
        Ok(dest.to_string_lossy().to_string())
    })
    .await
    .es()?
}

#[tauri::command]
pub fn install_tpgate(dir: String, base_dll: Option<String>, app: AppHandle) -> Res<TpgateStatus> {
    let dir_path = Path::new(&dir);
    let running = running_in(dir_path);
    if !running.is_empty() {
        return Err(format!("Close {} before installing TPGate", running.join(", ")));
    }
    let cached = ensure_cached_dll(&app)?;
    install_to_dir(dir_path, &cached, base_dll)
}

#[tauri::command]
pub fn restore_tpgate(dir: String, app: AppHandle) -> Res<TpgateStatus> {
    let dir_path = Path::new(&dir);
    let running = running_in(dir_path);
    if !running.is_empty() {
        return Err(format!("Close {} before restoring original DLL", running.join(", ")));
    }
    let cached = ensure_cached_dll(&app).ok();
    restore_from_dir(dir_path, cached.as_deref())
}

#[tauri::command]
pub fn setup_all_ace_games(dirs: Vec<String>, app: AppHandle) -> Res<BatchAceResult> {
    let cached = ensure_cached_dll(&app)?;
    let mut res = BatchAceResult::default();
    for dir in dirs {
        let dir_path = Path::new(&dir);
        if !dir_path.is_dir() {
            continue;
        }
        let Some(base) = detect_base_dll(dir_path) else {
            res.skipped.push(dir);
            continue;
        };
        let running = running_in(dir_path);
        if !running.is_empty() {
            res.errors.push(format!("{dir}: close {}", running.join(", ")));
            continue;
        }
        match install_to_dir(dir_path, &cached, Some(base)) {
            Ok(_) => res.configured.push(dir),
            Err(e) => res.errors.push(format!("{dir}: {e}")),
        }
    }
    Ok(res)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn install_and_restore_preserves_original_dll() {
        let tmp = std::env::temp_dir().join(format!("tpgate_test_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(&tmp).unwrap();

        let game_dir = tmp.join("Win64");
        std::fs::create_dir_all(&game_dir).unwrap();
        let orig = game_dir.join("SilverPalaceClient-Win64-ShippingBase.dll");
        std::fs::write(&orig, b"ORIGINAL_BASE").unwrap();

        let cached = tmp.join("tpgate.dll");
        std::fs::write(&cached, b"TPGATE_STAGE").unwrap();

        let st = install_to_dir(&game_dir, &cached, None).unwrap();
        assert!(st.installed);
        assert!(st.has_backup);
        assert_eq!(st.detected_base_dll.as_deref(), Some("SilverPalaceClient-Win64-ShippingBase.dll"));
        assert_eq!(std::fs::read(&orig).unwrap(), b"TPGATE_STAGE");
        assert_eq!(
            std::fs::read(game_dir.join("SilverPalaceClient-Win64-ShippingBase.dll.tpgate.bak")).unwrap(),
            b"ORIGINAL_BASE"
        );

        let restored = restore_from_dir(&game_dir, Some(&cached)).unwrap();
        assert!(!restored.installed);
        assert!(!restored.has_backup);
        assert_eq!(std::fs::read(&orig).unwrap(), b"ORIGINAL_BASE");

        let _ = std::fs::remove_dir_all(&tmp);
    }
}
