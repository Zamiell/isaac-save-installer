//! Platform-specific code for locating the Steam installation and the currently logged-in Steam
//! user.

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
    use anyhow::{bail, Result};
    use camino::Utf8PathBuf;

    pub fn get_steam_installation_path() -> Result<Utf8PathBuf> {
        bail!("Locating the Steam installation is not yet supported on this platform.")
    }

    pub fn get_steam_active_user_id() -> Result<u32> {
        bail!("Locating the active Steam user is not yet supported on this platform.")
    }
}

pub use platform::{get_steam_active_user_id, get_steam_installation_path};
