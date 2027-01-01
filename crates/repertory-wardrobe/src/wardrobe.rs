//! The wardrobe: which costumes are here, and which one goes next.

use crate::error::WardrobeError;
use crate::residency::Residency;
use crate::runtime::LoraRuntime;

/// One costume in the wardrobe.
#[derive(Debug, Clone, PartialEq)]
pub struct WardrobeEntry {
    /// The role that wears it.
    pub role: String,
    /// The adapter's path.
    pub lora: String,
    /// Where it is right now.
    pub residency: Residency,
    /// The clock reading when it was last worn.
    pub last_used: u64,
}

/// What happened when a role was dressed.
#[derive(Debug, Clone, PartialEq)]
pub enum DressOutcome {
    /// The costume was loaded, and this one was pushed out to make room.
    Dressed {
        /// The role that was pushed out, if there was one.
        evicted: Option<String>,
    },
    /// The costume was already here and ready.
    AlreadyResident,
}

/// The wardrobe.
///
/// The wardrobe holds at most `capacity` costumes. A warm costume is on
/// the GPU, a cooling one is in the CPU cache, a cold one is only in the
/// seed bank. When the wardrobe is full, the costume that goes out is the
/// coldest one, and within one residency the least recently worn. Cold
/// beats warm even when the warm one is newer: heat is the priority, age
/// only breaks the tie.
#[derive(Debug, Clone)]
pub struct Wardrobe {
    capacity: usize,
    entries: Vec<WardrobeEntry>,
    clock: u64,
}

impl Wardrobe {
    /// A wardrobe with room for `capacity` costumes.
    pub fn new(capacity: usize) -> Result<Wardrobe, WardrobeError> {
        if capacity == 0 {
            return Err(WardrobeError::NoCapacity);
        }
        Ok(Wardrobe {
            capacity,
            entries: Vec::new(),
            clock: 0,
        })
    }

    /// How many costumes fit.
    pub fn capacity(&self) -> usize {
        self.capacity
    }

    /// How many costumes are here.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Whether the wardrobe is empty.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Every costume, in the order they were dressed.
    pub fn entries(&self) -> &[WardrobeEntry] {
        &self.entries
    }

    /// Where a role's costume is.
    pub fn residency(&self, role: &str) -> Option<Residency> {
        self.entries
            .iter()
            .find(|e| e.role == role)
            .map(|e| e.residency)
    }

    /// Dress a role: make its costume ready to wear.
    ///
    /// When the wardrobe is full, the coldest costume goes out first. If the
    /// runtime then refuses to load the new costume, the costume that went
    /// out is put back and the wardrobe is left as it was.
    pub fn dress(
        &mut self,
        role: &str,
        lora: &str,
        runtime: &mut dyn LoraRuntime,
    ) -> Result<DressOutcome, WardrobeError> {
        if role.trim().is_empty() {
            return Err(WardrobeError::EmptyRole);
        }
        if let Some(entry) = self.entries.iter().find(|e| e.role == role) {
            if entry.lora == lora {
                self.touch(role)?;
                return Ok(DressOutcome::AlreadyResident);
            }
            return Err(WardrobeError::AlreadyDressed {
                role: role.to_string(),
            });
        }

        let mut evicted: Option<String> = None;
        let mut pushed_out: Option<WardrobeEntry> = None;
        if self.entries.len() >= self.capacity {
            let victim = self.victim().cloned().ok_or(WardrobeError::NoCapacity)?;
            runtime.unload(&victim.lora)?;
            self.entries.retain(|e| e.role != victim.role);
            evicted = Some(victim.role.clone());
            pushed_out = Some(victim);
        }

        if let Err(e) = runtime.load(lora) {
            // Put the wardrobe back the way it was, and tell the runtime to
            // hold the costume that went out again.
            if let Some(victim) = pushed_out {
                let _ = runtime.load(&victim.lora);
                self.entries.push(victim);
            }
            return Err(e);
        }

        self.entries.push(WardrobeEntry {
            role: role.to_string(),
            lora: lora.to_string(),
            residency: Residency::Warm,
            last_used: self.clock,
        });
        self.clock += 1;
        Ok(DressOutcome::Dressed { evicted })
    }

    /// Note that a role was worn.
    pub fn touch(&mut self, role: &str) -> Result<(), WardrobeError> {
        let entry = self
            .entries
            .iter_mut()
            .find(|e| e.role == role)
            .ok_or_else(|| WardrobeError::UnknownRole {
                role: role.to_string(),
            })?;
        entry.last_used = self.clock;
        self.clock += 1;
        Ok(())
    }

    /// Mark a costume as cooling: it is in the CPU cache, not on the GPU.
    pub fn cool(&mut self, role: &str) -> Result<(), WardrobeError> {
        let entry = self
            .entries
            .iter_mut()
            .find(|e| e.role == role)
            .ok_or_else(|| WardrobeError::UnknownRole {
                role: role.to_string(),
            })?;
        entry.residency = Residency::Cooling;
        Ok(())
    }

    /// Mark a costume as cold: only the seed bank has it.
    pub fn cold(&mut self, role: &str) -> Result<(), WardrobeError> {
        let entry = self
            .entries
            .iter_mut()
            .find(|e| e.role == role)
            .ok_or_else(|| WardrobeError::UnknownRole {
                role: role.to_string(),
            })?;
        entry.residency = Residency::Cold;
        Ok(())
    }

    /// Promote a cooling costume back to warm.
    pub fn promote(&mut self, role: &str) -> Result<(), WardrobeError> {
        let entry = self
            .entries
            .iter_mut()
            .find(|e| e.role == role)
            .ok_or_else(|| WardrobeError::UnknownRole {
                role: role.to_string(),
            })?;
        entry.residency = Residency::Warm;
        Ok(())
    }

    /// The costume that leaves next.
    ///
    /// Coldest first, then least recently worn, then the name, so that the
    /// order never depends on how the entries happened to be stored.
    pub fn victim(&self) -> Option<&WardrobeEntry> {
        self.entries.iter().min_by(|a, b| {
            a.residency
                .rank()
                .cmp(&b.residency.rank())
                .then(a.last_used.cmp(&b.last_used))
                .then(a.role.cmp(&b.role))
        })
    }
}
