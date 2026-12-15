//! iOS AUv3 extension and containing app built from one Rust static library.

use crate::util::AUv2Id;
use anyhow::{Context, Result, ensure};
use std::path::{Path, PathBuf};
use std::process::Command;

/// Apple SDK and matching ARM64 Rust target for an iOS build.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IosTarget {
    /// Physical iPhone or iPad.
    Device,
    /// Simulator running on Apple Silicon.
    Simulator,
}

impl IosTarget {
    /// Rust cross-compilation target supplying the static CLAP entry.
    pub fn triple(self) -> &'static str {
        match self {
            Self::Device => "aarch64-apple-ios",
            Self::Simulator => "aarch64-apple-ios-sim",
        }
    }

    /// Xcode SDK and product directory suffix.
    pub fn sdk(self) -> &'static str {
        match self {
            Self::Device => "iphoneos",
            Self::Simulator => "iphonesimulator",
        }
    }
}

/// Single-plugin AUv3 project configuration.
pub struct Auv3Options<'a> {
    /// Display name shared by the standalone app and its extension.
    pub name: &'a str,
    /// App bundle identifier. The extension adds `.auv3`.
    pub app_id: &'a str,
    /// Numeric dotted version shared by both bundles.
    pub version: &'a str,
    /// Vendor displayed by Audio Unit hosts.
    pub vendor: &'a str,
    /// Audio Unit component identity in type:subtype:manufacturer order.
    pub component: &'a str,
    /// SDK corresponding to the Rust static library.
    pub target: IosTarget,
    /// Minimum OS version used by Cargo and Xcode.
    pub deployment_target: &'a str,
    /// Signing team for development builds on a physical device.
    pub team: Option<&'a str>,
    /// Directory of factory presets copied into both bundles, if present.
    pub presets: &'a Path,
    /// Optional .xcassets catalog providing the primary AppIcon for both bundles.
    pub icon_asset_catalog: Option<&'a Path>,
    /// Use the Xcode debug configuration.
    pub debug: bool,
}

impl Auv3Options<'_> {
    /// Generates a reusable Xcode project and builds its app, including the AUv3.
    /// Without a team the device build is an unsigned compile check.
    pub fn build(&self, archive: &Path, build_dir: &Path) -> Result<PathBuf> {
        self.build_with_profile(archive, build_dir, None)
    }

    /// Optionally pin both device targets to a shared provisioning profile in Xcode.
    pub fn build_with_profile(
        &self,
        archive: &Path,
        build_dir: &Path,
        profile_uuid: Option<&str>,
    ) -> Result<PathBuf> {
        // Clear a cached selection when rebuilding with automatic signing.
        let profile =
            profile_uuid.filter(|_| self.target == IosTarget::Device && self.team.is_some());
        let config = if self.debug { "Debug" } else { "Release" };
        let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("auv3");
        let wrapper = std::env::var_os("CLAP_WRAPPER_CPP_DIR")
            .map(PathBuf::from)
            .unwrap_or_else(|| source.join("../../external/clap-wrapper"));
        // Pass an empty path to clear CMake's cached catalog when the plugin has none.
        let catalog = self
            .icon_asset_catalog
            .map(Path::canonicalize)
            .transpose()?
            .unwrap_or_default();
        let au: AUv2Id = self.component.parse()?;
        let mut configure = Command::new("cmake");
        configure
            .args(["-G", "Xcode", "-S"])
            .arg(&source)
            .arg("-B")
            .arg(build_dir);
        for (key, value) in [
            ("CMAKE_SYSTEM_NAME", "iOS"),
            ("CMAKE_OSX_ARCHITECTURES", "arm64"),
            ("CMAKE_OSX_SYSROOT", self.target.sdk()),
            ("CMAKE_OSX_DEPLOYMENT_TARGET", self.deployment_target),
            ("IOS_PROVISIONING_PROFILE", profile.unwrap_or_default()),
            (
                "CMAKE_XCODE_ATTRIBUTE_DEVELOPMENT_TEAM",
                self.team.unwrap_or_default(),
            ),
            ("PLUGIN_NAME", self.name),
            ("APP_ID", self.app_id),
            ("PLUGIN_VERSION", self.version),
            ("VENDOR", self.vendor),
            ("AU_TYPE", std::str::from_utf8(&au.type_)?),
            ("AU_SUBTYPE", std::str::from_utf8(&au.subtype)?),
            ("AU_MANUFACTURER", std::str::from_utf8(&au.manufacturer)?),
        ] {
            configure.arg(format!("-D{key}={value}"));
        }
        // Cache absolute paths so Xcode can regenerate outside Cargo's environment.
        configure
            .arg(format!(
                "-DWRAPPER_DIR={}",
                wrapper.canonicalize()?.display()
            ))
            .arg(format!(
                "-DCLAP_ARCHIVE={}",
                archive.canonicalize()?.display()
            ))
            .arg(format!("-DPRESETS_DIR={}", self.presets.display()))
            .arg(format!("-DICON_ASSET_CATALOG={}", catalog.display()));
        run(&mut configure)?;

        let app = build_dir
            .join(format!("{config}-{}", self.target.sdk()))
            .join(format!("{}.app", self.name));
        let mut build = Command::new("cmake");
        build
            .arg("--build")
            .arg(build_dir)
            .args(["--config", config, "--target", "Standalone"]);
        // Xcode leaves compiled assets and loose icon PNGs behind when a catalog is removed.
        if self.icon_asset_catalog.is_none() && app.join("Assets.car").is_file() {
            build.arg("--clean-first");
        }
        build.args(["--", "-quiet"]);
        // Only this command skips signing. The generated project retains automatic signing.
        if self.target == IosTarget::Device && self.team.is_none() {
            build.arg("CODE_SIGNING_ALLOWED=NO");
        }
        run(&mut build)?;

        let extension = app.join("PlugIns").join(format!("{}.appex", self.name));
        ensure!(
            extension.join(self.name).is_file(),
            "missing AUv3 extension at {}",
            extension.display()
        );
        Ok(app)
    }
}

/// Stops on the first failed project configuration or build.
fn run(command: &mut Command) -> Result<()> {
    let status = command
        .status()
        .with_context(|| format!("could not run {command:?}"))?;
    ensure!(status.success(), "{command:?} exited with {status}");
    Ok(())
}
