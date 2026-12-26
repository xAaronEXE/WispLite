use std::process::Command;

const SHELL: &str = env!("CARGO_BIN_EXE_wisplite");

fn assert_windows_gui(path: &str) {
    let bytes = std::fs::read(path).unwrap();
    let pe = u32::from_le_bytes(bytes[0x3c..0x40].try_into().unwrap()) as usize;
    assert_eq!(&bytes[pe..pe + 4], b"PE\0\0");
    // The subsystem is at offset 68 in both PE32 and PE32+ optional headers.
    let subsystem = pe + 24 + 68;
    assert_eq!(u16::from_le_bytes(bytes[subsystem..subsystem + 2].try_into().unwrap()), 2, "{path}");
}

#[test]
fn gui_entry_points_do_not_require_a_console() {
    assert_windows_gui(SHELL);
}

#[test]
fn version_still_works_with_redirected_output() {
    let output = Command::new(SHELL).arg("--version").output().unwrap();
    assert!(output.status.success());
    assert_eq!(String::from_utf8(output.stdout).unwrap().trim(), format!("{} {}", smooth_core::APP, env!("CARGO_PKG_VERSION")));
}

#[test]
fn invalid_recovery_arguments_are_rejected() {
    for args in [&["--watch", "0"][..], &["--watch", "invalid"], &["--guard"]] {
        let output = Command::new(SHELL).args(args).output().unwrap();
        assert_eq!(output.status.code(), Some(2), "{args:?}");
    }
}
