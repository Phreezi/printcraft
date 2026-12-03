//! PeDeeFe's own small UI kit: the colours, fonts and controls its own dialogs (Print, Updates, the
//! language prompt) are drawn with. PdfCraft moved its interface onto the craft framework (2026-12)
//! and removed the `theme` and `widgets` modules these dialogs were written against; they keep the
//! same look through this module, which takes its colours from the current egui visuals (so they
//! follow the light and dark themes) and its fonts from the families `crate::fonts` installs.

pub mod theme {
    use egui::{Color32, FontFamily, FontId};

    /// The interface's regular face.
    pub fn regular(size: f32) -> FontId {
        FontId::new(size, FontFamily::Proportional)
    }

    /// Inter Medium (the "medium" family `crate::fonts` installs).
    pub fn medium(size: f32) -> FontId {
        FontId::new(size, FontFamily::Name("medium".into()))
    }

    /// Inter SemiBold (the "semibold" family `crate::fonts` installs).
    pub fn semibold(size: f32) -> FontId {
        FontId::new(size, FontFamily::Name("semibold".into()))
    }

    /// The colours PeDeeFe's dialogs use, read from the current visuals.
    #[derive(Clone, Copy, Debug)]
    pub struct Tokens {
        pub dark: bool,
        pub card: Color32,
        pub border: Color32,
        pub divider: Color32,
        pub text: Color32,
        pub text_muted: Color32,
        /// Icons and neutral group headers.
        pub icon: Color32,
        pub hover: Color32,
        pub pressed: Color32,
        pub accent: Color32,
        pub field: Color32,
        pub page_shadow: Color32,
        pub group_fill: Color32,
        pub preview_fill: Color32,
        /// The hues of a dialog's sections (blue, teal, violet, amber, rose).
        pub section: [Color32; 5],
    }

    impl Tokens {
        pub fn get(ctx: &egui::Context) -> Self {
            Self::from_visuals(&ctx.global_style().visuals)
        }

        pub fn from_visuals(v: &egui::Visuals) -> Self {
            let dark = v.dark_mode;
            let text = v.text_color();
            let card = v.window_fill;
            let accent = v.selection.bg_fill;
            Tokens {
                dark,
                card,
                border: v.widgets.noninteractive.bg_stroke.color,
                divider: mix(card, text, 0.12),
                text,
                text_muted: v.weak_text_color(),
                icon: mix(card, text, 0.8),
                hover: v.widgets.hovered.weak_bg_fill,
                pressed: v.widgets.active.weak_bg_fill,
                accent,
                field: v.text_edit_bg_color(),
                page_shadow: Color32::from_black_alpha(if dark { 110 } else { 45 }),
                group_fill: if dark { mix(card, Color32::WHITE, 0.03) } else { mix(card, Color32::BLACK, 0.015) },
                preview_fill: if dark { mix(card, Color32::BLACK, 0.25) } else { mix(card, Color32::BLACK, 0.07) },
                section: [
                    Color32::from_rgb(0x3b, 0x6f, 0xd8),
                    Color32::from_rgb(0x1c, 0x93, 0x8a),
                    Color32::from_rgb(0x7c, 0x55, 0xd6),
                    Color32::from_rgb(0xc9, 0x86, 0x1a),
                    Color32::from_rgb(0xc8, 0x4a, 0x72),
                ],
            }
        }

        /// A section's header band: its hue faded into the card.
        pub fn section_band(&self, hue: Color32) -> Color32 {
            mix(self.card, hue, if self.dark { 0.18 } else { 0.12 })
        }

        /// Fill and text colour of a selected item.
        pub fn selected_pair(&self) -> (Color32, Color32) {
            (self.accent, Color32::WHITE)
        }
    }

    /// `a` blended towards `b` by `k` (0 = a, 1 = b).
    pub fn mix(a: Color32, b: Color32, k: f32) -> Color32 {
        let k = if k.is_finite() { k.clamp(0.0, 1.0) } else { 0.0 };
        let l = |x: u8, y: u8| (f32::from(x) + (f32::from(y) - f32::from(x)) * k).round().clamp(0.0, 255.0) as u8;
        Color32::from_rgba_unmultiplied(l(a.r(), b.r()), l(a.g(), b.g()), l(a.b(), b.b()), l(a.a(), b.a()))
    }

    /// A pointing hand over a clickable control.
    pub fn hand(resp: egui::Response) -> egui::Response {
        resp.on_hover_cursor(egui::CursorIcon::PointingHand)
    }
}

pub mod widgets {
    use egui::{Align2, Color32, CornerRadius, Rect, Response, Sense, Stroke, vec2};

    use super::theme::{self, Tokens};

    /// Padding inside every modal.
    const DIALOG_PAD_X: i8 = 20;
    const DIALOG_PAD_Y: i8 = 16;

