use crate::{
    backup::backup,
    change_steam_cloud::change_steam_cloud,
    delete::delete,
    enums::Activity,
    get_input::{
        check_pirate, prompt_do_something_else, prompt_for_activity, prompt_for_isaac_version,
        prompt_for_save_file, prompt_turn_steam_cloud_off, Nav,
    },
    install::install,
    print_error,
    save_data_path::{
        get_documents_save_data_path, get_steam_cloud_enabled, get_steam_save_data_path,
    },
    save_files::{get_save_files, print_save_files},
};
use anyhow::{bail, Context, Result};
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
            Nav::Select(&isaac_version) => isaac_version,
            Nav::Back => continue 'game,
            Nav::Quit => return Ok(()),
        };

        let documents_save_data_path = get_documents_save_data_path(isaac_version)?;
        let steam_cloud_enabled_initial = get_steam_cloud_enabled(&documents_save_data_path)?;
        let mut steam_cloud_enabled =
            prompt_turn_steam_cloud_off(&documents_save_data_path, steam_cloud_enabled_initial)?;

        // TODO: Verify "log.txt" location.

        'activity: loop {
            print_section(isaac_version.info().full_name);

            // Only look for Steam if it is needed, since that can fail (e.g. if the user is not logged
            // in to Steam).
            let save_data_path = match steam_cloud_enabled {
                true => get_steam_save_data_path()?,
                false => documents_save_data_path.clone(),
            };

            // Check the save files again every time, since the previous action may have changed
            // them.
            let save_files = get_save_files(isaac_version, &save_data_path, steam_cloud_enabled);
            print_save_files(&save_files);

            let activity = match prompt_for_activity()? {
                Nav::Select(&activity) => activity,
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
                    let save_file = match prompt_for_save_file(activity, &save_files)? {
                        Nav::Select(save_file) => save_file,
                        Nav::Back => continue 'activity,
                        Nav::Quit => return Ok(()),
                    };
                    match activity {
                        Activity::Install => install(save_file, isaac_version),
                        Activity::Backup => backup(save_file, isaac_version),
                        Activity::Delete => delete(save_file, isaac_version),
                        Activity::ChangeSteamCloud | Activity::ManuallyInstall => unreachable!(),
                    }
                }
            };

            // A failed action is not fatal: show the error and let the user try something else.
            if let Err(err) = result {
                print_error(&err);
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
