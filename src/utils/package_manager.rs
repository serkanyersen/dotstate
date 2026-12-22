use crate::utils::profile_manifest::{cask_token, normalize_tap_name, Package, PackageManager};
use anyhow::{Context, Result};
use std::path::PathBuf;
use std::process::Command;

/// Package manager implementation utilities
pub struct PackageManagerImpl;

/// Outcome of asking a package manager whether it has a package installed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ManagerCheckResult {
    /// Whether the manager reports the package as installed
    pub found: bool,
    /// The command that was run, for display
    pub command: String,
    /// Captured output of the command, for display
    pub output: String,
}

/// Environment variables that Homebrew needs to function correctly.
/// These must be explicitly passed to child processes because some systems
/// (especially custom Homebrew installations) rely on these being set.
const HOMEBREW_ENV_VARS: &[&str] = &[
    "HOMEBREW_PREFIX",
    "HOMEBREW_CELLAR",
    "HOMEBREW_REPOSITORY",
    "HOMEBREW_SHELLENV_PREFIX",
];

impl PackageManagerImpl {
    /// Create a brew Command with the necessary Homebrew environment variables.
    /// This ensures brew works correctly on systems with custom installations.
    #[must_use]
    pub fn brew_command() -> Command {
        let mut cmd = Command::new("brew");
        // Explicitly pass Homebrew environment variables from parent process
        for var in HOMEBREW_ENV_VARS {
            if let Ok(value) = std::env::var(var) {
                cmd.env(var, value);
            }
        }
        cmd
    }
    /// Check if binary exists in PATH (no shell, no injection risk)
    /// Implements PATH-walk in Rust for maximum security
    #[must_use]
    pub fn check_binary_in_path(binary_name: &str) -> bool {
        use std::env;

        // An empty name would match the PATH directories themselves
        if binary_name.is_empty() {
            return false;
        }

        // Get PATH environment variable
        let path_var = env::var("PATH").unwrap_or_default();

        // Split PATH by OS-specific separator
        let path_separator = if cfg!(windows) { ";" } else { ":" };

        for path_dir in path_var.split(path_separator) {
            let mut full_path = PathBuf::from(path_dir);
            full_path.push(binary_name);

            // Check if file exists and is executable
            if full_path.exists() && Self::is_executable(&full_path) {
                return true;
            }
        }

        false
    }

    /// Check if a file is executable (cross-platform)
    fn is_executable(path: &std::path::Path) -> bool {
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            if let Ok(metadata) = std::fs::metadata(path) {
                let perms = metadata.permissions();
                return perms.mode() & 0o111 != 0; // Check execute bit
            }
        }

        #[cfg(windows)]
        {
            // On Windows, .exe/.bat/.cmd files are considered executable
            if let Some(ext) = path.extension() {
                return matches!(
                    ext.to_str(),
                    Some("exe") | Some("bat") | Some("cmd") | Some("com")
                );
            }
        }

