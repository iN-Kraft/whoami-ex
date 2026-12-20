use std::collections::HashSet;
use std::fs;
use std::path::{Path};
use crate::steam_install::SteamInstall;

pub struct SteamInfo {
    installs: Box<[SteamInstall]>,
    user_ids: HashSet<u64>
}

impl SteamInfo {

    const ACCOUNT_BASE_ID: u64 = 76561197960265728;

    pub fn new(custom_dir: Option<&Path>) -> Self {
        let installs = SteamInstall::detect(custom_dir);
        let user_ids: HashSet<u64> = installs.iter().flat_map(|install| {
            Self::user_from_file(install).into_iter().chain(Self::user_from_userdata(install))
        }).collect();

        Self {
            installs: installs.into_boxed_slice(),
            user_ids
        }
    }

    fn user_from_file(install: &SteamInstall) -> Vec<u64> {
        let Ok(contents) = fs::read_to_string(install.loginusers_path()) else {
            return vec![];
        };

        let Ok(vdf) = steam_vdf_parser::parse_text(&contents) else {
            return vec![];
        };

        if !vdf.key().eq_ignore_ascii_case("users") {
            return vec![];
        }

        let Some(obj) = vdf.as_obj() else {
            return vec![];
        };

        obj.keys()
            .filter_map(|key| key.parse::<u64>().ok())
            .collect()
    }

    fn user_from_userdata(install: &SteamInstall) -> Vec<u64> {
        let Ok(entries) = fs::read_dir(install.userdata_path()) else {
            return vec![];
        };

        entries.filter_map(Result::ok)
            .filter(|entry| entry.file_type().is_ok_and(|ft| ft.is_dir()))
            .filter_map(|entry| {
                let name = entry.file_name();
                let account_id: u32 = name.to_str()?.parse().ok()?;

                if account_id == 0 {
                    return None;
                }

                Self::ACCOUNT_BASE_ID.checked_add(u64::from(account_id))
            }).collect()
    }

    pub fn installs(&self) -> &[SteamInstall] {
        &self.installs
    }

    pub fn user_ids(&self) -> &HashSet<u64> {
        &self.user_ids
    }

    pub fn is_native(&self) -> bool {
        self.installs.iter().any(|install| matches!(install, SteamInstall::Native(_)))
    }

    pub fn is_flatpak(&self) -> bool {
        self.installs.iter().any(|install| matches!(install, SteamInstall::Flatpak(_)))
    }

    pub fn is_custom(&self) -> bool {
        self.installs.iter().any(|install| matches!(install, SteamInstall::Custom(_)))
    }

    pub fn has_user(&self, id: u64) -> bool {
        self.user_ids.contains(&id)
    }
}

impl Default for SteamInfo {
    fn default() -> Self {
        Self::new(None)
    }
}