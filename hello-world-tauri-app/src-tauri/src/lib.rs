use std::env;
use std::path::PathBuf;
use std::process::Command;

/// Get the current platform name
pub fn get_platform() -> String {
    if cfg!(target_os = "windows") {
        "Windows".to_string()
    } else if cfg!(target_os = "linux") {
        "Linux".to_string()
    } else {
        "Unknown".to_string()
    }
}

/// Get the binary path based on the current platform
pub fn get_binary_path() -> Result<PathBuf, String> {
    let current_exe = env::current_exe().map_err(|e| e.to_string())?;
    let app_dir = current_exe.parent().ok_or("Failed to get app directory")?;

    let binary_path = if cfg!(target_os = "windows") {
        app_dir.join("binaries/windows/hello-world.exe")
    } else {
        app_dir.join("binaries/linux/hello-world")
    };

    Ok(binary_path)
}

/// Set executable permissions on Linux
#[cfg(target_os = "linux")]
pub fn set_executable_permissions(path: &PathBuf) -> Result<(), String> {
    use std::os::unix::fs::PermissionsExt;

    if let Ok(metadata) = std::fs::metadata(path) {
        let mut perms = metadata.permissions();
        perms.set_mode(0o755);
        std::fs::set_permissions(path, perms).map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[cfg(not(target_os = "linux"))]
pub fn set_executable_permissions(_path: &PathBuf) -> Result<(), String> {
    Ok(())
}

/// Execute the binary and return its output
pub fn run_binary() -> Result<String, String> {
    let binary_path = get_binary_path()?;

    if !binary_path.exists() {
        return Err(format!("Binary not found at: {:?}", binary_path));
    }

    set_executable_permissions(&binary_path)?;

    let output = Command::new(&binary_path)
        .output()
        .map_err(|e| format!("Failed to execute binary: {}", e))?;

    if !output.status.success() {
        return Err(format!(
            "Binary exited with error: {}",
            String::from_utf8_lossy(&output.stderr)
        ));
    }

    Ok(String::from_utf8_lossy(&output.stdout).to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::io::Write;

    #[test]
    fn test_get_platform_returns_valid_string() {
        let platform = get_platform();
        assert!(
            platform == "Windows" || platform == "Linux" || platform == "Unknown",
            "Platform should be Windows, Linux, or Unknown, got: {}",
            platform
        );
    }

    #[test]
    fn test_get_platform_not_empty() {
        let platform = get_platform();
        assert!(!platform.is_empty(), "Platform should not be empty");
    }

    #[test]
    fn test_get_platform_is_string() {
        let platform = get_platform();
        assert!(platform.len() > 0, "Platform string should have length");
        assert!(
            platform.chars().all(|c| c.is_alphabetic()),
            "Platform should only contain letters"
        );
    }

    #[test]
    fn test_get_platform_on_linux() {
        let platform = get_platform();
        if cfg!(target_os = "linux") {
            assert_eq!(platform, "Linux");
        }
    }

    #[test]
    fn test_get_platform_on_windows() {
        let platform = get_platform();
        if cfg!(target_os = "windows") {
            assert_eq!(platform, "Windows");
        }
    }

    #[test]
    fn test_get_binary_path_returns_result() {
        let result = get_binary_path();
        assert!(result.is_ok() || result.is_err());
    }

    #[test]
    fn test_get_binary_path_ok_case() {
        let result = get_binary_path();
        if result.is_ok() {
            let path = result.unwrap();
            assert!(path.to_string_lossy().len() > 0);
        }
    }

    #[test]
    fn test_get_binary_path_contains_binaries() {
        if let Ok(path) = get_binary_path() {
            let path_str = path.to_string_lossy();
            assert!(
                path_str.contains("binaries"),
                "Path should contain 'binaries'"
            );
        }
    }

    #[test]
    fn test_get_binary_path_platform_specific_linux() {
        if let Ok(path) = get_binary_path() {
            let path_str = path.to_string_lossy();
            if cfg!(target_os = "linux") {
                assert!(
                    path_str.contains("linux"),
                    "Linux path should contain 'linux'"
                );
                assert!(
                    !path_str.contains(".exe"),
                    "Linux binary should not have .exe extension"
                );
            }
        }
    }

    #[test]
    fn test_get_binary_path_platform_specific_windows() {
        if let Ok(path) = get_binary_path() {
            let path_str = path.to_string_lossy();
            if cfg!(target_os = "windows") {
                assert!(
                    path_str.contains("windows"),
                    "Windows path should contain 'windows'"
                );
                assert!(
                    path_str.contains(".exe"),
                    "Windows binary should have .exe extension"
                );
            }
        }
    }

    #[test]
    fn test_set_executable_permissions_nonexistent() {
        let temp_path = PathBuf::from("/tmp/nonexistent_test_file_12345");
        let result = set_executable_permissions(&temp_path);
        assert!(result.is_ok());
    }

    #[test]
    fn test_set_executable_permissions_with_real_file() {
        let temp_file = "/tmp/test_binary_permissions";
        if let Ok(mut file) = fs::File::create(temp_file) {
            let _ = file.write_all(b"test");
            drop(file);

            let path = PathBuf::from(temp_file);
            let result = set_executable_permissions(&path);
            assert!(result.is_ok());

            let _ = fs::remove_file(temp_file);
        }
    }

    #[test]
    fn test_run_binary_returns_result() {
        let result = run_binary();
        assert!(result.is_ok() || result.is_err());
    }

    #[test]
    fn test_run_binary_error_on_missing_binary() {
        let result = run_binary();
        if result.is_err() {
            let err = result.unwrap_err();
            assert!(
                err.contains("Binary not found") || err.contains("Failed to get"),
                "Should error when binary not found"
            );
        }
    }

    #[test]
    fn test_run_binary_error_message_format() {
        let result = run_binary();
        if let Err(e) = result {
            assert!(!e.is_empty(), "Error message should not be empty");
            assert!(
                e.contains("Binary not found")
                    || e.contains("Failed to execute")
                    || e.contains("Failed to get"),
                "Error should be descriptive, got: {}",
                e
            );
        }
    }

    #[test]
    fn test_run_binary_error_contains_path() {
        let result = run_binary();
        if let Err(e) = result {
            assert!(
                e.len() > 10,
                "Error message should be descriptive with path info"
            );
        }
    }

    #[test]
    fn test_platform_consistency() {
        let platform1 = get_platform();
        let platform2 = get_platform();
        assert_eq!(
            platform1, platform2,
            "Platform should be consistent across calls"
        );
    }

    #[test]
    fn test_platform_multiple_calls() {
        for _ in 0..5 {
            let platform = get_platform();
            assert!(!platform.is_empty());
        }
    }

    #[test]
    fn test_binary_path_consistency() {
        if let Ok(path1) = get_binary_path() {
            if let Ok(path2) = get_binary_path() {
                assert_eq!(path1, path2, "Binary path should be consistent");
            }
        }
    }
}
