use sysinfo::{ProcessRefreshKind, ProcessesToUpdate, System};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum StreamingSoftware {
    OBS,
    StreamLabs,
    XSplit,
    TwitchStudio,
    TikTokLiveStudio
}

impl StreamingSoftware {

    pub fn detect() -> Option<Self> {
        let Ok(mut sys) = System::new() else {
            return None;
        };

        sys.refresh_processes_specifics(
            ProcessesToUpdate::All,
            true,
            ProcessRefreshKind::nothing()
        );

        sys.processes().values().find_map(|proc| {
            let name = proc.name().to_string_lossy().to_ascii_lowercase();
            Self::from_process_name(&name)
        })
    }

    pub fn is_streaming() -> bool {
        Self::detect().is_some()
    }

    fn from_process_name(name: &str) -> Option<Self> {
        if matches!(name, "obs" | "obs64.exe" | "obs32.exe" | "obs-studio") {
            Some(Self::OBS)
        } else if name.contains("streamlabs") {
            Some(Self::StreamLabs)
        } else if name.starts_with("xsplit") {
            Some(Self::XSplit)
        } else if name == "twitchstudio.exe" {
            Some(Self::TwitchStudio)
        } else if name.contains("tiktok live studio") {
            Some(Self::TikTokLiveStudio)
        } else {
            None
        }
    }
}
