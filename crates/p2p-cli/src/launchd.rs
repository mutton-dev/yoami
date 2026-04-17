use std::path::{Path, PathBuf};

const LABEL: &str = "com.yoami.daemon";

pub fn launchd_plist_path() -> PathBuf {
    let home = std::env::var("HOME").unwrap_or_else(|_| "/tmp".to_string());
    PathBuf::from(home)
        .join("Library")
        .join("LaunchAgents")
        .join(format!("{}.plist", LABEL))
}

pub fn daemon_binary_path() -> PathBuf {
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            return dir.join("p2p-daemon");
        }
    }
    PathBuf::from("/usr/local/bin/p2p-daemon")
}

pub fn generate_plist(daemon_path: &Path) -> String {
    let log_dir = std::env::var("HOME").unwrap_or_else(|_| "/tmp".to_string());
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN"
  "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>Label</key>
    <string>{label}</string>
    <key>ProgramArguments</key>
    <array>
        <string>{daemon}</string>
    </array>
    <key>RunAtLoad</key>
    <true/>
    <key>KeepAlive</key>
    <true/>
    <key>StandardOutPath</key>
    <string>{log_dir}/.yoami/daemon.log</string>
    <key>StandardErrorPath</key>
    <string>{log_dir}/.yoami/daemon.err</string>
    <key>EnvironmentVariables</key>
    <dict>
        <key>YOAMI_TELEMETRY_ENABLED</key>
        <string>0</string>
    </dict>
</dict>
</plist>"#,
        label = LABEL,
        daemon = daemon_path.display(),
        log_dir = log_dir,
    )
}

pub fn install_service() -> anyhow::Result<()> {
    let daemon_path = daemon_binary_path();
    let plist_path = launchd_plist_path();

    if let Some(parent) = plist_path.parent() {
        std::fs::create_dir_all(parent)?;
    }

    let plist = generate_plist(&daemon_path);
    std::fs::write(&plist_path, plist)?;

    let status = std::process::Command::new("launchctl")
        .args(["load", "-w", plist_path.to_str().unwrap()])
        .status()?;

    if status.success() {
        println!("Service installed and started: {}", plist_path.display());
    } else {
        anyhow::bail!("launchctl load failed");
    }
    Ok(())
}

pub fn uninstall_service() -> anyhow::Result<()> {
    let plist_path = launchd_plist_path();

    if plist_path.exists() {
        let _ = std::process::Command::new("launchctl")
            .args(["unload", plist_path.to_str().unwrap()])
            .status();
        std::fs::remove_file(&plist_path)?;
        println!("Service uninstalled: {}", plist_path.display());
    } else {
        println!("Service not installed");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_plist_generation() {
        let daemon_path = PathBuf::from("/usr/local/bin/p2p-daemon");
        let plist = generate_plist(&daemon_path);
        assert!(plist.contains("com.yoami.daemon"));
        assert!(plist.contains("/usr/local/bin/p2p-daemon"));
        assert!(plist.contains("KeepAlive"));
    }

    #[test]
    fn test_plist_path() {
        let path = launchd_plist_path();
        assert!(path.to_str().unwrap().contains("Library/LaunchAgents"));
        assert!(path.to_str().unwrap().contains("com.yoami.daemon.plist"));
    }

    #[test]
    fn test_plist_contains_required_keys() {
        let plist = generate_plist(&PathBuf::from("/bin/p2p-daemon"));
        assert!(plist.contains("Label"));
        assert!(plist.contains("ProgramArguments"));
        assert!(plist.contains("RunAtLoad"));
        assert!(plist.contains("StandardOutPath"));
        assert!(plist.contains("StandardErrorPath"));
    }
}
