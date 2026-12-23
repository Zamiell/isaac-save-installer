use strum::{Display, VariantArray};

/// The variants are in the same order as they appear in the menu.
#[derive(Clone, Copy, Debug, Display, VariantArray)]
pub enum IsaacVersion {
    Rebirth,
    Afterbirth,
    AfterbirthPlus,
    AfterbirthPlusBP5,
    Repentance,
    RepentancePlus,
}

/// Everything that differs between the versions of the game.
pub struct IsaacVersionInfo {
    pub full_name: &'static str,

    /// The name of the directory inside of "My Games".
    pub directory_name: &'static str,

    /// The prefix of the save file names when Steam Cloud is on.
    pub steam_cloud_prefix: &'static str,

    /// The contents of the fully-unlocked save file.
    pub save_file_bytes: &'static [u8],
}

impl IsaacVersion {
    pub fn info(self) -> IsaacVersionInfo {
        match self {
            IsaacVersion::Rebirth => IsaacVersionInfo {
                full_name: "The Binding of Isaac: Rebirth",
                directory_name: "Binding of Isaac Rebirth",
                steam_cloud_prefix: "",
                save_file_bytes: include_bytes!("../saves/Rebirth/persistentgamedata.dat"),
            },
            IsaacVersion::Afterbirth => IsaacVersionInfo {
                full_name: "The Binding of Isaac: Afterbirth",
                directory_name: "Binding of Isaac Afterbirth",
                steam_cloud_prefix: "ab_",
                save_file_bytes: include_bytes!("../saves/Afterbirth/persistentgamedata.dat"),
            },
            IsaacVersion::AfterbirthPlus => IsaacVersionInfo {
                full_name: "The Binding of Isaac: Afterbirth+ (Vanilla through Booster Pack 4)",
                directory_name: "Binding of Isaac Afterbirth+",
                steam_cloud_prefix: "abp_",
                save_file_bytes: include_bytes!("../saves/Afterbirth+/persistentgamedata.dat"),
            },
            IsaacVersion::AfterbirthPlusBP5 => IsaacVersionInfo {
                full_name: "The Binding of Isaac: Afterbirth+ (Booster Pack 5)",
                directory_name: "Binding of Isaac Afterbirth+",
                steam_cloud_prefix: "abp_",
                save_file_bytes: include_bytes!("../saves/Afterbirth+BP5/persistentgamedata.dat"),
            },
            IsaacVersion::Repentance => IsaacVersionInfo {
                full_name: "The Binding of Isaac: Repentance",
                directory_name: "Binding of Isaac Repentance",
                steam_cloud_prefix: "rep_",
                save_file_bytes: include_bytes!("../saves/Repentance/persistentgamedata.dat"),
            },
            IsaacVersion::RepentancePlus => IsaacVersionInfo {
                full_name: "The Binding of Isaac: Repentance+",
                directory_name: "Binding of Isaac Repentance+",
                steam_cloud_prefix: "rep+",
                save_file_bytes: include_bytes!("../saves/Repentance+/persistentgamedata.dat"),
            },
        }
    }
}

/// The variants are in the same order as they appear in the menu.
#[derive(Clone, Copy, VariantArray)]
pub enum Activity {
    Install,
    Backup,
    Delete,
    ChangeSteamCloud,
    ManuallyInstall,
}

impl Activity {
    pub fn description(self) -> &'static str {
        match self {
            Activity::Install => "Install a new fully-unlocked file.",
            Activity::Backup => "Backup an existing save file.",
            Activity::Delete => "Delete an existing save file.",
            Activity::ChangeSteamCloud => {
                "Change your \"SteamCloud\" setting in the \"options.ini\" file."
            }
            Activity::ManuallyInstall => {
                "Manually install a save file without using this installer."
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The number of achievements is a little-endian integer at offset 24. It increases with every
    /// version of the game, so it identifies which version a save file is for.
    #[test]
    fn versions_have_the_matching_save_file() {
        let num_achievements: Vec<u32> = IsaacVersion::VARIANTS
            .iter()
            .map(|version| {
                let bytes = version.info().save_file_bytes;
                u32::from_le_bytes(bytes[24..28].try_into().unwrap())
            })
            .collect();
        assert_eq!(num_achievements, [179, 277, 349, 404, 638, 642]);
    }
}
