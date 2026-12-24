use std::path::{Path, PathBuf};
use std::sync::{LazyLock, Mutex};

use tiger_lib::{
    Confidence, Everything, LogReportMetadata, LogReportPointers, Severity, TigerHashMap,
    TigerHashSet, take_reports,
};

static TEST_MUTEX: LazyLock<Mutex<()>> = LazyLock::new(|| Mutex::new(()));

fn check_mod_helper(
    modname: &str,
) -> TigerHashMap<LogReportMetadata, TigerHashSet<LogReportPointers>> {
    let _guard = TEST_MUTEX.lock().unwrap();

    let vanilla_dir = PathBuf::from("tests/files/ck3");
    let mod_root = PathBuf::from(format!("tests/files/{modname}"));

    let mut everything =
        Everything::new(None, Some(&vanilla_dir), None, None, &mod_root, Vec::new()).unwrap();
    everything.load_all();
    everything.validate_all();

    take_reports()
}

fn take_report_contains(
    storage: &mut TigerHashMap<LogReportMetadata, TigerHashSet<LogReportPointers>>,
    pathname: &str,
    msg_contains: &str,
) -> Option<(LogReportMetadata, LogReportPointers)> {
    let mut result = None;
    storage.retain(|report, occurrences| {
        if report.msg.contains(msg_contains) {
            if let Some(pointers) =
                occurrences.extract_if(|p| p[0].loc.pathname() == pathname).next()
            {
                result = Some(((*report).clone(), pointers));
                if occurrences.is_empty() {
                    return false;
                }
            }
        }
        true
    });
    result
}

fn take_report(
    storage: &mut TigerHashMap<LogReportMetadata, TigerHashSet<LogReportPointers>>,
    pathname: &str,
    msg: &str,
) -> Option<(LogReportMetadata, LogReportPointers)> {
    let mut result = None;
    storage.retain(|report, occurrences| {
        if report.msg == msg {
            if let Some(pointers) =
                occurrences.extract_if(|p| p[0].loc.pathname() == pathname).next()
            {
                result = Some(((*report).clone(), pointers));
                if occurrences.is_empty() {
                    return false;
                }
            }
        }
        true
    });
    result
}

fn take_report_pointer(
    storage: &mut TigerHashMap<LogReportMetadata, TigerHashSet<LogReportPointers>>,
    pathname: &str,
    msg: &str,
    line: u32,
    column: u32,
) -> Option<(LogReportMetadata, LogReportPointers)> {
    let mut result = None;
    storage.retain(|report, occurrences| {
        if report.msg == msg {
            if let Some(pointers) = occurrences
                .extract_if(|p| {
                    p[0].loc.pathname() == pathname
                        && p[0].loc.line == line
                        && p[0].loc.column == column
                })
                .next()
            {
                result = Some(((*report).clone(), pointers));
                if occurrences.is_empty() {
                    return false;
                }
            }
        }
        true
    });
    result
}

fn ignore_reports(
    storage: &mut TigerHashMap<LogReportMetadata, TigerHashSet<LogReportPointers>>,
    pathname: &str,
) {
    storage.retain(|_, occurrences| {
        occurrences.retain(|p| p[0].loc.pathname() != pathname);
        if occurrences.is_empty() {
            return false;
        }
        true
    });
}

