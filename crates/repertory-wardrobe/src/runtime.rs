//! The part of the runtime the wardrobe needs, and a fake for it.

use crate::error::WardrobeError;

/// The GPU side of the costume rack.
///
/// The contract, in full:
///
/// * `load` makes the adapter resident on the GPU. When it fails it must
///   change nothing: the adapter is not resident, and nothing else moved.
/// * `unload` releases the adapter. When it fails it must leave the
///   adapter resident.
/// * `loaded` lists the adapters that are resident now.
///
/// The CPU cache and the seed bank are not this trait's business. The
/// wardrobe keeps the residency of every adapter it knows about; the
/// runtime only has to know what is on the GPU.
pub trait LoraRuntime {
    /// Make an adapter resident.
    fn load(&mut self, lora: &str) -> Result<(), WardrobeError>;
    /// Release an adapter.
    fn unload(&mut self, lora: &str) -> Result<(), WardrobeError>;
    /// The adapters that are resident.
    fn loaded(&self) -> Vec<String>;
}

/// A runtime that keeps a list and remembers what it was told to do.
#[derive(Debug, Clone, Default)]
pub struct FakeRuntime {
    resident: Vec<String>,
    calls: Vec<String>,
    /// The adapter that must fail to load.
    pub fail_to_load: Option<String>,
    /// The adapter that must fail to unload.
    pub fail_to_unload: Option<String>,
}

impl FakeRuntime {
    /// A runtime with nothing loaded.
    pub fn new() -> FakeRuntime {
        FakeRuntime::default()
    }

    /// What the runtime was told to do, in order.
    pub fn calls(&self) -> &[String] {
        &self.calls
    }
}

impl LoraRuntime for FakeRuntime {
    fn load(&mut self, lora: &str) -> Result<(), WardrobeError> {
        self.calls.push(format!("load {}", lora));
        if self.fail_to_load.as_deref() == Some(lora) {
            return Err(WardrobeError::Runtime {
                action: "load",
                lora: lora.to_string(),
                message: "the fake runtime was told to fail this one".to_string(),
            });
        }
        if !self.resident.iter().any(|l| l == lora) {
            self.resident.push(lora.to_string());
        }
        Ok(())
    }

    fn unload(&mut self, lora: &str) -> Result<(), WardrobeError> {
        self.calls.push(format!("unload {}", lora));
        if self.fail_to_unload.as_deref() == Some(lora) {
            return Err(WardrobeError::Runtime {
                action: "unload",
                lora: lora.to_string(),
                message: "the fake runtime was told to fail this one".to_string(),
            });
        }
        self.resident.retain(|l| l != lora);
        Ok(())
    }

    fn loaded(&self) -> Vec<String> {
        self.resident.clone()
    }
}
