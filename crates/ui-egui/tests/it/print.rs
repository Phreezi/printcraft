//! The Print dialog in the real shell (egui_kittest): settings, preview sheets, Save as PDF.

use egui::{Pos2, Rect, pos2, vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use pdfcraft_engine::print::{self, A4, Orientation, SizeMode};
use pdfcraft_ui_egui::print_ui::{
    PAPER_CHOICES, PickDrag, area_label, decimal_comma, drag_window, move_window, pick_note, poster_preview, poster_run, printable_aspect,
    scale_label, sheet_label, window_fit_percent, window_landscape,
};
use pdfcraft_ui_egui::settings::PdfCraftSettings;
use pdfcraft_ui_egui::{PdfCraftApp, PrintArea, PrintDraft, PrintHandling};

use std::cell::RefCell;
use std::path::Path;
use std::sync::Arc;

use craft::host::{Picked, ScriptedFiles};

use crate::support::AppHarness;

thread_local! {
    /// The pickers and files of this test's app (each test runs on its own thread).
    static FILES: RefCell<Arc<ScriptedFiles>> = RefCell::new(Arc::new(ScriptedFiles::new()));
}

/// Save as PDF's file picker answers `out` next.
fn save_to(out: &Path) {
    FILES.with(|f| f.borrow().queue(Picked::Paths(vec![out.to_path_buf()])));
}

/// What was written at `out`, if anything.
fn written(out: &Path) -> Option<Vec<u8>> {
    FILES.with(|f| f.borrow().file(out))
}

/// The app of [`harness`], its pickers answering from this test's files.
fn app() -> PdfCraftApp {
    crate::control::app_with_files(FILES.with(|f| f.borrow().clone()))
}

/// Print settings saved under PeDeeFe's key (`{"print": …}` JSON, as the dialog keeps them).
fn print_settings(json: &str) -> PdfCraftSettings {
    let mut s = PdfCraftSettings::default();
    let v: serde_json::Value = serde_json::from_str(json).unwrap();
    s.print.pedeefe = Some(v["print"].to_string());
    s
}

/// The Print dialog's control labelled `label`, not the window's menu item or the page box of the
/// same name.
fn dialog_button<'a>(h: &'a Harness<'static, PdfCraftApp>, label: &'a str) -> egui_kittest::Node<'a> {
    use egui::accesskit::Role;
    h.get_by(|n| n.label().as_deref() == Some(label) && !matches!(n.role(), Role::MenuItem | Role::TextInput | Role::Group))
}

fn harness() -> Harness<'static, PdfCraftApp> {
    let mut h = Harness::builder().with_size(egui::vec2(1400.0, 900.0)).build_eframe(|cc| {
        crate::support::install_runtime(&cc.egui_ctx);
        let mut app = app();
        app.set_option(&egui::Context::default(), "language", "en").unwrap();
        app.open_bytes(&egui::Context::default(), "form.pdf", None, include_bytes!("../data/form.pdf").to_vec()).unwrap();
        app
    });
    h.run_steps(4);
    h
}

#[test]
fn current_print_page_saves_the_viewed_page_when_labels_restart() {
    // Five distinct painted pages, labelled i, ii, iii, 1, 2.
    let mut objects = vec![
        "<< /Type /Catalog /Pages 2 0 R /PageLabels << /Nums [0 << /S /r >> 3 << /S /D /St 1 >>] >> >>".to_owned(),
        "<< /Type /Pages /Kids [3 0 R 5 0 R 7 0 R 9 0 R 11 0 R] /Count 5 /MediaBox [0 0 200 300] >>".to_owned(),
    ];
    for (i, color) in ["1 0 0", "0 1 0", "0 0 1", "1 1 0", "1 0 1"].iter().enumerate() {
        objects.push(format!("<< /Type /Page /Parent 2 0 R /Resources << >> /Contents {} 0 R >>", 4 + i * 2));
        let content = format!("{color} rg 0 0 200 300 re f");
        objects.push(format!("<< /Length {} >>\nstream\n{content}\nendstream", content.len()));
    }
    let mut bytes = b"%PDF-1.7\n".to_vec();
    let mut offsets = Vec::new();
    for (i, object) in objects.iter().enumerate() {
        offsets.push(bytes.len());
        bytes.extend_from_slice(format!("{} 0 obj\n{object}\nendobj\n", i + 1).as_bytes());
    }
    let xref = bytes.len();
    bytes.extend_from_slice(format!("xref\n0 {}\n0000000000 65535 f \n", objects.len() + 1).as_bytes());
    for offset in offsets {
        bytes.extend_from_slice(format!("{offset:010} 00000 n \n").as_bytes());
    }
    bytes.extend_from_slice(format!("trailer << /Size {} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n", objects.len() + 1).as_bytes());
    let mut h = Harness::builder().with_size(egui::vec2(1400.0, 900.0)).build_eframe(move |cc| {
        crate::support::install_runtime(&cc.egui_ctx);
        let mut app = app();
        app.set_option(&egui::Context::default(), "language", "en").unwrap();
        app.open_bytes(&egui::Context::default(), "labelled.pdf", None, bytes).unwrap();
        app
    });
    h.run_steps(4);
    let id = h.state().views[0].id;
    let labels: Vec<_> = h.state().session.get(id).unwrap().info.pages.iter().map(|p| p.label.as_str()).collect();
    assert_eq!(labels, ["i", "ii", "iii", "1", "2"]);
    for (current, expected) in [[255, 0, 0], [0, 255, 0]].into_iter().enumerate() {
        h.set_option("page", &(current + 1).to_string()).unwrap();
        h.run_steps(3);
        assert!(h.execute("print.dialog"));
        h.run_steps(3);
        dialog_button(&h, "Current page").click();
        h.run_steps(3);
        assert_eq!(h.state().print_draft.current_page, current);
        h.get_by_label("Sheet 1 of 1");
        let out = std::env::temp_dir().join(format!("pdfcraft-print-current-{}-{current}.pdf", std::process::id()));
        save_to(&out);
        h.state_mut().print_draft.printer = None;
        h.run_steps(1);
        h.get_by_label("Save as PDF").click();
        h.run_steps(3);
        assert!(!h.state().print_open);
        let saved = std::sync::Arc::new(written(&out).unwrap());
        let doc = pdfcraft_cos::Document::open(saved.clone()).unwrap();
        assert_eq!(pdfcraft_model::pages(&doc).len(), 1);
        let mut renderer = pdfcraft_render::PageRenderer::new(saved, Default::default());
        let shot = renderer.render(pdfcraft_render::RenderRequest { page: 0, scale: 1.0, ..Default::default() });
        assert!(shot.error.is_none(), "{:?}", shot.error);
        let center = ((shot.height / 2 * shot.width + shot.width / 2) * 4) as usize;
        assert_eq!(&shot.rgba[center..center + 3], &expected, "saved the wrong physical page for {current}");
    }
}

#[test]
fn print_dialog_lays_out_sheets_and_saves_a_pdf() {
    let mut h = harness();
    assert!(h.execute("print.dialog"));
    h.run_steps(3);
    assert!(h.state().print_open);
    // Each section is a titled panel.
    for title in ["Printer", "Pages to Print", "Page Sizing & Handling", "Orientation", "Comments & Forms"] {
        h.get_by_label(title);
    }
    h.get_by_label("Sheet 1 of 1");
    // Two copies of the one page, as a 2-up poster-free layout: Multiple.
    h.get_by_label("Multiple").click();
    h.run_steps(2);
    h.get_by_label("Sheet 1 of 1");
    // No printer on a test machine: Save as PDF.
    let out = std::env::temp_dir().join(format!("pdfcraft-print-test-{}.pdf", std::process::id()));
    save_to(&out);
    h.state_mut().print_draft.printer = None;
    // Chosen, so a printer list arriving late doesn't pick a real printer instead.
    h.state_mut().print_draft.printer_chosen = true;
    h.run_steps(1);
    h.get_by_label("Save as PDF").click();
    h.run_steps(3);
    assert!(!h.state().print_open);
    let bytes = written(&out).expect("saved");
    let doc = pdfcraft_cos::Document::open(std::sync::Arc::new(bytes)).unwrap();
    assert_eq!(pdfcraft_model::pages(&doc).len(), 1);
}

