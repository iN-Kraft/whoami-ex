use std::env::var;
use crate::compatibility_layer::CompatibilityLayer;
use crate::virtualization::Virtualization;

pub struct OsInfo {
    username: Option<String>,
    compatibility_layer: CompatibilityLayer,
    virtualization: Virtualization
}

impl OsInfo {

    pub fn username(&self) -> Option<&str> {
        self.username.as_deref()
    }

    pub fn compatibility_layer(&self) -> CompatibilityLayer {
        self.compatibility_layer
    }

    pub fn virtualization(&self) -> Virtualization {
        self.virtualization
    }

    fn detect_username() -> Option<String> {
        ["USER", "LOGNAME", "USERNAME", "WINEUSERNAME"].into_iter().find_map(|key| {
            let value = var(key).ok()?;
            (!value.is_empty()).then_some(value)
        })
    }

}

impl Default for OsInfo {
    fn default() -> Self {
        Self {
            username: Self::detect_username(),
            compatibility_layer: CompatibilityLayer::default(),
            virtualization: Virtualization::default()
        }
    }
}