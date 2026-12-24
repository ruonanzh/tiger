use std::collections::BTreeMap;
use std::path::PathBuf;

use crate::block::{BV, Block, Field};
use crate::ck3::data::titles::Tier;
use crate::date::Date;
use crate::everything::Everything;
use crate::fileset::{FileEntry, FileHandler};
use crate::helpers::TigerHashMap;
use crate::item::Item;
use crate::parse::ParserMemory;
use crate::pdxfile::PdxFile;
use crate::report::{ErrorKey, err, warn};
use crate::scopes::Scopes;
use crate::token::Token;
use crate::tooltipped::Tooltipped;
use crate::validator::Validator;
use crate::variables::Variables;

#[derive(Clone, Debug, Default)]
pub struct TitleHistories {
    histories: TigerHashMap<&'static str, TitleHistory>,
}

impl TitleHistories {
    pub fn load_item(&mut self, key: Token, mut block: Block) {
        if let Some(other) = self.histories.get_mut(key.as_str()) {
            // Multiple entries are valid but could easily be a mistake.
            if other.key.loc.kind >= key.loc.kind {
                warn(ErrorKey::DuplicateItem)
                    .msg("title has two definition blocks, they will be added together")
                    .loc(&other.key)
                    .loc_msg(key, "the other one is here")
                    .push();
            }
            other.block.append(&mut block);
        } else {
            self.histories.insert(key.as_str(), TitleHistory::new(key.clone(), block));
        }
    }

    pub fn scan_variables(&self, registry: &mut Variables) {
        for item in self.histories.values() {
            registry.scan(&item.block);
        }
    }

    pub fn exists(&self, key: &str) -> bool {
        self.histories.contains_key(key)
    }

    pub fn iter_keys(&self) -> impl Iterator<Item = &Token> {
        self.histories.values().map(|item| &item.key)
    }

    pub fn validate(&self, data: &Everything) {
        for item in self.histories.values() {
            item.validate(data);
        }
    }

    pub fn verify_has_holder(&self, key: &Token, date: Date, data: &Everything, overlord: &str) {
        if let Some(item) = self.histories.get(key.as_str()) {
            item.verify_has_holder(key, date, data, overlord);
        } else {
            let msg = format!("{key} has no title history");
            err(ErrorKey::MissingItem).msg(msg).loc(key).push();
        }
    }
}

impl FileHandler<Block> for TitleHistories {
    fn subpath(&self) -> PathBuf {
        PathBuf::from("history/titles")
    }

    fn load_file(&self, entry: &FileEntry, parser: &ParserMemory) -> Option<Block> {
        if !entry.filename().to_string_lossy().ends_with(".txt") {
            return None;
        }

        PdxFile::read_detect_encoding(entry, parser)
    }

    fn handle_file(&mut self, _entry: &FileEntry, mut block: Block) {
        for (key, block) in block.drain_definitions_warn() {
            if Tier::try_from(&key).is_ok() {
                self.load_item(key, block);
            } else {
                warn(ErrorKey::Validation).msg("expected title").loc(key).push();
            }
        }
    }
}

#[derive(Clone, Debug)]
pub struct TitleHistory {
    key: Token,
    block: Block,
    tier: Tier,
}

impl TitleHistory {
    pub fn new(key: Token, block: Block) -> Self {
        let tier = Tier::try_from(&key).unwrap(); // guaranteed by caller
        Self { key, block, tier }
    }

    // CK3 applies equal-date entries in source order. max_by_key keeps the last tie,
    // and get_field does the same for repeated assignments within one block.
    fn dated_fields(&self, name: &str) -> impl Iterator<Item = (Date, &BV)> {
        self.block.iter_fields().filter_map(move |Field(key, _, value)| {
            Some((Date::try_from(key).ok()?, value.get_block()?.get_field(name)?))
        })
    }

