use anyhow::{bail, Context, Result};
use chrono::{DateTime, Local};
use colored::*;
use std::fs::copy;

use crate::{
    enums::IsaacVersion,
    get_input::{confirm_backup_first, confirm_destroy_save_file},
    save_files::SaveFile,
    utils::get_dir_of_running_exe,
};

pub fn backup(save_file: &SaveFile, isaac_version: IsaacVersion) -> Result<()> {
    if !save_file.exists {
        bail!(
            "You cannot backup a save file for slot {} since the corresponding file does not exist.",
            save_file.slot,
        );
    }

    let source = save_file.path.as_str().green();
    let file_name = save_file
        .path
        .file_name()
        .with_context(|| format!("Failed to get the file name from the path of:\n{source}"))?;
    let destination_path = get_dir_of_running_exe()?.join(get_backup_file_name(
        file_name,
        isaac_version,
        Local::now(),
    ));
    let destination = destination_path.as_str().green();

    if destination_path.exists() {
        bail!(
            "You cannot backup that save file because the following file already exists in the directory next to this program:\n{destination}"
        )
    }

    copy(&save_file.path, &destination_path)
        .with_context(|| format!("Failed to copy:\n{source}\n-->\n{destination}"))?;

    println!("Successfully copied:\n{source}\n-->\n{destination}");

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
    save_file: &SaveFile,
    isaac_version: IsaacVersion,
    verb: &str,
) -> Result<bool> {
    if !confirm_destroy_save_file(save_file, verb)? {
        println!("Cancelled. Your save file was not changed.");
        return Ok(false);
    }

    if confirm_backup_first()? {
        backup(save_file, isaac_version)?;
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