#[test]
fn test_mod1() {
    let mut reports = check_mod_helper("mod1");

    let report = take_report(
        &mut reports,
        "localization/english/bad_loca_name.yml",
        "could not determine language from filename",
    );
    report.expect("language from filename test");

    let decisions = "common/decisions/decision.txt";

    let report =
        take_report(&mut reports, decisions, "missing english localization key my_decision");
    report.expect("missing loca key test; decision loca key test");
    let report =
        take_report(&mut reports, decisions, "missing english localization key my_decision_desc");
    report.expect("decision loca key_desc test");
    let report = take_report(
        &mut reports,
        decisions,
        "missing english localization key my_decision_confirm",
    );
    report.expect("decision loca key_confirm test");
    let report = take_report(
        &mut reports,
        decisions,
        "missing english localization key my_decision_tooltip",
    );
    report.expect("decision loca key_tooltip test");

    let report =
        take_report(&mut reports, decisions, "missing english localization key my_decision_also");
    report.expect("decision title field test");
    let report = take_report(
        &mut reports,
        decisions,
        "missing english localization key my_decision2_description",
    );
    report.expect("decision desc field test");
    let report =
        take_report(&mut reports, decisions, "missing english localization key totally_different");
    report.expect("decision selection_tooltip field test");
    let report =
        take_report(&mut reports, decisions, "missing english localization key my_decision2_c");
    report.expect("decision confirm field test");

    let report = take_report(&mut reports, decisions, "file  does not exist");
    let report = report.expect("decision empty picture field test");
    assert!(report.1[0].loc.line == 12);

    let events = "events/non-dup.txt";
    let report = take_report(&mut reports, events, "required field `option` missing");
    report.expect("event required field option");
    let report = take_report_contains(&mut reports, events, "duplicate event");
    assert!(report.is_none());

    let events = "events/test-script-values.txt";
    let report = take_report_contains(&mut reports, events, "`else` with a `limit`");
    report.expect("scriptvalue else with a limit");

    dbg!(&reports);

    assert!(reports.is_empty());
}

#[test]
fn test_mod2() {
    let mut reports = check_mod_helper("mod2");

    let interactions = "common/character_interactions/interaction.txt";

    let report = take_report(
        &mut reports,
        interactions,
        "missing english localization key test_interaction",
    );
    report.expect("interaction localization key test");
    let report = take_report(
        &mut reports,
        interactions,
        "missing english localization key test_interaction_extra_icon",
    );
    report.expect("interaction localization key_extra_icon test");
    let report = take_report(&mut reports, interactions, "file gfx/also_missing does not exist");
    let report = report.expect("interaction missing extra_icon file test");
    assert!(report.1[0].loc.line == 3);
    let report = take_report(
        &mut reports,
        interactions,
        "file gfx/interface/icons/character_interactions/missing_icon.dds does not exist",
    );
    report.expect("interaction missing icon test");

    let report = take_report(
        &mut reports,
        interactions,
        "you can define localization `test_interaction_desc`",
    );
    report.expect("desc tip missing");

    let report = take_report(&mut reports, interactions, "required field `category` missing");
    report.expect("interaction missing category test");

    let lists = "common/on_action/test-scripted-lists.txt";
    let report =
        take_report(&mut reports, lists, "`courtier_parent` expects scope:child to be set");
    report.expect("scope check for scripted lists");

    dbg!(&reports);

    assert!(reports.is_empty());
}

#[test]
fn test_mod3() {
    let mut reports = check_mod_helper("mod3");

    let single_unmatched = "common/on_action/test-single-unmatched-quote.txt";
    let report =
        take_report_pointer(&mut reports, single_unmatched, "quoted string not closed", 3, 21);
    report.expect("single unmatched quote test");
    ignore_reports(&mut reports, single_unmatched);

    let um_rhs_m_rhs = "common/on_action/test-unmatched-rhs-matched-rhs.txt";
    let report = take_report_pointer(&mut reports, um_rhs_m_rhs, "quoted string not closed", 3, 21);
    report.expect("unmatched rhs matched rhs test");
    ignore_reports(&mut reports, um_rhs_m_rhs);

    let um_rhs_m_lhs = "common/on_action/test-unmatched-rhs-matched-lhs.txt";
    let report = take_report_pointer(&mut reports, um_rhs_m_lhs, "quoted string not closed", 5, 21);
    report.expect("unmatched rhs matched lhs test");
    ignore_reports(&mut reports, um_rhs_m_lhs);

    let um_lhs_m_lhs = "common/on_action/test-unmatched-lhs-matched-lhs.txt";
    let report = take_report_pointer(&mut reports, um_lhs_m_lhs, "quoted string not closed", 5, 17);
    report.expect("unmatched lhs matched lhs test");
    ignore_reports(&mut reports, um_lhs_m_lhs);

    let um_lhs_m_rhs = "common/on_action/test-unmatched-lhs-matched-rhs.txt";
    let report = take_report_pointer(&mut reports, um_lhs_m_rhs, "quoted string not closed", 5, 17);
    report.expect("unmatched lhs matched rhs test");
    ignore_reports(&mut reports, um_lhs_m_rhs);

    let gui_matched = "gui/test-matched-quotes.gui";
    let report = take_report(&mut reports, gui_matched, "quoted string not closed");
    assert!(dbg!(report).is_none());
    ignore_reports(&mut reports, gui_matched);

    let gui_unmatched = "gui/test-unmatched-quotes.gui";
    let report =
        take_report_pointer(&mut reports, gui_unmatched, "quoted string not closed", 2, 15);
    report.expect("unmatched quote gui test");
    ignore_reports(&mut reports, gui_unmatched);

    let gui_unmatched_format = "gui/test-unmatched-quotes-format-string.gui";
    let report =
        take_report_pointer(&mut reports, gui_unmatched_format, "quoted string not closed", 2, 16);
    report.expect("unmatched quote format string gui test");
    ignore_reports(&mut reports, gui_unmatched_format);

    dbg!(&reports);

    assert!(reports.is_empty());
}

