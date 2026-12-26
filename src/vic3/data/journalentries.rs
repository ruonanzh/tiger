mod activation;

use crate::block::{BV, Block};
use crate::context::ScopeContext;
use crate::data::on_actions::validate_on_action;
use crate::db::{Db, DbKind};
use crate::desc::validate_desc;
use crate::everything::Everything;
use crate::game::GameFlags;
use crate::item::{Item, ItemLoader};
use crate::report::{ErrorKey, Severity, err, tips, warn};
use crate::scopes::Scopes;
use crate::script_value::validate_script_value;
use crate::token::Token;
use crate::tooltipped::Tooltipped;
use crate::validate::{validate_ifelse_sequence, validate_possibly_named_color};
use crate::validator::Validator;

#[derive(Clone, Debug)]
pub struct JournalEntry {}

inventory::submit! {
    ItemLoader::Normal(GameFlags::Vic3, Item::JournalEntry, JournalEntry::add)
}

impl JournalEntry {
    pub fn add(db: &mut Db, key: Token, block: Block) {
        db.add(Item::JournalEntry, key, block, Box::new(Self {}));
    }

    // Check the effective entry after database replacements and injections.
    fn validate_1153(key: &Token, block: &Block, vd: &mut Validator) {
        // Keep the existing checks inside these blocks, including scope diagnostics.
        for field in
            ["complete", "on_complete", "fail", "on_fail", "invalid", "on_invalid", "on_timeout"]
        {
            vd.replaced_field(field, "an `outcome` block in journal entries");
        }

        if block.field_value_is("transferable", "yes")
            && let Some(BV::Block(trigger)) = block.get_field("is_shown_when_inactive")
            && trigger.num_items() != 0
            && let Some(transfer) = block.get_key("transferable")
            && let Some(shown) = block.get_key("is_shown_when_inactive")
        {
            // An injection can introduce either half of this conflict.
            let (primary, other) = if shown.loc.kind > transfer.loc.kind {
                (shown, transfer)
            } else {
                (transfer, shown)
            };
            warn(ErrorKey::Validation)
                .msg("a nonempty `is_shown_when_inactive` makes the game remove `transferable = yes`")
                .loc(primary)
                .loc_msg(other, "conflicting field")
                .push();
        }

        // Malformed scalar values already get a structure diagnostic.
        match block.get_field("activation_description") {
            Some(BV::Value(_)) => return,
            Some(BV::Block(desc)) if desc.num_items() != 0 => return,
            _ => (),
        }
        tips(ErrorKey::JournalActivationDescription)
            .msg("journal entry has a missing or empty `activation_description` trigger")
            .loc(block.get_key("activation_description").unwrap_or(key))
            .push();
    }
}

