//! PeDeeFe's own dialogs, drawn as egui modals beside the dialog host's (`dialogs::host::windows`):
//! the first-start language question, the Print dialog (`print_ui`), and the update dialog and
//! notice (`platform::updates`).

use craft_ui::primitives::{Priority, ThumbRequest, ThumbnailOptions, Thumbnails};

use crate::PdfCraftApp;
use crate::canvas::pictures::{DocPages, PrintPage};
use crate::pedeefe_kit::theme::{self, Tokens};
use crate::pedeefe_kit::widgets;

/// Every PeDeeFe dialog that is open, once a frame.
pub(crate) fn show(app: &mut PdfCraftApp, ui: &mut egui::Ui) {
    let ctx = ui.ctx().clone();
    // First start: the language comes before anything else.
    if app.language_prompt {
        language_prompt(app, &ctx);
        return;
    }
    print_dialog(app, &ctx);
    #[cfg(not(target_arch = "wasm32"))]
    {
        crate::updates::dialog(app, &ctx);
        crate::updates::notice(app, &ctx);
    }
}

/// The first-run prompt: "Choose your language / Escolha o idioma" and one button per offered
/// language, named in itself. Every line is shown in all the offered languages (the English text
/// and its catalog translations), so nobody has to read a language they don't know to find
/// theirs. It stays until a language is chosen: Escape and clicks outside don't dismiss it.
fn language_prompt(app: &mut PdfCraftApp, ctx: &egui::Context) {
    use crate::i18n::{self, Lang};
    let t = Tokens::get(ctx);
    fn in_each(text: &'static str) -> Vec<&'static str> {
        let mut lines: Vec<&str> = Lang::offered().map(|l| i18n::tr(l, text)).collect();
        lines.dedup();
        lines
    }
    let mut chosen: Option<Lang> = None;
    egui::Modal::new(egui::Id::unique("language_prompt")).show(ctx, |ui| {
        const WIDTH: f32 = 360.0;
        ui.set_width(WIDTH);
        ui.vertical_centered(|ui| {
            widgets::app_icon(ui, 40.0);
            ui.add_space(6.0);
            let title = in_each("Choose your language").join(" / ");
            ui.add(egui::Label::new(egui::RichText::new(title).font(theme::semibold(17.0))).wrap());
            ui.add_space(2.0);
            for line in in_each("You can change it later in Preferences.") {
                ui.label(egui::RichText::new(line).color(t.text_muted));
            }
            ui.add_space(12.0);
            // Outlined buttons on a soft fill: the modal's own fill would hide plain ones.
            let w = &mut ui.visuals_mut().widgets;
            w.inactive.bg_stroke = egui::Stroke::new(1.0, t.border);
            w.inactive.weak_bg_fill = t.hover;
            w.hovered.bg_stroke = egui::Stroke::new(1.0, t.accent);
            for lang in Lang::offered() {
                let button = egui::Button::new(egui::RichText::new(lang.name()).font(theme::medium(15.0))).min_size(egui::vec2(WIDTH - 40.0, 38.0));
                if ui.add(button).clicked() {
                    chosen = Some(lang);
                }
                ui.add_space(4.0);
            }
        });
    });
    if let Some(lang) = chosen {
        app.choose_language(lang.code());
    }
}

/// The longest side, in pixels, of a page's picture in the print preview.
const PREVIEW_MAX_SIDE: u32 = 4096;

/// The Print dialog while `app.print_open`. Escape and a click outside cancel it (in the window
/// picker Escape only leaves the picker); a print or save that fails keeps it open, with the
/// reason in a notice.
fn print_dialog(app: &mut PdfCraftApp, ctx: &egui::Context) {
    if !app.print_open {
        return;
    }
    let Some((_, id)) = app.active_ids() else {
        app.print_open = false;
        return;
    };
    let Some(doc) = app.session.get(id) else {
        app.print_open = false;
        return;
    };
    let t = Tokens::get(ctx);
    let sizes: Vec<(f64, f64)> = doc.info.pages.iter().map(|p| (f64::from(p.width), f64::from(p.height))).collect();
    let labels: Vec<String> = doc.info.pages.iter().map(|p| p.label.clone()).collect();
    let width = if app.print_draft.picking {
        // The window picker wants room: most of the app window.
        (ctx.content_rect().width() - 80.0).clamp(crate::print_ui::DIALOG_WIDTH, 1600.0)
    } else {
        crate::print_ui::DIALOG_WIDTH
    };
    let picking = app.print_draft.picking;
    // The pages' pictures come from the framework's texture store, at the sharpness the dialog
    // asked for on the last frame (`preview_scales`), monochrome when printing in grayscale.
    let thumbs = Thumbnails::<PrintPage>::in_context(ctx, "pedeefe-print-preview", ThumbnailOptions::new().max_side(PREVIEW_MAX_SIDE));
    let pages = DocPages::new(&app.session, id);
    let scales = std::mem::take(&mut app.print_jobs.preview_scales);
    let grayscale = app.print_draft.grayscale;
    let ppp = ctx.pixels_per_point();
    let tex = |page: usize| -> Option<egui::TextureId> {
        let &(w, h) = sizes.get(page)?;
        let scale = scales.get(&page).copied().unwrap_or(1.0);
        let request = ThumbRequest::for_cell(w.max(h) as f32 * scale / ppp, ppp);
        thumbs.state(ctx, &pages, &PrintPage { doc: id, page, grayscale }, &request, Priority::VISIBLE).shown().map(|t| t.id)
    };
    // A menu open when the frame starts takes this frame's Escape (it closes the menu, not the dialog).
    let menu_was_open = egui::Popup::is_any_open(ctx);
    let draft = &mut app.print_draft;
    let mut wants = Vec::new();
    let modal = widgets::show_modal(ctx, "print", |ui| {
        ui.set_width(width);
        crate::print_ui::body(ui, draft, &t, &sizes, &labels, &tex, &mut wants)
    });
    // Rounded up to steps of √2: fewer re-renders while the window picker zooms.
    let mut next = std::collections::HashMap::new();
    for (page, want) in wants {
        if want.is_finite() && want > 0.0 {
            let step = 2f32.sqrt().powf(want.max(0.05).log(2f32.sqrt()).ceil());
            let e = next.entry(page).or_insert(step);
            *e = f32::max(*e, step);
        }
    }
    app.print_jobs.preview_scales = next;
    let (go, cancel) = modal.inner;
    // Escape closes the dialog (in the window picker it only left the picker, which took it).
    let escape = !picking && !app.print_draft.picking && !menu_was_open && crate::print_ui::escape_pressed(ctx);
    let close = go || cancel || escape || (modal.should_close() && !picking && !app.print_draft.picking && !menu_was_open);
    if go && !app.print_now() {
        return;
    }
    if close {
        app.print_open = false;
    }
}
