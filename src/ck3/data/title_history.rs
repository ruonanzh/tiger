use std::collections::{BTreeMap, BTreeSet};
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
        let dates: BTreeSet<_> = data
            .database
            .iter_key_block(Item::Bookmark)
            .filter_map(|(_, block)| {
                block.get_field_date("start_date").or_else(|| {
                    let group = block.get_field_value("group")?;
                    data.database
                        .get_key_block(Item::BookmarkGroup, group.as_str())?
                        .1
                        .get_field_date("default_start_date")
                })
            })
            .collect();
        let starts: Vec<_> = dates.into_iter().map(|date| Start::new(date, self)).collect();
        for item in self.histories.values() {
            item.validate(data, &starts);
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

// Keep the set of other titles small when checking rival allegiances at each start.
struct Start<'a> {
    date: Date,
    titles: TigerHashMap<&'static str, Vec<&'a TitleHistory>>,
}

impl<'a> Start<'a> {
    fn new(date: Date, histories: &'a TitleHistories) -> Self {
        let mut start = Self { date, titles: TigerHashMap::default() };
        for title in histories.histories.values().filter(|t| t.tier >= Tier::County) {
            for name in ["holder", "holder_ignore_head_of_faith_requirement"] {
                if let Some(id) = title.at(name, date).and_then(BV::get_value)
                    && !id.is("0")
                {
                    start.titles.entry(id.as_str()).or_default().push(title);
                }
            }
        }
        start
    }

    fn compatible(&self, subject: &TitleHistory, lord: &TitleHistory, data: &Everything) -> bool {
        let Some(count) = subject.living_holder(self.date, data) else { return false };
        let Some(duke) = lord.living_holder(self.date, data) else { return false };
        if count.is(duke.as_str()) {
            return false;
        }
        // An equal or higher title, or a second liege, can defeat the expected link.
        self.titles.get(count.as_str()).is_some_and(|titles| {
            titles.iter().all(|other| {
                if other.tier >= lord.tier {
                    return false;
                }
                if std::ptr::eq(*other, subject) {
                    return true;
                }
                let Some(link) = other.at("liege", self.date) else { return true };
                link.get_value().is_some_and(|key| {
                    data.title_history
                        .histories
                        .get(key.as_str())
                        .and_then(|t| t.living_holder(self.date, data))
                        .is_some_and(|holder| holder.is(duke.as_str()))
                })
            })
        })
    }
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

    fn at(&self, name: &str, date: Date) -> Option<&BV> {
        self.dated_fields(name)
            .filter(|(when, _)| *when <= date)
            .max_by_key(|(when, _)| *when)
            .map(|(_, field)| field)
            .or_else(|| self.block.get_field(name))
    }

    fn living_holder(&self, date: Date, data: &Everything) -> Option<&Token> {
        self.at("holder", date)?
            .get_value()
            .filter(|id| !id.is("0") && data.characters.is_alive(id, date))
    }

    // Only reconsider a missing initial assignment. Explicit vacancies, missing
    // characters and impossible dates still go through normal history validation.
    fn deferred_liege(
        &self,
        token: &Token,
        date: Date,
        end: Option<Date>,
        starts: &[Start],
        data: &Everything,
    ) -> bool {
        let Some(lord) = data.title_history.histories.get(token.as_str()) else { return false };
        let active = |t: Date| t >= date && end.is_none_or(|stop| t < stop);
        if self.tier < Tier::County
            || lord.tier <= self.tier
            || lord.at("holder", date).is_some()
            || [self, lord].iter().any(|t| {
                t.dated_fields("holder_ignore_head_of_faith_requirement")
                    .any(|(d, _)| end.is_none_or(|stop| d < stop))
                    || t.block.has_key("holder_ignore_head_of_faith_requirement")
            })
        {
            return false;
        }
        let grants: BTreeMap<_, _> =
            self.dated_fields("holder").filter(|(t, _)| *t > date && active(*t)).collect();
        let Some((&first, _)) = grants.first_key_value() else { return false };
        let mut relevant = starts.iter().filter(|s| active(s.date)).peekable();
        if relevant.peek().is_none()
            || !relevant.all(|s| s.date >= first && s.compatible(self, lord, data))
        {
            return false;
        }
        let appointments: BTreeMap<_, _> =
            lord.dated_fields("holder").filter(|(t, _)| active(*t)).collect();
        let Some((&installed, _)) = appointments.first_key_value() else { return false };
        if appointments.iter().any(|(&when, field)| {
            field.get_value().is_none_or(|id| id.is("0") || !data.characters.is_alive(id, when))
        }) {
            return false;
        }
        let incumbent = self.at("holder", date);
        let mut previous = self.living_holder(date, data);
        if incumbent.is_some() && previous.is_none() {
            return false;
        }
        for (when, value) in grants {
            let Some(next) = value.get_value() else { return false };
            if !data.characters.is_alive(next, when) || next.is("0") {
                return false;
            }
            if previous.is_some_and(|id| next.is(id.as_str())) {
                return false;
            }
            // A first grant on the appointment date depends on load order.
            // A handover can work even before appointment, but the gap still warrants a warning.
            if when <= installed {
                if incumbent.is_none() {
                    return false;
                }
            } else {
                let Some((&since, field)) = appointments.range(..=when).next_back() else {
                    return false;
                };
                if since == when
                    || field.get_value().is_none_or(|id| {
                        id.is(next.as_str()) || !data.characters.is_alive(id, when)
                    })
                {
                    return false;
                }
            }
            previous = Some(next);
        }
        if incumbent.is_some() {
            // A real handover can restore the link by game start. Retain the
            // earlier gap as a visible warning without predicting permanent failure.
            warn(ErrorKey::History)
                .msg(format!("{token} has no holder at {date}"))
                .loc(token)
                .push();
        }
        true
    }

    pub fn verify_has_holder(&self, token: &Token, date: Date, data: &Everything, overlord: &str) {
        let info = format!("setting the {overlord} will not have effect here");

        let holder = self.at("holder", date);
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

    fn validate_history(&self, date: Date, block: &Block, data: &Everything) {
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
            if let Some(title) = data.titles.get(token.as_str())
                && title.tier <= self.tier
            {
                let msg = format!("liege must be higher tier than {}", self.key);
                err(ErrorKey::TitleTier).msg(msg).loc(token).push();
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

    fn validate(&self, data: &Everything, starts: &[Start]) {
        data.verify_exists(Item::Title, &self.key);

        let mut vd = Validator::new(&self.block, data);
        vd.validate_history_blocks(|date, _key, block, data| {
            self.validate_history(date, block, data);
        });
        // Later writes (including zero) bound each link. Validate references and
        // tier in every block above, even when a same-day write supersedes it.
        let lieges: BTreeMap<_, _> = self.dated_fields("liege").collect();
        let mut end = None;
        for (date, field) in lieges.into_iter().rev() {
            if let Some(token) = field.get_value()
                && !token.is("0")
                && data.titles.get(token.as_str()).is_some()
                && !self.deferred_liege(token, date, end, starts, data)
            {
                data.title_history.verify_has_holder(token, date, data, "liege");
            }
            end = Some(date);
        }
    }
}