/// Pages picked beforehand are what the dialog offers to print (Acrobat's "Selected pages").
#[test]
fn print_dialog_prints_the_selected_pages() {
    use pdfcraft_ui_egui::PrintWhich;
    let mut h = harness();
    let bytes = h.state().session.create_blank(200.0, 300.0, 5).unwrap();
    h.state_mut().open_bytes(&egui::Context::default(), "five.pdf", None, bytes.as_ref().clone()).unwrap();
    h.run_steps(3);
    let tab = h.state().views.len() - 1;
    // Nothing picked: the whole document, and no "Selected pages" choice.
    assert!(h.execute("print.dialog"));
    h.run_steps(3);
    assert_eq!(h.state().print_draft.which, PrintWhich::All);
    assert!(h.query_by_label_contains("Selected pages").is_none());
    h.get_by_label("Sheet 1 of 5");
    h.state_mut().print_open = false;
    h.run_steps(2);
    // Pages 2 and 4 picked.
    h.state_mut().views[tab].select_pages(&[1, 3]);
    assert!(h.execute("print.dialog"));
    h.run_steps(3);
    assert_eq!(h.state().print_draft.which, PrintWhich::Selected);
    h.get_by_label("Selected pages (2)");
    h.get_by_label("Sheet 1 of 2");
    let out = std::env::temp_dir().join(format!("pdfcraft-print-selected-{}.pdf", std::process::id()));
    save_to(&out);
    h.state_mut().print_draft.printer = None;
    h.run_steps(1);
    h.get_by_label("Save as PDF").click();
    h.run_steps(3);
    assert!(!h.state().print_open);
    let saved = written(&out).expect("saved");
    let doc = pdfcraft_cos::Document::open(std::sync::Arc::new(saved)).unwrap();
    assert_eq!(pdfcraft_model::pages(&doc).len(), 2);
    // The selection gone, the remembered choice falls back to the whole document.
    h.state_mut().views[tab].select_pages(&[]);
    assert!(h.execute("print.dialog"));
    h.run_steps(3);
    assert_eq!(h.state().print_draft.which, PrintWhich::All);
    assert!(h.state().print_draft.selected.is_empty());
}

#[test]
fn invalid_ranges_are_explained_in_the_preview() {
    let mut h = harness();
    h.execute("print.dialog");
    h.run_steps(2);
    h.state_mut().print_draft.which = pdfcraft_ui_egui::PrintWhich::Range;
    h.state_mut().print_draft.range = "7".into();
    h.run_steps(2);
    h.get_by_label_contains("out of range");
}

#[test]
fn paper_is_a4_or_a3_and_a4_by_default() {
    assert_eq!(PAPER_CHOICES.map(|p| p.0), ["A4", "A3"]);
    let mut h = harness();
    h.execute("print.dialog");
    h.run_steps(3);
    h.get_by_label("A4");
    h.get_by_label("A3");
    assert!(h.query_by_label("US Letter").is_none(), "no other papers");
    let s = h.state().print_draft.settings(1, &[]).unwrap();
    assert_eq!(s.paper, pdfcraft_engine::print::A4);
    h.get_by_label("A3").click();
    h.run_steps(2);
    assert_eq!(h.state().print_draft.settings(1, &[]).unwrap().paper, pdfcraft_engine::print::A3);
}

#[test]
fn window_is_a_print_area_for_every_mode() {
    use pdfcraft_engine::print::Layout;
    let mut h = harness();
    h.execute("print.dialog");
    h.run_steps(3);
    // Four sizing modes, no Window tab: Window is the print area beside them, Full page first.
    for tab in ["Size", "Poster", "Multiple", "Booklet", "Full page", "Window"] {
        dialog_button(&h, tab);
    }
    assert_eq!(h.state().print_draft.area, PrintArea::FullPage);
    h.get_by_label_contains("Whole pages print");
    assert!(h.query_by_label("Select area…").is_none(), "no picker button for whole pages");
    // The tabs and the area choice share one row, the area on the right.
    let (size, window) = (h.get_by_label("Size").rect(), dialog_button(&h, "Window").rect());
    assert!((size.center().y - window.center().y).abs() < 1.0 && window.left() > h.get_by_label("Booklet").rect().right(), "{size:?} {window:?}");
    dialog_button(&h, "Window").click();
    h.run_steps(2);
    assert_eq!(h.state().print_draft.area, PrintArea::Window);
    assert_eq!(h.state().print_draft.handling, PrintHandling::Size, "the sizing mode stays");
    h.get_by_label_contains("No area yet");
    // The old Window-only output choice is gone (Size and Poster cover it), and so are "Whole
    // page" and the proportions check box (Shift while drawing).
    for gone in ["On one sheet", "As a poster", "Print the area:", "Whole page", "Keep the sheet"] {
        assert!(h.query_by_label_contains(gone).is_none(), "{gone}");
    }
    // An area (as the picker would leave it): Size prints it alone, Fit filling the sheet.
    h.state_mut().print_draft.region = Some([0.0, 0.0, 200.0, 141.0]);
    h.run_steps(2);
    h.get_by_label_contains("Area: 71 × 50 mm");
    let s = h.state().print_draft.settings(1, &[]).unwrap();
    assert_eq!(s.region, Some([0.0, 0.0, 200.0, 141.0]));
    assert!(matches!(s.layout, Layout::Size(SizeMode::Fit)));
    // Poster tiles the area over several sheets (a window over 3 sheets, say).
    h.get_by_label("Poster").click();
    h.run_steps(2);
    assert_eq!(h.state().print_draft.area, PrintArea::Window, "the area stays chosen across tabs");
    let s = h.state().print_draft.settings(1, &[]).unwrap();
    assert!(matches!(s.layout, Layout::Poster { .. }) && s.region.is_some());
    h.get_by_label_contains("Area: 71 × 50 mm");
    // Multiple and Booklet print each page's area too.
    for tab in ["Multiple", "Booklet"] {
        h.get_by_label(tab).click();
        h.run_steps(2);
        assert_eq!(h.state().print_draft.settings(1, &[]).unwrap().region, Some([0.0, 0.0, 200.0, 141.0]), "{tab}");
    }
    // Full page prints whole pages again, in every mode; the area is kept for later.
    h.get_by_label("Full page").click();
    h.run_steps(2);
    assert_eq!(h.state().print_draft.settings(1, &[]).unwrap().region, None);
    assert!(h.state().print_draft.region.is_some());
    // A window over several sheets: Poster at 500 % of the 71 × 50 mm area.
    let d = PrintDraft {
        handling: PrintHandling::Poster,
        area: PrintArea::Window,
        region: Some([0.0, 0.0, 200.0, 141.0]),
        poster_scale: 500.0,
        ..Default::default()
    };
    let sheets = print::layout(&[(300.0, 400.0)], &d.settings(1, &[]).unwrap()).unwrap();
    assert!(sheets.len() >= 2 && sheets.iter().all(|s| s.tile.is_some()), "{} sheets", sheets.len());
    for sheet in &sheets {
        let c = sheet.placed[0].clip;
        assert!(c[2] <= 200.0 + 1e-9 && c[3] <= 141.0 + 1e-9, "only the area prints: {c:?}");
    }
}

