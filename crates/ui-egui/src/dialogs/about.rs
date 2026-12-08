//! Help ▸ About: the framework's hosted About dialog over BrucitePDF's info and credits.

use craft::behavior::IconId;
use craft::ui::patterns::form_dialogs::{AboutImage, AboutInfo, AboutLink, AboutTab, HostedAbout};

use crate::{PdfCraftApp, brand};

/// What the About tab shows: BrucitePDF's name, blurb and version, the Norite Suite lockup, and links.
fn info() -> AboutInfo {
    let info = AboutInfo::new(
        "BrucitePDF",
        tl!("A fast, local, private PDF editor — part of the Norite Suite."),
        pdfcraft_engine::build_info::version(),
    )
    .mark(AboutImage::svg("BrucitePDF", brand::ICON_SVG))
    .part_of(AboutImage::svg("Norite", brand::NORITE_LOCKUP_LIGHT).dark(brand::NORITE_LOCKUP_DARK))
    .built_with(
        "Based on PdfCraft (MIT OR Apache-2.0) · Rendering: hayro · UI: egui · Icons: Lucide (ISC) · Fonts: Inter, JetBrains Mono, Dancing Script (OFL)",
    );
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
    fn about_links_keep_their_icons_and_destinations() {
        let info = super::info();
        assert_eq!(info.links.len(), pdfcraft_engine::links::LINKS.len());
        for (shown, expected) in info.links.iter().zip(pdfcraft_engine::links::LINKS) {
            assert_eq!(shown.url, expected.url);
            assert_eq!(shown.icon, Some(craft::behavior::IconId::new(expected.icon)));
        }
    }
}