        false
    }

    /// Check if package manager is installed
    /// Uses PATH-walk (no shell) for consistency and security
    #[must_use]
    pub fn is_manager_installed(manager: &PackageManager) -> bool {
        let binary_name = match manager {
            PackageManager::Brew | PackageManager::BrewTap | PackageManager::BrewCask => "brew",
            PackageManager::Apt => "apt-get",
            PackageManager::Yum => "yum",
            PackageManager::Dnf => "dnf",
            PackageManager::Pacman => "pacman",
            PackageManager::Snap => "snap",
            PackageManager::Cargo => "cargo",
            PackageManager::Npm => "npm",
            PackageManager::Bun => "bun",
            PackageManager::Pip => "pip",
            PackageManager::Pip3 => "pip3",
            PackageManager::Gem => "gem",
            PackageManager::Custom => return true, // Always available
        };

        Self::check_binary_in_path(binary_name)
    }

    /// Build install command as Command struct (no shell injection risk)
    /// For managed packages, we use direct `Command::new()` instead of sh -c
    #[must_use]
    pub fn build_install_command(manager: &PackageManager, package_name: &str) -> Command {
        match manager {
            PackageManager::Brew => {
                let mut cmd = Self::brew_command();
                cmd.arg("install").arg(package_name);
                cmd
            }
            PackageManager::BrewTap => {
                let mut cmd = Self::brew_command();
                cmd.arg("tap").arg(package_name);
                cmd
            }
            PackageManager::BrewCask => {
                let mut cmd = Self::brew_command();
                cmd.arg("install").arg("--cask").arg(package_name);
                // Some casks run sudo, which would prompt on the terminal behind our back.
                // With an askpass program set, Homebrew uses that instead, and this one always
                // declines, so the install fails with an error rather than hanging.
                if std::env::var_os("SUDO_ASKPASS").is_none() {
                    cmd.env("SUDO_ASKPASS", "/usr/bin/false");
                }
                cmd
            }
            PackageManager::Apt => {
                let mut cmd = Command::new("sudo");
                cmd.arg("apt-get")
                    .arg("install")
                    .arg("-y")
                    .arg(package_name);
                cmd
            }
            PackageManager::Yum => {
                let mut cmd = Command::new("sudo");
                cmd.arg("yum").arg("install").arg("-y").arg(package_name);
                cmd
            }
            PackageManager::Dnf => {
                let mut cmd = Command::new("sudo");
                cmd.arg("dnf").arg("install").arg("-y").arg(package_name);
                cmd
            }
            PackageManager::Pacman => {
                let mut cmd = Command::new("sudo");
                cmd.arg("pacman")
                    .arg("-S")
                    .arg("--noconfirm")
                    .arg(package_name);
                cmd
            }
            PackageManager::Snap => {
                let mut cmd = Command::new("sudo");
                cmd.arg("snap").arg("install").arg(package_name);
                cmd
            }
            PackageManager::Cargo => {
                let mut cmd = Command::new("cargo");
                cmd.arg("install").arg(package_name);
                cmd
            }
            PackageManager::Npm => {
                let mut cmd = Command::new("npm");
                cmd.arg("install").arg("-g").arg(package_name);
                cmd
            }
            PackageManager::Bun => {
                let mut cmd = Command::new("bun");
                cmd.arg("add").arg("-g").arg(package_name);
                cmd
            }
            PackageManager::Pip => {
                let mut cmd = Command::new("pip");
                cmd.arg("install").arg(package_name);
                cmd
            }
            PackageManager::Pip3 => {
                let mut cmd = Command::new("pip3");
                cmd.arg("install").arg(package_name);
                cmd
            }
            PackageManager::Gem => {
                let mut cmd = Command::new("gem");
                cmd.arg("install").arg(package_name);
                cmd
            }
            PackageManager::Custom => {
                // Custom packages use sh -c (user-provided command)
                // This is the only case where we go through shell
                let mut cmd = Command::new("sh");
                cmd.arg("-c");
                // Command will be set by caller
                cmd
            }
        }
    }

    /// Check if sudo password is required (for sudo-based installs)
    #[must_use]
    pub fn check_sudo_required(manager: &PackageManager) -> bool {
        match manager {
            PackageManager::Apt
            | PackageManager::Yum
            | PackageManager::Dnf
            | PackageManager::Pacman
            | PackageManager::Snap => {
                // Check if sudo -n (non-interactive) succeeds
                Command::new("sudo")
                    .arg("-n")
                    .arg("true")
                    .output()
                    .map(|o| !o.status.success())
                    .unwrap_or(true) // Assume required if check fails
            }
            _ => false,
        }
    }

    /// Build manager-native existence check command (fallback)
    /// Used when `binary_name` check fails or `binary_name` is missing
    #[must_use]
    pub fn build_manager_check_command(
        manager: &PackageManager,
        package_name: &str,
    ) -> Option<Command> {
        match manager {
            PackageManager::Brew => {
                // Use `brew list <name>` which works for both formulas and casks
                // Note: In v1, we don't distinguish between formulas and casks in the UI
                // If user adds a cask (e.g., via custom package or by using cask name),
                // binary check will work, and this fallback will also work
                // For formulas, this works. For casks, this also works.
                let mut cmd = Self::brew_command();
                cmd.arg("list").arg(package_name);
                Some(cmd)
            }
            PackageManager::BrewCask => {
                let mut cmd = Self::brew_command();
                cmd.arg("list").arg("--cask").arg(cask_token(package_name));
                Some(cmd)
            }
            // Taps can't be queried one by one; `run_manager_check` searches the list instead
            PackageManager::BrewTap => None,
            PackageManager::Apt => {
                let mut cmd = Command::new("dpkg");
                cmd.arg("-s").arg(package_name);
                Some(cmd)
            }
            PackageManager::Yum | PackageManager::Dnf => {
                let mut cmd = Command::new("rpm");
                cmd.arg("-q").arg(package_name);
                Some(cmd)
            }
            PackageManager::Pacman => {
                let mut cmd = Command::new("pacman");
                cmd.arg("-Q").arg(package_name);
                Some(cmd)
            }
            PackageManager::Snap => {
                let mut cmd = Command::new("snap");
                cmd.arg("list").arg(package_name);
                Some(cmd)
            }
            PackageManager::Cargo => {
                // Cargo doesn't have a native list command, use binary check
                None
            }
            // Bun can't query a single package; `run_manager_check` searches its list instead
            PackageManager::Bun => None,
            PackageManager::Npm => {
                let mut cmd = Command::new("npm");
                cmd.arg("list").arg("-g").arg(package_name);
                Some(cmd)
            }
            PackageManager::Pip | PackageManager::Pip3 => {
                let mut cmd = Command::new("pip");
                if matches!(manager, PackageManager::Pip3) {
                    cmd = Command::new("pip3");
                }
                cmd.arg("show").arg(package_name);
                Some(cmd)
            }
            PackageManager::Gem => {
                let mut cmd = Command::new("gem");
                cmd.arg("list").arg("-i").arg(package_name);
                Some(cmd)
            }
            PackageManager::Custom => None, // Custom uses user-provided check
        }
    }

    /// Ask the package manager itself whether a package is installed.
    ///
    /// Most managers answer through the exit status of a single-package query. Managers without
    /// such a query are checked by searching the list of installed packages.
    /// Returns `None` if the manager has no way to answer.
    pub fn run_manager_check(
        manager: &PackageManager,
        package_name: &str,
    ) -> Result<Option<ManagerCheckResult>> {
        if matches!(manager, PackageManager::Bun) {
            let installed = Self::list_bun_global_packages()?;
            return Ok(Some(ManagerCheckResult {
                found: installed.iter().any(|name| name == package_name),
                command: "bun pm ls -g".to_string(),
                output: installed.join("\n"),
            }));
        }
        if matches!(manager, PackageManager::BrewTap) {
            let wanted = normalize_tap_name(package_name);
            let taps = Self::list_brew(&["tap"])?;
            return Ok(Some(ManagerCheckResult {
                found: taps.iter().any(|tap| normalize_tap_name(tap) == wanted),
                command: "brew tap".to_string(),
                output: taps.join("\n"),
            }));
        }

        let Some(mut cmd) = Self::build_manager_check_command(manager, package_name) else {
            return Ok(None);
        };
        let command = format!("{cmd:?}");
        let output = cmd.output()?;
        let stdout = String::from_utf8_lossy(&output.stdout);
        let stderr = String::from_utf8_lossy(&output.stderr);
        Ok(Some(ManagerCheckResult {
            found: output.status.success(),
            command,
            output: format!("STDOUT:\n{stdout}\nSTDERR:\n{stderr}"),
        }))
    }

    /// Run a brew command that prints one name per line and return the names.
    pub fn list_brew(args: &[&str]) -> Result<Vec<String>> {
        let display = format!("brew {}", args.join(" "));
        let output = Self::brew_command()
            .args(args)
            .output()
            .with_context(|| format!("Failed to run {display}"))?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            anyhow::bail!("{display} failed: {}", stderr.trim());
        }

        Ok(String::from_utf8_lossy(&output.stdout)
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty())
            .map(str::to_string)
            .collect())
    }

    /// List the names of globally installed Bun packages.
    pub fn list_bun_global_packages() -> Result<Vec<String>> {
        let output = Command::new("bun")
            .args(["pm", "ls", "-g"])
            .output()
            .context("Failed to run bun pm ls -g")?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            if Self::is_bun_empty_global_error(&stderr) {
                return Ok(Vec::new());
            }
            anyhow::bail!("bun pm ls -g failed: {}", stderr.trim());
        }

        Ok(Self::parse_bun_global_list(&String::from_utf8_lossy(
            &output.stdout,
        )))
    }

    /// `bun pm ls -g` fails instead of printing an empty list when nothing is installed globally.
    /// The message depends on whether a global package was ever installed.
    fn is_bun_empty_global_error(stderr: &str) -> bool {
        stderr.contains("No package.json was found") || stderr.contains("missing lockfile")
    }

    /// Parse `bun pm ls -g` tree output (e.g. `├── pkg@1.0`, `└── @scope/pkg@1.0`).
    #[must_use]
    pub fn parse_bun_global_list(stdout: &str) -> Vec<String> {
        stdout
            .lines()
            .map(str::trim)
            // The first line is a summary (`... node_modules (N installed)`), not a package.
            .filter(|line| !line.contains("node_modules"))
            .filter_map(|line| {
                line.trim_start_matches(['├', '└', '│', '─', ' ', '\t'])
                    .split_whitespace()
                    .next()
            })
            .map(|token| {
                // Strip the trailing `@version`, but keep a leading scope:
                // `@scope/pkg@1.0` -> `@scope/pkg`, `pkg@1.0` -> `pkg`.
                let scope_len = usize::from(token.starts_with('@'));
                token[scope_len..]
                    .find('@')
                    .map_or(token, |idx| &token[..scope_len + idx])
                    .to_string()
            })
            .collect()
    }

    /// Get install command builder for a package (handles both managed and custom)
    #[must_use]
    pub fn get_install_command_builder(package: &Package) -> Command {
        if package.manager == PackageManager::Custom {
            let command_str = package
                .install_command
                .as_ref()
                .expect("Custom packages must have install_command");
            let mut cmd = Command::new("sh");
            cmd.arg("-c").arg(command_str);
            cmd
        } else {
            let package_name = package
                .package_name
                .as_ref()
                .expect("Managed packages must have package_name");
            Self::build_install_command(&package.manager, package_name)
        }
    }

    /// Get available package managers for current OS
    /// Filters out managers that are unlikely to be installed on this system
    #[must_use]
    pub fn get_available_managers() -> Vec<PackageManager> {
        let mut available = Vec::new();

        // Linux distribution package managers
        if cfg!(target_os = "linux") {
            available.extend(
                [
                    PackageManager::Apt,
                    PackageManager::Yum,
                    PackageManager::Dnf,
                    PackageManager::Pacman,
                    PackageManager::Snap,
                ]
                .into_iter()
                .filter(Self::is_manager_installed),
            );
        }

        // Homebrew (macOS and Linux)
        if Self::is_manager_installed(&PackageManager::Brew) {
            available.extend([
                PackageManager::Brew,
                PackageManager::BrewTap,
                PackageManager::BrewCask,
            ]);
        }

        // Language package managers (cross-platform, check if installed)
        if Self::is_manager_installed(&PackageManager::Cargo) {
            available.push(PackageManager::Cargo);
        }
        if Self::is_manager_installed(&PackageManager::Npm) {
            available.push(PackageManager::Npm);
        }
        if Self::is_manager_installed(&PackageManager::Bun) {
            available.push(PackageManager::Bun);
        }
        if Self::is_manager_installed(&PackageManager::Pip) {
            available.push(PackageManager::Pip);
        }
        if Self::is_manager_installed(&PackageManager::Pip3) {
            available.push(PackageManager::Pip3);
        }
        if Self::is_manager_installed(&PackageManager::Gem) {
            available.push(PackageManager::Gem);
        }

        // Custom is always available
        available.push(PackageManager::Custom);

        available
    }

    /// Suggest binary name from package name
    #[must_use]
    pub fn suggest_binary_name(package_name: &str) -> String {
        // Most package managers use the same name
        // Some exceptions: brew install git -> binary is "git"
        package_name.to_string()
    }

    /// Get installation instructions for missing package manager
    /// Note: We do NOT automatically install package managers.
    /// We only provide instructions for the user to install manually.
    #[must_use]
    pub fn installation_instructions(manager: &PackageManager) -> String {
        match manager {
            PackageManager::Brew | PackageManager::BrewTap | PackageManager::BrewCask => "Install Homebrew: /bin/bash -c \"$(curl -fsSL https://raw.githubusercontent.com/Homebrew/install/HEAD/install.sh)\"".to_string(),
            PackageManager::Apt => "apt-get is usually pre-installed on Debian/Ubuntu systems".to_string(),
            PackageManager::Yum => "yum is usually pre-installed on RHEL/CentOS systems".to_string(),
            PackageManager::Dnf => "dnf is usually pre-installed on Fedora systems".to_string(),
            PackageManager::Pacman => "pacman is usually pre-installed on Arch Linux".to_string(),
            PackageManager::Snap => "Install snapd: sudo apt-get install snapd (Debian/Ubuntu)".to_string(),
            PackageManager::Cargo => "Install Rust: curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh".to_string(),
            PackageManager::Npm => "Install Node.js: https://nodejs.org/".to_string(),
            PackageManager::Bun => "Install Bun: curl -fsSL https://bun.sh/install | bash".to_string(),
            PackageManager::Pip => "pip usually comes with Python".to_string(),
            PackageManager::Pip3 => "pip3 usually comes with Python 3".to_string(),
            PackageManager::Gem => "gem comes with Ruby".to_string(),
            PackageManager::Custom => "N/A - custom packages don't require a manager".to_string(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bun_list_strips_versions_and_keeps_scopes() {
        let sample = "/home/username/.bun/install/global node_modules (1105 installed)\n\
            ├── @antfu/ni@30.6.0\n\
            ├── ast-grep@0.1.0\n\
            ├── typescript@7.0.2\n\
            ├── aliased@npm:@scope/real@1.0.0\n\
            ├── versionless\n\
            └── @scope/pkg\n";
        assert_eq!(
            PackageManagerImpl::parse_bun_global_list(sample),
            [
                "@antfu/ni",
                "ast-grep",
                "typescript",
                "aliased",
                "versionless",
                "@scope/pkg"
            ]
        );
    }

    fn args(cmd: &Command) -> Vec<String> {
        std::iter::once(cmd.get_program())
            .chain(cmd.get_args())
            .map(|a| a.to_string_lossy().to_string())
            .collect()
    }

    #[test]
    fn brew_tap_and_cask_commands() {
        let tap = PackageManagerImpl::build_install_command(&PackageManager::BrewTap, "user/repo");
        assert_eq!(args(&tap), ["brew", "tap", "user/repo"]);

        // The install keeps the tap prefix, the check needs the bare token
        let name = "user/repo/app";
        let cask = PackageManagerImpl::build_install_command(&PackageManager::BrewCask, name);
        assert_eq!(args(&cask), ["brew", "install", "--cask", name]);
        let check =
            PackageManagerImpl::build_manager_check_command(&PackageManager::BrewCask, name)
                .unwrap();
        assert_eq!(args(&check), ["brew", "list", "--cask", "app"]);
    }

    #[test]
    fn empty_binary_name_is_never_found() {
        assert!(!PackageManagerImpl::check_binary_in_path(""));
    }

    #[test]
    fn bun_list_handles_empty_output() {
        assert!(PackageManagerImpl::parse_bun_global_list("").is_empty());
        assert!(PackageManagerImpl::parse_bun_global_list("\n  \n└──   \n").is_empty());
        let header_only = "/home/username/.bun/install/global node_modules (0 installed)\n";
        assert!(PackageManagerImpl::parse_bun_global_list(header_only).is_empty());
    }

    #[test]
    fn bun_empty_global_errors_are_recognized() {
        // Nothing was ever installed globally
        assert!(PackageManagerImpl::is_bun_empty_global_error(
            "error: No package.json was found for directory \"/home/username/.bun/install/global\""
        ));
        // Every global package was removed
        assert!(PackageManagerImpl::is_bun_empty_global_error(
            "error: missing lockfile, nothing to list"
        ));
        assert!(!PackageManagerImpl::is_bun_empty_global_error(
            "error: Failed to parse lockfile"
        ));
    }
}
