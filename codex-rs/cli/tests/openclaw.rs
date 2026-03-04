use anyhow::Result;
use predicates::prelude::PredicateBooleanExt;
use predicates::str::contains;

#[test]
fn openclaw_install_dry_run_uses_npm_by_default() -> Result<()> {
    assert_cmd::Command::new(codex_utils_cargo_bin::cargo_bin("codex")?)
        .args(["openclaw", "install", "--dry-run"])
        .assert()
        .success()
        .stdout(
            contains("Dry run: would run `npm install -g openclaw@latest`.").and(contains(
                "Next step: run `openclaw onboard --install-daemon`.",
            )),
        );

    Ok(())
}

#[test]
fn openclaw_install_dry_run_supports_pnpm() -> Result<()> {
    assert_cmd::Command::new(codex_utils_cargo_bin::cargo_bin("codex")?)
        .args(["openclaw", "install", "--manager", "pnpm", "--dry-run"])
        .assert()
        .success()
        .stdout(
            contains("Dry run: would run `pnpm add -g openclaw@latest`.").and(contains(
                "Next step: run `openclaw onboard --install-daemon`.",
            )),
        );

    Ok(())
}
