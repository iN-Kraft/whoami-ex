use std::env::var;
use vmaware::{VmBuilder, VmType};
use crate::compatibility_layer::CompatibilityLayer;
use crate::virtualization::Virtualization;

pub struct OsInfo {
    username: Option<String>,
    compatibility_layer: Option<CompatibilityLayer>,
    virtualization: Option<Virtualization>,
}

impl OsInfo {

    pub fn username(&self) -> Option<&str> {
        self.username.as_deref()
    }

    pub fn compatibility_layer(&self) -> Option<CompatibilityLayer> {
        self.compatibility_layer
    }

    pub fn virtualization(&self) -> Option<Virtualization> { self.virtualization }

    fn detect_username() -> Option<String> {
        ["USER", "LOGNAME", "USERNAME", "WINEUSERNAME"].into_iter().find_map(|key| {
            let value = var(key).ok()?;
            (!value.is_empty()).then_some(value)
        })
    }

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

        Self {
            username: Self::detect_username(),
            compatibility_layer,
            virtualization
        }
    }
}