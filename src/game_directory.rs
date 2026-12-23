//! Finds the save data directory by looking inside of the directory that the game is installed in.

use crate::steam::get_steam_library_paths;
use camino::{Utf8Path, Utf8PathBuf};
use std::fs::read_to_string;

const GAME_DIRECTORY_NAME: &str = "The Binding of Isaac Rebirth";

/// Every time that the game is launched, it writes the location of its save data to this file.
const SAVE_DATA_PATH_TXT: &str = "savedatapath.txt";
const SAVE_DATA_PATH_LABEL: &str = "save data path:";

/// Returns the save data directories that the installed copies of the game point to, in order of
/// preference. They are not guaranteed to exist.
pub fn get_save_data_path_candidates(version_directory_name: &str) -> Vec<Utf8PathBuf> {
    get_steam_library_paths()
        .into_iter()
        .map(|library_path| {
            library_path
                .join("steamapps")
                .join("common")
                .join(GAME_DIRECTORY_NAME)
        })
        .filter(|game_path| game_path.is_dir())
        .flat_map(|game_path| get_candidates_for_game(&game_path, version_directory_name))
        .collect()
}

fn get_candidates_for_game(game_path: &Utf8Path, version_directory_name: &str) -> Vec<Utf8PathBuf> {
    let mut candidates = Vec::new();

    let declared_path = read_to_string(game_path.join(SAVE_DATA_PATH_TXT))
        .ok()
        .and_then(|contents| parse_save_data_path(&contents));
    if let Some(declared_path) = declared_path {
        // The file only has the directory for the version of the game that was launched last, but
        // the directories for the other versions are next to it. (Joining does nothing if the path
        // is already absolute.)
        if let Some(parent) = game_path.join(declared_path).parent() {
            candidates.push(parent.join(version_directory_name));
            // The native Linux port uses lowercase directory names.
            candidates.push(parent.join(version_directory_name.to_lowercase()));
        }
    }

    // On some computers, the game puts its "Documents" directory next to the executable.
    candidates.push(
        game_path
            .join("Documents")
            .join("My Games")
            .join(version_directory_name),
    );

    candidates
}

/// Gets the path from a line like the following. (The slashes really are mixed like this.)
///
/// `Save Data Path: C:\Users\Alice/Documents/My Games/Binding of Isaac Repentance+/`
fn parse_save_data_path(contents: &str) -> Option<Utf8PathBuf> {
    contents.lines().find_map(|line| {
        let line = line.trim_start_matches('\u{feff}').trim();
        let label = line.get(..SAVE_DATA_PATH_LABEL.len())?;
        if !label.eq_ignore_ascii_case(SAVE_DATA_PATH_LABEL) {
            return None;
        }

        let path = line[SAVE_DATA_PATH_LABEL.len()..].trim();
        (!path.is_empty()).then(|| Utf8PathBuf::from(path))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::{create_dir_all, remove_dir_all, write};

    const REPENTANCE: &str = "Binding of Isaac Repentance";
    const REPENTANCE_PLUS: &str = "Binding of Isaac Repentance+";

    fn create_test_directory(name: &str) -> Utf8PathBuf {
        let path = Utf8PathBuf::from_path_buf(std::env::temp_dir())
            .unwrap()
            .join(format!(
                "isaac-game-directory-{name}-{}",
                std::process::id()
            ));
        create_dir_all(&path).unwrap();
        path
    }

    #[test]
    fn parses_the_save_data_path_line() {
        let contents = "Informational only.\r\n\r\nModding Data Path: C:\\Game/mods/\r\nSave Data Path: C:\\Users\\Alice/Documents/My Games/Binding of Isaac Repentance+/\r\n";
        assert_eq!(
            parse_save_data_path(contents).unwrap(),
            "C:\\Users\\Alice/Documents/My Games/Binding of Isaac Repentance+/"
        );
    }

    #[test]
    fn ignores_files_without_a_save_data_path() {
        for contents in [
            "",
            "Modding Data Path: /mods/",
            "Save Data Path:  ",
            "éééééééééé",
        ] {
            assert_eq!(parse_save_data_path(contents), None);
        }
    }

    #[test]
    fn finds_the_declared_directory_and_the_other_versions() {
        let root = create_test_directory("declared");
        let my_games = root.join("Documents").join("My Games");
        for name in [REPENTANCE, REPENTANCE_PLUS] {
            create_dir_all(my_games.join(name)).unwrap();
        }
        // This directory does not have "Documents" in it, so only the text file can be used.
        let game_path = root.join("game");
        create_dir_all(&game_path).unwrap();
        write(
            game_path.join(SAVE_DATA_PATH_TXT),
            format!("Save Data Path: {root}/Documents/My Games/{REPENTANCE_PLUS}/\r\n"),
        )
        .unwrap();

        for name in [REPENTANCE, REPENTANCE_PLUS] {
            let candidates = get_candidates_for_game(&game_path, name);
            let found = candidates.iter().find(|path| path.is_dir()).unwrap();
            assert_eq!(
                found.canonicalize_utf8().unwrap(),
                my_games.join(name).canonicalize_utf8().unwrap()
            );
        }

        remove_dir_all(&root).unwrap();
    }

    #[test]
    fn finds_documents_next_to_the_game() {
        let game_path = create_test_directory("documents");
        let expected = game_path
            .join("Documents")
            .join("My Games")
            .join(REPENTANCE_PLUS);

        // There is no text file.
        assert_eq!(
            get_candidates_for_game(&game_path, REPENTANCE_PLUS),
            [expected]
        );

        remove_dir_all(&game_path).unwrap();
    }
}
