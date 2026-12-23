use crate::{
    constants::{OPTIONS_INI, OPTIONS_SECTION_NAME, STEAM_CLOUD_NAME},
    enums::IsaacVersion,
    game_directory::get_save_data_path_candidates,
    get_input::prompt_for_log_txt_path,
    steam::{get_steam_active_user_id, get_steam_installation_path, ISAAC_STEAM_ID},
};
use anyhow::{bail, Context, Result};
use camino::{Utf8Path, Utf8PathBuf};
use colored::Colorize;
use std::fs::read_to_string;

const LOG_TXT: &str = "log.txt";

pub fn get_steam_save_data_path() -> Result<Utf8PathBuf> {
    let steam_installation_path = get_steam_installation_path()?;
    let steam_user_id = get_steam_active_user_id()?;

    let steam_save_data_path = steam_installation_path
        .join("userdata")
        .join(steam_user_id.to_string())
        .join(ISAAC_STEAM_ID.to_string())
        .join("remote");

    Ok(steam_save_data_path)
}

pub fn get_documents_save_data_path(isaac_version: IsaacVersion) -> Result<Utf8PathBuf> {
    let version_directory_name = isaac_version.info().directory_name;

    if let Some(path) = find_documents_save_data_path(version_directory_name) {
        return Ok(path);
    }

    // We could not automatically find the directory, so ask the user for it. (On Windows, this can
    // happen if the user has renamed their Windows user. On Linux, this can happen if the game is
    // being run through a custom Wine prefix.)
    let default_log_txt_path = get_default_log_txt_path(version_directory_name);
    println!(
        "{} Failed to find your documents save data directory at:\n{}\n\nDo you have the selected version of the game installed? If you do, try opening the game, closing the game, and then retrying (so that the \"{}\" file is created).\n",
        "Warning:".yellow(),
        default_log_txt_path.green(),
        LOG_TXT,
    );

    prompt_for_documents_save_data_path()
}

#[cfg(windows)]
fn find_documents_save_data_path(version_directory_name: &str) -> Option<Utf8PathBuf> {
    // The game itself knows best, so check what it says first.
    let path_from_game = get_save_data_path_candidates(version_directory_name)
        .into_iter()
        .find(|path| path.join(LOG_TXT).exists());
    if path_from_game.is_some() {
        return path_from_game;
    }

    let username = get_username();

    // If the user has a custom "Documents" directory, Isaac ignores this and instead puts its files
    // in the standard location. (e.g.
    // "C:\Users\Alice\Documents\My Games\Binding of Isaac Repentance\log.txt")
    find_save_data_path_on_drives(&username, "Documents", version_directory_name)
        // The standard documents location does not seem to exist, so the user might have a
        // "Documents" directory that is in a custom location. The "dirs_next" library queries the
        // Windows API to determine this.
        .or_else(|| {
            let documents_path = Utf8PathBuf::from_path_buf(dirs_next::document_dir()?).ok()?;
            get_save_data_path_if_exists(&documents_path, version_directory_name)
        })
        // As a last resort, try looking in the "OneDrive" directory. (e.g.
        // "C:\Users\Alice\OneDrive\Documents\My Games\Binding of Isaac Repentance\log.txt")
        .or_else(|| {
            find_save_data_path_on_drives(&username, "OneDrive\\Documents", version_directory_name)
        })
}

/// Looks inside of the user's home directory on the C drive first, and then on every other drive.
#[cfg(windows)]
fn find_save_data_path_on_drives(
    username: &str,
    documents_directory: &str,
    version_directory_name: &str,
) -> Option<Utf8PathBuf> {
    std::iter::once('C')
        .chain('A'..='Z')
        .find_map(|drive_letter| {
            let documents_path = Utf8PathBuf::from(format!("{drive_letter}:\\"))
                .join("Users")
                .join(username)
                .join(documents_directory);
            get_save_data_path_if_exists(&documents_path, version_directory_name)
        })
}

#[cfg(windows)]
fn get_save_data_path_if_exists(
    documents_path: &Utf8Path,
    version_directory_name: &str,
) -> Option<Utf8PathBuf> {
    let path = documents_path.join("My Games").join(version_directory_name);
    path.join(LOG_TXT).exists().then_some(path)
}

#[cfg(windows)]
fn get_username() -> String {
    whoami::username().unwrap_or_else(|_| String::from("unknown"))
}

#[cfg(windows)]
fn get_default_log_txt_path(version_directory_name: &str) -> String {
    format!(
        "C:\\Users\\{}\\Documents\\My Games\\{}\\{}",
        get_username(),
        version_directory_name,
        LOG_TXT,
    )
}

