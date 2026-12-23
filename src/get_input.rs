use crate::{
    constants::STEAM_CLOUD_NAME,
    enums::{Activity, IsaacVersion},
    save_data_path::set_steam_cloud_enabled,
    save_files::SaveFile,
};
use anyhow::{bail, Context, Result};
use camino::Utf8Path;
use colored::*;
use strum::VariantArray;

const SELECTION_ERROR_MSG: &str = "That is not a valid selection.";
const INPUT_NUMBER_EXPLANATION_MSG: &str = "[Type the number and press enter.]";
const INPUT_BOOL_EXPLANATION_MSG: &str = "[Type y or n and press enter.]";

/// The result of a menu: either one of its options, or a navigation command.
pub enum Nav<T> {
    Select(T),
    Back,
    Quit,
}

fn get_user_input_string() -> Result<String> {
    let mut input = String::new();
    let num_bytes = std::io::stdin()
        .read_line(&mut input)
        .context("Failed to read the input.")?;
    if num_bytes == 0 {
        // The input stream was closed (e.g. Ctrl+D on Linux or Ctrl+Z on Windows), so there is no
        // way to ask again.
        bail!("No input was provided.");
    }
    println!();

    let trimmed_input = input.trim().to_string();
    Ok(trimmed_input)
}

/// Asks until the user types a valid yes or no answer.
fn get_user_input_y_n() -> Result<bool> {
    loop {
        let input = get_user_input_string()?;

        match input.to_lowercase().as_str() {
            "y" | "yes" => return Ok(true),
            "n" | "no" => return Ok(false),
            _ => {
                println!("{} {}", "Error:".red(), SELECTION_ERROR_MSG);
                println!("{}", INPUT_BOOL_EXPLANATION_MSG);
            }
        }
    }
}

/// Shows a numbered menu together with the navigation options, and asks until the user picks
/// something valid. If `back_label` is provided, "0" goes back to the previous menu.
fn prompt_menu<'a, T>(
    question: &str,
    options: &'a [T],
    get_label: impl Fn(&T) -> String,
    back_label: Option<&str>,
) -> Result<Nav<&'a T>> {
    loop {
        println!("{question}");
        for (i, option) in options.iter().enumerate() {
            println!("{}) {}", i + 1, get_label(option));
        }
        if let Some(back_label) = back_label {
            println!("{}", format!("0) Go back ({})", back_label).cyan());
        }
        println!("{}", "q) Quit".cyan());
        println!("{}", INPUT_NUMBER_EXPLANATION_MSG);

        let input = get_user_input_string()?;
        match input.to_lowercase().as_str() {
            "q" | "quit" | "exit" => {
                if confirm_quit()? {
                    return Ok(Nav::Quit);
                }
                continue;
            }
            "0" | "b" | "back" if back_label.is_some() => return Ok(Nav::Back),
            _ => {}
        }

        if let Some(option) = get_selected_option(options, &input) {
            return Ok(Nav::Select(option));
        }

        println!("{} {}", "Error:".red(), SELECTION_ERROR_MSG);
        println!();
    }
}

/// The options are numbered starting from 1.
fn get_selected_option<'a, T>(options: &'a [T], input: &str) -> Option<&'a T> {
    let number = input.parse::<usize>().ok()?;
    options.get(number.checked_sub(1)?)
}

fn confirm_quit() -> Result<bool> {
    println!("Are you sure you want to quit?");
    println!("{}", INPUT_BOOL_EXPLANATION_MSG);

    get_user_input_y_n()
}

pub fn prompt_do_something_else() -> Result<bool> {
    println!("Do you want to do anything else? (Choosing \"n\" will close this program.)");
    println!("{}", INPUT_BOOL_EXPLANATION_MSG);

    get_user_input_y_n()
}

pub fn check_pirate() -> Result<()> {
    println!("Did you legally purchase the game on Steam?");
    println!("{}", INPUT_BOOL_EXPLANATION_MSG);

    let input = get_user_input_y_n()?;
    match input {
        true => Ok(()),
        false => {
            bail!("This installer will only work with the official Steam version of the game.")
        }
    }
}

pub fn prompt_for_isaac_version() -> Result<Nav<&'static IsaacVersion>> {
    prompt_menu(
        "Which game do you want to manage the save files for?",
        IsaacVersion::VARIANTS,
        |isaac_version| isaac_version.info().full_name.to_string(),
        None,
    )
}