impl DbKind for JournalEntry {
    fn validate(&self, key: &Token, block: &Block, data: &Everything) {
        let mut vd = Validator::new(block, data);

        if data.vic3_at_least_1_15_3() {
            Self::validate_1153(key, block, &mut vd);
        }

        data.verify_exists(Item::Localization, key);
        let loca = format!("{key}_reason");
        data.verify_exists_implied(Item::Localization, &loca, key);
        // TODO: make this depend on whether the journalentry uses the "goal" mechanic
        let loca = format!("{key}_goal");
        data.mark_used(Item::Localization, &loca);

        vd.field_choice("context", &["none", "country"]);
        let sc_context = if contextless(block, data) { Scopes::None } else { Scopes::Country };
        let mut sc = ScopeContext::new(sc_context, key);
        sc.define_name("journal_entry", Scopes::JournalEntry, key);
        sc.define_name("target", Scopes::all(), key);

        let mut country_sc = ScopeContext::new(Scopes::Country, key);
        country_sc.define_name("journal_entry", Scopes::JournalEntry, key);
        country_sc.define_name("target", Scopes::all(), key);

        let mut outcome_sc = sc.clone();
        let mut outcome_country_sc = country_sc.clone();
        vd.field_item("group", Item::JournalEntryGroup);
        vd.field_item_or_list("dlc", Item::Dlc);

        vd.field_item("icon", Item::File);
        vd.field_bool("highlight");

        vd.field_trigger("is_shown_when_inactive", Tooltipped::No, &mut sc);
        if data.vic3_at_least_1_15_3() && sc_context == Scopes::Country {
            vd.field_trigger("disable_evaluation", Tooltipped::No, &mut country_sc);
        }
        vd.field_trigger("should_be_involved", Tooltipped::No, &mut country_sc);
        vd.field_trigger("should_show_when_not_involved", Tooltipped::No, &mut country_sc);

        vd.multi_field_item("scripted_button", Item::ScriptedButton);

        vd.field_trigger("activation_description", Tooltipped::Yes, &mut sc);
        vd.field_validated_sc("reason", &mut sc, validate_desc);
        vd.field_trigger("possible", Tooltipped::Yes, &mut sc);
        vd.field_effect("immediate", Tooltipped::No, &mut sc);
        vd.field_effect("immediate_all_involved", Tooltipped::No, &mut country_sc);
        if block.has_key("outcome")
            && let Some(immediate) = block.get_field_block("immediate")
        {
            activation::inherit_saved_scopes(
                immediate,
                sc_context,
                data,
                &mut outcome_sc,
                &mut outcome_country_sc,
            );
        }

        let mut unique_flags = Vec::new();
        vd.multi_field_validated_block("outcome", |outcome, data| {
            // Each alternative starts from activation, independently of the preceding outcome.
            let mut sc = outcome_sc.clone();
            let mut country_sc = outcome_country_sc.clone();
            let mut vd = Validator::new(outcome, data);
            let flags = outcome.get_field_block("flags");
            let flag_token = |name: &str| flags.and_then(|b| b.iter_values().find(|t| t.is(name)));

            for flag in ["invalid_outcome", "timeout"] {
                if let Some(token) = flag_token(flag) {
                    if unique_flags.contains(&flag) {
                        let msg = format!(
                            "only one outcome per journal entry can have the `{flag}` flag"
                        );
                        err(ErrorKey::Validation).msg(msg).loc(token).push();
                    } else {
                        unique_flags.push(flag);
                    }
                }
            }
            if flag_token("hidden").is_none() {
                vd.req_field("header");
                vd.req_field("effect_header");
                if let Some(token) = flag_token("invalid_outcome") {
                    err(ErrorKey::Validation)
                        .msg("an invalid_outcome must also have the `hidden` flag")
                        .loc(token)
                        .push();
                }
            }
            vd.req_field("conclusion_desc");
            vd.field_localization("header", &mut sc);
            vd.field_localization("effect_header", &mut sc);
            vd.field_localization("conclusion_desc", &mut sc);
            vd.field_value("color");
            vd.field_list_choice(
                "flags",
                &["hidden", "timeout", "invalid_outcome", "fails_subgoal", "historical"],
            );
            if flag_token("timeout").is_some() {
                vd.ban_field("trigger", || "outcomes without the `timeout` flag");
            } else {
                vd.req_field("trigger");
                vd.field_trigger("trigger", Tooltipped::Yes, &mut sc);
            }
            vd.field_effect("effect", Tooltipped::Yes, &mut sc);
            vd.field_effect("effect_all_involved", Tooltipped::No, &mut country_sc);
            vd.multi_field_validated_sc("event_outcome_desc", &mut sc, validate_desc);
            vd.multi_field_validated_block_sc(
                "event_outcome_effect_desc",
                &mut sc,
                validate_effect_desc,
            );
        });

        vd.field_trigger("complete", Tooltipped::Yes, &mut sc);
        vd.field_effect("on_complete", Tooltipped::Yes, &mut sc);
        vd.field_effect("on_complete_all_involved", Tooltipped::No, &mut country_sc);
        vd.field_trigger("fail", Tooltipped::Yes, &mut sc);
        vd.field_effect("on_fail", Tooltipped::Yes, &mut sc);
        vd.field_effect("on_fail_all_involved", Tooltipped::No, &mut country_sc);
        vd.field_trigger("invalid", Tooltipped::No, &mut sc);
        vd.field_effect("on_invalid", Tooltipped::Yes, &mut sc);
        vd.field_effect("on_invalid_all_involved", Tooltipped::No, &mut country_sc);
        vd.field_effect("on_become_involved_after_activation", Tooltipped::No, &mut country_sc);
        vd.field_effect("on_no_longer_involved", Tooltipped::No, &mut country_sc);

        // Map modes are evaluated for each state, with a scope context separate from the JE.
        let mut map_sc = ScopeContext::new(Scopes::State, key);
        for field in ["map_color", "map_color_second"] {
            vd.field_validated_block_sc(field, &mut map_sc.clone(), |block, data, sc| {
                validate_map_color(block, data, sc, false);
            });
        }
        vd.field_effect("map_tooltip", Tooltipped::Yes, &mut map_sc);

        vd.multi_field_validated_block("widget", |block, data| {
            let mut vd = Validator::new(block, data);
            vd.field_item("gui", Item::File);
            vd.field_value("name");
            vd.field_value("container");
        });

        if !vd.field_validated_sc("status_desc", &mut sc, validate_desc) {
            data.mark_used(Item::Localization, &format!("{key}_status"));
        }

        vd.multi_field_validated_sc("event_outcome_activated_desc", &mut sc, validate_desc);
        vd.multi_field_validated_block_sc(
            "event_outcome_activated_effect_desc",
            &mut sc,
            validate_effect_desc,
        );
        vd.multi_field_validated_sc("event_outcome_invalidated_desc", &mut sc, validate_desc);
        vd.multi_field_validated_block_sc(
            "event_outcome_invalidated_effect_desc",
            &mut sc,
            validate_effect_desc,
        );
        vd.multi_field_validated_sc("event_outcome_completed_desc", &mut sc, validate_desc);
        vd.multi_field_validated_block_sc(
            "event_outcome_completed_effect_desc",
            &mut sc,
            validate_effect_desc,
        );
        vd.multi_field_validated_sc("event_outcome_failed_desc", &mut sc, validate_desc);
        vd.multi_field_validated_block_sc(
            "event_outcome_failed_effect_desc",
            &mut sc,
            validate_effect_desc,
        );
        vd.multi_field_validated_sc("event_outcome_timeout_desc", &mut sc, validate_desc);
        vd.multi_field_validated_block_sc(
            "event_outcome_timeout_effect_desc",
            &mut sc,
            validate_effect_desc,
        );
        vd.field_localization("custom_completion_header", &mut sc);
        vd.field_localization("custom_failure_header", &mut sc);
        vd.field_localization("custom_on_completion_header", &mut sc);
        vd.field_localization("custom_on_failure_header", &mut sc);

        vd.field_script_value("timeout", &mut sc);
        if let Some(token) = block.get_field_value("timeout")
            && token.is("0")
        {
            let msg = "as of 1.9.5, a timeout of 0 will close the journal entry immediately";
            err(ErrorKey::Logic).msg(msg).loc(token).push();
        }
        vd.field_effect("on_timeout", Tooltipped::Yes, &mut sc);
        vd.field_effect("on_timeout_all_involved", Tooltipped::No, &mut country_sc);

        vd.field_list_items("modifiers_while_active", Item::Modifier);
        vd.multi_field_validated_block_sc(
            "scaling_modifiers_while_active",
            &mut sc,
            |block, data, sc| {
                let mut vd = Validator::new(block, data);
                vd.req_field("modifier");
                vd.req_field("value");
                vd.field_item("modifier", Item::Modifier);
                vd.field_script_value("value", sc);
            },
        );

        for field in &["on_weekly_pulse", "on_monthly_pulse", "on_yearly_pulse"] {
            vd.multi_field_validated_block_sc(field, &mut sc, validate_on_action);
        }

        vd.field_script_value("current_value", &mut sc);
        vd.field_script_value("goal_add_value", &mut sc);
        vd.field_script_value("weight", &mut sc);

        vd.field_bool("transferable");
        vd.field_bool("can_revolution_inherit");

        vd.field_trigger("is_progressing", Tooltipped::No, &mut sc);
        vd.field_bool("progressbar");
        vd.multi_field_item("scripted_progress_bar", Item::ScriptedProgressBar);

        vd.field_bool("can_deactivate");

        if block.field_value_is("progressbar", "yes") {
            if !vd.field_validated_sc("progress_desc", &mut sc, validate_desc) {
                data.mark_used(Item::Localization, &format!("{key}_progress"));
            }
        } else if block.get_key("scripted_progress_bar").is_some() {
            vd.uncertain_field("progress_desc");
        } else {
            vd.ban_field("progress_desc", || "progressbar = yes or scripted_progress_bar");
        }

        vd.field_item("how_tutorial", Item::TutorialLesson);
        vd.field_item("why_tutorial", Item::TutorialLesson);

        vd.field_bool("should_be_pinned_by_default");
        vd.field_bool("should_be_pinned_by_default_involved");
        vd.field_bool("should_be_pinned_by_default_uninvolved_or_context");

        // undocumented

        vd.field_integer("active_update_frequency");
        vd.field_bool("should_update_on_player_command");
        vd.field_bool("display_progressbar_as_months");
        if let Some(callback) = block.get_key("is_shown_in_lobby")
            && sc_context == Scopes::None
        {
            // This callback is absent from the format guide. Contextless entries also
            // have country callbacks, so the general JE root is only a working assumption.
            sc.mark_root_inferred(callback);
        }
        vd.field_trigger("is_shown_in_lobby", Tooltipped::No, &mut sc);
    }

