# Changelog

All notable changes to DotState will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- **Packages**: Added `bun` as a package manager, including import of globally installed packages (#62, #68). Thanks @ajitzero!
- **Packages**: Homebrew taps and casks are now package managers of their own, `brew-tap` and `brew-cask` (#79). They are checked through Homebrew, so they need no binary name. `packages install` adds taps before anything else, and existing taps and casks can be imported in the TUI.
- **Sync with Remote**: Show an animated loading spinner dialog while syncing, so large payloads and slow connections give visible feedback instead of a frozen screen. Sync now runs on a background thread with the result polled via `tick()`, and both screens share one spinner frame table.
- **Nix**: Added a flake with a package, overlay, dev shell and Home Manager module for Linux and Apple Silicon macOS (#55, #57). Thanks @kaivalagi!

### Changed

- **Packages**: Update DotState on every machine that shares a repository before adding `bun`, `brew-tap` or `brew-cask` packages. Version 0.4.1 and older cannot read a manifest that uses them.
- **Packages**: Homebrew is now offered on Linux when `brew` is installed.

### Fixed

- **Homebrew**: `brew install dotstate` now installs a working binary on Linux. It used to download the macOS build.
- **Homebrew**: `brew upgrade dotstate` now finds new versions on Intel Macs. Homebrew misread the version from the archive name there, so every release looked the same.
- **Packages**: Editing a package whose manager is not installed on the current machine no longer switches it to another manager.
- **Packages**: Imported formulae from third-party taps now use the formula as binary name instead of the full `user/repo/formula` path.
- **Keymap**: The previous-field hint reads "Shift+Tab" instead of "Shift+Shift+Tab".
- **Sync with Remote**: Removed the write-only `sync_progress` state (replaced by the spinner).

---

## [0.4.1] - 2026-09-22

### Added

- **CLI**: `dotstate --skill` prints a built-in agent skill (SKILL.md) that teaches AI agents DotState's concepts and commands. `dotstate --skill --install` installs it to `~/.claude/skills/dotstate/`.
- **CLI**: `add` and `remove` accept `-y/--yes` to skip the confirmation prompt.
- **Omarchy**: `dotstate omarchy --install` adds DotState to the Omarchy app launcher with an icon and a floating window. It supports both Omarchy 3 (`hyprland.conf`) and Omarchy 4 Quattro (`hyprland.lua`). `--uninstall` removes everything it added.

### Changed

- **Dependencies**: `dirs` 6 -> 7 (#58). Require ratatui 0.30.2 and replace the deprecated `Cell::set_skip` with `set_diff_option`, which was failing CI under `-D warnings`.
- **Build**: `Cargo.lock` is now committed, so CI and `cargo install --locked` build with pinned dependency versions.

### Fixed

- **Doctor**: Report tracked symlinks whose storage file is missing (#59). Doctor used to compare only the recorded link path, so a dangling `~/.bashrc` showed as healthy. It now follows each link and lists the broken files as errors.
- **Sync**: Fixed sync reliability with the git rebase workflow. Sync no longer fails with "conflicts prevent checkout" when the local branch is ahead of the remote, a failed rebase no longer leaves the storage repo on a detached HEAD, and sync no longer creates empty "Update dotfiles" commits.

---

## [0.4.0] - 2026-05-30

### Added

- **Git**: Support for repositories using the SHA-256 object format (#35). DotState previously failed to open them with "unknown object format sha256". Enabled via git2 0.21's experimental `unstable-sha256` feature; SHA-256 hashing is routed through thread-safe vendored OpenSSL (`https` feature). When you add a local SHA-256 repo during setup, a confirmation popup warns that support is experimental and asks you to confirm before proceeding, and `doctor` flags already-configured SHA-256 repos.

### Changed

- **Dependencies**: Upgraded `git2` from 0.20 to 0.21. Adapted to its API changes (`Remote::url`, `Reference::name`, and `StatusEntry::path` now return `Result` instead of `Option`).

---

## [0.3.4] - 2026-05-17

### Fixed

- **Form Popups**: Enforce a minimum size and render a "Terminal too small" fallback so Create/Rename Profile, Add/Edit Package, Import, Profile Selection, and File Browser popups no longer silently collapse their inner fields on short terminals (#53)
- **Theme Contrast**: Recalibrated `text_muted`, `text_placeholder`, and `border` across every preset to clear WCAG 3:1 against the popup background. Tokyo Night Dark previously rendered labels and unfocused borders at ~1.85:1 / ~1.4:1, nearly invisible on Ghostty. Hierarchy preserved: `text` brightest, `text_muted` ~5:1, `text_placeholder` ~3.5:1 (clearly subordinate to typed text) (#53)
- **Manage Profiles**: Page footer is no longer hidden when a popup opens — it now dims behind the modal so the page hotkeys stay visible. Description input gained a placeholder hint
- **Text Input**: `TextInput::is_empty()` now checks raw emptiness instead of trimmed, so typed leading whitespace renders visibly rather than as invisible muted placeholder text. Callers needing the old behavior should use `text_trimmed().is_empty()`

---

## [0.3.3] - 2026-05-16

### Added

- **CLI**: `dotstate profile` shows the active profile, `dotstate profile list` lists all profiles with active/inactive markers, and `dotstate profile switch <name>` switches and activates a profile from the command line (#50)

### Fixed

- **Dialog Widget**: Prevent panic (`min > max`) when the terminal is narrower than the dialog's `min_width`; auto-width now degrades gracefully to the available width (#52)
- **Package Check**: Honor the user-provided `existence_check` field on custom packages — previously stored but never evaluated, so packages with a custom check were always reported via the binary/manager fallbacks (#51)

---

## [0.3.2] - 2026-03-30

### Added

- **Profile Inheritance**: Profiles can now inherit from a parent profile with child-wins override semantics. Multi-level chaining (child → parent → grandparent), cycle detection, delete protection for inherited profiles, and rename propagation across the inheritance chain. Manifest auto-migrates from v1 to v2.
- **Manage Profiles UI**: Create popup includes "Inherits From" field with live parent selection; profile details show resolved file counts with source annotations (own / inherited / common)
- **CLI**: `list` command groups files by source and shows inheritance chain; `activate` resolves the full inheritance chain

### Changed

- **Manage Profiles UI**: "Inherits From" and "Copy From" are now mutually exclusive in the create popup — selecting one disables the other with descriptive labels ("live link to parent profile" vs "one-time file copy")
- **Docs**: Updated README, website, and CONTRIBUTING.md with profile inheritance documentation

### Fixed

- **Profile Switch**: Atomic profile switching with rollback — if activating the new profile fails, the old profile's symlinks are restored automatically
- **Symlink Manager**: Deduplicated `activate_profile`/`ensure_profile_symlinks` into their resolved-file counterparts, eliminating parallel code paths
- **Navigation**: `NavigateWithMessage` payloads are now shown in a dialog instead of being dropped
- **Backups**: Switched backup session timestamps to filesystem-safe format (`YYYY-MM-DDTHH-MM-SS`)
- **Tests**: Made backup/symlink tests sandbox-safe using test-local paths instead of real home directory

---

## [0.3.1] - 2026-02-16

- **Manage Files**: Add visual differentiation for custom files and ability to permanently remove inactive custom entries from the file list (closes #43)
- **Docs**: Add profile workflow documentation to README and website (closes #42)

---

## [0.3.0] - 2026-02-05

### Added

- **Mouse Support**: Comprehensive mouse interactions across all screens — click to select, focus panes, scroll lists/previews, and interact with popup dialogs (Profile Create, Package Add/Edit, Package Import)
- **Themes**: Six new themes — Gruvbox Dark/Light, Catppuccin Mocha/Latte, and Tokyo Night Dark/Light

### Fixed

- **Sync Screen**: Focus-based pane switching (Tab key) and mouse-targeted scrolling between file list and diff preview
- **Scrolling**: Preview panes and dialogs now clamp scroll offset to prevent infinite scrolling past content

### Changed

- **Settings**: Renamed "Embed Credentials in URL" to "Token in Remote URL" with clearer description; hidden in local repo mode
- **Themes**: Simplified theme cycling logic

---

## [0.2.25] - 2026-02-04

### Fixed

- **Git SSH**: Use system git for SSH remote operations (fetch, push, pull, clone) to fix compatibility with 1Password SSH Agent, YubiKey Agent, Secretive, and other non-standard SSH agent implementations. HTTPS operations continue to use git2 as before.

---

## [0.2.24] - 2026-02-03

### Added

- **Dialogs**: Scrollable dialogs with keyboard navigation (↑↓/jk, PageUp/PageDown, Home) for viewing long content

### Fixed

- **Git Sync**: Improved recovery from failed sync operations - commit is automatically undone on push failure to preserve staged changes
- **Git Sync**: Better error messages for push rejections - now captures and displays full git hook output

---

## [0.2.23] - 2026-02-02

### Added

- **Settings**: New "Embed Credentials in URL" toggle - allows disabling credential embedding in git remote URLs for environments that reject URLs with embedded tokens

### Changed

- **Profile Selection**: Converted from full-screen to popup dialog during onboarding with inline profile creation and preview panel

### Fixed

- **Profile Selection**: Fixed text input where global keybindings interfered with typing
- **Git Sync**: Fixed silent push failures - server-side rejections are now properly captured and reported

---

## [0.2.22] - 2026-02-01

### Added

- **File Versioning**: Schema versioning for all config/data files with automatic migration on load. Files without a version field are treated as v0 and auto-migrated with backup safety.
- **Atomic Saves**: All config/data file saves now use atomic write (temp file + rename) to prevent corruption on crash.

### Fixed

- **Package Installation**: Fixed Homebrew on custom installations, CLI output streaming, TUI responsiveness during install, and auto-scroll behavior
- **Storage Setup**: Fixed GitHub setup progress popup being clipped
- **Packages CLI**: Fixed `packages list` and `packages check` not populating cache
- **Main Menu**: Fixed "requires setup" check using proper `is_repo_configured()`

---

## [0.2.21] - 2025-01-30

### Fixed

- **Storage Setup**: Fixed setup flow issues affecting both GitHub and local repo modes - async step handling no longer hangs, and "already configured" check now works correctly

---

## [0.2.20] - 2025-01-29

### Added

- **Code Quality**: Comprehensive clippy lint configuration with pedantic lints enabled

### Changed

- **Main Menu**: Selection now persists when navigating back from sub-screens

### Fixed

- **Dotfile Selection**: Added confirmation dialog when removing common files from sync
- **Stability**: Theme system recovers gracefully from RwLock poison instead of panicking
- **Stability**: Fixed potential race conditions in symlink metadata checks

---

## [0.2.19] - 2025-01-27

### Added

- **CLI**: `dotstate packages` subcommand for managing packages from command line
  - `packages list` - List packages with installation status
  - `packages add` - Add packages interactively or via flags
  - `packages remove` - Remove packages by name or selection
  - `packages check` - Check installation status
  - `packages install` - Install all missing packages
  - All commands support `--profile` flag for non-active profiles
- **CLI**: Modular CLI architecture with `src/cli/` folder structure

### Changed

- **App Architecture**: Major refactor of `app.rs` - reduced from ~2400 to ~1400 lines (40% reduction)
- **Screens**: Screens now handle their own actions via `process_action()` methods with type-safe action enums

---

## [0.2.18] - 2025-01-25

### Added

- **Storage Setup**: New unified storage setup screen with async GitHub flow, visual progress tracking, and edit token functionality in reconfiguration mode

### Fixed

- **Deactivate**: Fixed crash when deactivating directories containing symlinks; restore errors are now warnings instead of fatal
- **Storage Setup**: Improved error recovery - config resets to unconfigured state on failure, empty repos get default profile created
- **Storage Setup**: Fixed reconfiguration mode - Enter no longer triggers re-setup, disabled fields block input, token updates work with scoped tokens
- **Storage Setup**: Fixed global keybindings (q, t) being triggered while typing in text fields
- **Storage Setup**: Added support for fine-grained tokens (`github_pat_`) with detailed permission help text
- **Sync**: Fixed sync not detecting modified files (only untracked files were being detected)
- **Git**: Improved push error messages with token permission guidance for classic and fine-grained tokens
- **Documentation**: Updated README with detailed GitHub token setup guide

### Removed

- **GitHub Auth Screen**: Removed legacy screen, replaced by new `StorageSetupScreen`

---

## [0.2.17] - 2025-01-23

### Added

- **Dotfile Candidates**: Added AI tool configurations as sync candidates

### Changed

- **Installer**: Revamped install script with version detection, auto-PATH configuration, CLI flags, and ASCII banner

---

## [0.2.16] - 2025-01-21

### Fixed

- **Keymap**: Fixed vim keybindings `h` and `l` being captured as cursor movement instead of typing characters in text input fields (Fixes #39)

---

## [0.2.15] - 2025-01-21

### Fixed

- **Package Manager**: Fixed installation progress counter off-by-one error and added auto-scroll to output window
- **Package Manager**: Fixed app freeze with custom `sudo` commands (checks password requirement, closes stdin for interactive commands)
- **Package Manager**: Package check now shows detailed check attempts when package is not found

---

## [0.2.14] - 2025-01-21

### Fixed

- **Sync with Remote**: Fixed local repo mode to work without token and results popup now closes correctly with Enter key
- **Manage Files**: Fixed common files handling (warning dialog when trying to unsync, proper file marking when re-entering screen)

---

## [0.2.13] - 2025-01-21

### Added

- **UI**: Toast notification system for non-blocking success confirmations (auto-dismiss after 3 seconds)

### Changed

- **UI**: Error messages now display as centered modal dialogs instead of full-screen overlays
- **Manage Files**: Preview pane is now always visible, improving layout consistency
- **Package Manager**: Import tabs now use ratatui's built-in Tabs widget for consistent styling

### Fixed

- **Move to Common**: Fixed bug where confirming deletion of files with different content in other profiles did not actually delete them

---

## [0.2.12] - 2025-01-20

### Fixed

- **Sync Validation**: Added symlink validation before adding directories to sync, preventing crashes from broken, circular, or problematic symlinks

---

## [0.2.11] - 2025-01-20

### Added

- **Package Manager**: Import packages from installed package managers with `Shift+I`. Supports Homebrew, Pacman, APT, DNF, Yum, Snap, Cargo, npm, pip, and gem with a tabbed interface, multi-select filtering, and result caching
- **Package Manager**: Prompt to install newly added packages if not already installed

### Changed

- **Sync**: Now uses git rebase instead of merge when pulling remote changes, resulting in cleaner linear commit history
- **Package Manager**: Improved status cache management for added/deleted packages

### Fixed

- **Sync**: Fixed various issues with rebase workflow (branch reference updates, detached HEAD state)
- **Package Manager**: Fixed installation reliability and UI rendering issues
- **Keymap**: Fixed Shift+key bindings on terminals that send uppercase characters

---

## [0.2.10] - 2025-01-19

### Changed

- **CLI**: Enhanced doctor command with comprehensive diagnostics:
  - Added version check (shows if updates are available)
  - Added 7 diagnostic categories: Environment, Configuration, Repository, Profiles, Symlinks, Backups, Filesystem
  - Added `--verbose` flag for detailed output with file paths and extra info
  - Added `--json` flag for machine-readable output (scripting support)
  - Colored output with timing per check and summary statistics
  - Fixed backup check to read actual config setting and correct backup location (~/.dotstate-backups)

### Security

- **Git URLs**: Credentials/tokens are now redacted from git remote URLs in all output (doctor, error messages, UI displays)

### Fixed

- **Sync Service**: Fixed `move_to_common` and `move_from_common` to use SymlinkManager instead of raw symlinks, ensuring proper symlink tracking

## [0.2.9] - 2026-01-19

### Added

- **CLI**: Add doctor command to check for issues with the dotstate configuration

### Fixed

- **Package Manager**: Only update packages in the manage packages screen if the active profile has changed.
- **Setup**: Fix an issue where common files were not created after setup.
- **CLI**: Fix an issue where activate/deactivate commands were not working properly.
- **Symlinks**: Fix an issue where symlinks tracking could go out of sync.
- **UI**: Unified some more UI components

## [0.2.8] - 2026-01-17

### Added

- **Settings**: Added new settings page with options to configure keymap, icon set, backups, and updates
- **Theme**: Added new themes: Solarized, Solarized Dark, and Midnight

### Changed

- **Theme**: Updated color definitions to be more consistent

## [0.2.7] - 2026-01-17

### Added

- **Theme**: Added new fixed theme with unified colors

### Fixed

- **Keymap**: Fixed keyhandling issues when inputs are focused

### Changed

- **Theme**: Updated color definitions to be more consistent

## [0.2.6] - 2026-01-16

### Added

- **Package Check Status**: Show the status of package checks in the UI and remember the status for each package
- **File Manager**: Show details of the folder contents in the file manager

### Changed

- **Theme**: Unify border styles and add to themes

### Fixed

- **Package Manager**: Fix check all packages command

---

## [0.2.5] - 2026-01-16

### Added

- **Common Files Support**: Core implementation for shared dotfiles that persist across multiple profiles
- **Improved File Management**:
  - New 'Move' action with dedicated keybindings for better file organization
  - Dialog-based validation and confirmation when moving files to the common profile
- **Sync Enhancements**:
  - Automatic management of common file symlinks after remote sync operations
  - Sync service now detects and includes files from the manifest that are missing in the local configuration
  - Integration of profile symlink verification into the sync process for better consistency
- **UI Improvements**:
  - Visual error display during profile creation for better feedback
  - Standardized title padding across all screens

### Changed

- **UI Component Standardization**:
  - Standardized all Popups and Dialogs (Delete, Switch, Create, Rename) for a uniform look and feel
  - Improved popup rendering with footers now correctly placed inside borders
- **GitHub Authentication**: Refactored `GitHubAuthScreen` for improved rendering and more robust event handling

### Removed

- **ViewSyncedFiles Screen**: Removed the redundant "View Synced Files" screen to streamline the user flow

---

## [0.2.4] - 2026-01-14

### Added

- **Configurable Keymap System**: Complete refactor of keyboard command handling to use a configurable keymap system
  - Three preset keymaps: Standard (arrow keys), Vim (hjkl), and Emacs (Ctrl+N/P)
  - Custom key binding overrides - override any action with any key combination
  - Override shadowing - when an action is overridden, preset bindings for that action are automatically removed
  - Dynamic footer display - UI footers automatically reflect actual key bindings including overrides
  - Help overlay (press `?`) shows all current key bindings based on your configuration
  - Keymap configuration stored in `~/.config/dotstate/config.toml` with TOML format
  - Example configuration file: `examples/keymap_override_example.toml`
  - All screens and components migrated to use keymap actions instead of hardcoded keys
  - Support for modifier keys in overrides (e.g., `ctrl+h`, `ctrl+shift+j`)
  - Support for special keys in overrides (e.g., `f1`, `enter`, `esc`, `tab`)

- **Enhanced Git Sync Status**: Detailed tracking of ahead/behind counts and pending changes
- **Icon System**: Native support for NerdFonts, Emojis, and ASCII icons with configurable settings
- **New Main Menu**: Redesigned main menu interface for better usability
- **Enhanced Status UI**: Improved detailed Git status display for sync operations

### Changed

- **Keyboard Event Handling**: All keyboard commands now use the configurable keymap system instead of hardcoded key checks
- **Component Event Handling**: Components now use keymap actions instead of hardcoded key codes
- **Footer Display**: Footers dynamically show actual key bindings based on current keymap configuration
- **Help Overlay**: Help overlay now displays all bindings from keymap (preset + overrides) instead of hardcoded values
- **Architectural Refactor**: Major migration to a Screen-based architecture for better state management and UI responsiveness
- **Text Input Handling**: Unified and improved text input behavior across all screens
- **Sync Efficiency**: Improved efficiency of file syncing operations
- **Performance**: Optimized profile checks to reduce IO operations
- **UI Components**: Refactored UI components for consistency and better performance

### Fixed

- Removed redundant hardcoded key fallbacks that were no longer needed after keymap migration
- Fixed component event handling to properly use keymap system
- Fixed display functions to reflect actual key bindings instead of preset-only values
- **Keymap Display**: Fixed display issues for keymaps and footers
- **Profile Selection**: Fixed bug with initial profile selection logic

---

## [0.2.2] - 2026-01-09

### Added

- Robust integration tests to catch bugs related to syncing early on

### Fixed

- Users could add nested files or nested .git folder, which would cause the app to crash before completing the sync
- main menu default selection fixed.

## [0.2.1] - 2026-01-08

### Fixed

- **Universal Linux Binaries**: Switched from glibc to musl static linking for Linux builds
  - Fixes GLIBC version errors (`GLIBC_2.38 not found`, `GLIBC_2.39 not found`) on older systems
  - Binaries now work on any Linux distribution regardless of glibc version
  - Tested on Ubuntu 22.04/20.04, Debian 11, Alpine, CentOS 7, and Amazon Linux 2
  - Resolves [#12](https://github.com/serkanyersen/dotstate/issues/12)

### Changed

- Release workflow now uses `cross` tool with musl targets for Linux builds
- Install script updated to download musl binaries (`*-linux-musl` instead of `*-linux-gnu`)

## [0.2.0] - 2026-01-07

### Added

- **Local Repository Mode**: Use your own git repository instead of having DotState create one via GitHub
  - Support for any git host (GitHub, GitLab, Bitbucket, self-hosted, etc.)
  - Uses system git credentials (SSH keys, git credential manager) - no token required
  - New setup mode selection screen on initial setup
  - Validation for local repos (checks for .git directory and origin remote)
- **Update Notifications**: DotState now checks for updates and notifies you when a new version is available
  - Update notification banner in main menu
  - New `dotstate upgrade` CLI command with interactive options
  - Configurable check interval and ability to disable update checks
  - Multiple update methods: install script, cargo, or homebrew
- **Theme System**: Comprehensive theme support for light and dark terminal backgrounds
  - Automatic theme detection and adaptation
  - Light and dark themes with consistent color palette
  - Syntax highlighting themes automatically match UI theme (light/dark)
  - All UI elements (headers, footers, borders, text, lists) use theme colors
  - Configurable via `theme` setting in config file (`"dark"` or `"light"`)
  - `--no-colors` CLI flag to disable colors entirely
  - `theme = "nocolor"` to disable all UI colors (same as `NO_COLOR=1`)
- Custom commit message support for `dotstate sync -m "message"`
- Automatic commit message generation from changed files (when no `-m` flag is provided)
- Unified commit logic for both CLI and TUI

### Changed

- Renamed "Setup GitHub Repository" to "Setup git repository" in main menu
- Updated menu explanation to describe both setup options (GitHub vs Local)
- Sync operations now work without token in Local mode
- CLI commands updated to support Local mode
- Improved popup sizing for custom packages
- Enhanced package checking UX (removed auto-check on page load)
- Better error messages and user feedback
- Commit messages are now automatically generated from changed files instead of generic "Update dotfiles"
- Made existence check field optional for custom packages (if empty, uses standard binary name check)
- **UI Color System**: All hardcoded colors replaced with theme-based system
  - Consistent color usage across all components
  - Better visibility in both light and dark terminals
  - All borders, headers, footers, and text now respect theme settings

### Fixed

- Fixed git clone failures caused by `.gitconfig` URL rewrites (e.g., `url."git@github.com:".insteadOf = "https://github.com/"`)
  - Token is now embedded directly in the URL to bypass gitconfig rewrites
  - Improved error messages to show underlying git2 errors with troubleshooting tips
  - Handle existing repositories more gracefully (reuse instead of failing)
- Fixed `dotstate logs` command showing incomplete path (now includes `dotstate.log` filename)

## [0.1.3] - 2025-12-23

### Added

- cargo publish workflow
- updated website instructions

## [0.1.2] - 2025-12-23

### Added

- homebrew tap

## [0.1.1] - 2025-12-23

### Added

- Syntax Highlighting for file previews
- Added preview to sync changes page
- added website

## [0.1.0] - 2025-01-22

### Added

- Initial release
- TUI interface for managing dotfiles
- GitHub sync functionality
- Profile management (multiple profiles support)
- Automatic symlink management
- Backup system before file operations
- CLI commands for automation
- File browser for custom file selection
- Package manager integration
- Real-time installation progress
- Mouse support in TUI

### Security

- No shell injection vulnerabilities
- Safe path validation
- Git repository detection to prevent nested repos
