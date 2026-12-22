use std::ffi::{c_char, CString};
use std::ptr::null_mut;
use crate::compatibility_layer::CompatibilityLayer as RustCompatibilityLayer;
use crate::OsInfo;
use crate::virtualization::Virtualization as RustVirtualization;
use crate::distro::Distro as RustDistro;

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CompatibilityLayer {
    Unknown = -1,
    Native = 0,
    Wine = 1,
    Proton = 2
}

impl From<Option<RustCompatibilityLayer>> for CompatibilityLayer {
    fn from(layer: Option<RustCompatibilityLayer>) -> Self {
        match layer {
            Some(RustCompatibilityLayer::Native) => Self::Native,
            Some(RustCompatibilityLayer::Wine) => Self::Wine,
            Some(RustCompatibilityLayer::Proton) => Self::Proton,
            None => Self::Unknown
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Virtualization {
    pub is_vm: bool,
    pub is_container: bool,
}

impl From<RustVirtualization> for Virtualization {
    fn from(value: RustVirtualization) -> Self {
        Self {
            is_vm: value.is_vm(),
            is_container: value.is_container()
        }
    }
}

#[repr(C)]
#[derive(Debug)]
pub struct Distro {
    pub id: *mut c_char,
    pub name: *mut c_char,
    pub pretty_name: *mut c_char,
    pub version_id: *mut c_char,
}

fn option_str_to_c_char(value: Option<&str>) -> *mut c_char {
    value.and_then(|s| CString::new(s).ok()).map_or(null_mut(), CString::into_raw)
}

impl From<&RustDistro> for Distro {
    fn from(distro: &RustDistro) -> Self {
        Self {
            id: option_str_to_c_char(distro.id()),
            name: option_str_to_c_char(distro.name()),
            pretty_name: option_str_to_c_char(distro.pretty_name()),
            version_id: option_str_to_c_char(distro.version_id()),
        }
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn os_info_new() -> *mut OsInfo {
    Box::into_raw(Box::new(OsInfo::default()))
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn os_info_free(ptr: *mut OsInfo) {
    if !ptr.is_null() {
        unsafe {
            drop(Box::from_raw(ptr));
        }
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn os_info_username(info: *const OsInfo) -> *mut c_char {
    let Some(info) = (unsafe { info.as_ref() }) else {
        return null_mut();
    };
    let Some(name) = info.username() else {
        return null_mut();
    };

    CString::new(name).map_or(null_mut(), CString::into_raw)
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn os_info_real_name(info: *const OsInfo) -> *mut c_char {
    let Some(info) = (unsafe { info.as_ref() }) else {
        return null_mut();
    };
    let Some(name) = info.real_name() else {
        return null_mut();
    };

    CString::new(name).map_or(null_mut(), CString::into_raw)
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn os_info_compatibility_layer(info: *const OsInfo) -> CompatibilityLayer {
    let Some(info) =(unsafe { info.as_ref() }) else {
        return CompatibilityLayer::Unknown;
    };

    info.compatibility_layer().into()
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn os_info_virtualization(info: *const OsInfo, out: *mut Virtualization) -> bool {
    let Some(info) = (unsafe { info.as_ref() }) else {
        return false;
    };
    let Some(out) = (unsafe { out.as_mut() }) else {
        return false;
    };
    let Some(virt) = info.virtualization() else {
        return false;
    };

    *out = virt.into();
    true
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn os_info_distro(info: *const OsInfo, out: *mut Distro) -> bool {
    let Some(info) = (unsafe { info.as_ref() }) else {
        return false;
    };
    let Some(out) = (unsafe { out.as_mut() }) else {
        return false;
    };
    let Some(distro) = info.distro() else {
        return false;
    };

    *out = distro.into();
    true
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn os_info_free_string(ptr: *mut c_char) {
    if !ptr.is_null() {
        unsafe { drop(CString::from_raw(ptr)) }
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn distro_free(distro: *mut Distro) {
    let Some(distro) = (unsafe { distro.as_mut() }) else {
        return;
    };

    for field in [
        &mut distro.id,
        &mut distro.name,
        &mut distro.pretty_name,
        &mut distro.version_id,
    ] {
        if !field.is_null() {
            unsafe { drop(CString::from_raw(*field)); }
            *field = null_mut();
        }
    }
}