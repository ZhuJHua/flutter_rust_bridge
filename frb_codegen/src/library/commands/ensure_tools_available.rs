use crate::utils::dart_repository::dart_repo::{DartDependencyMode, DartRepository};
use anyhow::bail;
use cargo_metadata::VersionReq;
use lazy_static::lazy_static;
use std::path::Path;

lazy_static! {
    /// The lower bound is what `flutter create` pins for its `package_ffi`/`plugin_ffi`
    /// templates. The upper bound matches the pubspecs that we generate, since a new ffigen
    /// major may again change its output in a way that we have to handle explicitly.
    pub(crate) static ref FFIGEN_REQUIREMENT: VersionReq = VersionReq::parse(">=20.1.1, <22.0.0").unwrap();
}

pub fn ensure_tools_available(
    dart_root: &Path,
    enable_deps_check: bool,
    needs_ffigen: bool,
) -> anyhow::Result<()> {
    let repo = DartRepository::from_path(dart_root)?;
    if !repo.toolchain_available() {
        // This will stop the whole generator and tell the users, so we do not care about testing it
        // frb-coverage:ignore-start
        bail!("Dart/Flutter toolchain not available");
        // frb-coverage:ignore-end
    }

    if enable_deps_check && needs_ffigen {
        repo.has_specified_and_installed("ffigen", DartDependencyMode::Dev, &FFIGEN_REQUIREMENT)?;
        // This empty bracket ("}") is weirdly not covered, while lines above and below it are
        // frb-coverage:ignore-start
    }
    // frb-coverage:ignore-end

    Ok(())
}
