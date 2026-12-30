use super::*;
use std::path::Path;

#[test]
fn embedded_catalog_loads() {
    let harnesses = load().expect("embedded catalog present");
    assert_eq!(harnesses.len(), 25);
}

#[test]
fn precompiled_catalog_matches_disk_catalog() {
    let embedded = load().expect("embedded catalog loads");
    let disk = super::super::loader::load(Path::new("harnesses")).expect("disk catalog loads");
    assert_eq!(embedded.len(), disk.len());
    for (emb, dsk) in embedded.iter().zip(disk.iter()) {
        assert_eq!(emb.name, dsk.name);
        assert_eq!(emb.display, dsk.display);
        assert_eq!(emb.description, dsk.description);
        assert_eq!(emb.binary, dsk.binary);
        assert_eq!(emb.env_mode, dsk.env_mode);
        assert_eq!(emb.env, dsk.env);
        assert_eq!(emb.sunset, dsk.sunset);
        assert_eq!(emb.capabilities, dsk.capabilities);
    }
}