#[test]
fn the_picker_line_follows_the_sizing_mode() {
    let r = [0.0, 0.0, 200.0, 141.0];
    let mut d = PrintDraft { area: PrintArea::Window, region: Some(r), ..Default::default() };
    assert_eq!(pick_note(&d, r), "Area: 71 × 50 mm · prints at 421% on one sheet");
    d.size = SizeMode::Actual;
    assert_eq!(pick_note(&d, r), "Area: 71 × 50 mm · prints at 100% on one sheet");
    d.size = SizeMode::Shrink;
    assert_eq!(pick_note(&d, r), "Area: 71 × 50 mm · prints at 100% on one sheet");
    d.size = SizeMode::Custom(250.0);
    d.custom_scale = 250.0;
    assert_eq!(pick_note(&d, r), "Area: 71 × 50 mm · prints at 250% on one sheet");
    d.handling = PrintHandling::Poster;
    assert_eq!(pick_note(&d, r), "Area: 71 × 50 mm · prints as a poster at 200%");
    d.handling = PrintHandling::Booklet;
    assert_eq!(pick_note(&d, r), "Area: 71 × 50 mm");
}

#[test]
fn window_picker_draws_and_moves_the_area() {
    let mut h = harness();
    h.execute("print.dialog");
    h.run_steps(3);
    dialog_button(&h, "Window").click();
    h.run_steps(2);
    h.get_by_label("Select area…").click();
    h.run_steps(4);
    assert!(h.state().print_draft.picking);
    h.get_by_label("Select the area to print");
    assert!(h.query_by_label("Whole page").is_none());
    assert!(h.query_by_label_contains("Keep the sheet").is_none());
    h.get_by_label_contains("Hold Shift while dragging");
    // Simulate the gestures' results through the draft (pointer drags are covered by the
    // geometry tests below), then accept.
    h.state_mut().print_draft.region = Some([10.0, 10.0, 110.0, 80.0]);
    h.run_steps(2);
    h.get_by_label("Use this area").click();
    // The dialog narrows again and takes a frame or two to re-centre.
    h.run_steps(4);
    assert!(!h.state().print_draft.picking, "back to the settings");
    assert!(h.state().print_draft.region.is_some());
    // Cancel puts back the area from before.
    let before = h.state().print_draft.region;
    h.get_by_label("Select area…").click();
    h.run_steps(4);
    h.state_mut().print_draft.region = Some([0.0, 0.0, 50.0, 50.0]);
    h.state_mut().print_draft.pick.drag = Some(PickDrag::Draw { start: (0.0, 0.0) });
    h.run_steps(1);
    h.get_by_label("Cancel").click();
    h.run_steps(2);
    assert_eq!(h.state().print_draft.region, before);
    assert!(!h.state().print_draft.picking);
    // Escape leaves the picker the same way, and only the picker: the dialog stays open.
    h.run_steps(3);
    h.get_by_label("Select area…").click();
    h.run_steps(4);
    assert!(h.state().print_draft.picking);
    h.state_mut().print_draft.region = Some([0.0, 0.0, 60.0, 60.0]);
    h.run_steps(1);
    h.key_press(egui::Key::Escape);
    h.run_steps(3);
    assert!(!h.state().print_draft.picking, "Escape cancels the picker");
    assert_eq!(h.state().print_draft.region, before, "and puts the area back");
    assert!(h.state().print_open, "the Print dialog stays open");
    h.get_by_label("Select area…");
}

/// Drag in the harness from `from` to `to` (screen points), with the given modifiers held.
fn drag(h: &mut Harness<'static, PdfCraftApp>, from: Pos2, to: Pos2, modifiers: egui::Modifiers) {
    h.hover_at(from);
    h.run_steps(1);
    h.event(egui::Event::PointerButton { pos: from, button: egui::PointerButton::Primary, pressed: true, modifiers });
    h.run_steps(1);
    for k in 1..=4 {
        h.event(egui::Event::PointerMoved(from + (to - from) * (k as f32 / 4.0)));
        h.run_steps(1);
    }
    h.event(egui::Event::PointerButton { pos: to, button: egui::PointerButton::Primary, pressed: false, modifiers });
    h.run_steps(2);
}

fn near(a: [f64; 4], b: [f64; 4], tol: f64) -> bool {
    a.iter().zip(b).all(|(x, y)| (x - y).abs() <= tol)
}

#[test]
fn window_picker_shift_drag_keeps_the_sheet_shape() {
    let mut h = harness();
    h.execute("print.dialog");
    h.run_steps(3);
    dialog_button(&h, "Window").click();
    h.run_steps(2);
    h.get_by_label("Select area…").click();
    h.run_steps(4);
    assert!(h.state().print_draft.picking);
    // form.pdf is one 300 × 400 page, fitted into the canvas less 16 points a side.
    let rect = h.get_by_label("Print area").rect();
    let fit = ((rect.width() - 32.0) / 300.0).min((rect.height() - 32.0) / 400.0);
    let page = Rect::from_center_size(rect.center(), vec2(300.0 * fit, 400.0 * fit));
    let at = |x: f32, y: f32| pos2(page.left() + x * fit, page.top() + (400.0 - y) * fit);
    let tol = 1.5 / fit as f64 + 0.5;
    // A plain drag prints exactly the box drawn.
    drag(&mut h, at(50.0, 350.0), at(250.0, 250.0), egui::Modifiers::NONE);
    let r = h.state().print_draft.region.expect("an area");
    assert!(near(r, [50.0, 250.0, 250.0, 350.0], tol), "{r:?}");
    // With Shift: the sheet's proportions (a wide box: a landscape A4 sheet). (Drawn
    // afresh: a drag from the area's corner would resize it.)
    h.state_mut().print_draft.region = None;
    h.run_steps(1);
    h.event(egui::Event::ModifiersChanged(egui::Modifiers::SHIFT));
    drag(&mut h, at(50.0, 350.0), at(250.0, 250.0), egui::Modifiers::SHIFT);
    h.event(egui::Event::ModifiersChanged(egui::Modifiers::NONE));
    h.run_steps(1);
    let r = h.state().print_draft.region.expect("an area");
    let aspect = printable_aspect(A4, true);
    assert!((((r[2] - r[0]) / (r[3] - r[1])) - aspect).abs() < 0.01, "{r:?}: {} vs {aspect}", (r[2] - r[0]) / (r[3] - r[1]));
    assert!(near(r, [50.0, 350.0 - 200.0 / aspect, 250.0, 350.0], tol), "{r:?}");
    // A corner resizes: the opposite corner stays put.
    let bottom_right = (r[2] as f32, r[1] as f32);
    drag(&mut h, at(bottom_right.0, bottom_right.1), at(280.0, 150.0), egui::Modifiers::NONE);
    let r = h.state().print_draft.region.expect("an area");
    assert!(near(r, [50.0, 150.0, 280.0, 350.0], tol), "{r:?}");
}

#[test]
fn window_geometry() {
    let a4 = pdfcraft_engine::print::A4;
    // Fit adds no margin: the shape that fills the sheet is the sheet's own.
    let r = printable_aspect(a4, false);
    assert!((r - 595.28 / 841.89).abs() < 1e-9);
    assert!((printable_aspect(a4, true) - 1.0 / r).abs() < 1e-9);
    assert!(window_landscape(Orientation::Auto, 300.0, 200.0));
    assert!(!window_landscape(Orientation::Portrait, 300.0, 200.0));
    // With Shift: the dragged box grows to the sheet's shape, covering the drag.
    let page = (1000.0, 1000.0);
    let w = drag_window((100.0, 100.0), (400.0, 150.0), page, Some(1.0 / r));
    assert!(((w[2] - w[0]) / (w[3] - w[1]) - 1.0 / r).abs() < 1e-6, "{w:?}");
    assert!((w[2] - w[0] - 300.0).abs() < 1e-6, "covers the drag");
    // Dragging up and left works too, and the box stays on the page.
    let w = drag_window((100.0, 100.0), (-500.0, -500.0), page, Some(1.0));
    assert_eq!(w, [0.0, 0.0, 100.0, 100.0]);
    // Without: just the box, clamped.
    assert_eq!(drag_window((10.0, 20.0), (1200.0, 5.0), page, None), [10.0, 5.0, 1000.0, 20.0]);
    // Moving stays on the page.
    assert_eq!(move_window([0.0, 0.0, 100.0, 100.0], 950.0, -20.0, page), [900.0, 0.0, 1000.0, 100.0]);
    // A window the size of an A4 sheet prints at 100% on A4, and fills A3 at about 141%.
    let full = [0.0, 0.0, 595.28, 841.89];
    assert!((window_fit_percent(full, a4, Orientation::Auto) - 100.0).abs() < 1e-6);
    let a3 = 100.0 * (841.89 / 595.28_f64).min(1190.55 / 841.89);
    assert!((window_fit_percent(full, pdfcraft_engine::print::A3, Orientation::Auto) - a3).abs() < 1e-6, "about 141% on A3");
    assert_eq!(area_label([0.0, 0.0, 841.89, 595.28]), "297 × 210 mm");
}

