use nexus_core::NexusCore;
use std::sync::{Arc, Mutex};

/// Thread-safe handle to the single NEXUS Core backend instance shared across Tauri IPC calls.
pub struct AppState {
    pub core: Arc<Mutex<NexusCore>>,
}

impl AppState {
    pub fn new(core: NexusCore) -> Self {
        Self {
            core: Arc::new(Mutex::new(core)),
        }
    }

    #[cfg(test)]
    pub fn with_core<T, F>(&self, f: F) -> Result<T, String>
    where
        F: FnOnce(&NexusCore) -> Result<T, String>,
    {
        let guard = self
            .core
            .lock()
            .map_err(|_| "internal backend lock poisoned".to_string())?;
        f(&guard)
    }
}