    fn has_property(&self, _key: &Token, block: &Block, property: &str, data: &Everything) -> bool {
        property == "none_context" && contextless(block, data)
    }
}

fn contextless(block: &Block, data: &Everything) -> bool {
    match block.get_field_value("context").map(Token::as_str) {
        Some("country") => false,
        Some("none") => true,
        _ => block.get_field_value("group").is_some_and(|group| {
            data.item_has_property(Item::JournalEntryGroup, group.as_str(), "none_context")
        }),
    }
}

#[derive(Clone, Debug)]
pub struct JournalEntryGroup {}

inventory::submit! {
    ItemLoader::Normal(GameFlags::Vic3, Item::JournalEntryGroup, JournalEntryGroup::add)
}

impl JournalEntryGroup {
    pub fn add(db: &mut Db, key: Token, block: Block) {
        db.add(Item::JournalEntryGroup, key, block, Box::new(Self {}));
    }
}

impl DbKind for JournalEntryGroup {
    fn validate(&self, key: &Token, block: &Block, data: &Everything) {
        data.verify_exists(Item::Localization, key);

        let mut vd = Validator::new(block, data);
        vd.field_choice("context", &["none", "country"]);
        vd.field_bool("themed");
        vd.field_bool("updates_strategic_region_stances");
        vd.field_item("illustration", Item::File);
    }

