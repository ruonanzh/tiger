#![cfg(feature = "vic3")]

use std::fs;
use std::path::Path;
use tiger_lib::{Everything, Game, take_reports};

fn scan(root: &Path, version: &str) -> Vec<String> {
    let mut data = Everything::new(None, None, None, None, root, Vec::new()).unwrap();
    data.set_vic3_game_version(Some(version));
    data.load_all();
    data.validate_all();
    take_reports().into_iter().map(|(r, _)| r.msg.to_string()).collect()
}

#[test]
fn vic3_153_checks_nested_fields_and_quoted_scope_parameters() {
    Game::set(Game::Vic3).unwrap();
    let root = std::env::temp_dir().join(format!("vic3-153-{}", std::process::id()));
    let write = |path: &str, text: &str| {
        let path = root.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, format!("\u{feff}{text}")).unwrap();
    };
    write(
        "common/state_traits/probe.txt",
        "probe = { technology_modifier = { technologies = { bad_technology } modifier = { bad_state_modifier = 5 } } }",
    );
    write(
        "common/buildings/probe.txt",
        "probe = { can_downsize = { bad_downsize_trigger = yes } }",
    );
    write("common/interest_tier_types/probe.txt", "probe = { neighbor_involvement = 300 }");
    write(
        "common/defines/probe.txt",
        "NCountry = { CONSTRUCTION_QUEUE_INCREMENT_BULK_MEDIUM = 25 }",
    );
    write(
        "common/scripted_triggers/probe.txt",
        r#"probe_comparison = { "ai_army_comparison($TARGET$)" > 0 }"#,
    );
    write(
        "common/law_groups/probe.txt",
        "probe = { change_allowed_trigger = { probe_comparison = { TARGET = bad_country_scope } } }",
    );
    write(
        "gui/probe.gui",
        r#"template probe {
    visible = "[BuildingBrowserPanel.IsBulkActionAllActive('privatization')]"
    visible = "[Country.HasYearOfGDPHistory]"
    visible = "[GreaterThan_int32(ConstructionAmountMenuItem.GetAmount, '(int32)0')]"
    visible = "[Market.IsBulkActionAllActive('privatization')]"
    visible = "[BuildingBrowserPanel.IsBulkActionNoneActive]"
    visible = "[Not(Country.GetGDPGrowthOverPastYear)]"
}"#,
    );
    let previous = scan(&root, "1.15.2");
    let current = scan(&root, "1.15.3");
    for name in [
        "technology_modifier",
        "can_downsize",
        "neighbor_involvement",
        "HasYearOfGDPHistory",
        "ConstructionAmountMenuItem",
        "CONSTRUCTION_QUEUE_INCREMENT_BULK_MEDIUM",
    ] {
        assert!(previous.iter().any(|s| s.contains(name)), "{previous:?}");
        assert!(!current.iter().any(|s| s.contains(name)), "{current:?}");
    }
    for name in [
        "bad_technology",
        "modifier type definition does not exist",
        "bad_downsize_trigger",
        "bad_country_scope",
    ] {
        assert!(current.iter().any(|s| s.contains(name)), "{current:?}");
    }
    assert!(!current.iter().any(|s| s.contains("$TARGET$")), "{current:?}");
    for message in [
        "IsBulkActionAllActive cannot follow a Market",
        "IsBulkActionNoneActive takes 1",
        "GetGDPGrowthOverPastYear returns CFixedPoint",
    ] {
        assert!(current.iter().any(|s| s.contains(message)), "{current:?}");
    }
    write(
        "common/law_groups/probe.txt",
        "probe = { change_allowed_trigger = { probe_comparison = { TARGET = root } } }",
    );
    let repaired = scan(&root, "1.15.3");
    assert!(
        !repaired.iter().any(|s| s.contains("TARGET") || s.contains("bad_country_scope")),
        "{repaired:?}"
    );
    fs::remove_dir_all(root).unwrap();
}
