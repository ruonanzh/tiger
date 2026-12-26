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
        "probe = { can_downsize = { bad_downsize_trigger = yes } category_building_type = missing_building }",
    );
    write(
        "common/company_types/probe.txt",
        "company_probe = { can_establish_in = { is_capital = yes bad_state_trigger = yes } }",
    );
    write(
        "common/country_formation/probe.txt",
        r#"GBR = { inherit_primary_culture = {
            culture_can_have_mass_migration_to_country = scope:country
            bad_culture_trigger = yes
        } }"#,
    );
    write(
        "localization/english/probe_l_english.yml",
        "l_english:\n institution_probe: \"Institution\"\n institution_probe_desc: \"Description\"\n",
    );
    write(
        "common/institutions/probe.txt",
        r#"institution_probe = { dynamic_name = { first_valid = { triggered_desc = {
            desc = missing_institution_name
            trigger = { is_player = yes bad_name_trigger = yes }
        } } } }"#,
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
    let gates = "common/buildings/gates.txt";
    write(
        gates,
        "gate = { can_build = { bad_gate_trigger = yes } can_build_government = { bad_public_trigger = yes } can_build_private = { bad_private_trigger = yes } }",
    );
    let previous = scan(&root, "1.15.2");
    let current = scan(&root, "1.15.3");
    let obsolete = "`can_build` has been replaced by";
    assert!(!previous.iter().any(|s| s.starts_with(obsolete)));
    assert!(current.iter().any(|s| s.starts_with(obsolete)));
    for trigger in ["bad_gate_trigger", "bad_public_trigger", "bad_private_trigger"] {
        assert!(current.iter().any(|s| s.contains(trigger)), "{current:?}");
    }
    for name in [
        "technology_modifier",
        "can_downsize",
        "category_building_type",
        "can_establish_in",
        "inherit_primary_culture",
        "dynamic_name",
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
        "missing_building",
        "bad_state_trigger",
        "bad_culture_trigger",
        "missing_institution_name",
        "bad_name_trigger",
        "bad_country_scope",
    ] {
        assert!(current.iter().any(|s| s.contains(name)), "{current:?}");
    }
    assert!(!current.iter().any(|s| s.contains("$TARGET$")), "{current:?}");
    for valid in
        ["is_capital", "culture_can_have_mass_migration_to_country", "scope:country", "is_player"]
    {
        assert!(!current.iter().any(|s| s.contains(valid)), "{current:?}");
    }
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
    write(
        gates,
        "gate = { can_build_government = { always = yes } can_build_private = { always = no } }",
    );
    let repaired = scan(&root, "1.15.3");
    assert!(!repaired.iter().any(|s| s.contains("can_build")));
    assert!(
        !repaired.iter().any(|s| s.contains("TARGET") || s.contains("bad_country_scope")),
        "{repaired:?}"
    );
    write(
        "common/scripted_effects/message.txt",
        r#"message_probe = {
            send_interface_message = {
                title = probe_title
                desc = probe_description
                icon = "gfx/missing_probe.dds"
                add_decree = missing_probe_decree
                misspelled_child_effect = yes
            }
            send_interface_message = { desc = probe_description }
            send_interface_message_typo = yes
        }"#,
    );
    write(
        "common/law_groups/probe.txt",
        r#"probe = { change_allowed_trigger = {
            has_any_regional_objective = { region = sr:missing_probe_region }
            has_regional_objective = { type = missing_probe_objective }
            days_since_movement_type_defeated = { type = missing_movement value > 3 }
            every_state_typo = yes
            any_scope_state = { in_tropics = yes cold_effect > 0.5 }
        } }"#,
    );
    let messages = scan(&root, "1.15.3");
    for expected in [
        "missing_probe.dds",
        "missing_probe_decree",
        "misspelled_child_effect",
        "required field `title` missing",
        "send_interface_message_typo",
        "missing_probe_region",
        "required field `region` missing",
        "every_state_typo",
    ] {
        assert!(messages.iter().any(|s| s.contains(expected)), "{expected}: {messages:?}");
    }
    for name in [
        "send_interface_message",
        "in_tropics",
        "cold_effect",
        "has_regional_objective",
        "has_any_regional_objective",
        "days_since_movement_type_defeated",
        "add_decree",
    ] {
        assert!(
            !messages.iter().any(|s| s.contains(&format!("unknown token `{name}`"))),
            "{messages:?}"
        );
    }
    write(
        "gui/probe.gui",
        r#"template valid {
    visible = "[Not(SeaNodeMovementMarker.GetSeaNode.IsSelectionEditingNavalMission)]"
    visible = "[BattleParticipant.AccessWarParticipant.GetCountry.IsValid]"
    visible = "[GreaterThan_float(IntToUnsigned('(int32)1'), '(float)0')]"
    onclick = "[MilitaryFormation.Check]"
}"#,
    );
    let old = scan(&root, "1.15.1");
    let new = scan(&root, "1.15.3");
    for token in ["IsSelectionEditingNavalMission", "AccessWarParticipant"] {
        assert!(old.iter().any(|s| s.contains(token)), "{old:?}");
        assert!(!new.iter().any(|s| s.contains(token)), "{new:?}");
    }
    assert!(!new.iter().any(|s| s.contains("IntToUnsigned")), "{new:?}");
    write(
        "gui/probe.gui",
        r#"template invalid {
    visible = "[Country.IsSelectionEditingNavalMission]"
    visible = "[Country.AccessWarParticipant.GetCountry.IsValid]"
    visible = "[Country.GetTargetInvolvementTooltipTagIn]"
    visible = "[Not(IntToUnsigned('(int32)1'))]"
}"#,
    );
    let invalid = scan(&root, "1.15.3");
    for expected in [
        "IsSelectionEditingNavalMission cannot follow a Country",
        "AccessWarParticipant cannot follow a Country",
        "GetTargetInvolvementTooltipTagIn takes 1",
        "IntToUnsigned returns float",
    ] {
        assert!(invalid.iter().any(|s| s.contains(expected)), "{invalid:?}");
    }
    write(
        "common/scripted_triggers/scopes.txt",
        r#"scope_probe = {
            any_country = {
                any_scope_strait = { any_scope_state = { in_tropics = yes } }
                any_scope_regional_objective = {
                    country = { is_player = yes }
                    region = { any_scope_state = { in_north_hemisphere = yes } }
                    is_completed = yes
                    start_date > 1836.1.1
                }
                any_scope_culture = { shares_heritage_trait_with_culture = this }
                any_political_movement = { any_preferred_law = { always = yes } }
            }
            any_character = { any_preferred_law = { always = yes } }
        }"#,
    );
    let valid = scan(&root, "1.15.3");
    for field in [
        "any_scope_state",
        "any_preferred_law",
        "shares_heritage_trait_with_culture",
        "country",
        "region",
        "is_completed",
        "start_date",
    ] {
        assert!(!valid.iter().any(|s| s.starts_with(&format!("`{field}` is for"))), "{valid:?}");
    }
    write(
        "common/scripted_triggers/scopes.txt",
        r#"scope_probe = {
            any_country = {
                any_preferred_law = { always = yes }
                shares_heritage_trait_with_culture = this
                is_completed = yes
            }
        }"#,
    );
    let wrong_scope = scan(&root, "1.15.3");
    for field in ["any_preferred_law", "shares_heritage_trait_with_culture", "is_completed"] {
        assert!(
            wrong_scope.iter().any(|s| s.starts_with(&format!("`{field}` is for"))),
            "{wrong_scope:?}"
        );
    }
    // Inferred and explicitly configured list types have different provenance.
    write(
        "common/scripted_effects/lists.txt",
        r#"list_probe = {
            every_country = {
                add_to_variable_list = { name = people target = this }
                add_to_variable_list = { name = people target = ruler }
                add_to_global_variable_list = { name = leaders target = this }
                add_to_global_variable_list = { name = leaders target = ruler }
                add_to_variable_list = { name = people target = bogus_scope_probe }
            }
        }"#,
    );
    let inferred = scan(&root, "1.15.3");
    for name in ["people", "leaders"] {
        assert!(
            inferred.iter().any(|s| s.contains(&format!("{name} was deduced"))),
            "{inferred:?}"
        );
    }
    let mismatch = "`ruler` produces character but expected country";
    assert!(!inferred.iter().any(|s| s == mismatch), "{inferred:?}");
    assert!(inferred.iter().any(|s| s.contains("bogus_scope_probe")), "{inferred:?}");
    write(
        "vic3-tiger.conf",
        "scope_override = { var_list:people = country global_list:leaders = country }",
    );
    let config = root.join("vic3-tiger.conf");
    let mut data = Everything::new(Some(&config), None, None, None, &root, Vec::new()).unwrap();
    data.set_vic3_game_version(Some("1.15.3"));
    data.load_all();
    data.validate_all();
    let configured = take_reports();
    assert_eq!(
        configured
            .iter()
            .filter(|(r, _)| r.msg.as_str() == mismatch)
            .map(|(_, locations)| locations.len())
            .sum::<usize>(),
        2
    );
    fs::remove_dir_all(root).unwrap();
}