    fn dialog_frame(ctx: &egui::Context) -> egui::Frame {
        let t = Tokens::get(ctx);
        egui::Frame::new()
            .fill(t.card)
            .stroke(Stroke::new(1.0, t.border))
            .corner_radius(CornerRadius::same(10))
            .inner_margin(egui::Margin::symmetric(DIALOG_PAD_X, DIALOG_PAD_Y))
            .shadow(ctx.global_style().visuals.window_shadow)
    }

    /// A modal with the card fill, a 10-point corner and room around its contents.
    pub fn show_modal<R>(ctx: &egui::Context, id: &str, content: impl FnOnce(&mut egui::Ui) -> R) -> egui::ModalResponse<R> {
        egui::Modal::new(egui::Id::unique(("pedeefe-modal", id))).frame(dialog_frame(ctx)).show(ctx, content)
    }

    /// A rounded button; `primary` fills it with the accent colour.
    pub fn pill_button(ui: &mut egui::Ui, label: &str, primary: bool) -> Response {
        let t = Tokens::get(ui.ctx());
        let font = theme::medium(12.5);
        let text_color = if primary { Color32::WHITE } else { t.text };
        let galley = ui.painter().layout_no_wrap(label.to_owned(), font, text_color);
        let w = galley.size().x;
        let (rect, resp) = ui.allocate_exact_size(vec2(w + 26.0, 28.0), Sense::click());
        resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, ui.is_enabled(), label));
        let enabled = ui.is_enabled();
        let (fill, stroke) = if primary {
            let fill = if resp.is_pointer_button_down_on() {
                t.accent.lerp_to_gamma(Color32::BLACK, 0.22)
            } else if resp.hovered() {
                t.accent.lerp_to_gamma(Color32::WHITE, 0.08)
            } else {
                t.accent
            };
            (if enabled { fill } else { t.accent.gamma_multiply(0.45) }, Stroke::NONE)
        } else {
            let fill = if resp.is_pointer_button_down_on() {
                t.pressed
            } else if resp.hovered() {
                t.hover
            } else {
                t.card
            };
            (fill, Stroke::new(1.0, t.border))
        };
        ui.painter().rect(rect, CornerRadius::same(14), fill, stroke, egui::StrokeKind::Inside);
        let color = if enabled { text_color } else { text_color.gamma_multiply(0.6) };
        ui.painter().galley(rect.center() - galley.size() / 2.0, galley, color);
        if enabled { theme::hand(resp) } else { resp }
    }

    const CHECKBOX_RADIUS: u8 = 3;

    /// A checkbox whose box is an outlined rounded square.
    pub fn checkbox<'a>(checked: &'a mut bool, atoms: impl egui::IntoAtoms<'a>) -> impl egui::Widget + 'a {
        #[allow(clippy::disallowed_methods, clippy::disallowed_types, reason = "PeDeeFe's dialogs style the box here")]
        let widget = egui::Checkbox::new(checked, atoms);
        toggle(widget, Some(CHECKBOX_RADIUS))
    }

    /// A radio button with an outline and a fill, like [`checkbox`].
    pub fn radio<'a>(selected: bool, atoms: impl egui::IntoAtoms<'a>) -> impl egui::Widget + 'a {
        #[allow(clippy::disallowed_methods, clippy::disallowed_types, reason = "PeDeeFe's dialogs style the circle here")]
        let widget = egui::RadioButton::new(selected, atoms);
        toggle(widget, None)
    }

    /// [`radio`] selected while `*current == alternative`; a click selects it.
    pub fn radio_value<'a, V: PartialEq>(ui: &mut egui::Ui, current: &mut V, alternative: V, atoms: impl egui::IntoAtoms<'a>) -> Response {
        let mut response = ui.add(radio(*current == alternative, atoms));
        if response.clicked() && *current != alternative {
            *current = alternative;
            response.mark_changed();
        }
        response
    }

    fn toggle<'a>(widget: impl egui::Widget + 'a, radius: Option<u8>) -> impl egui::Widget + 'a {
        move |ui: &mut egui::Ui| {
            ui.scope(|ui| {
                let t = Tokens::get(ui.ctx());
                let w = &mut ui.visuals_mut().widgets;
                if let Some(radius) = radius {
                    for v in [&mut w.noninteractive, &mut w.inactive, &mut w.hovered, &mut w.active, &mut w.open] {
                        v.corner_radius = CornerRadius::same(radius);
                    }
                }
                if w.inactive.bg_stroke.is_empty() {
                    w.inactive.bg_stroke = Stroke::new(1.0, t.border);
                }
                if w.hovered.bg_stroke.is_empty() {
                    w.hovered.bg_stroke = Stroke::new(1.0, t.text_muted);
                }
                ui.add(widget)
            })
            .inner
        }
    }

    /// A titled panel for one section of a dialog: a header band tinted with the section's `hue`,
    /// then the content inside a rounded border. Returns what `add` returns.
    pub fn group<R>(ui: &mut egui::Ui, title: &str, hue: Color32, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
        let t = Tokens::get(ui.ctx());
        group_with(
            ui,
            hue,
            |ui| {
                ui.label(egui::RichText::new(title).font(theme::semibold(13.5)).color(t.text));
            },
            add,
        )
    }

    /// [`group`] with its own header row (after the marker bar).
    pub fn group_with<R>(ui: &mut egui::Ui, hue: Color32, header: impl FnOnce(&mut egui::Ui), add: impl FnOnce(&mut egui::Ui) -> R) -> R {
        let t = Tokens::get(ui.ctx());
        let r = 8;
        egui::Frame::new()
            .fill(t.group_fill)
            .stroke(Stroke::new(1.0, t.border))
            .corner_radius(CornerRadius::same(r))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                let spacing = ui.spacing().item_spacing;
                ui.spacing_mut().item_spacing.y = 0.0;
                egui::Frame::new()
                    .fill(t.section_band(hue))
                    .corner_radius(CornerRadius { nw: r - 1, ne: r - 1, sw: 0, se: 0 })
                    .inner_margin(egui::Margin { left: 10, right: 12, top: 6, bottom: 6 })
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing = spacing;
                            let (bar, _) = ui.allocate_exact_size(vec2(4.0, 15.0), Sense::hover());
                            ui.painter().rect_filled(bar, CornerRadius::same(2), hue);
                            header(ui);
                        });
                    });
                egui::Frame::new()
                    .inner_margin(egui::Margin { left: 12, right: 12, top: 8, bottom: 10 })
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.spacing_mut().item_spacing = spacing;
                        add(ui)
                    })
                    .inner
            })
            .inner
    }

    /// A segmented control: one strip of buttons, the selected one filled. Returns the index of
    /// the segment clicked.
    pub fn segmented(ui: &mut egui::Ui, id_salt: &str, labels: &[&str], selected: usize) -> Option<usize> {
        let t = Tokens::get(ui.ctx());
        let font = theme::medium(13.0);
        let bold = theme::semibold(13.0);
        let widths = segment_widths(ui, labels);
        let total: f32 = widths.iter().sum::<f32>() + 4.0;
        let (strip, _) = ui.allocate_exact_size(vec2(total, 32.0), Sense::hover());
        ui.painter().rect(strip, CornerRadius::same(8), t.field, Stroke::new(1.0, t.border), egui::StrokeKind::Inside);
        let (sel_fill, sel_text) = t.selected_pair();
        let mut clicked = None;
        let mut x = strip.left() + 2.0;
        for (i, (label, w)) in labels.iter().zip(&widths).enumerate() {
            let seg = Rect::from_min_size(egui::pos2(x, strip.top() + 2.0), vec2(*w, strip.height() - 4.0));
            x += w;
            let resp = ui.interact(seg, egui::Id::unique((id_salt, i)), Sense::click());
            let on = i == selected;
            resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, ui.is_enabled(), on, *label));
            if on {
                ui.painter().rect(seg, CornerRadius::same(6), sel_fill, Stroke::NONE, egui::StrokeKind::Inside);
            } else if resp.hovered() {
                ui.painter().rect_filled(seg, CornerRadius::same(6), t.hover);
            }
            if i + 1 < labels.len() && !on && i + 1 != selected {
                let sx = seg.right();
                ui.painter().line_segment([egui::pos2(sx, seg.top() + 7.0), egui::pos2(sx, seg.bottom() - 7.0)], Stroke::new(1.0, t.border));
            }
            let (f, c) = if on { (bold.clone(), sel_text) } else { (font.clone(), if resp.hovered() { t.text } else { t.text_muted }) };
            ui.painter().text(seg.center(), Align2::CENTER_CENTER, *label, f, c);
            if resp.clicked() {
                clicked = Some(i);
            }
        }
        clicked
    }

    fn segment_widths(ui: &egui::Ui, labels: &[&str]) -> Vec<f32> {
        let t = Tokens::get(ui.ctx());
        let bold = theme::semibold(13.0);
        labels.iter().map(|l| ui.painter().layout_no_wrap((*l).to_owned(), bold.clone(), t.text).size().x + 28.0).collect()
    }

    /// The width [`segmented`] takes for `labels`.
    pub fn segmented_width(ui: &egui::Ui, labels: &[&str]) -> f32 {
        segment_widths(ui, labels).iter().sum::<f32>() + 4.0
    }

    /// PeDeeFe's icon at `size` points.
    pub fn app_icon(ui: &mut egui::Ui, size: f32) -> Response {
        ui.add(
            egui::Image::from_bytes("bytes://pedeefe-icon.svg", include_bytes!("../../../assets/brand/pedeefe/logo/pedeefe-icon.svg"))
                .fit_to_exact_size(vec2(size, size))
                .alt_text(tl!("PeDeeFe icon")),
        )
    }
}