pub fn prompt_turn_steam_cloud_off(
    documents_save_data_path: &Utf8Path,
    steam_cloud_enabled: bool,
) -> Result<bool> {
    if !steam_cloud_enabled {
        return Ok(false);
    }

    println!("{} You have \"SteamCloud=1\" in your options.ini file, which is not recommended, since it can interfere with installing a full save file. Additionally, you are more likely to permanently lose your save to cloud sync issues. Do you want me to disable it for you?", "Warning:".yellow());
    println!("{}", INPUT_BOOL_EXPLANATION_MSG);

    // Returns whether Steam Cloud is still enabled after the prompt.
    let turn_off = get_user_input_y_n()?;
    if turn_off {
        set_steam_cloud_enabled(documents_save_data_path, false)?;
    }
    Ok(!turn_off)
}

pub fn confirm_toggle_steam_cloud(steam_cloud_enabled: bool) -> Result<bool> {
    let verb = match steam_cloud_enabled {
        true => "on",
        false => "off",
    };
    println!(
        "Currently, the \"{}\" feature is turned {}.",
        STEAM_CLOUD_NAME, verb,
    );
    if steam_cloud_enabled {
        println!("Turning it off will make the game read from the save files in the \"Documents\" directory instead of in the \"Steam\" directory.");
        println!("Doing this is recommended since it makes managing your save files easier.");
        println!("You can also try doing this as a troubleshooting technique if you have previously installed save files and the game does not seem to be reading them.");
        println!();
        println!("Do you want to turn it off?")
    } else {
        println!("Turning it on will make the game read from the save files in the \"Steam\" directory instead of in the \"Documents\" directory.");
        println!();
        println!("Do you want to turn it on?")
    }
    println!("{}", INPUT_BOOL_EXPLANATION_MSG);

    get_user_input_y_n()
}

pub fn confirm_destroy_save_file(save_file: &SaveFile, verb: &str) -> Result<bool> {
    println!(
        "{} This will permanently {} your existing save file in slot {}:\n{}\nAre you sure?",
        "Warning:".yellow(),
        verb,
        save_file.slot,
        save_file.path.as_str().green(),
    );
    println!("{}", INPUT_BOOL_EXPLANATION_MSG);

    get_user_input_y_n()
}

pub fn confirm_backup_first() -> Result<bool> {
    println!("Do you want to back up the existing save file first? (This is recommended.)");
    println!("{}", INPUT_BOOL_EXPLANATION_MSG);

    get_user_input_y_n()
}

pub fn prompt_for_activity() -> Result<Nav<&'static Activity>> {
    prompt_menu(
        "What do you want to do?",
        Activity::VARIANTS,
        |activity| activity.description().to_string(),
        Some("choose a different game"),
    )
}

pub fn prompt_for_save_file(activity: Activity, save_files: &[SaveFile]) -> Result<Nav<&SaveFile>> {
    let verb = match activity {
        Activity::Backup => "backup",
        Activity::Install => "install the fully-unlocked save file to",
        Activity::Delete => "delete",
        Activity::ChangeSteamCloud | Activity::ManuallyInstall => unreachable!(),
    };

    prompt_menu(
        &format!("Which save file do you want to {verb}?"),
        save_files,
        |save_file| format!("Save slot {}", save_file.slot),
        Some("choose a different action"),
    )
}

pub fn prompt_for_log_txt_path() -> Result<String> {
    println!(
        "Please paste the full path to your \"log.txt\" file (or the directory that contains it)."
    );
    #[cfg(windows)]
    println!("(e.g. C:\\Users\\Alice\\Documents\\My Games\\Binding of Isaac Repentance+\\log.txt)");
    #[cfg(not(windows))]
    println!("(e.g. ~/.local/share/Steam/steamapps/compatdata/250900/pfx/drive_c/users/steamuser/Documents/My Games/Binding of Isaac Repentance+/log.txt)");
    println!("[Paste the path and press enter, or press enter without typing anything to quit.]");

    get_user_input_string()
}

pub fn prompt_for_user_to_hit_enter() -> Result<()> {
    get_user_input_string()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn menu_options_are_numbered_from_one() {
        let options = ["a", "b"];
        assert_eq!(get_selected_option(&options, "1"), Some(&"a"));
        assert_eq!(get_selected_option(&options, "2"), Some(&"b"));
        for input in ["0", "3", "-1", "", "a"] {
            assert_eq!(get_selected_option(&options, input), None);
        }
    }
}
