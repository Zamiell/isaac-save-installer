use anyhow::{bail, Context, Result};
use camino::Utf8PathBuf;
use chrono::{DateTime, Local};
use colored::*;
use std::fs::copy;

use crate::{
    enums::IsaacVersion,
    get_input::{confirm_backup_first, confirm_destroy_save_file},
    utils::get_dir_of_running_exe,
};

pub fn backup(
    (existing_save_file_path, exists): &(Utf8PathBuf, bool),
    save_file_slot: usize,
    isaac_version: IsaacVersion,
) -> Result<()> {
    if !exists {
        bail!(
            "You cannot backup a save file for slot {} since the corresponding file does not exist.",
            save_file_slot,
        );
    }

    let dir_path = get_dir_of_running_exe()?;
    let file_name = existing_save_file_path.file_name().context(format!(
        "Failed to get the file name from the path of:\n{}",
        existing_save_file_path.to_string().green(),
    ))?;
    let destination_path =
        dir_path.join(get_backup_file_name(file_name, isaac_version, Local::now()));

    if destination_path.exists() {
        bail!(
            "You cannot backup that save file because the following file already exists in the directory next to this program:\n{}",
            destination_path.to_string().green(),
        )
    }

    copy(existing_save_file_path, &destination_path).context(format!(
        "Failed to copy:\n{}\n-->\n{}",
        existing_save_file_path.to_string().green(),
        destination_path.to_string().green(),
    ))?;

    println!(
        "Successfully copied:\n{}\n-->\n{}",
        existing_save_file_path.to_string().green(),
        destination_path.to_string().green(),
    );

    Ok(())
}

/// The version and the time are included so that backups never collide with each other: every
/// version of the game uses the same file names when Steam Cloud is off.
fn get_backup_file_name(
    file_name: &str,
    isaac_version: IsaacVersion,
    now: DateTime<Local>,
) -> String {
    // Colons are not allowed in Windows file names.
    let timestamp = now.format("%Y-%m-%d_%H-%M-%S");
    format!("{isaac_version}_{timestamp}_{file_name}")
}

/// To be used before overwriting or deleting an existing save file. Returns false if the user does
/// not want to continue. If a requested backup fails, an error is returned so that the save file is
/// left alone.
pub fn confirm_and_offer_backup(
    save_file: &(Utf8PathBuf, bool),
    save_file_slot: usize,
    isaac_version: IsaacVersion,
    verb: &str,
) -> Result<bool> {
    if !confirm_destroy_save_file(&save_file.0, save_file_slot, verb)? {
        println!("Cancelled. Your save file was not changed.");
        return Ok(false);
    }

    if confirm_backup_first()? {
        backup(save_file, save_file_slot, isaac_version)?;
        println!();
    }

    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    #[test]
    fn backup_file_name_has_version_and_time() {
        let now = Local.with_ymd_and_hms(2026, 1, 2, 13, 4, 5).unwrap();
        assert_eq!(
            get_backup_file_name("persistentgamedata1.dat", IsaacVersion::Repentance, now),
            "Repentance_2026-01-02_13-04-05_persistentgamedata1.dat"
        );
    }
}