/// On Linux, the game can store its "documents" files in several places:
///
/// - Inside the Proton prefix of any Steam library, e.g.
///   "~/.local/share/Steam/steamapps/compatdata/250900/pfx/drive_c/users/steamuser/Documents/My
///   Games/Binding of Isaac Repentance+". (This is the only option for Repentance and
///   Repentance+, which do not have a native Linux version.)
/// - In the data directory of the native Linux port (Rebirth, Afterbirth, and Afterbirth+), e.g.
///   "~/.local/share/binding of isaac afterbirth+".
/// - Inside of a plain Wine prefix.
/// - Wherever the installed game says that it is.
///
/// If more than one of these contains a "log.txt" file (e.g. the user has played both the native
/// and the Proton version), we pick the one that the game wrote to most recently.
#[cfg(not(windows))]
fn find_documents_save_data_path(version_directory_name: &str) -> Option<Utf8PathBuf> {
    get_linux_documents_save_data_path_candidates(version_directory_name)
        .into_iter()
        .filter_map(|path| {
            let modified = path.join(LOG_TXT).metadata().ok()?.modified().ok()?;
            Some((path, modified))
        })
        .max_by_key(|(_, modified)| *modified)
        .map(|(path, _)| path)
}

#[cfg(not(windows))]
fn get_linux_documents_save_data_path_candidates(version_directory_name: &str) -> Vec<Utf8PathBuf> {
    let mut candidates = get_save_data_path_candidates(version_directory_name);

    // Proton prefixes in every Steam library folder.
    for library_path in crate::steam::get_steam_library_paths() {
        candidates.push(
            get_proton_documents_path(&library_path)
                .join("My Games")
                .join(version_directory_name),
        );
    }

    // The native Linux port, which uses a lowercase directory name inside of "$XDG_DATA_HOME".
    if let Some(data_dir) = dirs_next::data_dir().and_then(|p| Utf8PathBuf::from_path_buf(p).ok()) {
        candidates.push(data_dir.join(version_directory_name.to_lowercase()));
        candidates.push(data_dir.join(version_directory_name));
    }

    // A plain Wine prefix.
    if let Some(home) = dirs_next::home_dir().and_then(|p| Utf8PathBuf::from_path_buf(p).ok()) {
        let wine_prefix = std::env::var("WINEPREFIX")
            .ok()
            .filter(|dir| !dir.is_empty())
            .map(Utf8PathBuf::from)
            .unwrap_or_else(|| home.join(".wine"));
        let username = std::env::var("USER").unwrap_or_default();
        if !username.is_empty() {
            candidates.push(
                wine_prefix
                    .join("drive_c/users")
                    .join(username)
                    .join("Documents/My Games")
                    .join(version_directory_name),
            );
        }
    }

    candidates
}

#[cfg(not(windows))]
fn get_proton_documents_path(library_path: &Utf8Path) -> Utf8PathBuf {
    library_path
        .join("steamapps/compatdata")
        .join(ISAAC_STEAM_ID.to_string())
        .join("pfx/drive_c/users/steamuser/Documents")
}

#[cfg(not(windows))]
fn get_default_log_txt_path(version_directory_name: &str) -> String {
    let library_path =
        get_steam_installation_path().unwrap_or_else(|_| Utf8PathBuf::from("~/.local/share/Steam"));
    get_proton_documents_path(&library_path)
        .join("My Games")
        .join(version_directory_name)
        .join(LOG_TXT)
        .to_string()
}

/// Repeatedly asks the user for the location of their "log.txt" file (or the directory containing
/// it) until a valid one is provided. An empty input aborts.
fn prompt_for_documents_save_data_path() -> Result<Utf8PathBuf> {
    loop {
        let input = prompt_for_log_txt_path()?;
        if input.is_empty() {
            bail!("No \"{}\" location was provided.", LOG_TXT);
        }

        match parse_documents_save_data_path(&input) {
            Some(path) => return Ok(path),
            None => println!(
                "{} Failed to find a \"{}\" file at:\n{}\n",
                "Error:".red(),
                LOG_TXT,
                input.green(),
            ),
        }
    }
}

/// Converts user input into the directory containing "log.txt", if it exists. Accepts either the
/// path to the "log.txt" file itself or the directory that contains it.
fn parse_documents_save_data_path(input: &str) -> Option<Utf8PathBuf> {
    // Windows Explorer's "Copy as path" feature wraps the path in double quotes.
    let trimmed = input.trim().trim_matches(|c| c == '"' || c == '\'');
    let path = expand_tilde(trimmed);

    if path.is_dir() {
        return path.join(LOG_TXT).is_file().then_some(path);
    }

    if path.is_file() && path.file_name() == Some(LOG_TXT) {
        return path.parent().map(Utf8Path::to_path_buf);
    }

    None
}

