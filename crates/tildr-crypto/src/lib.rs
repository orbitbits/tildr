mod bundle;
mod detect;
mod gpg;
mod manifest;

pub use bundle::{BundleState, DecryptedBundle, EntryState};
pub use detect::detect_gpg_available;
pub use gpg::{GpgIntegration, Recipient};
pub use manifest::EncryptManifest;

#[cfg(test)]
mod tests;