    fn has_property(
        &self,
        _key: &Token,
        block: &Block,
        property: &str,
        _data: &Everything,
    ) -> bool {
        if property == "none_context" {
            return block.get_field_value("context").is_some_and(|v| v.is("none"));
        }
        false
    }
}

fn validate_map_color(block: &Block, data: &Everything, sc: &mut ScopeContext, conditional: bool) {
    validate_ifelse_sequence(block, "if", "else_if", "else");

    let mut vd = Validator::new(block, data);
    if conditional {
        vd.req_field_warn("limit");
        vd.field_trigger("limit", Tooltipped::No, sc);
    }
    vd.multi_field_validated("value", validate_map_color_value);
    vd.multi_field_validated_block_sc("lerp", sc, |block, data, sc| {
        let mut vd = Validator::new(block, data);
        for field in ["min_color", "max_color"] {
            vd.multi_field_validated(field, validate_map_color_value);
        }
        vd.multi_field_validated_sc("factor", sc, validate_script_value);
    });

    for (field, conditional) in [("if", true), ("else_if", true), ("else", false)] {
        vd.multi_field_validated_block(field, |block, data| {
            validate_map_color(block, data, &mut sc.clone(), conditional);
        });
    }
}

fn validate_map_color_value(bv: &BV, data: &Everything) {
    validate_possibly_named_color(bv, data);
    if let BV::Block(block) = bv {
        // The shared color validator only checks scalar components.
        let mut vd = Validator::new(block, data);
        vd.set_max_severity(Severity::Warning);
        vd.values();
    }
}

fn validate_effect_desc(block: &Block, data: &Everything, sc: &mut ScopeContext) {
    let mut vd = Validator::new(block, data);

    vd.field_localization("header", sc);
    let mut display_sc = sc.clone();
    display_sc.set_effects_display_only(true);
    if display_sc.scopes(data) == Scopes::None {
        // Contextless outcomes render effects against a viewer that is unknown here.
        display_sc.mark_root_inferred(&Token::new("event_outcome_effect_desc", block.loc));
    }
    vd.field_effect("effect", Tooltipped::Yes, &mut display_sc);
}
