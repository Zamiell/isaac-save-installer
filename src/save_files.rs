use crate::enums::IsaacVersion;
use camino::{Utf8Path, Utf8PathBuf};
use colored::Colorize;

const NUM_SAVE_SLOTS: usize = 3;

/// One of the save slots in the game. The corresponding file might not exist yet.
pub struct SaveFile {
    /// Starts at 1.
    pub slot: usize,
    pub path: Utf8PathBuf,
    pub exists: bool,
}

pub fn get_save_files(
    isaac_version: IsaacVersion,
    save_data_path: &Utf8Path,
    steam_cloud_enabled: bool,
) -> Vec<SaveFile> {
    let prefix = match steam_cloud_enabled {
        true => isaac_version.info().steam_cloud_prefix,
        false => "",
    };

    (1..=NUM_SAVE_SLOTS)
        .map(|slot| {
            let path = save_data_path.join(format!("{prefix}persistentgamedata{slot}.dat"));
            let exists = path.exists();
            SaveFile { slot, path, exists }
        })
        .collect()
}

pub fn print_save_files(save_files: &[SaveFile]) {
    println!("Your current save files are as follows:");
    for save_file in save_files {
        let value = match save_file.exists {
            true => save_file.path.as_str().green(),
            false => "[empty]".cyan(),
        };
        println!("{}) {}", save_file.slot, value);
    }
    println!();
}

#[cfg(test)]
mod tests {
    use super::*;
    use strum::VariantArray;

    fn get_first_file_names(steam_cloud_enabled: bool) -> Vec<String> {
        IsaacVersion::VARIANTS
            .iter()
            .map(|&version| {
                let save_files =
                    get_save_files(version, Utf8Path::new("nonexistent"), steam_cloud_enabled);
                assert_eq!(save_files.len(), NUM_SAVE_SLOTS);
                assert_eq!(save_files[0].slot, 1);
                assert!(!save_files[0].exists);
                save_files[0].path.file_name().unwrap().to_string()
            })
            .collect()
    }

    #[test]
    fn steam_cloud_file_names_have_a_prefix() {
        assert_eq!(
            get_first_file_names(true),
            [
                "persistentgamedata1.dat",
                "ab_persistentgamedata1.dat",
                "abp_persistentgamedata1.dat",
                "abp_persistentgamedata1.dat",
                "rep_persistentgamedata1.dat",
                "rep+persistentgamedata1.dat",
            ]
        );
    }

    #[test]
    fn documents_file_names_have_no_prefix() {
        for file_name in get_first_file_names(false) {
            assert_eq!(file_name, "persistentgamedata1.dat");
        }
    }
}
