use std::path::PathBuf;

/// Get the path to the systemd user service file.
pub fn systemd_service_path() -> PathBuf {
    let home = std::env::var("HOME").unwrap_or_else(|_| "/tmp".to_string());
    PathBuf::from(home)
        .join(".config")
        .join("systemd")
        .join("user")
        .join("p2p-daemon.service")
}

/// Get the daemon binary path, or default to /usr/local/bin/p2p-daemon.
pub fn daemon_binary_path() -> PathBuf {
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            return dir.join("p2p-daemon");
        }
    }
    PathBuf::from("/usr/local/bin/p2p-daemon")
}

/// Generate systemd unit file content for p2p-daemon.
pub fn generate_service_unit(daemon_path: &str) -> String {
    let home = std::env::var("HOME").unwrap_or_else(|_| "/tmp".to_string());
    format!(
        "[Unit]\nDescription=Yoami P2P Agent Daemon\nAfter=network.target\n\n[Service]\nExecStart={daemon}\nRestart=on-failure\nRestartSec=5\nStandardOutput=append:{home}/.yoami/daemon.log\nStandardError=append:{home}/.yoami/daemon.err\n\n[Install]\nWantedBy=default.target\n",
        daemon = daemon_path,
        home = home,
    )
}

/// Install and enable the systemd user service.
pub fn install_service() -> anyhow::Result<()> {
    let daemon_path = daemon_binary_path();
    let service_path = systemd_service_path();

    if let Some(parent) = service_path.parent() {
        std::fs::create_dir_all(parent)?;
    }

    let unit = generate_service_unit(daemon_path.to_str().unwrap_or("p2p-daemon"));
    std::fs::write(&service_path, unit)?;

    let _ = std::process::Command::new("systemctl")
        .args(["--user", "daemon-reload"])
        .status();
    let status = std::process::Command::new("systemctl")
        .args(["--user", "enable", "--now", "p2p-daemon.service"])
        .status()?;

    if status.success() {
        println!("systemd service installed: {}", service_path.display());
    }
    Ok(())
}

/// Disable and remove the systemd user service.
pub fn uninstall_service() -> anyhow::Result<()> {
    let service_path = systemd_service_path();
    let _ = std::process::Command::new("systemctl")
        .args(["--user", "disable", "--now", "p2p-daemon.service"])
        .status();
    if service_path.exists() {
        std::fs::remove_file(&service_path)?;
    }
    println!("systemd service removed");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_service_file_generation() {
        let unit = generate_service_unit("/usr/local/bin/p2p-daemon");
        assert!(unit.contains("[Unit]"));
        assert!(unit.contains("[Service]"));
        assert!(unit.contains("[Install]"));
        assert!(unit.contains("p2p-daemon"));
        assert!(unit.contains("Restart=on-failure"));
    }

    #[test]
    fn test_service_file_path() {
        let path = systemd_service_path();
        assert!(path.to_str().unwrap().contains("p2p-daemon.service"));
        assert!(path.to_str().unwrap().contains(".config/systemd/user"));
    }

    #[test]
    fn test_daemon_binary_path_default() {
        let path = daemon_binary_path();
        assert!(path.to_str().unwrap().contains("p2p-daemon"));
    }

    #[test]
    fn test_service_unit_no_pii() {
        let unit = generate_service_unit("/usr/local/bin/p2p-daemon");
        // Ensure the unit file doesn't contain sensitive information
        assert!(!unit.contains("password"));
        assert!(!unit.contains("token"));
        assert!(!unit.contains("secret"));
    }
}