#[test]
fn print_settings_are_remembered() {
    let mut first = app();
    first.print_draft.printer = Some("Office".into());
    first.print_draft.printer_chosen = true;
    first.print_draft.paper = 1;
    first.print_draft.grayscale = true;
    first.print_draft.duplex = pdfcraft_engine::print::spool::Duplex::LongEdge;
    let saved = first.settings_snapshot();
    let mut again = app();
    again.apply_settings(&saved);
    let d = &again.print_draft;
    assert_eq!(d.printer.as_deref(), Some("Office"));
    assert!(d.printer_chosen && d.grayscale);
    // The proportions check box and the Window tab's output choice are gone (Shift while
    // dragging; the Size and Poster tabs): not saved any more, and a file from before, which has
    // them, still loads.
    assert!(first.print_draft.prefs().get("lock_aspect").is_none());
    assert!(first.print_draft.prefs().get("window_poster").is_none());
    let mut old = app();
    old.apply_settings(&print_settings(r#"{"print": {"paper": "A3", "lock_aspect": false, "window_poster": true}}"#));
    assert_eq!(old.print_draft.paper, 0, "a paper saved by an earlier version doesn't come back: A4");
    assert_eq!((old.print_draft.area, old.print_draft.handling), (PrintArea::FullPage, PrintHandling::Size));
    // The print area and the window last for the session, not between sessions.
    let mut window = app();
    window.print_draft.area = PrintArea::Window;
    window.print_draft.region = Some([1.0, 2.0, 30.0, 40.0]);
    let mut next = app();
    next.apply_settings(&window.settings_snapshot());
    assert_eq!((next.print_draft.area, next.print_draft.region), (PrintArea::FullPage, None));
    // The paper isn't remembered: the next session starts on A4 after an A3 print.
    assert!(first.print_draft.prefs().get("paper").is_none());
    assert_eq!(d.paper, 0);
    assert_eq!(d.duplex, pdfcraft_engine::print::spool::Duplex::LongEdge);
    // Untrusted settings: nonsense keeps the defaults.
    let mut odd = app();
    odd.apply_settings(&print_settings(r#"{"print": {"paper": "Letter", "dpi": 7, "printer": 12, "duplex": "sideways"}}"#));
    assert_eq!(odd.print_draft.paper, 0);
    assert_eq!(odd.print_draft.dpi, 300);
    assert_eq!(odd.print_draft.printer, None);
}

/// The dialog opens on A4 every time, also after an A3 print or an A3 chosen and cancelled in
/// the same session.
#[test]
fn every_opening_of_the_dialog_starts_on_a4() {
    let mut h = harness();
    assert!(h.execute("print.dialog"));
    h.run_steps(2);
    h.state_mut().print_draft.paper = 1;
    h.run_steps(2);
    h.key_press(egui::Key::Escape);
    h.run_steps(2);
    assert!(!h.state().print_open);
    assert!(h.execute("print.dialog"));
    h.run_steps(2);
    assert_eq!(h.state().print_draft.paper, 0, "A4 again after A3 was chosen");
    let settings = h.state().print_draft.settings(1, &[]).expect("settings");
    assert_eq!(settings.paper, A4);
}

#[test]
fn a_printer_list_arriving_keeps_the_users_choice() {
    use pdfcraft_engine::print::spool::Printer;
    let list = || {
        vec![
            Printer { name: "A".into(), default: false, two_sided: None, description: String::new() },
            Printer { name: "B".into(), default: true, two_sided: None, description: String::new() },
        ]
    };
    let mut d = pdfcraft_ui_egui::PrintDraft { listing: true, ..Default::default() };
    d.printers_arrived(list());
    assert_eq!(d.printer.as_deref(), Some("B"), "nothing chosen: the default");
    assert!(!d.listing);
    let mut d = pdfcraft_ui_egui::PrintDraft { printer: Some("A".into()), printer_chosen: true, ..Default::default() };
    d.printers_arrived(list());
    assert_eq!(d.printer.as_deref(), Some("A"), "the chosen printer stays");
    let mut d = pdfcraft_ui_egui::PrintDraft { printer: Some("Gone".into()), printer_chosen: true, ..Default::default() };
    d.printers_arrived(list());
    assert_eq!(d.printer.as_deref(), Some("B"), "a printer that is gone falls back to the default");
    let mut d = pdfcraft_ui_egui::PrintDraft { printer: None, printer_chosen: true, ..Default::default() };
    d.printers_arrived(list());
    assert_eq!(d.printer, None, "Save as PDF, chosen, stays");
}

#[test]
fn preview_labels_format_like_acrobat() {
    assert_eq!(decimal_comma(1188.04), "1188,04");
    assert_eq!(decimal_comma(0.5), "0,50");
    assert_eq!(decimal_comma(f64::NAN), "—");
    assert_eq!(sheet_label("A4", A4, Some((720.0, 1440.0))), "A4 - 210 × 297 mm [254,00 × 508,00 mm]");
    assert_eq!(sheet_label("A3", (1190.55, 841.89), None), "A3 - 420 × 297 mm");
    assert_eq!(scale_label(Some(1.864)), "Scale: 186%");
    assert_eq!(scale_label(Some(5.0)), "Scale: 500%");
    assert_eq!(scale_label(None), "Scale: —");
    assert_eq!(scale_label(Some(f64::INFINITY)), "Scale: —");
}

/// The dialog open on form.pdf (one 300 × 400 page), with `set` applied to the draft.
fn dialog_with(set: impl FnOnce(&mut PrintDraft)) -> Harness<'static, PdfCraftApp> {
    let mut h = harness();
    assert!(h.execute("print.dialog"));
    h.run_steps(2);
    set(&mut h.state_mut().print_draft);
    h.run_steps(3);
    h
}

#[test]
fn preview_reports_the_real_scale_and_printed_size() {
    // Fit: the 300 × 400 page fills the A4 sheet (595.28 × 841.89, no margin) at 198 %: edge to
    // edge across.
    let h = dialog_with(|_| {});
    h.get_by_label("Scale: 198%");
    h.get_by_label("Sheets: 1");
    h.get_by_label("A4 - 210 × 297 mm [210,00 × 280,00 mm]");
    let h = dialog_with(|d| d.size = SizeMode::Actual);
    h.get_by_label("Scale: 100%");
    h.get_by_label("A4 - 210 × 297 mm [105,83 × 141,11 mm]");
    let h = dialog_with(|d| d.size = SizeMode::Shrink);
    h.get_by_label("Scale: 100%");
    let h = dialog_with(|d| {
        d.size = SizeMode::Custom(50.0);
        d.custom_scale = 50.0;
    });
    h.get_by_label("Scale: 50%");
    h.get_by_label("A4 - 210 × 297 mm [52,92 × 70,56 mm]");
    // Two per sheet: side by side on a landscape sheet.
    let h = dialog_with(|d| d.handling = PrintHandling::Multiple);
    h.get_by_label("Scale: 133%");
    h.get_by_label("A4 - 297 × 210 mm [141,09 × 188,12 mm]");
    // A booklet: the blank back borrows the front's scale.
    let mut h = dialog_with(|d| d.handling = PrintHandling::Booklet);
    h.get_by_label("Scale: 134%");
    h.get_by_label("Sheets: 2");
    h.get_by_label("›").click();
    h.run_steps(2);
    h.get_by_label("Sheet 2 of 2");
    h.get_by_label("Scale: 134%");
    // A window, fitted to the sheet (landscape, edge to edge across).
    let h = dialog_with(|d| {
        d.area = PrintArea::Window;
        d.region = Some([0.0, 0.0, 200.0, 141.0]);
    });
    h.get_by_label("Scale: 421%");
    h.get_by_label("A4 - 297 × 210 mm [297,00 × 209,39 mm]");
    // A page the sheet's size prints at 100 % with Fit, the same as Actual size (R3).
    let mut h = harness();
    let bytes = h.state().session.create_blank(A4.0, A4.1, 1).unwrap();
    h.state_mut().open_bytes(&egui::Context::default(), "a4.pdf", None, bytes.as_ref().clone()).unwrap();
    h.run_steps(2);
    h.execute("print.dialog");
    h.run_steps(3);
    assert_eq!(h.state().print_draft.size, SizeMode::Fit, "Fit is the default");
    h.get_by_label("Scale: 100%");
    h.get_by_label("A4 - 210 × 297 mm [210,00 × 297,00 mm]");
    // On A3 it fills the sheet.
    h.get_by_label("A3").click();
    h.run_steps(2);
    h.get_by_label("Scale: 141%");
}

#[test]
#[allow(clippy::cognitive_complexity)]
fn poster_preview_shows_the_whole_page_grid() {
    // 500 %: 1500 × 2000 points in 3 × 3 A4 tiles.
    let mut h = dialog_with(|d| {
        d.handling = PrintHandling::Poster;
        d.poster_scale = 500.0;
    });
    h.get_by_label("Scale: 500%");
    h.get_by_label("Sheets: 9");
    h.get_by_label("A4 - 210 × 297 mm [529,17 × 705,56 mm]");
    h.get_by_label("Sheet 1 of 9");
    // The drawing is the whole page with the grid over it, not one zoomed tile.
    h.get_by_label("Poster preview: 3 × 3 tiles, tile 1 highlighted");
    h.get_by_label("›").click();
    h.run_steps(2);
    h.get_by_label("Sheet 2 of 9");
    h.get_by_label("Scale: 500%");
    h.get_by_label("Poster preview: 3 × 3 tiles, tile 2 highlighted");
    // The default 200 %: two tiles.
    let h = dialog_with(|d| d.handling = PrintHandling::Poster);
    h.get_by_label("Sheets: 2");
    h.get_by_label("A4 - 210 × 297 mm [211,67 × 282,22 mm]");
    // The tiles of one page form one run, which covers the whole page; a page printed twice
    // gives two runs.
    let draft = PrintDraft { handling: PrintHandling::Poster, poster_scale: 500.0, ..Default::default() };
    let settings = draft.settings(1, &[]).unwrap();
    let sheets = print::layout(&[(300.0, 400.0)], &settings).unwrap();
    assert_eq!(poster_run(&sheets, 4), Some(0..9));
    let union = sheets
        .iter()
        .map(|s| s.placed[0].clip)
        .fold([f64::MAX, f64::MAX, f64::MIN, f64::MIN], |u, c| [u[0].min(c[0]), u[1].min(c[1]), u[2].max(c[2]), u[3].max(c[3])]);
    assert_eq!(union, [0.0, 0.0, 300.0, 400.0]);
    let twice = print::layout(&[(300.0, 400.0)], &print::Settings { pages: vec![0, 0], ..settings }).unwrap();
    assert_eq!(twice.len(), 18);
    assert_eq!(poster_run(&twice, 10), Some(9..18));
    assert_eq!(poster_run(&twice, 99), None);
    let size = print::layout(&[(300.0, 400.0)], &PrintDraft::default().settings(1, &[]).unwrap()).unwrap();
    assert_eq!(poster_run(&size, 0), None);

    // What the preview draws. The whole 300 × 400 page fits 424 × 524 less the 12-point margin
    // at 1.25 points per point, centred: 375 × 500.
    let area = Rect::from_min_size(pos2(10.0, 20.0), vec2(424.0, 524.0));
    let g = poster_preview(&sheets, 0..9, &[(300.0, 400.0)], None, area, 0).unwrap();
    assert_eq!(g.page, 0);
    assert_eq!(g.zoom, 1.25);
    assert!(close(g.page_rect, Rect::from_center_size(area.center(), vec2(375.0, 500.0))), "{:?}", g.page_rect);
    assert!(close(g.uv, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0))), "{:?}", g.uv);
    // Nine tiles, numbered in sheet order, in a 3 × 3 grid from the top left, row by row, that
    // together cover exactly the page.
    assert_eq!(g.grid, (3, 3));
    assert_eq!(g.tiles.iter().map(|t| t.0).collect::<Vec<_>>(), (1..=9).collect::<Vec<_>>());
    assert!(close(g.tiles.iter().fold(Rect::NOTHING, |u, t| u.union(t.1)), g.page_rect));
    for (i, &(_, r)) in g.tiles.iter().enumerate() {
        assert!(g.page_rect.expand(1e-3).contains_rect(r), "tile {i} {r:?}");
        let (row, col) = (i / 3, i % 3);
        if col > 0 {
            assert!(r.left() > g.tiles[i - 1].1.left() && (r.top() - g.tiles[i - 1].1.top()).abs() < 1e-3, "tile {i} {r:?}");
        }
        if row > 0 {
            assert!(r.top() > g.tiles[i - 3].1.top() && (r.left() - g.tiles[i - 3].1.left()).abs() < 1e-3, "tile {i} {r:?}");
        }
    }
    assert!((g.tiles[0].1.min - g.page_rect.min).length() < 1e-3);
    assert!((g.tiles[8].1.max - g.page_rect.max).length() < 1e-3);
    assert!(g.tiles[4].1.contains(g.page_rect.center()));
    // The highlighted tile is the current sheet's; a sheet outside the poster marks none.
    for j in 0..9 {
        assert_eq!(poster_preview(&sheets, 0..9, &[(300.0, 400.0)], None, area, j).unwrap().current, Some(j));
    }
    assert_eq!(poster_preview(&sheets, 0..9, &[(300.0, 400.0)], None, area, 9).unwrap().current, None);
    // The second copy of a page printed twice: the same picture, numbered from 1 again.
    let again = poster_preview(&twice, 9..18, &[(300.0, 400.0)], None, area, 10).unwrap();
    assert_eq!((again.page_rect, again.current, again.tiles.len(), again.tiles[0].0), (g.page_rect, Some(1), 9, 1));
    // A window printed as a poster: the window, not the page, fills the preview.
    let window = PrintDraft {
        handling: PrintHandling::Poster,
        area: PrintArea::Window,
        region: Some([0.0, 0.0, 200.0, 141.0]),
        poster_scale: 500.0,
        ..Default::default()
    };
    let wsheets = print::layout(&[(300.0, 400.0)], &window.settings(1, &[]).unwrap()).unwrap();
    let run = poster_run(&wsheets, 0).unwrap();
    let w = poster_preview(&wsheets, run.clone(), &[(300.0, 400.0)], window.region, area, 0).unwrap();
    assert_eq!(w.zoom, 2.0);
    assert!(close(w.page_rect, Rect::from_center_size(area.center(), vec2(400.0, 282.0))), "{:?}", w.page_rect);
    assert!(close(w.uv, Rect::from_min_max(pos2(0.0, 1.0 - 141.0 / 400.0), pos2(200.0 / 300.0, 1.0))), "{:?}", w.uv);
    assert_eq!(w.tiles.len(), run.len());
    assert!(close(w.tiles.iter().fold(Rect::NOTHING, |u, t| u.union(t.1)), w.page_rect));
    // Nothing to draw: no poster preview, no panic.
    assert_eq!(poster_preview(&sheets, 0..9, &[], None, area, 0), None);
    assert_eq!(poster_preview(&sheets, 50..60, &[(300.0, 400.0)], None, area, 0), None);
    assert!(poster_preview(&sheets, 0..usize::MAX, &[(300.0, 400.0)], None, Rect::NOTHING, 0).is_none_or(|g| g.tiles.len() == 9));
}

fn close(a: Rect, b: Rect) -> bool {
    (a.min - b.min).length() < 1e-3 && (a.max - b.max).length() < 1e-3
}

#[test]
fn control_verbs_set_the_print_area_and_poster_scale() {
    let mut app = app();
    app.set_option(&egui::Context::default(), "print-area", "window").unwrap();
    assert_eq!(app.print_draft.area, PrintArea::Window);
    app.set_option(&egui::Context::default(), "print-area", "full").unwrap();
    assert_eq!(app.print_draft.area, PrintArea::FullPage);
    assert!(app.set_option(&egui::Context::default(), "print-area", "sideways").is_err());
    // The old Window tab: a script asking for it gets the Window area, the sizing mode unchanged.
    app.set_option(&egui::Context::default(), "print-tab", "poster").unwrap();
    app.set_option(&egui::Context::default(), "print-tab", "window").unwrap();
    assert_eq!((app.print_draft.area, app.print_draft.handling), (PrintArea::Window, PrintHandling::Poster));
    assert!(app.set_option(&egui::Context::default(), "print-window-output", "poster").is_err(), "the Window-only output choice is gone");
    app.set_option(&egui::Context::default(), "print-poster-scale", "350%").unwrap();
    assert_eq!(app.print_draft.poster_scale, 350.0);
    for bad in ["5", "5000", "NaN", "inf", "big"] {
        assert!(app.set_option(&egui::Context::default(), "print-poster-scale", bad).is_err(), "{bad}");
    }
    assert_eq!(app.print_draft.poster_scale, 350.0);
    assert!(app.set_option(&egui::Context::default(), "print-lock", "on").is_err(), "the proportions lock is gone");
}

#[test]
fn print_dialog_opens_at_its_final_size() {
    // The settings scroll on a short screen; the scroll area must not make the dialog unfold
    // frame by frame (it then also moves under the pointer).
    let mut h = harness();
    h.execute("print.dialog");
    h.run_steps(3);
    let first = (h.get_by_label("A3").rect(), h.get_by_label("Sheets: 1").rect());
    for _ in 0..6 {
        h.run_steps(1);
        assert_eq!((h.get_by_label("A3").rect(), h.get_by_label("Sheets: 1").rect()), first);
    }
}

#[test]
fn cut_stack_dialog_previews_saves_and_refuses_duplex() {
    use pdfcraft_engine::print::{PageOrder, spool::Duplex};
    let mut h = harness();
    // Ten source pages, generated using the headless engine.
    let bytes = h.state().session.create_blank(200.0, 300.0, 10).unwrap();
    h.state_mut().open_bytes(&egui::Context::default(), "numbered.pdf", None, bytes.as_ref().clone()).unwrap();
    h.execute("print.dialog");
    h.run_steps(3);
    h.get_by_label("Multiple").click();
    h.run_steps(2);
    // Pick the new order through the actual widgets.
    h.get_by_value("Horizontal").click();
    h.run_steps(2);
    h.get_by_label("Cut and stack").click();
    h.run_steps(2);
    assert_eq!(h.state().print_draft.order, PageOrder::CutStack);
    h.state_mut().print_draft.per_sheet = 4;
    h.run_steps(2);
    h.get_by_label("Sheet 1 of 3");
    h.get_by_label_contains("Keep the sheets in order");
    h.get_by_label("›").click();
    h.run_steps(2);
    h.get_by_label("Sheet 2 of 3");
    h.state_mut().print_draft.duplex = Duplex::LongEdge;
    h.run_steps(2);
    h.get_by_label_contains("Cut and stack needs Two-sided: Off");
    assert!(!h.state_mut().print_now());
    h.state_mut().print_draft.duplex = Duplex::Off;
    h.state_mut().print_draft.printer = None;
    // Chosen, so a printer list arriving late doesn't pick a real printer instead.
    h.state_mut().print_draft.printer_chosen = true;
    let out = std::env::temp_dir().join(format!("pdfcraft-cut-stack-ui-{}.pdf", std::process::id()));
    save_to(&out);
    h.run_steps(2);
    h.get_by_label("Save as PDF").click();
    h.run_steps(3);
    assert!(!h.state().print_open);
    let printed = pdfcraft_cos::Document::open(std::sync::Arc::new(written(&out).unwrap())).unwrap();
    assert_eq!(pdfcraft_model::pages(&printed).len(), 3);
}

#[test]
fn a_failed_save_as_pdf_keeps_the_dialog_open() {
    let out = std::env::temp_dir().join(format!("pdfcraft-missing-{}", std::process::id())).join("x.pdf");
    FILES.with(|f| *f.borrow_mut() = Arc::new(ScriptedFiles::new().failing_writes(&out)));
    let mut h = harness();
    assert!(h.execute("print.dialog"));
    h.run_steps(3);
    h.state_mut().print_draft.printer = None;
    h.state_mut().print_draft.printer_chosen = true;
    // The write fails.
    save_to(&out);
    h.run_steps(2);
    h.get_by_label("Save as PDF").click();
    h.run_steps(3);
    assert!(h.state().print_open, "the dialog stays open, with its settings");
    let toast = crate::support::shown_notice(&h).unwrap_or_default();
    assert!(toast.contains("Could not save"), "the user is told why: {toast:?}");
}

/// The dialog on form.pdf printing to `out` (Save as PDF, as there is no printer here).
fn saving_dialog(out: &std::path::Path) -> Harness<'static, PdfCraftApp> {
    let mut h = harness();
    assert!(h.execute("print.dialog"));
    h.run_steps(3);
    save_to(out);
    h.state_mut().print_draft.printer = None;
    h.state_mut().print_draft.printer_chosen = true;
    h.run_steps(2);
    h
}