#[test]
fn test_ck3_failure_only_boolean_or() {
    let reports = check_mod_helper("mod_or_tooltip");
    assert!(reports.keys().any(|r| r.msg.contains("unknown token `unknown_condition`")));
    assert!(reports.keys().any(|r| r.msg.contains("unexpected comparator !=")));
    let mut lines = Vec::new();
    for (report, occurrences) in reports {
        if report.msg.contains("OR is a too complex trigger") {
            assert_eq!(report.severity, Severity::Warning);
            for pointers in occurrences {
                assert_eq!(
                    pointers[0].loc.pathname(),
                    Path::new("common/character_interactions/tooltip.txt")
                );
                lines.push(pointers[0].loc.line);
            }
        }
    }
    lines.sort_unstable();
    assert_eq!(lines, [8, 9, 10, 11, 12, 13]);
}

#[test]
fn test_mod_or_single() {
    let mut reports = check_mod_helper("mod_or_single");

    let on_actions = "common/on_action/test-single-item-or.txt";
    let report = take_report(&mut reports, on_actions, "OR with only one item inside is useless");
    let report = report.expect("single-item OR test");
    assert_eq!(
        report.0.severity,
        Severity::Tips,
        "a single-item OR should be a tip, not a warning"
    );
    assert_ne!(report.0.severity, Severity::Warning, "a single-item OR should not be a warning");
    assert_eq!(
        report.0.confidence,
        Confidence::Reasonable,
        "a single-item OR tip should be stated with the usual confidence"
    );
    dbg!(&reports);
}

#[test]
fn test_faith_block_trigger() {
    let mut reports = check_mod_helper("mod4");

    let events = "events/test-faith-block-trigger.txt";

    // `faith = { ... }`, `culture = { ... }` and `government_type = { ... }` in a trigger are
    // scope drills into those scopes.
    let report = take_report(&mut reports, events, "expected value, found block");
    assert!(dbg!(report).is_none(), "faith = {{ ... }} should be accepted in a trigger");

    // The body of a scope drill must still be validated, in the drilled-into scope.
    let report = take_report(&mut reports, events, "unknown token `bogus_trigger_in_faith_scope`");
    report.expect("unknown token in faith scope body");
    let report = take_report(&mut reports, events, "unknown token `bogus_culture_trigger`");
    report.expect("unknown token in culture scope body");
    let report = take_report(&mut reports, events, "unknown token `bogus_government_type_trigger`");
    report.expect("unknown token in government_type scope body");

    dbg!(&reports);
}

