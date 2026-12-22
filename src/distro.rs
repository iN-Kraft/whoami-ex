use std::fs;
use std::path::Path;

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Distro {
    id: Option<String>,
    name: Option<String>,
    pretty_name: Option<String>,
    version_id: Option<String>,
}

impl Distro {
    pub fn id(&self) -> Option<&str> {
        self.id.as_deref()
    }

    pub fn name(&self) -> Option<&str> {
        self.name.as_deref()
    }

    pub fn pretty_name(&self) -> Option<&str> {
        self.pretty_name.as_deref()
    }

    pub fn version_id(&self) -> Option<&str> {
        self.version_id.as_deref()
    }

    #[cfg(target_os = "linux")]
    pub(crate) fn detect() -> Option<Self> {
        Self::detect_from_paths(&[r"/run/host/os-release", r"/etc/os-release", r"/usr/lib/os-release"])
    }

    #[cfg(target_os = "windows")]
    pub(crate) fn detect() -> Option<Self> {
        const RELATIVE_PATHS: &[&str] = &[
            r"\run\host\os-release",
            r"\etc\os-release",
            r"\usr\lib\os-release",
        ];

        if let Some(distro) = Self::detect_on_drive('Z', RELATIVE_PATHS) {
            return Some(distro);
        }

        ('D'..'Y').find_map(|drive| Self::detect_on_drive(drive, RELATIVE_PATHS))
    }

    #[cfg(target_os = "windows")]
    fn detect_on_drive(drive: char, relative_paths: &[&str]) -> Option<Self> {
        relative_paths.iter()
            .filter_map(|rel| fs::read_to_string(format!("{drive}:{rel}")).ok())
            .find_map(|content| Self::parse_os_release(&content))
    }

    #[cfg(not(any(target_os = "linux", target_os = "windows")))]
    pub(crate) fn detect() -> Option<Self> {
        None
    }

    fn detect_from_paths(paths: &[&str]) -> Option<Self> {
        paths.iter()
            .filter_map(|p| fs::read_to_string(Path::new(p)).ok())
            .find_map(|content| Self::parse_os_release(&content))
    }

    fn parse_os_release(content: &str) -> Option<Self> {
        let mut id = None;
        let mut name = None;
        let mut pretty_name = None;
        let mut version_id = None;

        for line in content.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }

            let Some((key, raw_value)) = line.split_once('=') else {
                continue;
            };

            let value = raw_value.trim().trim_matches(|c| c == '"' || c == '\'').to_string();
            if value.is_empty() {
                continue;
            }

            match key.trim() {
                "ID" => id = Some(value),
                "NAME" => name = Some(value),
                "PRETTY_NAME" => pretty_name = Some(value),
                "VERSION_ID" => version_id = Some(value),
                _ => {}
            }
        }

        if id.is_none() && name.is_none() && pretty_name.is_none() && version_id.is_none() {
            return None;
        }

        Some(Self {
            id,
            name,
            pretty_name,
            version_id
        })
    }
}