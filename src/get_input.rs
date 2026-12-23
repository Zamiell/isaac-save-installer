use crate::{
    constants::STEAM_CLOUD_NAME,
    enums::{Activity, IsaacVersion},
    save_data_path::toggle_steam_cloud_enabled,
};
use anyhow::{bail, Context, Result};
use camino::Utf8Path;
use colored::*;
use std::ops::RangeInclusive;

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

/// Shows a numbered menu (printed by `print_options`) together with the navigation options, and
/// asks until the user picks something valid. `select` converts the typed number into an option.
/// If `back_label` is provided, "0" goes back to the previous menu.
fn prompt_menu<T>(
    print_options: impl Fn(),
    back_label: Option<&str>,
    select: impl Fn(usize) -> Option<T>,
) -> Result<Nav<T>> {
    loop {
        print_options();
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

        if let Some(selection) = input.parse::<usize>().ok().and_then(&select) {
            return Ok(Nav::Select(selection));
        }

        println!("{} {}", "Error:".red(), SELECTION_ERROR_MSG);
        println!();
    }
}

pub fn confirm_quit() -> Result<bool> {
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

pub fn prompt_for_isaac_version() -> Result<Nav<IsaacVersion>> {
    prompt_menu(
        || {
            println!("Which game do you want to manage the save files for?");
            println!("1) The Binding of Isaac: Rebirth");
            println!("2) The Binding of Isaac: Afterbirth");
            println!("3) The Binding of Isaac: Afterbirth+ (Vanilla through Booster Pack 4)");
            println!("4) The Binding of Isaac: Afterbirth+ (Booster Pack 5)");
            println!("5) The Binding of Isaac: Repentance");
            println!("6) The Binding of Isaac: Repentance+");
        },
        None,
        // e.g. 1 corresponds to element 0
        |input| IsaacVersion::from_repr(input.checked_sub(1)?),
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
        toggle_steam_cloud_enabled(documents_save_data_path, steam_cloud_enabled)?;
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

pub fn confirm_destroy_save_file(
    save_file_path: &Utf8Path,
    save_file_slot: usize,
    verb: &str,
) -> Result<bool> {
    println!(
        "{} This will permanently {} your existing save file in slot {}:\n{}\nAre you sure?",
        "Warning:".yellow(),
        verb,
        save_file_slot,
        save_file_path.to_string().green(),
    );
    println!("{}", INPUT_BOOL_EXPLANATION_MSG);

    get_user_input_y_n()
}

pub fn confirm_backup_first() -> Result<bool> {
    println!("Do you want to back up the existing save file first? (This is recommended.)");
    println!("{}", INPUT_BOOL_EXPLANATION_MSG);

    get_user_input_y_n()
}

pub fn prompt_for_activity() -> Result<Nav<Activity>> {
    prompt_menu(
        || {
            println!("What do you want to do?");
            println!("1) Install a new fully-unlocked file.");
            println!("2) Backup an existing save file.");
            println!("3) Delete an existing save file.");
            println!("4) Change your \"SteamCloud\" setting in the \"options.ini\" file.");
            println!("5) Manually install a save file without using this installer.");
        },
        Some("choose a different game"),
        // e.g. 1 corresponds to element 0
        |input| Activity::from_repr(input.checked_sub(1)?),
    )
}

pub fn prompt_for_save_file_slot(activity: Activity) -> Result<Nav<usize>> {
    let verb = match activity {
        Activity::Backup => "backup",
        Activity::Install => "install the fully-unlocked save file to",
        Activity::Delete => "delete",
        _ => "touch",
    };

    prompt_menu(
        || {
            println!("Which save file do you want to {}?", verb);
            println!("1) Save slot 1");
            println!("2) Save slot 2");
            println!("3) Save slot 3");
        },
        Some("choose a different action"),
        |input| RangeInclusive::new(1, 3).contains(&input).then_some(input),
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

    // We cannot use "try_read!" here, since it stops at the first whitespace character and paths
    // can contain spaces (e.g. "My Games").
    let mut input = String::new();
    std::io::stdin()
        .read_line(&mut input)
        .context("Failed to read the path.")?;
    println!();

    Ok(input.trim().to_string())
}

pub fn prompt_for_user_to_hit_enter() -> Result<()> {
    get_user_input_string()?;
    Ok(())
}
