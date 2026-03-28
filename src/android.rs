pub mod adapter;
pub mod characteristic;
pub mod descriptor;
pub mod device;
pub mod service;

#[cfg(feature = "l2cap")]
pub mod l2cap_channel;

#[allow(mismatched_lifetime_syntaxes)]
pub(crate) mod bindings;
pub(crate) mod error;
mod async_util;
mod callback;
mod event_receiver;
mod gatt_tree;
mod jni;
mod util;
mod vm_context;

/// A platform-specific device identifier.
/// On android it contains the Bluetooth address in the format `AB:CD:EF:01:23:45`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct DeviceId(pub(crate) String);

impl std::fmt::Display for DeviceId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(&self.0, f)
    }
}
