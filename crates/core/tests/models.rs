use autocaption_core::models::check;

#[test]
fn a_missing_incomplete_or_damaged_models_folder_is_explained() {
    let d = tempfile::tempdir().unwrap();
    let models = d.path().join("models");
    assert!(check(&models).unwrap_err().message.contains("missing"));
    std::fs::create_dir_all(models.join("large-v3")).unwrap();
    assert!(check(&models).unwrap_err().message.contains("incomplete"), "no list of files");
    std::fs::write(models.join("manifest.json"), r#"{"large-v3/model.bin": 5}"#).unwrap();
    assert!(check(&models).unwrap_err().message.contains("incomplete"));
    std::fs::write(models.join("large-v3/model.bin"), b"123").unwrap();
    assert!(check(&models).unwrap_err().message.contains("damaged"));
    std::fs::write(models.join("large-v3/model.bin"), b"12345").unwrap();
    check(&models).unwrap();
}
