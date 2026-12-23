//! Platform-specific code for locating the Steam installation and the currently logged-in Steam
//! user.

use crate::vdf::{self, Vdf};
use camino::{Utf8Path, Utf8PathBuf};
use std::fs::read_to_string;

#[cfg(windows)]
mod platform {
    use anyhow::{bail, Context, Result};
    use camino::Utf8PathBuf;
    use winreg::enums::HKEY_CURRENT_USER;

    const STEAM_REGISTRY_PATH: &str = "Software\\Valve\\Steam";
    const STEAM_PATH_KEY_VALUE: &str = "SteamPath";
    const ACTIVE_PROCESS_REGISTRY_PATH: &str = "Software\\Valve\\Steam\\ActiveProcess";
    const ACTIVE_USER_KEY_VALUE: &str = "ActiveUser";

    pub fn get_steam_installation_path() -> Result<Utf8PathBuf> {
        let hkcu = winreg::RegKey::predef(HKEY_CURRENT_USER);
        let steam_key = hkcu.open_subkey(STEAM_REGISTRY_PATH).context(format!(
            "Failed to get the Windows registry key: {}",
            STEAM_REGISTRY_PATH
        ))?;
        let steam_path_string: String =
            steam_key.get_value(STEAM_PATH_KEY_VALUE).context(format!(
                "Failed to get the \"{}\" value from the Windows registry key: {}",
                STEAM_PATH_KEY_VALUE, STEAM_REGISTRY_PATH
            ))?;
        let steam_path = Utf8PathBuf::from(steam_path_string);

        Ok(steam_path)
    }

    pub fn get_steam_active_user_id() -> Result<u32> {
        let hkcu = winreg::RegKey::predef(HKEY_CURRENT_USER);
        let active_process_key =
            hkcu.open_subkey(ACTIVE_PROCESS_REGISTRY_PATH)
                .context(format!(
                    "Failed to get the Windows registry key: {}",
                    ACTIVE_PROCESS_REGISTRY_PATH
                ))?;
        let active_user: u32 = active_process_key
            .get_value(ACTIVE_USER_KEY_VALUE)
            .context(format!(
                "Failed to get the \"{}\" value from the Windows registry key: {}",
                ACTIVE_USER_KEY_VALUE, ACTIVE_PROCESS_REGISTRY_PATH
            ))?;

        match active_user {
            0 => bail!("You are not currently logged into Steam. Please make sure that Steam is open and that you are logged in."),
            _ => Ok(active_user),
        }
    }
}

#[cfg(not(windows))]
mod platform {
    use super::read_vdf;
    use crate::vdf::Vdf;
    use anyhow::{bail, Context, Result};
    use camino::{Utf8Path, Utf8PathBuf};
    use colored::Colorize;

    /// The difference between a 64-bit Steam ID and the 32-bit account ID that Steam uses for the
    /// directory names inside of "userdata".
    const STEAM_ID_64_OFFSET: u64 = 76_561_197_960_265_728;

    const FLATPAK_STEAM_DIR: &str = ".var/app/com.valvesoftware.Steam";

    fn home_dir() -> Result<Utf8PathBuf> {
        let home = dirs_next::home_dir().context("Failed to find your home directory.")?;
        Utf8PathBuf::from_path_buf(home).map_err(|path| {
            anyhow::anyhow!("Failed to convert the following path to UTF8:\n{:?}", path)
        })
    }

    /// The possible locations of the Steam installation, in order of preference: the native
    /// package (which symlinks "~/.steam/steam" to the real location) and then Flatpak.
    fn steam_root_candidates(home: &Utf8Path) -> Vec<Utf8PathBuf> {
        let xdg_data_home = std::env::var("XDG_DATA_HOME")
            .ok()
            .filter(|dir| !dir.is_empty())
            .map(Utf8PathBuf::from)
            .unwrap_or_else(|| home.join(".local/share"));

        vec![
            home.join(".steam/steam"),
            home.join(".steam/root"),
            xdg_data_home.join("Steam"),
            home.join(".local/share/Steam"),
            home.join(FLATPAK_STEAM_DIR).join(".local/share/Steam"),
            home.join(FLATPAK_STEAM_DIR).join(".steam/steam"),
        ]
    }

    /// The possible locations of "registry.vdf", which holds the equivalent of the
    /// "HKCU\\Software\\Valve\\Steam" registry key on Windows.
    fn registry_vdf_candidates(home: &Utf8Path) -> Vec<Utf8PathBuf> {
        vec![
            home.join(".steam/registry.vdf"),
            home.join(FLATPAK_STEAM_DIR).join(".steam/registry.vdf"),
        ]
    }

    pub fn get_steam_installation_path() -> Result<Utf8PathBuf> {
        let home = home_dir()?;
        let candidates = steam_root_candidates(&home);

        for candidate in &candidates {
            if candidate.join("userdata").is_dir() || candidate.join("steamapps").is_dir() {
                // Resolve symlinks like "~/.steam/steam" so that printed paths are meaningful.
                let resolved = candidate
                    .canonicalize_utf8()
                    .unwrap_or_else(|_| candidate.clone());
                return Ok(resolved);
            }
        }

        let tried = candidates
            .iter()
            .map(|path| path.to_string())
            .collect::<Vec<_>>()
            .join("\n");
        bail!(
            "Failed to find your Steam installation. The following locations were checked:\n{}",
            tried.green(),
        )
    }

