use std::sync::atomic::{AtomicBool, Ordering};

/// Close is intercepted only while the tray and its restore menu are ready.
#[derive(Default)]
pub struct WindowClose(AtomicBool);

impl WindowClose {
    pub fn set(&self, enabled: bool) {
        self.0.store(enabled, Ordering::Relaxed);
    }

    pub fn intercept(&self, hide: impl FnOnce() -> bool) -> bool {
        self.0.load(Ordering::Relaxed) && hide()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn disabled_policy_and_failed_hide_allow_normal_close() {
        let close = WindowClose::default();
        assert!(!close.intercept(|| panic!("default must close normally")));
        close.set(true);
        assert!(close.intercept(|| true));
        assert!(!close.intercept(|| false));
        close.set(false);
        assert!(!close.intercept(|| panic!("no restore menu remains")));
    }
}
