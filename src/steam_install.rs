use std::collections::HashSet;
use std::env::{home_dir, var_os};
use std::path::{Path, PathBuf};

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum SteamInstall {
    Native(PathBuf),
    Flatpak(PathBuf),
    Snap(PathBuf),
    Custom(PathBuf)
}

impl SteamInstall {
    pub(crate) fn root(&self) -> &Path {
        match self {
            Self::Native(path)
            | Self::Flatpak(path)
            | Self::Snap(path)
            | Self::Custom(path) => path
        }
    }

    pub(crate) fn loginusers_path(&self) -> PathBuf {
        self.root().join("config").join("loginusers.vdf")
    }

    pub(crate) fn userdata_path(&self) -> PathBuf {
        self.root().join("userdata")
    }

    pub fn detect(custom_root: Option<&Path>) -> Vec<Self> {
        let mut candidates = Vec::new();

        if let Some(root) = custom_root {
            candidates.push(Self::Custom(root.to_path_buf()));
        }

        candidates.extend(Self::platform_candidates());

        let mut seen = HashSet::new();
        candidates.into_iter().filter(|install| {
            let file = install.loginusers_path();
            if !file.is_file() {
                return false;
            }

            let canonical = file.canonicalize().unwrap_or(file);
            seen.insert(canonical)
        }).collect()
    }

    #[cfg(target_os = "linux")]
    fn platform_candidates() -> Vec<Self> {
        let mut candidates = Vec::new();

        if let Some(xdg) = var_os("XDG_DATA_HOME") {
            candidates.push(Self::Native(PathBuf::from(xdg).join("Steam")));
        }

        if let Some(home) = home_dir() {
            candidates.extend([
                // Native
                Self::Native(home.join(".local/share/Steam")),
                Self::Native(home.join(".steam/steam")),
                Self::Native(home.join(".steam/debian-installation")),
                Self::Native(home.join(".steam/root")),

                // Flatpak
                Self::Flatpak(home.join(".var/app/com.valvesoftware.Steam/.local/share/Steam")),
                Self::Flatpak(home.join(".var/app/com.valvesoftware.Steam/.steam/steam")),
                Self::Flatpak(home.join(".var/app/com.valvesoftware.Steam/.steam/root")),

                // Snap
                Self::Snap(home.join("snap/steam/common/.local/share/Steam")),
                Self::Snap(home.join("snap/steam/common/.steam/steam")),
                Self::Snap(home.join("snap/steam/common/.steam/root")),
            ]);
        }

        candidates
    }

    #[cfg(target_os = "macos")]
    fn platform_candidates() -> Vec<Self> {
        home_dir().map(|home| vec![Self::Native(home.join("Library/Application Support/Steam"))]).unwrap_or_default()
    }

    #[cfg(target_os = "windows")]
    fn platform_candidates() -> Vec<Self> {
        use winreg::enums::*;
        use winreg::RegKey;

        let mut candidates = Vec::new();

        if let Ok(key) = RegKey::predef(HKEY_CURRENT_USER).open_subkey(r"Software\Valve\Steam") {
            if let Ok(path) = key.get_value::<String, _>("SteamPath") {
                candidates.push(Self::Native(PathBuf::from(path)));
            }
        }

        if let Ok(key) = RegKey::predef(HKEY_LOCAL_MACHINE).open_subkey(r"SOFTWARE\WOW6432Node\Valve\Steam") {
            if let Ok(path) = key.get_value::<String, _>("InstallPath") {
                candidates.push(Self::Native(PathBuf::from(path)));
            }
        }

        if let Some(pf86) = var_os("ProgramFiles(x86)") {
            candidates.push(Self::Native(PathBuf::from(pf86).join("Steam")));
        }
        if let Some(pf) = var_os("ProgramFiles") {
            candidates.push(Self::Native(PathBuf::from(pf).join("Steam")));
        }

        candidates
    }
}
