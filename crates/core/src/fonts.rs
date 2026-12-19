//! The font families installed in Windows.
pub fn families() -> Vec<String> {
    let mut db = fontdb::Database::new();
    db.load_system_fonts();
    let mut names: Vec<String> = db.faces().filter_map(|f| f.families.first().map(|(name, _)| name.clone())).filter(|n| !n.starts_with('@')).collect();
    names.sort_by_key(|n| n.to_lowercase());
    names.dedup();
    names
}
