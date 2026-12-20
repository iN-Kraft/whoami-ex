use std::fmt::Debug;
use std::fs;
use std::path::Path;
use std::process::Command;

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub struct Virtualization {
    is_vm: bool,
    is_container: bool
}

impl Virtualization {

    const KEYWORDS: &[&str] = &[
        "qemu", "kvm", "vmware", "virtualbox", "parallels", "hyper-v", "virtual machine", "xen",
        "bhyve", "bochs", "amazon ec2", "google", "openstack"
    ];
    const CONTAINERS: &[&str] = &[
        "docker", "podman", "lxc", "lxc-libvirt", "openvz", "systemd-nspawn", "rkt", "wsl", "proot",
        "pouch", "kubepods", "containerd"
    ];

    pub fn is_none_detected(&self) -> bool {
        !self.is_vm && !self.is_container
    }

    #[cfg(target_os = "linux")]
    fn detect_platform() -> Self {
        let mut is_vm = false;
        let mut is_container = false;

        if let Some(virt) = Self::run_command("systemd-detect-virt", &[]) {
            for line in virt.lines() {
                let trimmed = line.trim();
                if trimmed == "none" || trimmed.is_empty() {
                    continue;
                }

                if Self::CONTAINERS.contains(&trimmed) {
                    is_container = true;
                } else {
                    is_vm = true;
                }
            }
        }

        if !is_vm {
            if let Some(output) = Self::run_command("virt-what", &[]) {
                if !output.trim().is_empty() {
                    is_vm = true;
                }
            }
        }

        if !is_container {
            is_container = Self::detect_container_linux();
        }

        if !is_vm {
            is_vm = Self::detect_vm_dmi() || Self::detect_vm_cpuid().is_some();
        }

        Self {
            is_vm,
            is_container
        }
    }

    #[cfg(target_os = "windows")]
    fn detect_platform() -> Self {
        let is_vm = match Self::detect_vm_cpuid().as_deref() {
            Some("Microsoft Hv") => Self::detect_vm_windows_bios(),
            Some(_) => true,
            None => Self::detect_vm_windows_bios()
        };

        Self {
            is_vm,
            is_container: false
        }
    }

    #[cfg(target_os = "macos")]
    fn detect_platform() -> Self {
        let is_vm = Self::run_command("sysctl", &["-n", "kern.hv_vmm_present"])
            .is_some_and(|out| out.trim() == "1");

        Self {
            is_vm,
            is_container: false
        }
    }

    #[cfg(not(any(target_os = "linux", target_os = "windows", target_os = "macos")))]
    fn detect_platform() -> Self {
        Self {
            is_vm: false,
            is_container: false
        }
    }

    #[cfg(any(target_os = "linux", target_os = "macos"))]
    fn run_command(cmd: &str, args: &[&str]) -> Option<String> {
        let output = Command::new(cmd).args(args).output().ok()?;
        if !output.status.success() {
            return None;
        }
        String::from_utf8(output.stdout).ok()
    }

    #[cfg(target_os = "linux")]
    fn detect_container_linux() -> bool {
        if Path::new("/.dockerenv").exists() || Path::new("/run/.containerenv").exists() {
            return true;
        }

        if let Ok(cgroup) = fs::read_to_string("/proc/1/cgroup") {
            let lower = cgroup.to_ascii_lowercase();
            return Self::CONTAINERS.iter().any(|kw| lower.contains(kw))
        }

        false
    }

    #[cfg(target_os = "linux")]
    fn detect_vm_dmi() -> bool {
        [
            "/sys/class/dmi/id/sys_vendor",
            "/sys/class/dmi/id/product_name",
            "/sys/class/dmi/id/board_name",
        ].into_iter().filter_map(|path| fs::read_to_string(path).ok()).any(|content| {
            let lower = content.to_ascii_lowercase();
            Self::KEYWORDS.iter().any(|kw| lower.contains(kw))
        })
    }

    #[cfg(target_os = "windows")]
    fn detect_vm_windows_bios() -> bool {
        let output = Command::new("reg")
            .args(["query", r"HKLM\HARDWARE\DESCRIPTION\System\BIOS"])
            .output();

        let Ok(out) = output else {
            return false;
        };

        let text = String::from_utf8_lossy(&out.stdout).to_ascii_lowercase();
        Self::KEYWORDS.iter().any(|kw| text.contains(kw))
    }

    #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
    fn detect_vm_cpuid() -> Option<String> {
        #[cfg(target_arch = "x86")]
        use core::arch::x86::__cpuid;
        #[cfg(target_arch = "x86_64")]
        use core::arch::x86_64::__cpuid;

        let leaf1 = __cpuid(1);
        if (leaf1.ecx & (1 << 31)) == 0 {
            return None;
        }

        let leaf_hv = __cpuid(0x4000_0000);
        let mut vendor = [0u8; 12];
        vendor[0..4].copy_from_slice(&leaf_hv.ebx.to_le_bytes());
        vendor[4..8].copy_from_slice(&leaf_hv.ecx.to_le_bytes());
        vendor[8..12].copy_from_slice(&leaf_hv.edx.to_le_bytes());

        let vendor_str = String::from_utf8_lossy(&vendor).trim_end_matches('\0').to_string();
        (!vendor_str.is_empty()).then_some(vendor_str)
    }

    #[cfg(not(any(target_arch = "x86", target_arch = "x86_64")))]
    fn detect_vm_cpuid() -> Option<String> { None }
}

impl Default for Virtualization {
    fn default() -> Self {
        Virtualization::detect_platform()
    }
}