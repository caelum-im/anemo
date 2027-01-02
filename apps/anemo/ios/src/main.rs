// SPDX-License-Identifier: AGPL-3.0-or-later
// Additional permission under AGPLv3 section 7: see LICENSE-EXCEPTION.md.

//! Anemo for iOS.

#[cfg(target_os = "ios")]
fn main() -> anyhow::Result<()> {
    caelum_core::start_app(&caelum_core::ANEMO, caelum_matrix::BACKEND);
    caelum_core::set_licenses(include_str!("../../licenses.json"));
    caelum_ios::main()
}

#[cfg(not(target_os = "ios"))]
fn main() {
    eprintln!("This is Anemo for iOS: see scripts/build-ios.sh.");
}
