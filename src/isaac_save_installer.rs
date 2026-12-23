use crate::{
    backup::backup,
    change_steam_cloud::change_steam_cloud,
    delete::delete,
    enums::{Activity, IsaacVersion},
    get_input::{
        check_pirate, prompt_do_something_else, prompt_for_activity, prompt_for_isaac_version,
        prompt_for_save_file_slot, prompt_turn_steam_cloud_off, Nav,
    },
    install::install,
    save_data_path::{
        get_documents_save_data_path, get_steam_cloud_enabled, get_steam_save_data_path,
    },
};
use anyhow::{bail, Context, Result};
use camino::{Utf8Path, Utf8PathBuf};
use colored::*;
use sysinfo::System;

const VERSION: &str = env!("CARGO_PKG_VERSION");

pub fn isaac_save_installer() -> Result<()> {
    #[cfg(windows)]
    colored::control::set_virtual_terminal(true)
        .expect("Failed to set the virtual terminal setting.");
    print_banner();
    check_if_root()?;
    check_if_isaac_open()?;
    check_pirate()?;

    // Each "continue 'game" goes back to the game selection menu, and each "continue 'activity"
    // goes back to the main menu for the selected game. Returning means that the user chose to
    // close the program.
    'game: loop {
        print_section("Game selection");
        let isaac_version = match prompt_for_isaac_version()? {
            Nav::Select(isaac_version) => isaac_version,
            Nav::Back => continue 'game,
            Nav::Quit => return Ok(()),
        };

        let documents_save_data_path = get_documents_save_data_path(isaac_version)?;
        let steam_cloud_enabled_initial = get_steam_cloud_enabled(&documents_save_data_path)?;
        let mut steam_cloud_enabled =
            prompt_turn_steam_cloud_off(&documents_save_data_path, steam_cloud_enabled_initial)?;

        // TODO: Verify "log.txt" location.

        'activity: loop {
            print_section(isaac_version.full_name());

            // Only look for Steam if it is needed, since that can fail (e.g. if the user is not logged
            // in to Steam).
            let save_data_path = match steam_cloud_enabled {
                true => get_steam_save_data_path()?,
                false => documents_save_data_path.clone(),
            };

            // Check the save files again every time, since the previous action may have changed
            // them.
            let existing_save_files =
                get_existing_save_files(isaac_version, &save_data_path, steam_cloud_enabled);
            print_save_files(&existing_save_files)?;

            let activity = match prompt_for_activity()? {
                Nav::Select(activity) => activity,
                Nav::Back => continue 'game,
                Nav::Quit => return Ok(()),
            };

            let result = match activity {
                Activity::ChangeSteamCloud => {
                    let result = change_steam_cloud(&documents_save_data_path, steam_cloud_enabled);
                    // The setting may have been toggled, which changes where the save files are.
                    steam_cloud_enabled = get_steam_cloud_enabled(&documents_save_data_path)?;
                    result
                }
                Activity::ManuallyInstall => {
                    println!("First, download the fully unlocked save file from here:");
                    println!("https://github.com/Zamiell/isaac-save-installer/tree/main/saves");
                    println!("Second, rename the downloaded file to have the same name as your existing save file, and then overwrite your existing save file with the downloaded one.");
                    Ok(())
                }
                Activity::Install | Activity::Backup | Activity::Delete => {
                    let save_file_slot = match prompt_for_save_file_slot(activity)? {
                        Nav::Select(save_file_slot) => save_file_slot,
                        Nav::Back => continue 'activity,
                        Nav::Quit => return Ok(()),
                    };
                    let save_file_index = save_file_slot - 1;
                    let save_file = existing_save_files.get(save_file_index).context(format!(
                        "Failed to get the save file at index: {}",
                        save_file_index
                    ))?;

                    match activity {
                        Activity::Install => install(save_file, save_file_slot, isaac_version),
                        Activity::Backup => backup(save_file, save_file_slot, isaac_version),
                        Activity::Delete => delete(save_file, save_file_slot, isaac_version),
                        Activity::ChangeSteamCloud | Activity::ManuallyInstall => unreachable!(),
                    }
                }
            };

            // A failed action is not fatal: show the error and let the user try something else.
            if let Err(err) = result {
                println!("{} {:#}", "Error:".red(), err);
                println!();
                crate::print_permissions_hint();
            }
            println!();

            if !prompt_do_something_else()? {
                return Ok(());
            }
        }
    }
}

