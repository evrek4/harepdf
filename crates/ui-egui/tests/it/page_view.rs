//! The app window at desktop size shows a document's pages: a debug-build assert on the first
//! frame is invisible to a component trial, so the whole app runs here.

use egui_kittest::Harness;

#[test]
fn a_document_tab_shows_its_pages_for_a_few_frames() {
    let mut h = Harness::builder().with_size(egui::vec2(1400.0, 900.0)).build_eframe(|cc| {
        crate::support::install_runtime(&cc.egui_ctx);
        {
            let mut app = crate::control::new_app();
            app.set_option(&egui::Context::default(), "language", "en").unwrap();
            app.open_bytes(&egui::Context::default(), "pages.pdf", None, crate::support::fixtures::pdf_pages(2)).unwrap();
            app
        }
    });
    crate::support::settle(&mut h);
    h.run_steps(5);
    assert!(!h.state().views[0].visible_page_rects().is_empty(), "the pages are placed on screen");
}

#[test]
fn scrolling_down_multi_page_document_in_dark_page_mode_produces_no_errors() {
    let mut h = Harness::builder().with_size(egui::vec2(1400.0, 900.0)).build_eframe(|cc| {
        crate::support::install_runtime(&cc.egui_ctx);
        let mut app = crate::control::new_app();
        app.set_option(&egui::Context::default(), "language", "en").unwrap();
        app.open_bytes(&egui::Context::default(), "scroll.pdf", None, crate::support::fixtures::pdf_pages(6)).unwrap();
        app
    });
    crate::support::settle(&mut h);
    assert!(h.state_mut().execute(&egui::Context::default(), "view.page_dark_mode"));
    assert!(h.state().reading_colors.params.is_some_and(|p| p.invert));
    for _ in 0..8 {
        h.key_press(egui::Key::PageDown);
        h.run_steps(3);
    }
    crate::support::settle(&mut h);
    assert!(h.state().views[0].page_errors().is_empty(), "scrolling down must not produce page errors");
}
