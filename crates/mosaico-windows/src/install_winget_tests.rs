use mosaico_core::Error;

use super::*;

// #350
#[test]
fn a_version_is_upgraded_to_with_winget_pausing_only_on_failure() {
    // Act
    let line = upgrade_command("0.15.2", false).unwrap();

    // Assert
    assert_eq!(
        line,
        "winget upgrade --id jmelosegui.mosaico --exact --source winget --version 0.15.2 \
         --accept-source-agreements --accept-package-agreements || pause"
    );
}

#[test]
fn the_installed_version_is_installed_again_with_winget_writing_every_file() {
    // Act
    let line = upgrade_command("0.15.2", true).unwrap();

    // Assert
    assert_eq!(
        line,
        "winget install --id jmelosegui.mosaico --exact --source winget --version 0.15.2 \
         --force --custom \"REINSTALL=ALL REINSTALLMODE=vamus\" \
         --accept-source-agreements --accept-package-agreements || pause"
    );
}

#[test]
fn text_that_is_not_a_version_never_reaches_the_command_line() {
    // Act / Assert
    for bad in ["1.0 & calc", "", "1.0\"", "v1.0.0", "1.0|calc", "1.0\n2"] {
        let error = upgrade_command(bad, false).unwrap_err();
        assert!(
            matches!(error, Error::Platform { .. }),
            "{bad:?}: {error:?}"
        );
    }
}