    pub fn get_steam_active_user_id() -> Result<u32> {
        let home = home_dir()?;

        // 1) The user that is currently logged into a running Steam client.
        if let Some(user_id) = get_active_user_from_registry_vdf(&home) {
            return Ok(user_id);
        }

        // 2) The user that most recently logged in, which works even when Steam is closed.
        let steam_path = get_steam_installation_path()?;
        if let Some(user_id) = get_most_recent_user_from_login_users(&steam_path) {
            return Ok(user_id);
        }

        // 3) The only user that has data for the game.
        if let Some(user_id) = get_only_user_with_isaac_data(&steam_path) {
            return Ok(user_id);
        }

        bail!("Failed to determine which Steam account you are using. Please make sure that Steam is open and that you are logged in.")
    }

    fn get_active_user_from_registry_vdf(home: &Utf8Path) -> Option<u32> {
        registry_vdf_candidates(home).iter().find_map(|path| {
            let registry = read_vdf(path)?;
            let active_user = registry
                .get_path(&[
                    "Registry",
                    "HKCU",
                    "Software",
                    "Valve",
                    "Steam",
                    "ActiveProcess",
                    "ActiveUser",
                ])?
                .as_str()?
                .parse::<u32>()
                .ok()?;
            (active_user != 0).then_some(active_user)
        })
    }

    fn get_most_recent_user_from_login_users(steam_path: &Utf8Path) -> Option<u32> {
        let login_users = read_vdf(&steam_path.join("config/loginusers.vdf"))?;
        let users = login_users.get("users")?;

        users.entries().iter().find_map(|(steam_id_64, user)| {
            let most_recent = user.get("MostRecent").and_then(Vdf::as_str) == Some("1");
            if !most_recent {
                return None;
            }
            steam_id_64_to_account_id(steam_id_64)
        })
    }

    fn get_only_user_with_isaac_data(steam_path: &Utf8Path) -> Option<u32> {
        let user_ids: Vec<u32> = steam_path
            .join("userdata")
            .read_dir_utf8()
            .ok()?
            .filter_map(Result::ok)
            .filter(|entry| {
                entry
                    .path()
                    .join(super::ISAAC_STEAM_ID.to_string())
                    .is_dir()
            })
            .filter_map(|entry| entry.file_name().parse::<u32>().ok())
            .filter(|&id| id != 0)
            .collect();

        match user_ids.as_slice() {
            [only] => Some(*only),
            _ => None,
        }
    }

    pub(super) fn steam_id_64_to_account_id(steam_id_64: &str) -> Option<u32> {
        let id = steam_id_64.parse::<u64>().ok()?;
        let account_id = id.checked_sub(STEAM_ID_64_OFFSET)?;
        u32::try_from(account_id).ok()
    }
}

pub use platform::{get_steam_active_user_id, get_steam_installation_path};

/// The Steam app ID of The Binding of Isaac: Rebirth (which all of the DLCs share).
pub const ISAAC_STEAM_ID: u32 = 250900;

fn read_vdf(path: &Utf8Path) -> Option<Vdf> {
    read_to_string(path)
        .ok()
        .map(|contents| vdf::parse(&contents))
}

/// Returns every Steam library folder (the main installation plus any extra drives), as listed in
/// "steamapps/libraryfolders.vdf".
pub fn get_steam_library_paths() -> Vec<Utf8PathBuf> {
    let Ok(steam_path) = get_steam_installation_path() else {
        return Vec::new();
    };

    let mut library_paths = vec![steam_path.clone()];
    let library_folders = read_vdf(&steam_path.join("steamapps").join("libraryfolders.vdf"));
    let folders = library_folders
        .as_ref()
        .and_then(|library_folders| library_folders.get("libraryfolders"))
        .map(Vdf::entries)
        .unwrap_or_default();
    for (_, folder) in folders {
        if let Some(path) = folder.get("path").and_then(Vdf::as_str) {
            let path = resolve_symlinks(Utf8PathBuf::from(path));
            if !library_paths.contains(&path) {
                library_paths.push(path);
            }
        }
    }

    library_paths
}

#[cfg(not(windows))]
fn resolve_symlinks(path: Utf8PathBuf) -> Utf8PathBuf {
    path.canonicalize_utf8().unwrap_or(path)
}

/// On Windows, resolving a path would convert it to the "\\?\" format, which is confusing to show to
/// the user.
#[cfg(windows)]
fn resolve_symlinks(path: Utf8PathBuf) -> Utf8PathBuf {
    path
}

#[cfg(all(test, not(windows)))]
mod tests {
    use super::platform::steam_id_64_to_account_id;

    #[test]
    fn converts_steam_id_64_to_account_id() {
        assert_eq!(steam_id_64_to_account_id("76561197960287930"), Some(22202));
        assert_eq!(steam_id_64_to_account_id("123"), None);
        assert_eq!(steam_id_64_to_account_id("not a number"), None);
    }
}
