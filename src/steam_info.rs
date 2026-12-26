use std::collections::{HashMap};
use std::fs;
use std::path::{Path};
use std::time::UNIX_EPOCH;
use crate::steam_install::SteamInstall;

pub struct SteamInfo {
    installs: Box<[SteamInstall]>,
    users: Box<[SteamUser]>,
    active_user_index: Option<usize>
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct SteamUser {
    id: u64
}

impl SteamUser {

    pub fn id(&self) -> u64 { self.id }

    pub fn account_id(&self) -> u32 {
        (self.id() & 0xFFFF_FFFF) as u32
    }

    pub fn universe(&self) -> u8 {
        ((self.id() >> 56) & 0xFF) as u8
    }

    pub fn id_2(&self) -> String {
        let account_id = self.account_id();
        format!("STEAM_{}:{}:{}", self.universe(), account_id % 2, account_id / 2)
    }

    pub fn id_3(&self) -> String {
        format!("[U:1:{}]", self.account_id())
    }

    pub fn hex(&self) -> String {
        format!("steam:{:x}", self.id())
    }
}

struct UserCandidate {
    auto_login: bool,
    last_login: u64
}

impl SteamInfo {

    const ACCOUNT_BASE_ID: u64 = 76561197960265728;

    pub fn new(custom_dir: Option<&Path>) -> Self {
        let installs = SteamInstall::detect(custom_dir);
        let mut candidates: HashMap<u64, UserCandidate> = HashMap::new();

        for install in &installs {
            let folder_times = Self::user_from_userdata(install);

            for (id, auto_login, timestamp) in Self::user_from_file(install) {
                let last_login = timestamp.unwrap_or_else(|| folder_times.get(&id).copied().unwrap_or(0));

                candidates.entry(id)
                    .and_modify(|existing| {
                        existing.auto_login |= auto_login;
                        existing.last_login = existing.last_login.max(last_login);
                    })
                    .or_insert(UserCandidate {
                        auto_login,
                        last_login
                    });
            }

            for (id, mtime) in folder_times {
                candidates.entry(id).or_insert(UserCandidate {
                    auto_login: false,
                    last_login: mtime
                });
            }
        }

        let active_user_id = candidates.iter()
            .max_by_key(|(_, c)| (c.auto_login, c.last_login))
            .map(|(id, _)| *id);

        let users: Box<[SteamUser]> = candidates.into_keys()
            .map(|id| SteamUser { id })
            .collect();

        let active_user_index = active_user_id.and_then(|id| users.iter().position(|user| user.id == id));

        Self {
            installs: installs.into_boxed_slice(),
            users,
            active_user_index
        }
    }

    fn user_from_file(install: &SteamInstall) -> Vec<(u64, bool, Option<u64>)> {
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

        obj.iter()
            .filter_map(|(key, value)| {
                let id = key.parse::<u64>().ok()?;
                let entry = value.as_obj()?;

                let mut auto_login = false;
                let mut timestamp = None;

                for (field_key, field_val) in entry {
                    let Some(val) = field_val.as_str() else {
                        continue;
                    };

                    if field_key.eq_ignore_ascii_case("AutoLogin") {
                        auto_login = val == "1";
                    } else if field_key.eq_ignore_ascii_case("timestamp") {
                        timestamp = val.parse::<u64>().ok();
                    }
                }

                Some((id, auto_login, timestamp))
            }).collect()
    }

    fn user_from_userdata(install: &SteamInstall) -> HashMap<u64, u64> {
        let Ok(entries) = fs::read_dir(install.userdata_path()) else {
            return HashMap::new();
        };

        entries.filter_map(Result::ok)
            .filter(|entry| entry.file_type().is_ok_and(|ft| ft.is_dir()))
            .filter_map(|entry| {
                let name = entry.file_name();
                let account_id: u32 = name.to_str()?.parse().ok()?;

                if account_id == 0 {
                    return None;
                }

                let id = Self::ACCOUNT_BASE_ID.checked_add(u64::from(account_id))?;
                let modified = entry.metadata().ok()?
                    .modified().ok()?
                    .duration_since(UNIX_EPOCH).ok()?
                    .as_secs();

                Some((id, modified))
            }).collect()
    }

    pub fn installs(&self) -> &[SteamInstall] {
        &self.installs
    }

    pub fn users(&self) -> &[SteamUser] {
        &self.users
    }

    pub fn active_user(&self) -> Option<&SteamUser> {
        self.active_user_index.map(|i| &self.users[i])
    }

    pub fn is_native(&self) -> bool {
        self.installs.iter().any(|install| matches!(install, SteamInstall::Native(_)))
    }

    pub fn is_flatpak(&self) -> bool {
        self.installs.iter().any(|install| matches!(install, SteamInstall::Flatpak(_)))
    }

    pub fn is_snap(&self) -> bool {
        self.installs.iter().any(|install| matches!(install, SteamInstall::Snap(_)))
    }

    pub fn is_custom(&self) -> bool {
        self.installs.iter().any(|install| matches!(install, SteamInstall::Custom(_)))
    }
}

impl Default for SteamInfo {
    fn default() -> Self {
        Self::new(None)
    }
}