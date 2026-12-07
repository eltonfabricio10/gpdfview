use std::sync::{Mutex, MutexGuard};

static POPPLER_ACCESS: Mutex<()> = Mutex::new(());

/// Takes the global Poppler lock. Poppler-glib is not thread-safe, so
/// every Poppler call in the process goes through this single lock (B1).
///
/// A poisoned lock is recovered with `into_inner()` instead of failing:
/// the panic that poisoned it is already gone, and refusing every later
/// Poppler call would brick the viewer for the rest of the session
/// (B13). Recovery also keeps `find_text_rectangles_in_document_cancellable`
/// from discarding a valid search result when the final lock fails (B36).
pub fn lock() -> MutexGuard<'static, ()> {
    POPPLER_ACCESS
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn poisoned_lock_is_recovered_instead_of_failing() {
        let handle = std::thread::spawn(|| {
            let _guard = POPPLER_ACCESS.lock().expect("take the lock to poison it");
            panic!("poison the Poppler lock on purpose");
        });
        assert!(handle.join().is_err(), "the thread should have panicked");
        // The lock must still be acquirable afterwards.
        let _guard = lock();
    }
}
