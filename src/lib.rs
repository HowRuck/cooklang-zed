//! Cooklang language support for the Zed editor.
//!
//! This extension provides syntax highlighting, diagnostics, and completions
//! for [Cooklang](https://cooklang.org) recipe files (`.cook`).
//!
//! The `cook` CLI (language server) is always downloaded from GitHub releases.
//! The official [`@cookmd/mcp`](https://github.com/cook-md/cook-mcp) server
//! provides MCP tools for Zed's AI agent, installed via Zed's managed npm.

use std::fs;
use zed_extension_api::{self as zed, ContextServerId, LanguageServerId, Result};

/// Configuration for downloading a binary from GitHub releases.
struct BinarySpec {
    /// GitHub repository in "owner/repo" format.
    repo: &'static str,
    /// Prefix for the cache directory (e.g. "cookcli" -> "cookcli-1.2.3/").
    cache_prefix: &'static str,
    /// Name of the binary inside the archive (e.g. "cook").
    binary_name: &'static str,
    /// Builds the asset name for a given version, platform, and architecture.
    asset_name: fn(&str, zed::Os, zed::Architecture) -> Result<String>,
}

/// Returns the asset name for the `cook` CLI binary.
fn cook_asset_name(version: &str, platform: zed::Os, arch: zed::Architecture) -> Result<String> {
    match (platform, arch) {
        (zed::Os::Mac, zed::Architecture::Aarch64) => {
            Ok(format!("cook-{version}-macos-aarch64.tar.gz"))
        }
        (zed::Os::Mac, zed::Architecture::X8664) => {
            Ok(format!("cook-{version}-macos-x86_64.tar.gz"))
        }
        (zed::Os::Linux, zed::Architecture::X8664) => {
            Ok(format!("cook-{version}-linux-x86_64-musl.tar.gz"))
        }
        (zed::Os::Linux, zed::Architecture::Aarch64) => {
            Ok(format!("cook-{version}-linux-aarch64-musl.tar.gz"))
        }
        (zed::Os::Linux, zed::Architecture::X86) => {
            Ok(format!("cook-{version}-linux-i686-musl.tar.gz"))
        }
        (zed::Os::Windows, zed::Architecture::X8664) => {
            Ok(format!("cook-{version}-windows-x86_64.zip"))
        }
        (zed::Os::Windows, zed::Architecture::Aarch64) => {
            Ok(format!("cook-{version}-windows-aarch64.zip"))
        }
        (zed::Os::Windows, zed::Architecture::X86) => {
            Ok(format!("cook-{version}-windows-i686.zip"))
        }
        (zed::Os::Mac, zed::Architecture::X86) => {
            Err("cookcli does not publish 32-bit macOS builds".into())
        }
    }
}

/// Specification for the `cook` CLI binary.
const COOK_SPEC: BinarySpec = BinarySpec {
    repo: "cooklang/cookcli",
    cache_prefix: "cookcli",
    binary_name: "cook",
    asset_name: cook_asset_name,
};

/// npm package name for the official Cook MCP server.
const COOKMD_PACKAGE: &str = "@cookmd/mcp";
/// Path to the server entry point within the npm package.
const COOKMD_SERVER_PATH: &str = "node_modules/@cookmd/mcp/bin/cook-mcp.js";

/// Downloads a binary from GitHub releases, caching by version.
///
/// Always fetches the latest release. Returns the cached path if the
/// version matches; otherwise downloads and removes old versions.
///
/// # Errors
///
/// Returns an error if the release cannot be fetched, no matching asset
/// exists, or the download fails.
fn download_binary(spec: &BinarySpec) -> Result<String> {
    let release = zed::latest_github_release(
        spec.repo,
        zed::GithubReleaseOptions {
            require_assets: true,
            pre_release: false,
        },
    )?;

    // release.version is the raw tag name (e.g. "v0.45.0"); asset names
    // use the version without the "v" prefix.
    let version = release.version.trim_start_matches('v');
    let (platform, arch) = zed::current_platform();

    let asset_name = (spec.asset_name)(version, platform, arch)?;

    let asset = release
        .assets
        .iter()
        .find(|asset| asset.name == asset_name)
        .ok_or_else(|| {
            format!(
                "no asset found matching {asset_name:?} in {}/releases; available: {:?}",
                spec.repo,
                release.assets.iter().map(|a| &a.name).collect::<Vec<_>>()
            )
        })?;

    let version_dir = format!("{}-{version}", spec.cache_prefix);
    let binary_path = match platform {
        zed::Os::Windows => format!("{version_dir}/{}.exe", spec.binary_name),
        _ => format!("{version_dir}/{}", spec.binary_name),
    };

    // Only download if this exact version is not already cached
    if !fs::metadata(&binary_path).is_ok_and(|stat| stat.is_file()) {
        fs::create_dir_all(&version_dir)
            .map_err(|err| format!("failed to create directory '{version_dir}': {err}"))?;

        zed::download_file(
            &asset.download_url,
            &version_dir,
            match platform {
                zed::Os::Windows => zed::DownloadedFileType::Zip,
                _ => zed::DownloadedFileType::GzipTar,
            },
        )
        .map_err(|e| format!("failed to download {}: {e}", spec.binary_name))?;

        zed::make_file_executable(&binary_path)?;

        // Clean up old versions, keeping only the current one.
        // INTENTIONAL: best-effort cleanup - a stale directory that cannot be
        // removed does not affect the freshly installed binary.
        let prefix = format!("{}-", spec.cache_prefix);
        let entries =
            fs::read_dir(".").map_err(|e| format!("failed to list working directory: {e}"))?;
        for entry in entries {
            let entry = entry.map_err(|e| format!("failed to load directory entry: {e}"))?;
            let name = entry.file_name();
            let name_str = name.to_str().unwrap_or_default();
            if name_str.starts_with(&prefix) && name_str != version_dir {
                fs::remove_dir_all(entry.path()).ok();
            }
        }
    }

    Ok(binary_path)
}

