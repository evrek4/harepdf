//! Help ▸ About: the framework's hosted About dialog over the app's info and the baked credits.

use craft::ui::patterns::form_dialogs::{AboutImage, AboutInfo, AboutTab, HostedAbout};

use crate::PdfCraftApp;

/// The HarePDF mark; the framework draws it through its SVG picture.
const MARK: &[u8] = include_bytes!("../../../../assets/app-icon/harepdf.svg");

/// What the About tab shows: HarePDF's name, blurb and version.
fn info() -> AboutInfo {
    let info = AboutInfo::new(
        "HarePDF",
        tl!("HarePDF — based on PdfCraft (MIT OR Apache-2.0)."),
        pdfcraft_engine::build_info::version(),
    )
    .mark(AboutImage::svg("HarePDF", MARK))
    .built_with("Rendering: hayro (bootstrap) · UI: egui · Icons: Lucide (ISC) · Fonts: Inter, JetBrains Mono, Dancing Script (OFL)");
    info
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
