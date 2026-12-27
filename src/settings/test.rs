use super::*;

fn temp_file(name: &str) -> PathBuf {
    std::env::temp_dir().join(format!("pi-sim-settings-{}-{name}", std::process::id()))
}

#[test]
fn missing_file_gives_defaults() {
    let settings = Settings::load(&temp_file("missing.json")).unwrap();
    assert_eq!(settings, Settings::default());
}

#[test]
fn saved_settings_load_back() {
    let path = temp_file("roundtrip.json");
    let settings = Settings {
        output_folder: Some(PathBuf::from("pins")),
    };
    settings.save(&path).unwrap();
    assert_eq!(Settings::load(&path).unwrap(), settings);
    std::fs::remove_file(&path).unwrap();
}

#[test]
fn broken_file_is_an_error() {
    let path = temp_file("broken.json");
    std::fs::write(&path, "not json").unwrap();
    assert!(Settings::load(&path).is_err());
    std::fs::remove_file(&path).unwrap();
}
