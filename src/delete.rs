use anyhow::{bail, Context, Result};
use camino::Utf8PathBuf;
use colored::*;
use std::fs::remove_file;

use crate::{backup::confirm_and_offer_backup, enums::IsaacVersion};

pub fn delete(
    save_file: &(Utf8PathBuf, bool),
    save_file_slot: usize,
    isaac_version: IsaacVersion,
) -> Result<()> {
    let (existing_save_file_path, exists) = save_file;
    if !exists {
        bail!(
            "You cannot delete a save file for slot {} since the corresponding file does not exist.",
            save_file_slot,
        );
    }

    if !confirm_and_offer_backup(save_file, save_file_slot, isaac_version, "delete")? {
        return Ok(());
    }

    remove_file(existing_save_file_path).context(format!(
        "Failed to delete:\n{}",
        existing_save_file_path.to_string().green(),
    ))?;

    println!(
        "Successfully deleted:\n{}",
        existing_save_file_path.to_string().green(),
    );

    Ok(())
}