fn print_section(title: &str) {
    println!("{}", format!("──── {} ────", title).bold());
    println!();
}

fn print_banner() {
    println!("+------------------------------------+");
    println!("|   The Binding of Isaac: Rebirth    |");
    println!("|             (and DLCs)             |");
    println!("| Fully Unlocked Save File Installer |");
    println!("|               v{}               |", VERSION);
    println!("+------------------------------------+");
    println!();
}

/// The names of the game's process. On Linux, the game either runs through Proton (where the
/// Windows executable name is kept) or as the native port of Rebirth / Afterbirth / Afterbirth+.
#[cfg(windows)]
const ISAAC_PROCESS_NAMES: &[&str] = &["isaac-ng.exe"];
#[cfg(not(windows))]
const ISAAC_PROCESS_NAMES: &[&str] = &["isaac-ng.exe", "isaac.x64", "isaac.i386", "isaac"];

fn check_if_isaac_open() -> Result<()> {
    let system = System::new_all().context("Failed to get the list of running processes.")?;
    let num_isaac_processes: usize = ISAAC_PROCESS_NAMES
        .iter()
        .map(|name| system.processes_by_exact_name(name.as_ref()).count())
        .sum();

    match num_isaac_processes {
        0 => Ok(()),
        _ => bail!("You are currently running The Binding of Isaac: Rebirth.\nClose the game before you run this installer."),
    }
}

/// On Linux, running as root (e.g. with "sudo") would make us look for Steam in "/root" and leave
/// behind save files that the game cannot write to, so refuse to do so.
#[cfg(not(windows))]
fn check_if_root() -> Result<()> {
    use std::os::unix::fs::MetadataExt;

    let is_root = std::fs::metadata("/proc/self")
        .map(|metadata| metadata.uid() == 0)
        .unwrap_or(false);
    if is_root {
        bail!("Do not run this installer as root (e.g. with \"sudo\"). Run it as the same user that you play the game with.");
    }

    Ok(())
}

#[cfg(windows)]
fn check_if_root() -> Result<()> {
    Ok(())
}

fn get_existing_save_files(
    isaac_version: IsaacVersion,
    save_data_path: &Utf8Path,
    steam_cloud_enabled: bool,
) -> Vec<(Utf8PathBuf, bool)> {
    const NUM_SAVE_FILES: u32 = 3;

    let prefix = get_file_name_prefix(isaac_version, steam_cloud_enabled);

    let mut save_file_paths: Vec<(Utf8PathBuf, bool)> = Vec::new();
    for i in 0..NUM_SAVE_FILES {
        let file_name = format!("{}persistentgamedata{}.dat", prefix, i + 1);
        let save_file_path = save_data_path.join(file_name);
        let exists = save_file_path.exists();
        let tuple = (save_file_path, exists);
        save_file_paths.push(tuple);
    }

    save_file_paths
}

fn get_file_name_prefix(isaac_version: IsaacVersion, steam_cloud_enabled: bool) -> String {
    if !steam_cloud_enabled {
        return String::from("");
    }

    let prefix = match isaac_version {
        IsaacVersion::Rebirth => "",
        IsaacVersion::Afterbirth => "ab_",
        IsaacVersion::AfterbirthPlus | IsaacVersion::AfterbirthPlusBP5 => "abp_",
        IsaacVersion::Repentance => "rep_",
        IsaacVersion::RepentancePlus => "rep+",
    };

    String::from(prefix)
}

fn print_save_files(existing_save_files: &[(Utf8PathBuf, bool)]) -> Result<()> {
    println!("Your current save files are as follows:");
    for (i, (save_file_path, exists)) in existing_save_files.iter().enumerate() {
        let value = match exists {
            true => save_file_path.to_string().green(),
            false => "[empty]".cyan(),
        };
        println!("{}) {}", i + 1, value);
    }
    println!();

    Ok(())
}
