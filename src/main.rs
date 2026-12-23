use anyhow::Error;

use colored::*;
use get_input::prompt_for_user_to_hit_enter;
use isaac_save_installer::isaac_save_installer;

mod backup;
mod change_steam_cloud;
mod constants;
mod delete;
mod enums;
mod get_input;
mod install;
mod isaac_save_installer;
mod save_data_path;
mod save_files;
mod steam;
mod utils;
#[cfg(not(windows))]
mod vdf;

fn main() {
    if let Err(err) = isaac_save_installer() {
        print_error(&err);
        println!();
        println!("You can now close this window.");
        prompt_for_user_to_hit_enter().ok();
        std::process::exit(1);
    }

    // The user chose to close the program, so there is no need to wait for them to read anything.
    println!("Goodbye!");
}

pub fn print_error(err: &Error) {
    // The alternate format includes the underlying causes (e.g. "Permission denied").
    println!("{} {:#}", "Error:".red(), err);
    println!();
    print_permissions_hint();
}

#[cfg(windows)]
fn print_permissions_hint() {
    println!("If you think the error is related to permissions, then you can try running this program again as an administrator:");
    println!("https://www.digitalcitizen.life/run-as-admin/");
}

#[cfg(not(windows))]
fn print_permissions_hint() {
    println!("If you think the error is related to permissions, then make sure that your save files and the directories that contain them are owned by your user (and not by root). For example:");
    println!("ls -l ~/.local/share/Steam/steamapps/compatdata/250900/pfx/drive_c/users/steamuser/Documents/\"My Games\"");
}
