//! Explicit opt-in to menu-bar dictation without global input privileges.
//! Freeze the listener choice for its lifetime. A new grant takes effect
//! only on the next launch, when the keyboard monitor can be installed.
use std::sync::atomic::{AtomicBool, Ordering};

use crate::desktop::permission_guide;

static ACTIVE: AtomicBool = AtomicBool::new(false);

pub(crate) fn active() -> bool {
    ACTIVE.load(Ordering::Acquire)
}

pub(crate) fn restore() {
    if !permission_guide::split_accessibility() {
        return;
    }
    let Ok(directory) = crate::app_paths::support_dir() else {
        return;
    };
    let path = directory.join(super::MANUAL_DICTATION);
    if path.is_file() {
        if permission_guide::post_event_access() {
            if let Err(error) = std::fs::remove_file(path) {
                tracing::warn!(%error, "could not clear manual dictation preference");
            }
        } else {
            ACTIVE.store(true, Ordering::Release);
        }
    }
}

pub(crate) fn enable() {
    ACTIVE.store(true, Ordering::Release);
    permission_guide::close(super::PermissionKind::Accessibility);
    let saved = crate::app_paths::support_dir().and_then(|directory| {
        std::fs::create_dir_all(&directory)?;
        super::write_owner_only_marker(&directory.join(super::MANUAL_DICTATION), false)?;
        crate::durable::sync_directory(&directory)?;
        Ok(())
    });
    if let Err(error) = saved {
        tracing::warn!(%error, "manual dictation enabled for this session only");
    }
}
