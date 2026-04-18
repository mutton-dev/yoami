use crate::Keypair;
use std::io::Write;
use std::path::Path;

pub fn save_keypair(path: &Path, keypair: &Keypair) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let bytes = keypair.to_secret_bytes();

    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        let mut f = std::fs::OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .mode(0o600)
            .open(path)?;
        f.write_all(&bytes)?;
    }
    #[cfg(not(unix))]
    {
        let mut f = std::fs::File::create(path)?;
        f.write_all(&bytes)?;
    }
    Ok(())
}

pub fn load_keypair(path: &Path) -> std::io::Result<Keypair> {
    let bytes = std::fs::read(path)?;
    let arr: [u8; 32] = bytes.try_into().map_err(|_| {
        std::io::Error::new(std::io::ErrorKind::InvalidData, "key file must be 32 bytes")
    })?;
    Ok(Keypair::from_secret_bytes(&arr))
}

pub fn keypair_exists(path: &Path) -> bool {
    path.exists()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Keypair;

    #[test]
    fn roundtrip() {
        let kp = Keypair::generate();
        let path = std::env::temp_dir().join(format!("yoami_test_{}.key", std::process::id()));
        save_keypair(&path, &kp).unwrap();
        let loaded = load_keypair(&path).unwrap();
        std::fs::remove_file(&path).ok();
        assert_eq!(kp.to_secret_bytes(), loaded.to_secret_bytes());
    }
}
