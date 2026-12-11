//! E2E-testing-only marker command.

use specta::specta;

/// Report whether manual onboarding should be bypassed.
///
/// True only for `--features e2e-testing` builds launched with
/// `SKILLDECK_BYPASS_ONBOARDING` set (the demo-recording harness in
/// `scripts/demo-reset.mjs`). Plain E2E test builds must NOT bypass:
/// the onboarding specs assert the wizard is shown and completable.
#[specta]
#[tauri::command]
pub async fn is_e2e_testing() -> bool {
    cfg!(feature = "e2e-testing") && std::env::var_os("SKILLDECK_BYPASS_ONBOARDING").is_some()
}