#[test]
fn test_faith_filter_value_path() {
    let mut reports = check_mod_helper("mod5");

    let events = "events/test-faith-filter.txt";

    // A trigger block matches keys case-insensitively, so `FAITH = faith:catholic` is the same
    // filter as `faith = faith:catholic`, and the value is checked as a faith target.
    let report = take_report_contains(&mut reports, events, "unknown field `FAITH`");
    assert!(dbg!(report).is_none(), "`FAITH` should not be an unknown field");
    let report = take_report(&mut reports, events, "unknown token `FAITH`");
    assert!(dbg!(report).is_none(), "`FAITH` should not be an unknown token");
    let report = take_report(
        &mut reports,
        events,
        "faith catholic not defined in common/religion/faith_types/",
    );
    report.expect("`FAITH = faith:catholic` value should be validated as a faith target");

    // The filter value is validated like any other target, which includes the checks that the
    // lowercase spelling of the key gets.
    let report = take_report(&mut reports, events, "target `this` makes no sense here");
    report.expect("`FAITH = this` should be checked as a normal target");
    let report = take_report(&mut reports, events, "`this` produces character but expected faith");
    report.expect("`FAITH = this` should be checked against the faith scope");

    dbg!(&reports);
}

#[test]
fn test_ck3_override_and_indent_diagnostics() {
    let reports = check_mod_helper("mod6");
    let check = |file: &str, msg: &str, severity: Severity, lines: &[u32]| {
        let mut found = Vec::new();
        for (report, occurrences) in &reports {
            if report.msg.contains(msg) {
                for p in occurrences {
                    if p[0].loc.pathname() == file {
                        assert_eq!(report.severity, severity, "{file} {msg}");
                        found.push(p[0].loc.line);
                    }
                }
            }
        }
        found.sort_unstable();
        assert_eq!(found, lines, "{file} {msg}");
    };
    for lang in ["english", "russian"] {
        let file = |prefix: &str| format!("localization/{lang}/{prefix}_l_{lang}.yml");
        check(&file("a"), "redefined", Severity::Warning, &[]);
        // Even when a replacement exists, two conflicting ordinary entries still warn.
        check(&file("b"), "redefined", Severity::Warning, &[2, 3]);
    }
    check("common/script_values/base.txt", "redefined", Severity::Tips, &[1]);
    check("common/script_values/mixed.txt", "redefined", Severity::Warning, &[1, 2]);
    check("common/script_values/solo.txt", "redefined", Severity::Warning, &[1]);
    check("common/script_values/update.txt", "redefined", Severity::Warning, &[5]);
    check("common/scripted_triggers/base.txt", "redefined", Severity::Tips, &[1, 2]);
    check("common/scripted_triggers/update.txt", "redefined", Severity::Warning, &[1]);
    check("common/scripted_effects/base.txt", "redefined", Severity::Tips, &[1]);
    check("common/scripted_effects/third.txt", "redefined", Severity::Warning, &[1]);
    check("gui/indent.gui", "possible brace error", Severity::Tips, &[3]);
    check("common/script_values/indent.txt", "possible brace error", Severity::Warning, &[3]);
    check("gui/broken.gui", "opening { was never closed", Severity::Error, &[1]);
}

#[test]
fn test_duplicate_item_origin() {
    let mut reports = check_mod_helper("mod4");

    let msg = "event is redefined by another event";

    // Vanilla event overridden by the mod: this is deliberate, so it should be a tip.
    let report = take_report(&mut reports, "events/dup-origin.txt", msg);
    let report = report.expect("vanilla+mod duplicate event test");
    assert_eq!(report.0.severity, Severity::Tips);
    assert_eq!(report.1[1].loc.pathname(), Path::new("events/override-dup-origin.txt"));

    // Event defined twice inside the mod: this is a silent self-overwrite, so keep the warning.
    let report = take_report(&mut reports, "events/self-dup-a.txt", msg);
    let report = report.expect("mod+mod duplicate event test");
    assert_eq!(report.0.severity, Severity::Warning);
    assert_eq!(report.1[1].loc.pathname(), Path::new("events/self-dup-b.txt"));

    // Gui types keep the earlier definition and drop the later block, so the duplicate is a
    // warning even though the two files are in the same mod.
    let msg = "gui type is redefined by another gui type";
    let report = take_report(&mut reports, "gui/self-dup-type-a.gui", msg)
        .or_else(|| take_report(&mut reports, "gui/self-dup-type-b.gui", msg));
    let report = report.expect("mod+mod duplicate gui type test");
    assert_eq!(report.0.severity, Severity::Warning);
    let mut paths: Vec<&Path> = report.1.iter().map(|p| p.loc.pathname()).collect();
    paths.sort_unstable();
    assert_eq!(
        paths,
        vec![Path::new("gui/self-dup-type-a.gui"), Path::new("gui/self-dup-type-b.gui")]
    );

    dbg!(&reports);
}

