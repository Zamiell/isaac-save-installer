use crate::{backup::confirm_and_offer_backup, enums::IsaacVersion, save_files::SaveFile};
use anyhow::{bail, Context, Result};
use colored::Colorize;
use std::fs::remove_file;

pub fn delete(save_file: &SaveFile, isaac_version: IsaacVersion) -> Result<()> {
    if !save_file.exists {
        bail!(
            "You cannot delete a save file for slot {} since the corresponding file does not exist.",
            save_file.slot,
        );
    }

    if !confirm_and_offer_backup(save_file, isaac_version, "delete")? {
        return Ok(());
    }

    let path = save_file.path.as_str().green();
    remove_file(&save_file.path).with_context(|| format!("Failed to delete:\n{path}"))?;

    println!("Successfully deleted:\n{path}");

    Ok(())
}