/// Zed extension implementation for Cooklang language support.
struct CooklangExtension {
    cached_mcp_path: Option<String>,
}

impl CooklangExtension {
    /// Returns the `cook` binary path, downloading the latest release.
    fn language_server_binary_path(
        &mut self,
        language_server_id: &LanguageServerId,
        _worktree: &zed::Worktree,
    ) -> Result<String> {
        zed::set_language_server_installation_status(
            language_server_id,
            &zed::LanguageServerInstallationStatus::CheckingForUpdate,
        );

        let path = download_binary(&COOK_SPEC)?;

        zed::set_language_server_installation_status(
            language_server_id,
            &zed::LanguageServerInstallationStatus::None,
        );

        Ok(path)
    }

    /// Ensures `@cookmd/mcp` is installed, returns its entry point path.
    ///
    /// Uses Zed's managed Node.js and npm; no system Node.js required.
    fn cookmd_server_path(&mut self) -> Result<String> {
        let server_exists = fs::metadata(COOKMD_SERVER_PATH).is_ok_and(|s| s.is_file());

        if self.cached_mcp_path.is_some() && server_exists {
            return Ok(COOKMD_SERVER_PATH.to_string());
        }

        let version = zed::npm_package_latest_version(COOKMD_PACKAGE)?;
        let installed = zed::npm_package_installed_version(COOKMD_PACKAGE)?;

        if !server_exists || installed.as_ref() != Some(&version) {
            zed::npm_install_package(COOKMD_PACKAGE, &version)
                .map_err(|e| format!("failed to install {COOKMD_PACKAGE}@{version}: {e}"))?;

            if !fs::metadata(COOKMD_SERVER_PATH).is_ok_and(|s| s.is_file()) {
                return Err(format!(
                    "installed package '{COOKMD_PACKAGE}' did not contain expected path '{COOKMD_SERVER_PATH}'"
                ));
            }
        }

        let path = COOKMD_SERVER_PATH.to_string();
        self.cached_mcp_path = Some(path.clone());
        Ok(path)
    }
}

impl zed::Extension for CooklangExtension {
    fn new() -> Self {
        Self {
            cached_mcp_path: None,
        }
    }

    fn language_server_command(
        &mut self,
        language_server_id: &LanguageServerId,
        worktree: &zed::Worktree,
    ) -> Result<zed::Command> {
        let binary_path = self.language_server_binary_path(language_server_id, worktree)?;

        Ok(zed::Command {
            command: binary_path,
            args: vec!["lsp".to_string()],
            env: Default::default(),
        })
    }

    fn context_server_command(
        &mut self,
        context_server_id: &ContextServerId,
        _project: &zed::Project,
    ) -> Result<zed::Command> {
        match context_server_id.as_ref() {
            "cookmd-mcp" => {
                let server_path = self.cookmd_server_path()?;
                let node = zed::node_binary_path()?;
                let abs_path = std::env::current_dir()
                    .map_err(|e| format!("failed to get current dir: {e}"))?
                    .join(&server_path)
                    .to_string_lossy()
                    .to_string();
                Ok(zed::Command {
                    command: node,
                    args: vec![abs_path],
                    env: Default::default(),
                })
            }
            _ => Err(format!("unknown context server: {context_server_id}")),
        }
    }
}

zed::register_extension!(CooklangExtension);
