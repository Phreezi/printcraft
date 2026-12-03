//! Help ▸ About: the framework's hosted About dialog over the app's info and the baked credits.

use craft::behavior::IconId;
use craft::ui::patterns::form_dialogs::{AboutImage, AboutInfo, AboutLink, AboutTab, HostedAbout};

use crate::PdfCraftApp;

/// PeDeeFe's icon (assets/brand/pedeefe, the fork's own artwork). PeDeeFe is not an ArtCraft
/// product and shows none of its marks (NOTICE; PdfCraft's brand licence).
const MARK: &[u8] = include_bytes!("../../../../assets/brand/pedeefe/logo/pedeefe-icon.svg");

/// What the About tab shows: PeDeeFe's name, blurb and version, the credit to PdfCraft, and the
/// project links.
fn info() -> AboutInfo {
    // PeDeeFe's own wording (it doesn't claim PdfCraft's clean-room process).
    let blurb = format!(
        "{} {}. Copyright (c) 2026 ArtCraft Team and the PdfCraft contributors.",
        tl!("An open-source PDF application written in Rust. MIT OR Apache-2.0."),
        crate::i18n::credit()
    );
    let info = AboutInfo::new(pdfcraft_engine::links::APP_NAME, crate::i18n::kept(blurb), crate::updates::APP_VERSION)
        .mark(AboutImage::svg(pdfcraft_engine::links::APP_NAME, MARK))
        .built_with("Rendering: hayro (bootstrap) · UI: egui · Icons: Lucide (ISC) · Fonts: Inter, JetBrains Mono, Dancing Script (OFL)");
    info.links(pdfcraft_engine::links::LINKS.iter().map(|l| AboutLink::new(tl!(l.label).to_string(), l.url).icon(IconId::new(l.icon))))
}

impl PdfCraftApp {
    /// Opens the About window on `tab` (Help ▸ About, `help.about`).
    pub(crate) fn open_about(&mut self, tab: AboutTab) {
        crate::dialogs::host::open(self, HostedAbout::new(info(), crate::credits_data::credits()).tab(tab));
    }

    /// Opens the link the user activated in the About window, the way the `help.*` link commands do.
    pub(crate) fn about_pass(&mut self, _ctx: &egui::Context) {
        let Some(url) = self.dialogs.get_mut::<HostedAbout>().and_then(HostedAbout::take_link) else {
            return;
        };
        self.open_url(&url);
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn about_community_links_keep_their_icons_and_destinations() {
        let info = super::info();
        assert_eq!(info.links.len(), pdfcraft_engine::links::LINKS.len());
        for (shown, expected) in info.links.iter().zip(pdfcraft_engine::links::LINKS) {
            assert_eq!(shown.url, expected.url);
            assert_eq!(shown.icon, Some(craft::behavior::IconId::new(expected.icon)));
        }
    }
}