/// R2: "I type 1-2 in Pages and press Enter: Enter doesn't print."
#[test]
fn enter_prints_from_the_pages_field() {
    let out = std::env::temp_dir().join(format!("pdfcraft-enter-pages-{}.pdf", std::process::id()));
    let mut h = saving_dialog(&out);
    // Choose Pages, click into its field, type, press Enter.
    h.get_by(|n| n.role() == egui::accesskit::Role::RadioButton && n.label().as_deref() == Some("Pages")).click();
    h.run_steps(2);
    assert_eq!(h.state().print_draft.which, pdfcraft_ui_egui::PrintWhich::Range);
    h.get_by_role_and_label(egui::accesskit::Role::TextInput, "Pages").click();
    h.run_steps(2);
    h.get_by_role_and_label(egui::accesskit::Role::TextInput, "Pages").type_text("1");
    h.run_steps(1);
    assert_eq!(h.state().print_draft.range, "1");
    assert!(h.get_by_role_and_label(egui::accesskit::Role::TextInput, "Pages").is_focused(), "typing in the field");
    h.key_press(egui::Key::Enter);
    h.run_steps(3);
    assert!(!h.state().print_open, "Enter printed and closed the dialog");
    let doc = pdfcraft_cos::Document::open(std::sync::Arc::new(written(&out).expect("printed"))).unwrap();
    assert_eq!(pdfcraft_model::pages(&doc).len(), 1);
}

