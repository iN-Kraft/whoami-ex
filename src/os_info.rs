use std::env::var;
use std::fs;
use vmaware::{VmBuilder, VmType};
use crate::compatibility_layer::CompatibilityLayer;
use crate::distro::Distro;
use crate::virtualization::Virtualization;

pub struct OsInfo {
    username: Option<String>,
    real_name: Option<String>,
    compatibility_layer: Option<CompatibilityLayer>,
    virtualization: Option<Virtualization>,
    distro: Option<Distro>
}

impl OsInfo {

    pub fn username(&self) -> Option<&str> {
        self.username.as_deref()
    }

    pub fn real_name(&self) -> Option<&str> { self.real_name.as_deref() }

    pub fn compatibility_layer(&self) -> Option<CompatibilityLayer> {
        self.compatibility_layer
    }

    pub fn virtualization(&self) -> Option<Virtualization> { self.virtualization }

    pub fn distro(&self) -> Option<&Distro> { self.distro.as_ref() }

    fn detect_username() -> Option<String> {
        ["USER", "LOGNAME", "USERNAME", "WINEUSERNAME"].into_iter().find_map(|key| {
            let value = var(key).ok()?;
            (!value.is_empty()).then_some(value)
        })
    }

    #[cfg(target_os = "linux")]
    fn detect_real_name(username: Option<&str>) -> Option<String> {
        let target_user = username?;
        let content = fs::read_to_string("/etc/passwd").ok()?;

        for line in content.lines() {
            let mut fields = line.split(':');
            let user = fields.next()?;
            if user != target_user {
                continue;
            }

            let gecos = fields.nth(3)?;
            let full_name = gecos.split(',').next()?.trim();
            return (!full_name.is_empty()).then_some(full_name.to_string());
        }

        None
    }

    #[cfg(target_os = "macos")]
    fn detect_real_name(_: Option<&str>) -> Option<String> {
        let output = std::process::Command::new("id").arg("-F").output().ok()?;
        if !output.status.success() {
            return None;
        }

        let name = String::from_utf8(output.stdout).ok()?;
        let trimmed = name.trim();
        (!trimmed.is_empty()).then_some(trimmed.to_string())
    }

    #[cfg(target_os = "windows")]
    fn detect_real_name(_: Option<&str>) -> Option<String> {
        #[link(name = "secur32")]
        unsafe extern "system" {
            fn GetUserNameExW(name_format: i32, name_buffer: *mut u16, n_size: *mut u32) -> u8;
        }

        const NAME_DISPLAY: i32 = 3;
        let mut size: u32 = 0;

        unsafe {
            GetUserNameExW(NAME_DISPLAY, std::ptr::null_mut(), &mut size);
        }
        if size == 0 {
            return None;
        }

        let mut buffer = vec![0u16; size as usize];
        let ok = unsafe {
            GetUserNameExW(NAME_DISPLAY, buffer.as_mut_ptr(), &mut size)
        };
        if ok == 0 {
            return None;
        }

        if buffer.last() == Some(&0) {
            buffer.pop();
        }

        let name = String::from_utf16_lossy(&buffer);
        let trimmed = name.trim();
        (!trimmed.is_empty()).then_some(trimmed.to_string())
    }

    #[cfg(not(any(target_os = "linux", target_os = "windows", target_os = "macos")))]
    fn detect_real_name(_: Option<&str>) -> Option<String> { None }
}

impl Default for OsInfo {
    fn default() -> Self {
        let vm_result = VmBuilder::new()
            .high_threshold(true)
            .multiple_brands(true)
            .detect();

        let (virtualization, compatibility_layer) = match vm_result {
            Ok(vm) => {
                let is_layer = matches!(vm.vm_type, VmType::CompatibilityLayer);
                (
                    Some(Virtualization::from_vm(&vm)),
                    Some(CompatibilityLayer::from_detected(is_layer))
                )
            }
            Err(_) => (None, None),
        };

        let distro = match compatibility_layer {
            Some(CompatibilityLayer::Wine | CompatibilityLayer::Proton) => Distro::detect(),
            _ if cfg!(target_os = "linux") => Distro::detect(),
            _ => None
        };
        let username = Self::detect_username();
        let real_name = Self::detect_real_name(username.as_deref())
            .filter(|name| name.chars().nth(1).is_some());

        Self {
            username,
            real_name,
            compatibility_layer,
            virtualization,
            distro
        }
    }
}