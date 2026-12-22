use std::env::var_os;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CompatibilityLayer {
    Native,
    Wine,
    Proton
}

impl CompatibilityLayer {

    const PROTON_VARS: &[&str] = &[
        "STEAM_COMPAT_DATA_PATH",
        "STEAM_COMPAT_CLIENT_INSTALL_PATH",
        "PROTON_LOG",
        "SteamGameId"
    ];

    #[cfg(target_os = "windows")]
    pub(crate) fn from_detected(flag: bool) -> Self {
        if !flag {
            return CompatibilityLayer::Native;
        }

        if Self::detect_proton() {
            CompatibilityLayer::Proton
        } else {
            CompatibilityLayer::Wine
        }
    }

    #[cfg(not(target_os = "windows"))]
    pub(crate) fn from_detected(_: bool) -> CompatibilityLayer {
        CompatibilityLayer::Native
    }

    #[cfg(target_os = "windows")]
    fn detect_proton() -> bool {
        Self::PROTON_VARS.into_iter().any(|key| var_os(key).is_some())
    }
}

impl Default for CompatibilityLayer {
    fn default() -> Self { CompatibilityLayer::Native }
}