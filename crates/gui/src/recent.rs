//! Remembers which photos were opened last.

use std::path::{Path, PathBuf, absolute};

use eframe::Storage;

const STORAGE_KEY: &str = "recent_photos";
const MAX_COUNT: usize = 8;

/// Photos that were opened, newest first.
#[derive(Default)]
pub struct RecentPhotos(Vec<PathBuf>);

impl RecentPhotos {
    /// Reads the list that was stored when the application was last closed.
    pub fn restore(storage: Option<&dyn Storage>) -> Self {
        Self(
            storage.and_then(|storage| eframe::get_value(storage, STORAGE_KEY)).unwrap_or_default(),
        )
    }

    /// Stores the list for the next start.
    pub fn store(&self, storage: &mut dyn Storage) {
        eframe::set_value(storage, STORAGE_KEY, &self.0);
    }

    /// All photos, newest first.
    pub fn paths(&self) -> &[PathBuf] {
        &self.0
    }

    /// Puts a photo at the top of the list.
    pub fn add(&mut self, path: &Path) {
        self.forget(path);
        self.0.insert(0, full(path));
        self.0.truncate(MAX_COUNT);
    }

    /// Removes a photo, for example because it no longer exists.
    pub fn forget(&mut self, path: &Path) {
        let path = full(path);
        self.0.retain(|recent| *recent != path);
    }

    /// Removes all photos.
    pub fn clear(&mut self) {
        self.0.clear();
    }
}

/// Relative paths would mean something else at the next start.
fn full(path: &Path) -> PathBuf {
    absolute(path).unwrap_or_else(|_| path.to_path_buf())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn photos_are_listed_once_and_newest_first() {
        let mut recent = RecentPhotos::default();
        for name in ["/a", "/b", "/a"] {
            recent.add(Path::new(name));
        }

        assert_eq!(recent.paths(), [full(Path::new("/a")), full(Path::new("/b"))]);
    }

    #[test]
    fn the_list_stays_short() {
        let mut recent = RecentPhotos::default();
        for index in 0..20 {
            recent.add(&PathBuf::from(format!("/{index}")));
        }

        assert_eq!(recent.paths().len(), MAX_COUNT);
        assert_eq!(recent.paths()[0], full(Path::new("/19")));
    }
}
