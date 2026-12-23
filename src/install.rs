use crate::{backup::confirm_and_offer_backup, enums::IsaacVersion, save_files::SaveFile};
use anyhow::{Context, Result};
use colored::Colorize;
use std::fs::write;

pub fn install(save_file: &SaveFile, isaac_version: IsaacVersion) -> Result<()> {
    if save_file.exists && !confirm_and_offer_backup(save_file, isaac_version, "overwrite")? {
        return Ok(());
    }

    let path = save_file.path.as_str().green();
    write(&save_file.path, isaac_version.info().save_file_bytes)
        .with_context(|| format!("Failed to write data to the following path:\n{path}"))?;

    println!("Successfully installed a fully-unlocked save file to:\n{path}");

    Ok(())
}