    pub fn verify_has_holder(&self, token: &Token, date: Date, data: &Everything, overlord: &str) {
        let info = format!("setting the {overlord} will not have effect here");

        let holder = self
            .dated_fields("holder")
            .filter(|(when, _)| *when <= date)
            .max_by_key(|(when, _)| *when)
            .map(|(_, field)| field)
            .or_else(|| self.block.get_field("holder"));
        if let Some(holder) = holder {
            // if holder is not a value then we already warned about that
            if let Some(holder) = holder.get_value() {
                if holder.is("0") {
                    let msg = format!("{token} has no holder at {date}");
                    err(ErrorKey::History).msg(msg).info(info).loc(token).push();
                } else if !data.item_exists(Item::Character, holder.as_str()) {
                    data.verify_exists_implied(Item::Character, holder.as_str(), token);
                } else if !data.characters.is_alive(holder, date) {
                    let msg = format!("holder of {token} is not alive at {date}");
                    err(ErrorKey::History).msg(msg).info(info).loc(token).push();
                }
            }
        } else {
            let msg = format!("{token} has no holder at {date}");
            err(ErrorKey::History).msg(msg).info(info).loc(token).push();
        }
    }

    fn validate_history(&self, date: Date, block: &Block, data: &Everything, liege: Option<&BV>) {
        let mut vd = Validator::new(block, data);
        vd.field_numeric("change_development_level");
        vd.field_numeric("change_prosperity_level");
        if let Some(token) = vd.field_value("holder")
            && !token.is("0")
        {
            data.verify_exists(Item::Character, token);
            if data.item_exists(Item::Character, token.as_str()) {
                data.characters.verify_alive(token, date);
            }
        }
        if let Some(token) = vd.field_value("holder_ignore_head_of_faith_requirement")
            && !token.is("0")
        {
            data.verify_exists(Item::Character, token);
            if data.item_exists(Item::Character, token.as_str()) {
                data.characters.verify_alive(token, date);
            }
        }

        if let Some(token) = vd.field_value("liege")
            && !token.is("0")
        {
            data.verify_exists(Item::Title, token);
            if let Some(title) = data.titles.get(token.as_str()) {
                if title.tier <= self.tier {
                    let msg = format!("liege must be higher tier than {}", self.key);
                    err(ErrorKey::TitleTier).msg(msg).loc(token).push();
                }
                // Validate references and tier even when a later entry supersedes this link.
                if liege.and_then(BV::get_value).is_some_and(|last| std::ptr::eq(last, token)) {
                    data.title_history.verify_has_holder(token, date, data, "liege");
                }
            }
        }

        if let Some(token) = vd.field_value("de_jure_liege")
            && !token.is("0")
        {
            data.verify_exists(Item::Title, token);
            if let Some(title) = data.titles.get(token.as_str())
                && title.tier <= self.tier
            {
                let msg = format!("liege must be higher tier than {}", self.key);
                err(ErrorKey::TitleTier).msg(msg).loc(token).push();
            }
        }

        vd.field_validated_block("tributary_of", |block, data| {
            let mut vd = Validator::new(block, data);
            vd.field_validated_value("suzerain", |_, mut vvd| {
                if vvd.value().is("0") {
                    vvd.accept();
                    return;
                }
                vvd.item(Item::Title);
                data.title_history.verify_has_holder(vvd.value(), date, data, "suzerain");
            });
            vd.field_item("contract_group", Item::SubjectContractGroup);
        });

        vd.field_item("government", Item::GovernmentType);
        // undocumented
        if let Some(token) = vd.field_value("clerical_region")
            && !token.is("none")
        {
            data.verify_exists(Item::Region, token);
        }

        vd.field_block("succession_laws"); // TODO
        vd.field_bool("remove_succession_laws");

        vd.field_item("name", Item::Localization);
        vd.field_bool("reset_name");

        vd.field_item("insert_title_history", Item::TitleHistory);

        vd.field_effect_rooted("effect", Tooltipped::No, Scopes::LandedTitle);
    }

    pub fn validate(&self, data: &Everything) {
        data.verify_exists(Item::Title, &self.key);

        let mut vd = Validator::new(&self.block, data);
        let lieges: BTreeMap<_, _> = self.dated_fields("liege").collect();
        vd.validate_history_blocks(|date, _key, block, data| {
            self.validate_history(date, block, data, lieges.get(&date).copied());
        });
    }
}
