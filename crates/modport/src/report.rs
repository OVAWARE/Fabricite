//! The conversion report: what translated, what the bridge answers, and every gap, per mod.

use std::fmt::Write as _;

use crate::emit::Stats;
use crate::model::Batch;

fn percent(part: usize, whole: usize) -> String {
    if whole == 0 {
        return "n/a".to_owned();
    }
    format!("{:.1}%", part as f64 * 100.0 / whole as f64)
}

pub fn summary_line(name: &str, stats: &Stats) -> String {
    format!(
        "{name:<40} classes {:>5}  methods {:>6} translated {:>6}  calls out {:>6} bridged {:>6}  mixin injectors {:>4} (woven {}/{}, vanilla bound {}/{})",
        stats.classes,
        stats.methods,
        percent(stats.translated, stats.methods - stats.methods.saturating_sub(stats.translated + stats.failed.len()) .min(stats.methods)),
        stats.calls_external,
        percent(stats.calls_bridged, stats.calls_external),
        stats.injectors,
        stats.injectors_applied,
        stats.injectors_woven,
        stats.injectors_bound,
        stats.injectors_vanilla,
    )
}

pub fn markdown(batch: &Batch, stats: &[Stats], problems: &[Vec<String>], top: usize) -> String {
    let mut out = String::from("# calcite-modport conversion report\n\n");
    let mut total = Stats::default();
    for stat in stats {
        total.add(stat);
    }
    let translatable = total.translated + total.failed.len();
    let _ = writeln!(out, "| Mod | Loader | Classes | Methods translated | Calls bridged | Fields bridged | Mixin injectors woven | Vanilla injectors bound |");
    let _ = writeln!(out, "|---|---|---:|---:|---:|---:|---:|---:|");
    for (jar, stat) in batch.mods.iter().zip(stats) {
        let _ = writeln!(
            out,
            "| {} {} | {:?} | {} | {} / {} ({}) | {} / {} ({}) | {} / {} ({}) | {} / {} | {} / {} |",
            jar.id,
            jar.version,
            jar.loader,
            stat.classes,
            stat.translated,
            stat.translated + stat.failed.len(),
            percent(stat.translated, stat.translated + stat.failed.len()),
            stat.calls_bridged,
            stat.calls_external,
            percent(stat.calls_bridged, stat.calls_external),
            stat.fields_bridged,
            stat.fields_external,
            percent(stat.fields_bridged, stat.fields_external),
            stat.injectors_applied,
            stat.injectors_woven,
            stat.injectors_bound,
            stat.injectors_vanilla,
        );
    }
    let _ = writeln!(
        out,
        "| **All** | | {} | {} / {} ({}) | {} / {} ({}) | {} / {} ({}) | {} / {} | {} / {} |\n",
        total.classes,
        total.translated,
        translatable,
        percent(total.translated, translatable),
        total.calls_bridged,
        total.calls_external,
        percent(total.calls_bridged, total.calls_external),
        total.fields_bridged,
        total.fields_external,
        percent(total.fields_bridged, total.fields_external),
        total.injectors_applied,
        total.injectors_woven,
        total.injectors_bound,
        total.injectors_vanilla,
    );
    let _ = writeln!(out, "Reachable methods converted: {} (unreachable, left out: {}).", total.methods, total.unreachable);
    let _ = writeln!(out, "Bytecode instructions translated: {}. Instructions that use game client classes (they fail with NoClassDefFoundError if reached, as on a dedicated server): {}. Methods of client-only classes: {}. Client-only mixins skipped: {}.\n", total.instructions, total.client_references, total.client_methods, total.client_mixins_skipped);
    if !total.failed.is_empty() {
        let _ = writeln!(out, "## Methods that did not translate ({})\n", total.failed.len());
        for failure in total.failed.iter().take(top) {
            let _ = writeln!(out, "- {failure}");
        }
        out.push('\n');
    }
    let section = |out: &mut String, title: &str, map: &std::collections::BTreeMap<String, usize>| {
        if map.is_empty() {
            return;
        }
        let mut entries: Vec<(&String, &usize)> = map.iter().collect();
        entries.sort_by(|left, right| right.1.cmp(left.1).then(left.0.cmp(right.0)));
        let _ = writeln!(out, "## {title} ({} distinct, {} uses)\n", entries.len(), map.values().sum::<usize>());
        for (key, count) in entries.into_iter().take(top) {
            let _ = writeln!(out, "- {count} × `{key}`");
        }
        out.push('\n');
    };
    section(&mut out, "Calls with no bridge yet", &total.unbridged);
    section(&mut out, "Fields with no bridge yet", &total.unbridged_fields);
    section(&mut out, "Vanilla mixin targets with no Calcite site", &total.unbound);
    section(&mut out, "Unsupported invokedynamic bootstraps", &total.dynamic_unsupported);
    if !total.not_applied.is_empty() {
        let _ = writeln!(out, "## Woven injectors that matched nothing ({})\n", total.not_applied.len());
        for entry in total.not_applied.iter().take(top) {
            let _ = writeln!(out, "- {entry}");
        }
        out.push('\n');
    }
    for (jar, problems) in batch.mods.iter().zip(problems) {
        if !problems.is_empty() || !jar.mixin_plugins.is_empty() {
            let _ = writeln!(out, "## {} notes\n", jar.id);
            for problem in problems {
                let _ = writeln!(out, "- {problem}");
            }
            for plugin in &jar.mixin_plugins {
                let _ = writeln!(out, "- mixin config plugin `{plugin}` decides at run time which mixins apply; every mixin was applied");
            }
            out.push('\n');
        }
    }
    out
}