/// 2026-12: "When I click the Pages field, choose Pages": a click in the field while All is
/// chosen chooses Pages and the field takes the typing; choosing Pages puts the cursor there.
#[test]
fn clicking_the_pages_field_chooses_pages() {
    let out = std::env::temp_dir().join(format!("pdfcraft-click-pages-{}.pdf", std::process::id()));
    let mut h = saving_dialog(&out);
    assert_eq!(h.state().print_draft.which, pdfcraft_ui_egui::PrintWhich::All);
    h.get_by_role_and_label(egui::accesskit::Role::TextInput, "Pages").click();
    h.run_steps(2);
    assert_eq!(h.state().print_draft.which, pdfcraft_ui_egui::PrintWhich::Range, "the click chose Pages");
    h.get_by_role_and_label(egui::accesskit::Role::TextInput, "Pages").type_text("2");
    h.run_steps(1);
    assert_eq!(h.state().print_draft.range, "2");
    // Back to All, then the Pages radio: the cursor goes to the field.
    h.get_by(|n| n.role() == egui::accesskit::Role::RadioButton && n.label().as_deref() == Some("All")).click();
    h.run_steps(2);
    assert_eq!(h.state().print_draft.which, pdfcraft_ui_egui::PrintWhich::All);
    h.get_by(|n| n.role() == egui::accesskit::Role::RadioButton && n.label().as_deref() == Some("Pages")).click();
    h.run_steps(2);
    assert_eq!(h.state().print_draft.which, pdfcraft_ui_egui::PrintWhich::Range);
    assert!(h.get_by_role_and_label(egui::accesskit::Role::TextInput, "Pages").is_focused(), "choosing Pages focuses its field");
    let _ = std::fs::remove_file(out);
}

