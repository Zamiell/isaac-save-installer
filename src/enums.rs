use strum_macros::{Display, FromRepr};

#[derive(Clone, Copy, Display, FromRepr)]
pub enum IsaacVersion {
    Rebirth,
    Afterbirth,
    AfterbirthPlus,
    AfterbirthPlusBP5,
    Repentance,
    RepentancePlus,
}

impl IsaacVersion {
    pub fn full_name(self) -> &'static str {
        match self {
            IsaacVersion::Rebirth => "The Binding of Isaac: Rebirth",
            IsaacVersion::Afterbirth => "The Binding of Isaac: Afterbirth",
            IsaacVersion::AfterbirthPlus => "The Binding of Isaac: Afterbirth+",
            IsaacVersion::AfterbirthPlusBP5 => "The Binding of Isaac: Afterbirth+ (Booster Pack 5)",
            IsaacVersion::Repentance => "The Binding of Isaac: Repentance",
            IsaacVersion::RepentancePlus => "The Binding of Isaac: Repentance+",
        }
    }
}

#[derive(Clone, Copy, FromRepr, PartialEq)]
pub enum Activity {
    Install,
    Backup,
    Delete,
    ChangeSteamCloud,
    ManuallyInstall,
}