#[test]
fn test_scripted_gui_scope_none() {
    let mut reports = check_mod_helper("mod4");

    let gui = "gui/test-scripted-guis.gui";

    // A scripted gui declared with `scope = none` has no root scope, so its datafunction chain
    // may start with GuiScope.AddScope instead of GuiScope.SetRoot. The scope=none calls on lines 2
    // and 4 must not be reported; the call on line 3 declares a scope and still needs the root.
    // The scope=none gui uses `scope:owner` in its is_valid, so this also checks that the
    // AddScope at the start of the chain is processed and not skipped. The call on line 5 is for a
    // gui that leaves out the `scope` field, which must be treated like `scope = none`.
    let report = take_report(&mut reports, gui, "expected SetRoot");
    let report = report.expect("declared scope still requires GuiScope.SetRoot");
    assert_eq!(report.1[0].loc.line, 3);

    dbg!(&reports);
}

#[test]
fn test_story_intervals() {
    // In CK3 1.21.2 a named block containing only a constant ticks every day.
    let mut reports = check_mod_helper("mod4");
    let file = "common/script_values/story_intervals.txt";
    let msg = "dynamic script values are not allowed here";
    let report = take_report(&mut reports, file, msg).expect("block interval");
    assert_eq!(report.1[0].loc.line, 2);
    assert!(take_report(&mut reports, file, msg).is_none());
    assert!(take_report(&mut reports, "common/story_cycles/intervals.txt", msg).is_none());
}

#[test]
fn test_house_aspiration_localization() {
    let mut reports = check_mod_helper("mod4");
    let file = "common/house_aspirations/aspiration.txt";
    assert!(take_report_contains(&mut reports, file, "legacy_only_house_aspiration").is_some());
    assert!(take_report_contains(&mut reports, file, "expected yes or no").is_some());
    assert!(take_report_contains(&mut reports, file, "localization key").is_none());
}

#[test]
fn test_reader_variable_diagnostics() {
    let mut reports = check_mod_helper("mod4");
    let file = "common/script_values/reader_errors.txt";
    for key in ["missing_value", "missing_directive"] {
        let msg = format!("reader variable {key} not defined");
        assert!(take_report(&mut reports, file, &msg).is_some());
    }
    // A plain unknown target and the same target loaded from a defined variable.
    for _ in 0..2 {
        assert!(take_report(&mut reports, file, "unknown token `invalid_target`").is_some());
    }
    assert!(take_report_contains(&mut reports, file, "unknown token").is_none());
    assert!(take_report_contains(&mut reports, file, "reader variable").is_none());
}

#[test]
fn test_religion_datafunction_keys() {
    let mut reports = check_mod_helper("mod4");
    let file = "localization/english/religion_l_english.yml";
    for key in [
        "bad_rite",
        "bad_type",
        "bad_terminal",
        "bad_faith",
        "bad_family",
        "bad_religion",
        "bad_category",
        "bad_group",
        "bad_doctrine",
        "bad_site",
        "bad_tenet",
        "bad_fulfillment",
    ] {
        let msg = format!("{key} not defined in ");
        assert!(take_report_contains(&mut reports, file, &msg).is_some(), "{key}");
    }
    assert!(take_report_contains(&mut reports, file, "faith fixture_rite not defined").is_some());
    assert!(take_report_contains(&mut reports, file, "not defined in").is_none());
}

