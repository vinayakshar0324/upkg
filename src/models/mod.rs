mod manager;
mod package;
mod system;

pub use manager::{DetectedManager, ManagerKind};
pub use package::Package;
pub use system::{OperatingSystem, SystemInfo};
