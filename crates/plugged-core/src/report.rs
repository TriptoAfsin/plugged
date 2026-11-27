// SPDX-License-Identifier: AGPL-3.0-or-later

//! Report export (SPECIFICATION.md F51): Markdown, JSON and CSV. Serials and
//! volume labels are never in the model, so they can't leak from here.

use crate::issues::Issue;
use crate::model::Snapshot;

fn speed(s: Option<crate::Speed>) -> String {
    s.map(|s| s.short()).unwrap_or_else(|| "—".into())
}

pub fn markdown(snap: &Snapshot, issues: &[Issue]) -> String {
    let mut out = String::from("# Plugged report\n\n");
    if !issues.is_empty() {
        out.push_str("## Issues\n\n");
        for i in issues {
            out.push_str(&format!("- **{}**: {}\n", i.kind.label(), i.title));
        }
        out.push('\n');
    }
    out.push_str(
        "## Devices\n\n| Device | Kind | Bus | Running at | Capable of |\n|---|---|---|---|---|\n",
    );
    for d in snap.visible() {
        out.push_str(&format!(
            "| {} | {} | {} | {} | {} |\n",
            d.name.replace('|', "/"),
            d.kind.group(),
            d.bus_label,
            speed(d.running),
            speed(d.capable)
        ));
    }
    out
}

pub fn json(snap: &Snapshot, issues: &[Issue]) -> String {
    let v = serde_json::json!({ "devices": snap.visible().collect::<Vec<_>>(), "ports": snap.ports, "board": snap.board, "issues": issues });
    serde_json::to_string_pretty(&v).unwrap_or_default()
}

pub fn csv(snap: &Snapshot) -> String {
    let q = |s: &str| format!("\"{}\"", s.replace('"', "\"\""));
    let mut out = String::from("name,kind,bus,running,capable,vendor_id,product_id\n");
    for d in snap.visible() {
        out.push_str(&format!(
            "{},{},{},{},{},{},{}\n",
            q(&d.name),
            q(d.kind.group()),
            q(&d.bus_label),
            q(&speed(d.running)),
            q(&speed(d.capable)),
            d.vendor_id.map(|v| format!("{v:04x}")).unwrap_or_default(),
            d.product_id.map(|v| format!("{v:04x}")).unwrap_or_default(),
        ));
    }
    out
}