#[test]
fn test_activity_planner_localization() {
    let reports = check_mod_helper("mod4");
    let file = "common/activities/activity_types/planner.txt";
    let missing = |key: &str| {
        reports.iter().any(|(report, occurrences)| {
            report.msg.ends_with(&format!("localization key {key}"))
                && occurrences.iter().any(|p| p[0].loc.pathname() == file)
        })
    };
    for key in [
        "solo_activity",
        "solo_activity_host_desc",
        "normal_category",
        "visible_option",
        "featured_guest_desc",
        "guest_activity_guest_help_text",
        "invite_activity_guest_help_text",
        "default_activity_guest_help_text",
    ] {
        assert!(missing(key), "{key}");
    }
    for key in [
        "solo_activity_name",
        "solo_activity_owner",
        "hidden_category",
        "solo_activity_guest_help_text",
    ] {
        assert!(!missing(key), "{key}");
    }
}

#[test]
fn test_script_value_branch_guards() {
    let reports = check_mod_helper("mod4");
    let file = "common/script_values/branch_guards.txt";
    let mut lines = Vec::new();
    for (report, occurrences) in reports {
        if report.msg.contains("does not change the script value") {
            for pointers in occurrences {
                if pointers[0].loc.pathname() == file {
                    lines.push(pointers[0].loc.line);
                }
            }
        }
    }
    lines.sort_unstable();
    // Standalone, terminal, wholly empty, unrelated, missing limit and nested cases.
    assert_eq!(lines, [11, 15, 18, 19, 20, 23, 28, 32]);
}

#[test]
fn test_old_target_filter_wording() {
    let mut reports = check_mod_helper("mod4");

    let interactions = "common/character_interactions/old_target_filter.txt";
    let report = take_report(
        &mut reports,
        interactions,
        "the docs suggest `target_filter = artifacts` with `target_source = recipient`; \
         `recipient_artifacts` still works",
    );
    let report = report.expect("old target_filter wording test");
    assert_eq!(report.0.severity, tiger_lib::Severity::Warning);
    ignore_reports(&mut reports, interactions);

    dbg!(&reports);
}

#[test]
fn test_ck3_define_list_separators() {
    let reports = check_mod_helper("mod_define_lists");
    let lines = |file: &str, msg: &str| {
        let mut found: Vec<_> = reports
            .iter()
            .filter(|(report, _)| report.msg.contains(msg))
            .flat_map(|(_, occurrences)| occurrences)
            .filter(|p| p[0].loc.pathname() == file)
            .map(|p| p[0].loc.line)
            .collect();
        found.sort_unstable();
        found.dedup();
        found
    };
    let defines = "common/defines/probe.txt";
    assert_eq!(lines(defines, "unrecognized character"), [5, 6, 10]);
    assert!(lines(defines, "quoted string not closed").is_empty());
    assert_eq!(lines(defines, "unknown define"), [11]);
    assert_eq!(lines("common/scripted_effects/probe.txt", "unrecognized character"), [2]);
}

#[test]
fn test_trade_targets_and_bookmark_designs() {
    let reports = check_mod_helper("mod_trade_bookmarks");
    let check = |file: &str, msg: &str, expected: &[u32]| {
        let mut lines = Vec::new();
        for (report, occurrences) in &reports {
            if report.msg.contains(msg) {
                for p in occurrences {
                    if p[0].loc.pathname() == file {
                        lines.push(p[0].loc.line);
                    }
                }
            }
        }
        lines.sort_unstable();
        assert_eq!(lines, expected, "{file} {msg}");
    };
    let interactions = "common/character_interactions/probe.txt";
    check(interactions, "expected one of", &[30, 31, 32]);
    check(interactions, "unknown field", &[]);
    check(interactions, "unknown token `invalid_trade_predicate`", &[33]);
    check(interactions, "but scope seems to be", &[37]);
    let bookmarks = "common/bookmarks/bookmarks/probe.txt";
    check(bookmarks, "bookmark portrait for", &[6, 7, 8]);
    check(bookmarks, "expected one of", &[8]);
    check(bookmarks, "required field `title` missing", &[9]);
    let duplicate = "a decision can have only one widget";
    check("common/decisions/probe.txt", duplicate, &[3]);
    assert!(reports.keys().any(|r| r.msg == duplicate && r.severity == Severity::Fatal));
}
