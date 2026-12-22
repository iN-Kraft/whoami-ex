use vmaware::{Vm, VmType};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Virtualization {
    is_vm: bool,
    is_container: bool,
}

impl Virtualization {

    pub(crate) fn from_vm(vm: &Vm) -> Self {
        Self {
            is_vm: vm.is_vm && vm.vm_type != VmType::CompatibilityLayer,
            is_container: vm.vm_type == VmType::Container
        }
    }

    pub(crate) const fn none() -> Self {
        Self {
            is_vm: false,
            is_container: false
        }
    }

    pub fn is_none_detected(&self) -> bool {
        !self.is_vm() && !self.is_container()
    }

    pub fn is_vm(&self) -> bool {
        self.is_vm
    }

    pub fn is_container(&self) -> bool {
        self.is_container
    }
}
