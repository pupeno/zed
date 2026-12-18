#[test]
fn separate_user_data() {
    assert!(paths::config_dir().ends_with(if cfg!(windows) { "ZedP" } else { "zedp" }));
    let directory = if cfg!(any(windows, target_os = "macos")) {
        "ZedP"
    } else {
        "zedp"
    };
    assert!(paths::data_dir().ends_with(directory));
    assert!(paths::database_dir().starts_with(paths::data_dir()));
}
