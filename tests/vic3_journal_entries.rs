#![cfg(feature = "vic3")]

use std::fs;
use std::path::Path;
use tiger_lib::{Everything, Game, Severity, take_reports};

fn scan(root: &Path, version: &str) -> Vec<(Severity, String, u32)> {
    let mut data = Everything::new(None, None, None, None, root, Vec::new()).unwrap();
    data.set_vic3_game_version(Some(version));
    data.load_all();
    data.validate_all();
    let mut results = Vec::new();
    for (report, occurrences) in take_reports() {
        for pointers in occurrences {
            results.push((report.severity, report.msg.to_string(), pointers[0].loc.line));
        }
    }
    results
}

#[test]
fn journal_entry_diagnostics_follow_the_effective_definition() {
    Game::set(Game::Vic3).unwrap();
    let root = std::env::temp_dir().join(format!("vic3-je-{}", std::process::id()));
    let dir = root.join("common/journal_entries");
    fs::create_dir_all(&dir).unwrap();
    let file = dir.join("probe.txt");
    let write = |body: &str| fs::write(&file, format!("\u{feff}{body}")).unwrap();
    let legacy =
        ["complete", "on_complete", "fail", "on_fail", "invalid", "on_invalid", "on_timeout"];
    let script = legacy.map(|field| format!("{field} = {{}}")).join("\n");
    write(&format!(
        "je_old = {{\n{script}\ntransferable = yes\nis_shown_when_inactive = {{ always = no }}\n}}\nje_empty = {{ activation_description = {{}} }}"
    ));
    let relevant = |(_, msg, _): &(_, String, _)| {
        msg.contains("an `outcome` block in journal entries")
            || msg.contains("remove `transferable")
            || msg.contains("missing or empty `activation_description")
    };
    assert!(!scan(&root, "1.15.2").iter().any(relevant));
    let found = scan(&root, "1.15.3");
    assert_eq!(found.iter().filter(|r| relevant(r)).count(), 10, "{found:?}");
    for (i, field) in legacy.iter().enumerate() {
        assert!(found.iter().any(|(s, m, l)| *s == Severity::Error
            && m.starts_with(&format!("`{field}` has been replaced"))
            && *l == i as u32 + 2));
    }
    assert!(
        found
            .iter()
            .any(|(s, m, l)| *s == Severity::Warning && *l == 9 && m.contains("transferable"))
    );
    for line in [1, 12] {
        assert!(found.iter().any(|(s, m, l)| *s == Severity::Tips
            && *l == line
            && m.contains("activation_description")));
    }

    write(
        r#"je_ok = { activation_description = { always = no } transferable = yes
        is_shown_when_inactive = {} timeout = 12
        outcome = { flags = { timeout hidden } conclusion_desc = test effect = {} }
        immediate = { set_variable = { name = invalid value = 1 } }
    }
    je_visible = { activation_description = { always = yes } transferable = no
        is_shown_when_inactive = { always = no } }
    je_replace = { invalid = {} }
    REPLACE:je_replace = { activation_description = { always = yes } }
    INJECT:je_visible = { possible = { always = no } }"#,
    );
    let repaired = scan(&root, "1.15.3");
    assert!(!repaired.iter().any(relevant), "{repaired:?}");
    write(
        "je_base = { activation_description = { always = yes } transferable = yes }\nINJECT:je_base = { is_shown_when_inactive = { always = yes } }",
    );
    let merged = scan(&root, "1.15.3");
    assert_eq!(merged.iter().filter(|r| relevant(r)).count(), 1, "{merged:?}");
    assert!(merged.iter().any(|(s, m, _)| *s == Severity::Warning && m.contains("transferable")));

    write(
        r#"je_filter = {
    activation_description = { always = yes }
    disable_evaluation = { NOT = { this = root } }
    disable_evaluaton = { always = yes }
}
je_invalid = {
    activation_description = { always = yes }
    disable_evaluation = { unknown_qa_trigger = yes }
}
je_global = {
    context = none
    activation_description = { always = yes }
    disable_evaluation = { always = yes }
}"#,
    );
    let previous = scan(&root, "1.15.2");
    assert!(previous.iter().any(|(_, m, l)| *l == 3 && m.contains("disable_evaluation")));
    let current = scan(&root, "1.15.3");
    assert!(!current.iter().any(|(_, _, l)| *l == 3), "{current:?}");
    for (line, name) in
        [(4, "disable_evaluaton"), (8, "unknown_qa_trigger"), (13, "disable_evaluation")]
    {
        assert!(current.iter().any(|(_, m, l)| *l == line && m.contains(name)), "{current:?}");
    }
    fs::remove_dir_all(root).unwrap();
}
