/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/11 15:18:28.933335
+ Revised: 	2026/12/27 03:23:05.076017
*/

//! Embedded images: the approved mascot, the Breren logo, the languages' flags and the interface icons, so a built app
//! needs no asset folder; and the cache of pictures resampled per size the mascot and the
//! account's picture share.

mod branding;
mod flags;
pub mod frames;
mod icons;
mod mascot;
#[cfg(test)]
mod tests;

pub use branding::breren_logo;
pub use flags::flag;
pub use icons::Icon;
pub use mascot::mascot;

use gpui::{AssetSource, SharedString};
use std::borrow::Cow;

pub struct Assets;

impl AssetSource for Assets {
    fn load(&self, path: &str) -> gpui::Result<Option<Cow<'static, [u8]>>> {
        Ok(files()
            .find(|(asset, _)| *asset == path)
            .map(|(_, bytes)| Cow::Borrowed(bytes)))
    }

    fn list(&self, path: &str) -> gpui::Result<Vec<SharedString>> {
        Ok(files()
            .map(|(asset, _)| asset)
            .filter(|asset| asset.starts_with(path))
            .map(SharedString::from)
            .collect())
    }
}

/// Every embedded file, by asset path.
fn files() -> impl Iterator<Item = (&'static str, &'static [u8])> {
    Icon::ALL
        .iter()
        .map(|icon| (icon.path(), icon.bytes()))
        .chain(branding::FILES)
        .chain(flags::FILES)
}
