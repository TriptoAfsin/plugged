// SPDX-License-Identifier: AGPL-3.0-or-later

//! Vendor and product names from the pci.ids and usb.ids databases the
//! system already has (Linux: hwdata or pciutils/usbutils). Read-only files;
//! nothing is downloaded (AGENTS.md §2 rule 11).

#![allow(dead_code)]

use std::collections::HashMap;

#[derive(Default)]
pub struct Ids {
    vendors: HashMap<u16, String>,
    products: HashMap<(u16, u16), String>,
}

impl Ids {
    /// Parse the first of `paths` that exists.
    pub fn load(paths: &[&str]) -> Ids {
        paths
            .iter()
            .find_map(|p| std::fs::read(p).ok())
            .map(|b| Ids::parse(&String::from_utf8_lossy(&b)))
            .unwrap_or_default()
    }

    /// The format: a vendor line "1022  Advanced Micro Devices, Inc.", then
    /// its devices indented by one tab, sub-devices by two. Class lists
    /// ("C 03 ...") end the vendor section.
    pub fn parse(text: &str) -> Ids {
        let mut ids = Ids::default();
        let mut vendor: Option<u16> = None;
        for line in text.lines() {
            if line.starts_with('#') || line.trim().is_empty() {
                continue;
            }
            if line.starts_with("C ") {
                break;
            }
            if let Some(rest) = line.strip_prefix('\t') {
                if rest.starts_with('\t') {
                    continue;
                }
                if let (Some(v), Some((id, name))) = (vendor, rest.split_once("  "))
                    && let Ok(d) = u16::from_str_radix(id.trim(), 16)
                {
                    ids.products.insert((v, d), name.trim().to_string());
                }
            } else if let Some((id, name)) = line.split_once("  ") {
                vendor = u16::from_str_radix(id.trim(), 16).ok();
                if let Some(v) = vendor {
                    ids.vendors.insert(v, name.trim().to_string());
                }
            }
        }
        ids
    }

    pub fn vendor(&self, v: u16) -> Option<&str> {
        self.vendors.get(&v).map(String::as_str)
    }

    /// A readable name: "NVIDIA GeForce RTX 3070" from
    /// "NVIDIA Corporation" + "GA104 [GeForce RTX 3070]".
    pub fn name(&self, v: u16, d: u16) -> Option<String> {
        let product = self.products.get(&(v, d))?;
        let vendor = self.vendor(v).map(short_vendor).unwrap_or_default();
        let model = match (product.find('['), product.rfind(']')) {
            (Some(a), Some(b)) if b > a + 1 => product[a + 1..b].to_string(),
            _ => product.clone(),
        };
        Some(
            if vendor.is_empty() || model.to_lowercase().starts_with(&vendor.to_lowercase()) {
                model
            } else {
                format!("{vendor} {model}")
            },
        )
    }
}

/// "Advanced Micro Devices, Inc. [AMD/ATI]" → "AMD"; "Intel Corporation" → "Intel".
pub fn short_vendor(v: &str) -> String {
    if let (Some(a), Some(b)) = (v.find('['), v.rfind(']'))
        && b > a + 1
    {
        return v[a + 1..b].split('/').next().unwrap_or(v).to_string();
    }
    let mut s = v.to_string();
    for tail in [
        " Corporation",
        " Corp.",
        ", Inc.",
        " Inc.",
        " Co., Ltd.",
        " Co.,Ltd.",
        " Technology",
        " Semiconductor",
        " Electronics",
        " Ltd.",
        " GmbH",
        " AG",
    ] {
        if let Some(i) = s.find(tail) {
            s.truncate(i);
        }
    }
    s.trim().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_and_names() {
        let ids = Ids::parse(
            "# comment\n10de  NVIDIA Corporation\n\t2484  GA104 [GeForce RTX 3070]\n\t\t1458 4011  sub\n1022  Advanced Micro Devices, Inc. [AMD]\n\t14dd  Raphael Root Port\nC 03  Display\n",
        );
        assert_eq!(
            ids.name(0x10de, 0x2484).as_deref(),
            Some("NVIDIA GeForce RTX 3070")
        );
        assert_eq!(
            ids.name(0x1022, 0x14dd).as_deref(),
            Some("AMD Raphael Root Port")
        );
        assert_eq!(short_vendor("Intel Corporation"), "Intel");
    }
}