#[test]
fn enter_prints_with_nothing_focused_and_commits_a_typed_number() {
    let out = std::env::temp_dir().join(format!("pdfcraft-enter-copies-{}.pdf", std::process::id()));
    let mut h = saving_dialog(&out);
    h.key_press(egui::Key::Enter);
    h.run_steps(3);
    assert!(!h.state().print_open, "Enter is the Print button");
    assert!(written(&out).is_some());
    // A custom scale typed into its field, then Enter: printed with the new value.
    let mut h = saving_dialog(&out);
    h.state_mut().print_draft.size = SizeMode::Custom(100.0);
    h.state_mut().print_draft.custom_scale = 100.0;
    h.run_steps(2);
    h.get_by_value("100 %").click();
    h.run_steps(2);
    h.get_by(|n| n.role() == egui::accesskit::Role::SpinButton && n.is_focused()).type_text("50");
    h.run_steps(1);
    h.key_press(egui::Key::Enter);
    h.run_steps(3);
    assert!(!h.state().print_open);
    assert_eq!(h.state().print_draft.custom_scale, 50.0, "the typed value counts");
    let doc = pdfcraft_cos::Document::open(std::sync::Arc::new(written(&out).expect("printed"))).unwrap();
    let page = &pdfcraft_model::pages(&doc)[0];
    let contents = page.dict.get(b"Contents").expect("contents").clone();
    let content = match &*doc.resolve(&contents) {
        pdfcraft_cos::Object::Stream(st) => String::from_utf8_lossy(&st.decoded().unwrap()).into_owned(),
        other => panic!("{other:?}"),
    };
    assert!(content.starts_with("q 0.5 0 0 0.5 "), "printed at 50 %: {content}");
}

/// The Enter that opens the dialog (the command palette's "print" + Enter) must not also print:
/// the user sees the dialog first, and the next Enter prints.
#[test]
fn the_enter_that_opens_the_dialog_does_not_print() {
    let out = std::env::temp_dir().join(format!("pdfcraft-enter-palette-{}.pdf", std::process::id()));
    let mut h = harness();
    save_to(&out);
    h.state_mut().print_draft.printer = None;
    h.state_mut().print_draft.printer_chosen = true;
    h.set_option("palette", "").unwrap();
    h.run_steps(2);
    h.event(egui::Event::Text("print".into()));
    h.run_steps(2);
    h.key_press(egui::Key::Enter);
    h.run_steps(3);
    assert!(h.state().print_open, "the palette opened the dialog");
    assert!(written(&out).is_none(), "nothing printed before the dialog was seen");
    h.key_press(egui::Key::Enter);
    h.run_steps(3);
    assert!(!h.state().print_open, "the second Enter prints");
    assert!(written(&out).is_some());
}

/// R4: page-range errors read in the UI's language, under the preview and in the toast.
#[test]
fn page_range_errors_are_translated() {
    use pdfcraft_ui_egui::PrintWhich;
    let out = std::env::temp_dir().join(format!("pdfcraft-range-pt-{}.pdf", std::process::id()));
    let mut h = saving_dialog(&out);
    h.set_option("language", "pt-pt").unwrap();
    for (range, subset, message) in [
        ("5", print::Subset::All, "A página 5 está fora do intervalo (1–1)"),
        ("a", print::Subset::All, "«a» não é um número nem uma etiqueta de página"),
        ("1", print::Subset::Even, "Não há páginas para imprimir"),
    ] {
        h.state_mut().print_draft.which = PrintWhich::Range;
        h.state_mut().print_draft.range = range.into();
        h.state_mut().print_draft.subset = subset;
        h.run_steps(2);
        h.get_by_label_contains(message);
        h.key_press(egui::Key::Enter);
        h.run_steps(2);
        assert!(h.state().print_open, "nothing to print: the dialog stays");
        assert!(!h.state_mut().print_now());
        h.run_steps(1);
        let toast = crate::support::shown_notice(&h).unwrap_or_default();
        assert_eq!(toast, message);
    }
    assert!(written(&out).is_none());
}

#[test]
fn enter_does_not_print_while_a_menu_or_the_picker_is_open() {
    let out = std::env::temp_dir().join(format!("pdfcraft-enter-menu-{}.pdf", std::process::id()));
    let mut h = saving_dialog(&out);
    // An open combo box takes Enter (to pick its item).
    h.get_by_value("Document and markups").click();
    h.run_steps(2);
    h.get_by_label("Form fields only");
    h.key_press(egui::Key::Enter);
    h.run_steps(3);
    assert!(h.state().print_open, "a menu was open: no print");
    assert!(written(&out).is_none());
    // The window picker: Enter does nothing there either. (The Enter picked the menu's item and
    // closed it; an Escape now would close the dialog.)
    if egui::Popup::is_any_open(&h.ctx) {
        h.key_press(egui::Key::Escape);
        h.run_steps(2);
    }
    assert!(h.state().print_open, "closing the menu left the dialog open");
    h.state_mut().print_draft.area = PrintArea::Window;
    h.run_steps(2);
    h.get_by_label("Select area…").click();
    h.run_steps(3);
    assert!(h.state().print_draft.picking);
    h.key_press(egui::Key::Enter);
    h.run_steps(3);
    assert!(h.state().print_open);
    assert!(h.state().print_draft.picking, "still picking");
    assert!(written(&out).is_none());
    // Escape still cancels: the picker first, then the dialog.
    h.key_press(egui::Key::Escape);
    h.run_steps(2);
    h.key_press(egui::Key::Escape);
    h.run_steps(2);
    assert!(!h.state().print_open);
    assert!(written(&out).is_none(), "cancelled, not printed");
}

#[test]
fn quick_print_prepares_fit_sheets_on_a4_without_the_dialog() {
    let (pdf, sheets) = pdfcraft_ui_egui::quick_print::prepare("form.pdf", include_bytes!("../data/form.pdf").to_vec()).unwrap();
    assert_eq!(sheets, 1);
    let doc = pdfcraft_cos::Document::open(std::sync::Arc::new(pdf)).unwrap();
    let pages = pdfcraft_model::pages(&doc);
    assert_eq!(pages.len(), 1);
    // The form's 300 × 400 pt page prints on A4; an A3 drawing (landscape) too, fitted and turned.
    let settings = pdfcraft_ui_egui::quick_print::settings(&[(300.0, 400.0)]);
    assert_eq!((settings.paper, settings.layout, settings.orientation), (A4, print::Layout::Size(SizeMode::Fit), Orientation::Auto));
    let drawing = pdfcraft_ui_egui::quick_print::settings(&[(1190.55, 841.89)]);
    let sheets = print::layout(&[(1190.55, 841.89)], &drawing).unwrap();
    let sheet = sheets[0].size;
    assert!((sheet.0 - A4.1).abs() < 0.01 && (sheet.1 - A4.0).abs() < 0.01, "a landscape A4 sheet: {sheet:?}");
    assert!(sheets[0].placed[0].scale() < 1.0, "the A3 drawing shrinks to fit A4");
}

