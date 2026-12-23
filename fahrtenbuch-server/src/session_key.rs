use std::fs::{self, OpenOptions};
use std::io::{ErrorKind, Write};
use std::path::Path;

use anyhow::Context;
use tower_sessions::cookie::Key;

/// Loads the key that signs the session cookies, or creates it if the file does not exist.
///
/// The key has to be the same after a restart, otherwise all users would be logged out.
pub fn load_or_create(path: impl AsRef<Path>) -> anyhow::Result<Key> {
    let path = path.as_ref();

    match fs::read(path) {
        Ok(bytes) => Key::try_from(bytes.as_slice())
            .with_context(|| format!("{} does not contain a valid key", path.display())),
        Err(e) if e.kind() == ErrorKind::NotFound => {
            let key = Key::generate();

            let mut options = OpenOptions::new();
            options.write(true).create_new(true);

            // only the server should be able to read the key
            #[cfg(unix)]
            std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);

            options
                .open(path)
                .and_then(|mut file| file.write_all(key.master()))
                .with_context(|| format!("failed to create {}", path.display()))?;

            Ok(key)
        }
        Err(e) => Err(e).with_context(|| format!("failed to read {}", path.display())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_key_is_reused() {
        let path = std::env::temp_dir().join(format!("session-{}.key", std::process::id()));

        let created = load_or_create(&path).unwrap();
        let loaded = load_or_create(&path).unwrap();
        fs::write(&path, "too short").unwrap();
        let invalid = load_or_create(&path);
        fs::remove_file(&path).unwrap();

        assert!(created == loaded);
        assert!(invalid.is_err());
    }
}
