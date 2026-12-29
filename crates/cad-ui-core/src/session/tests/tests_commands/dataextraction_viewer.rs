
#[test]
fn dataextraction_is_viewer_legal() {
    let dir = temp_dir("viewer");
    let path = dir.join("extract.csv");
    let session = session_with_database(wide_database(), Rc::new(NativeFiles));
    session
        .core
        .controller
        .borrow_mut()
        .session
        .switch_mode(cad_app::AppMode::Viewer)
        .expect("switch to Viewer");
    session
        .command(&format!("DATAEXTRACTION {}", path.display()))
        .expect("a read-only export is Viewer-legal");
    assert!(path.exists(), "the Viewer export wrote the file");
}
