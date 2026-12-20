use std::env::var_os;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CompatibilityLayer {
    Native,
    Wine,
    Proton
}

impl CompatibilityLayer {

    const WINE_VARS: &[&str] = &["WINEPREFIX", "WINELOADERNOEXEC", "WINEDEBUG", "WINEUSERNAME"];
    const PROTON_VARS: &[&str] = &["STEAM_COMPAT_DATA_PATH", "STEAM_COMPAT_CLIENT_INSTALL_PATH", "PROTON_LOG", "SteamGameId"];

    #[cfg(target_os = "windows")]
    fn detect() -> CompatibilityLayer {
        if !Self::detect_wine() {
            return CompatibilityLayer::Native;
        }

        if Self::detect_proton() {
            CompatibilityLayer::Proton
        } else {
            CompatibilityLayer::Wine
        }
    }

    #[cfg(not(target_os = "windows"))]
    fn detect() -> CompatibilityLayer {
        CompatibilityLayer::Native
    }

    #[cfg(target_os = "windows")]
    fn detect_wine() -> bool {
        if Self::detect_wine_ntdll() {
            return true;
        }

        Self::WINE_VARS.into_iter().any(|key| var_os(key).is_some())
    }

    #[cfg(target_os = "windows")]
    fn detect_wine_ntdll() -> bool {
        unsafe extern "system" {
            fn GetModuleHandleA(lpModuleName: *const u8) -> *mut core::ffi::c_void;
            fn GetProcAddress(hModule: *mut core::ffi::c_void, lpProcName: *const u8) -> *mut core::ffi::c_void;
        }

        unsafe {
            let ntdll = GetModuleHandleA(c"ntdll.dll".as_ptr().cast());
            if ntdll.is_null() {
                return false;
            }
            !GetProcAddress(ntdll, c"wine_get_version".as_ptr().cast()).is_null()
        }
    }

    #[cfg(target_os = "windows")]
    fn detect_proton() -> bool {
        Self::PROTON_VARS.into_iter().any(|key| var_os(key).is_some())
    }
}

impl Default for CompatibilityLayer {
    fn default() -> Self { Self::detect() }
}