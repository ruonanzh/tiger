use std::fs;

use tiger_lib::{Everything, Game, Severity, take_reports};

#[test]
fn vic3_diagnostics_preserve_errors_and_point_to_related_definitions() {
    Game::set(Game::Vic3).unwrap();
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    let write = |path: &str, text: &str| {
        let path = root.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, format!("\u{feff}{text}")).unwrap();
    };
    let terrain = "common/terrain/probe.txt";
    let chain = "common/tutorial_lesson_chains/probe.txt";
    let bars = "common/scripted_progress_bars/probe.txt";
    write(
        terrain,
        "farmland_wheat = {}\nfarmland_rye = {}\nrocky_coast = {}\nhills = {}\nbills = {}",
    );
    write(chain, "guide = {\n save_progress_in_gamestate = no\n}");
    write(
        "common/tutorial_lessons/probe.txt",
        "lesson = {\n chain = guide\n step = {\n pause_game = yes\n }\n}",
    );
    write(bars, "probe = {\n name = a desc = b\n default_bad = yes\n default = yes\n}");
    write(
        "common/scripted_triggers/probe.txt",
        r#"province_probe = {
        has_terrain = farmlands
        has_terrain = coast_rocky
        has_terrain = rocky_coats
        has_terrain = rocky_cost
        has_terrain = rocky_coastt
        has_terrain = rocky_coast
        has_terrain = mills
    }
    country_probe = {
        country_has_building_group_levels = {
            target = bt:building_example
            value >= 1
        }
    }"#,
    );
    let scan = || {
        let mut data = Everything::new(None, None, None, None, root, Vec::new()).unwrap();
        data.set_vic3_game_version(Some("1.15.3"));
        data.load_all();
        data.validate_all();
        take_reports()
    };
    let reports = scan();
    let lookup = |text: &str| {
        reports
            .iter()
            .find(|(m, _)| m.severity == Severity::Error && m.msg.contains(text))
            .unwrap_or_else(|| panic!("missing {text}: {reports:?}"))
    };
    for key in ["coast_rocky", "rocky_coats", "rocky_cost", "rocky_coastt"] {
        let (meta, _) = lookup(&format!("terrain {key} not defined"));
        assert!(meta.info.as_deref().unwrap().contains("rocky_coast"));
    }
    assert!(lookup("terrain mills not defined").0.info.is_none());
    assert!(!reports.keys().any(|m| m.msg.contains("terrain rocky_coast not defined")));
    assert_eq!(
        lookup("terrain farmlands not defined").0.info.as_deref(),
        Some("Related terrain keys: farmland_rye, farmland_wheat")
    );
    for (msg, expected) in [
        ("expected exactly 1 of default", vec![1, 3, 4]),
        ("pause_game", vec![2, 2, 4]),
        ("required field `type` missing", vec![11, 12]),
    ] {
        let (_, hits) = lookup(msg);
        assert_eq!(hits.len(), 1);
        let frames = hits.iter().next().unwrap();
        let mut lines: Vec<_> = frames.iter().map(|p| p.loc.line).collect();
        lines.sort_unstable();
        assert_eq!(lines, expected, "{msg}");
        if msg == "pause_game" {
            assert!(
                frames
                    .iter()
                    .any(|p| p.loc.pathname().to_string_lossy().replace('\\', "/") == chain)
            );
        }
    }
    write(chain, "guide = { save_progress_in_gamestate = yes }");
    write(bars, "probe = { name = a desc = b default_bad = yes }");
    write(terrain, "hills = {}\nfarmlands = {}");
    let repaired = scan();
    assert!(!repaired.keys().any(|m| m.msg.contains("pause_game")
        || m.msg.contains("expected exactly 1 of default")
        || m.msg.contains("terrain farmlands not defined")));
    assert!(repaired.keys().any(|m| m.msg.contains("terrain mills not defined")
        && m.info.as_deref().is_some_and(|s| s.contains("hills"))));
    assert!(
        repaired
            .keys()
            .any(|m| m.msg.contains("terrain coast_rocky not defined") && m.info.is_none())
    );
}