/// Properties… shows the printer driver's own options (CUPS) and sends only those changed.
#[test]
fn print_dialog_shows_the_printer_driver_options() {
    use pdfcraft_engine::print::spool;
    let mut h = harness();
    assert!(h.execute("print.dialog"));
    h.run_steps(3);
    h.state_mut().print_draft.printer = None;
    h.run_steps(1);
    assert!(h.query_by(|n| n.label().as_deref() == Some("Properties…") && n.is_disabled()).is_some(), "Save as PDF has no driver");
    let tray = spool::PrinterOption {
        key: "InputSlot".into(),
        label: "Paper tray".into(),
        group: "Media".into(),
        choices: vec![("AutoSelect".into(), "Auto tray select".into()), ("Tray2".into(), "Tray 2".into())],
        default: "AutoSelect".into(),
    };
    {
        let d = &mut h.state_mut().print_draft;
        d.printer = Some("Test_Queue".into());
        d.driver_options = Some(("Test_Queue".into(), vec![tray]));
        d.driver_choices.insert("InputSlot".into(), "Tray2".into());
        d.show_driver_options = true;
    }
    h.run_steps(2);
    h.get_by_label("Printer properties");
    h.get_by_label("Media");
    assert!(h.query_all_by_label("Paper tray").next().is_some(), "the option and its drop-down");
    assert_eq!(h.state().print_draft.job("form.pdf").options, [("InputSlot".to_string(), "Tray2".to_string())]);
    h.get_by_label("Reset to printer defaults").click();
    h.run_steps(2);
    assert!(h.state().print_draft.job("form.pdf").options.is_empty(), "defaults are not sent");
    // Options read for another printer never go with this one's job.
    h.state_mut().print_draft.driver_choices.insert("InputSlot".into(), "Tray2".into());
    h.state_mut().print_draft.printer = Some("Other_Queue".into());
    assert!(h.state().print_draft.job("form.pdf").options.is_empty());
}

/// The desktop app lists printers in the background (PowerShell on Windows takes a second or
/// more): the dialog opens at once, then preselects the default when the list arrives — unless
/// the user has already picked a printer.
#[test]
fn printers_listed_in_the_background_preselect_the_default_unless_one_was_picked() {
    use pdfcraft_engine::print::spool::Printer;
    use std::sync::{Arc, Mutex};
    let mut h = harness();
    // The source waits until the test lets it answer, so the dialog is seen while it looks.
    let gate = Arc::new(Mutex::new(()));
    let hold = gate.lock().unwrap();
    let wait = gate.clone();
    h.state_mut().printer_source = Some(Arc::new(move || {
        let _open = wait.lock();
        vec![
            Printer { name: "Office".into(), default: false, two_sided: None, description: String::new() },
            Printer { name: "Front Desk".into(), default: true, two_sided: None, description: String::new() },
        ]
    }));
    assert!(h.execute("print.dialog"));
    h.run_steps(2);
    assert!(h.state().print_open, "the dialog doesn't wait for the printers");
    assert!(h.state().print_draft.listing);
    assert_eq!(h.state().print_draft.printer, None);
    drop(hold);
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
    while h.state().print_draft.listing && std::time::Instant::now() < deadline {
        h.run_steps(1);
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    assert!(!h.state().print_draft.listing);
    assert_eq!(h.state().print_draft.printers.len(), 2);
    assert_eq!(h.state().print_draft.printer.as_deref(), Some("Front Desk"));

    // Opened again: last time's list shows at once; a choice made before the fresh list
    // arrives is kept.
    h.state_mut().print_open = false;
    let hold = gate.lock().unwrap();
    assert!(h.execute("print.dialog"));
    h.run_steps(2);
    assert_eq!(h.state().print_draft.printers.len(), 2, "the last list shows while looking");
    {
        let d = &mut h.state_mut().print_draft;
        d.printer = None;
        d.printer_chosen = true;
    }
    drop(hold);
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
    while h.state().print_draft.listing && std::time::Instant::now() < deadline {
        h.run_steps(1);
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    assert!(!h.state().print_draft.listing);
    assert_eq!(h.state().print_draft.printer, None, "Save as PDF, as picked");
}

/// A driver Windows reports without two-sided printing keeps its own setting whatever Two-sided
/// says (some print both sides with it Off), so the dialog says where to change it.
#[test]
fn a_printer_without_two_sided_printing_points_to_its_properties() {
    use pdfcraft_engine::print::spool::Printer;
    let mut h = harness();
    h.state_mut().printer_source = Some(std::sync::Arc::new(|| {
        vec![
            Printer { name: "Office PCL".into(), default: true, two_sided: Some(true), description: String::new() },
            Printer { name: "Office PS".into(), default: false, two_sided: Some(false), description: String::new() },
        ]
    }));
    assert!(h.execute("print.dialog"));
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
    while h.state().print_draft.printers.is_empty() && std::time::Instant::now() < deadline {
        h.run_steps(1);
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    h.run_steps(2);
    let note = "doesn't take two-sided settings";
    assert!(h.query_by_label_contains(note).is_none(), "a driver that prints two-sided as asked");
    h.state_mut().print_draft.printer = Some("Office PS".into());
    h.run_steps(2);
    h.get_by_label_contains(note);
}

/// MELHORIAS item 4: pages 1-2 printed from one document; the next document's Print starts at
/// All again (and without the first one's window). The printer and the rest stay remembered.
#[test]
fn the_next_document_prints_all_pages_again() {
    use pdfcraft_ui_egui::PrintWhich;
    let mut h = harness();
    let first = h.state().session.create_blank(200.0, 300.0, 5).unwrap();
    h.state_mut().open_bytes(&egui::Context::default(), "first.pdf", None, first.as_ref().clone()).unwrap();
    h.run_steps(3);
    assert!(h.execute("print.dialog"));
    h.run_steps(3);
    {
        let d = &mut h.state_mut().print_draft;
        d.which = PrintWhich::Range;
        d.range = "1-2".into();
        d.area = PrintArea::Window;
        d.region = Some([0.0, 0.0, 100.0, 100.0]);
        d.copies = 2;
    }
    h.run_steps(2);
    h.get_by_label("Sheet 1 of 2");
    h.state_mut().print_open = false;
    h.run_steps(2);
    // The same document keeps its choice.
    assert!(h.execute("print.dialog"));
    h.run_steps(3);
    assert_eq!(h.state().print_draft.which, PrintWhich::Range);
    assert_eq!(h.state().print_draft.range, "1-2");
    h.state_mut().print_open = false;
    h.run_steps(2);
    // The next document starts at All.
    let second = h.state().session.create_blank(200.0, 300.0, 3).unwrap();
    h.state_mut().open_bytes(&egui::Context::default(), "second.pdf", None, second.as_ref().clone()).unwrap();
    h.run_steps(3);
    assert!(h.execute("print.dialog"));
    h.run_steps(3);
    let d = &h.state().print_draft;
    assert_eq!(d.which, PrintWhich::All);
    assert!(d.range.is_empty());
    assert_eq!(d.area, PrintArea::FullPage);
    assert_eq!(d.region, None);
    assert_eq!(d.copies, 2, "the other settings are remembered");
    h.get_by_label("Sheet 1 of 3");
}
