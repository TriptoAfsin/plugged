// SPDX-License-Identifier: AGPL-3.0-or-later

//! Icons embedded in the binary, so nothing is read from disk at start-up
//! (DESIGN.md § Icons).

use gpui::{AssetSource, SharedString};
use std::borrow::Cow;

#[path = "icons_list.rs"]
mod list;

pub struct Assets;

impl AssetSource for Assets {
    fn load(&self, path: &str) -> anyhow::Result<Option<Cow<'static, [u8]>>> {
        Ok(list::ICONS
            .iter()
            .find(|(p, _)| *p == path)
            .map(|(_, b)| Cow::Borrowed(*b)))
    }

    fn list(&self, path: &str) -> anyhow::Result<Vec<SharedString>> {
        Ok(list::ICONS
            .iter()
            .filter(|(p, _)| p.starts_with(path))
            .map(|(p, _)| SharedString::from(*p))
            .collect())
    }
}

/// An embedded icon's SVG by name: `svg_bytes("refresh")`.
pub fn svg_bytes(name: &str) -> Option<&'static [u8]> {
    let path = format!("icons/{name}.svg");
    list::ICONS
        .iter()
        .find(|(p, _)| *p == path)
        .map(|(_, b)| *b)
}

/// An icon's asset path by name: `icon("ssd")`.
pub fn icon(name: &str) -> SharedString {
    SharedString::from(format!("icons/{name}.svg"))
}