/// Expands a leading "~" to the user's home directory, since paths typed into the prompt are not
/// expanded by a shell. (This is a no-op on Windows, where "~" is not used.)
fn expand_tilde(path: &str) -> Utf8PathBuf {
    if cfg!(not(windows)) {
        if let Some(rest) = path.strip_prefix('~') {
            if rest.is_empty() || rest.starts_with('/') {
                if let Some(home) =
                    dirs_next::home_dir().and_then(|p| Utf8PathBuf::from_path_buf(p).ok())
                {
                    return home.join(rest.trim_start_matches('/'));
                }
            }
        }
    }

    Utf8PathBuf::from(path)
}

pub fn get_steam_cloud_enabled(documents_save_data_path: &Utf8Path) -> Result<bool> {
    let options_ini = get_options_ini(documents_save_data_path)?;

    let options_section = options_ini
        .section(Some(OPTIONS_SECTION_NAME))
        .context(format!(
            "The \"{}\" file does not have a section called: {}",
            OPTIONS_INI, OPTIONS_SECTION_NAME,
        ))?;

    let steam_cloud_string = options_section.get(STEAM_CLOUD_NAME).context(format!(
        "The \"{}\" file does not have a key called: {}",
        OPTIONS_INI, STEAM_CLOUD_NAME,
    ))?;

    match steam_cloud_string {
        "0" => Ok(false),
        "1" => Ok(true),
        _ => bail!(
            "The value for the \"{}\" key is invalid: {}",
            STEAM_CLOUD_NAME,
            steam_cloud_string,
        ),
    }
}

fn get_options_ini(documents_save_data_path: &Utf8Path) -> Result<ini::Ini> {
    let options_ini_path = get_options_ini_path(documents_save_data_path)?;

    let options_ini_string = read_to_string(&options_ini_path).context(format!(
        "Failed to read the file:\n{}",
        options_ini_path.to_string().green(),
    ))?;

    let options_ini = ini::Ini::load_from_str(&options_ini_string).context(format!(
        "Failed to parse the file:\n{}",
        options_ini_path.to_string().green(),
    ))?;

    Ok(options_ini)
}

fn get_options_ini_path(documents_save_data_path: &Utf8Path) -> Result<Utf8PathBuf> {
    let options_ini_path = documents_save_data_path.join(OPTIONS_INI);

    if !options_ini_path.exists() {
        bail!(
            "Failed to find your \"{}\" file at:\n{}",
            OPTIONS_INI,
            options_ini_path.to_string().green(),
        );
    }

    Ok(options_ini_path)
}

pub fn set_steam_cloud_enabled(documents_save_data_path: &Utf8Path, enabled: bool) -> Result<()> {
    let mut options_ini = get_options_ini(documents_save_data_path)?;
    let new_setting = match enabled {
        true => "1",
        false => "0",
    };
    options_ini
        .with_section(Some(OPTIONS_SECTION_NAME))
        .set(STEAM_CLOUD_NAME, new_setting);

    let options_ini_path = get_options_ini_path(documents_save_data_path)?;
    options_ini.write_to_file(&options_ini_path)?;

    println!(
        "Successfully set the \"{}\" value to \"{}\" in the following file:\n{}",
        STEAM_CLOUD_NAME,
        new_setting,
        options_ini_path.to_string().green(),
    );

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::{create_dir_all, remove_dir_all, write};

    #[test]
    fn steam_cloud_can_be_turned_off_and_on() {
        let dir = Utf8PathBuf::from_path_buf(std::env::temp_dir())
            .unwrap()
            .join(format!("isaac-save-installer-test-{}", std::process::id()));
        create_dir_all(&dir).unwrap();
        let options_ini_path = dir.join(OPTIONS_INI);
        write(
            &options_ini_path,
            "[Options]\r\nLanguage=0\r\nSteamCloud=1\r\nMusicVolume=0.5000\r\n",
        )
        .unwrap();

        assert!(get_steam_cloud_enabled(&dir).unwrap());
        for enabled in [false, false, true] {
            set_steam_cloud_enabled(&dir, enabled).unwrap();
            assert_eq!(get_steam_cloud_enabled(&dir).unwrap(), enabled);
        }

        // The other settings must be preserved.
        let options_ini = get_options_ini(&dir).unwrap();
        let section = options_ini.section(Some(OPTIONS_SECTION_NAME)).unwrap();
        assert_eq!(section.len(), 3);
        assert_eq!(section.get("Language"), Some("0"));
        assert_eq!(section.get("MusicVolume"), Some("0.5000"));

        remove_dir_all(&dir).unwrap();
    }
}
