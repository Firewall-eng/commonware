//! Process implementations.

#[cfg(all(not(target_arch = "wasm32"), not(target_os = "zkvm")))]
commonware_macros::stability_mod!(BETA, pub mod metered);
