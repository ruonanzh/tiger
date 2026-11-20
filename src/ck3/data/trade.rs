use crate::block::Block;
use crate::ck3::data::titles::Tier;
use crate::ck3::modif::ModifKinds;
use crate::context::ScopeContext;
use crate::db::{Db, DbKind};
use crate::everything::Everything;
use crate::game::GameFlags;
use crate::item::{Item, ItemLoader};
use crate::modif::validate_modifs;
use crate::report::{ErrorKey, err};
use crate::scopes::Scopes;
use crate::token::Token;
use crate::validator::Validator;

#[derive(Clone, Debug)]
enum TradeDefinition {
    Good,
    Category,
    Potential,
    Toll,
    Task,
}

inventory::submit! {
    ItemLoader::Normal(GameFlags::Ck3, Item::TradeGoodType, TradeDefinition::add_good)
}
inventory::submit! {
    ItemLoader::Normal(GameFlags::Ck3, Item::TradeGoodCategory, TradeDefinition::add_category)
}
inventory::submit! {
    ItemLoader::Normal(GameFlags::Ck3, Item::CountyTradeGoodPotential, TradeDefinition::add_potential)
}
inventory::submit! {
    ItemLoader::Normal(GameFlags::Ck3, Item::TollLevel, TradeDefinition::add_toll)
}
inventory::submit! {
    ItemLoader::Normal(GameFlags::Ck3, Item::TradeTask, TradeDefinition::add_task)
}

impl TradeDefinition {
    fn add_good(db: &mut Db, key: Token, block: Block) {
        db.add(Item::TradeGoodType, key, block, Box::new(Self::Good));
    }

    fn add_category(db: &mut Db, key: Token, block: Block) {
        db.add(Item::TradeGoodCategory, key, block, Box::new(Self::Category));
    }

    fn add_potential(db: &mut Db, key: Token, block: Block) {
        db.add(Item::CountyTradeGoodPotential, key, block, Box::new(Self::Potential));
    }

    fn add_toll(db: &mut Db, key: Token, block: Block) {
        db.add(Item::TollLevel, key, block, Box::new(Self::Toll));
    }

    fn add_task(db: &mut Db, key: Token, block: Block) {
        db.add(Item::TradeTask, key, block, Box::new(Self::Task));
    }
}

impl DbKind for TradeDefinition {
    fn validate(&self, key: &Token, block: &Block, data: &Everything) {
        let mut vd = Validator::new(block, data);
        match self {
            Self::Good => {
                // Vanilla silk has a fractional price even though the .info says integer.
                vd.field_numeric("base_price");
                vd.field_list_integers_exactly("origin", 2);
                vd.field_value("category");
                vd.field_bool("is_basic");
                for suffix in
                    ["buy_price_add", "buy_price_mult", "sell_price_add", "sell_price_mult"]
                {
                    data.verify_exists_implied(
                        Item::Modifier,
                        &format!("{key}_{suffix}_modifier"),
                        key,
                    );
                }
            }
            Self::Category => {
                vd.field_bool("need");
                vd.field_list_numeric_exactly("color", 4);
                vd.field_list_items("trade_goods", Item::TradeGoodType);
                vd.field_validated_block("per_level_interval", |block, data| {
                    validate_modifs(
                        block,
                        data,
                        ModifKinds::Character,
                        Validator::new(block, data),
                    );
                });
                vd.multi_field_validated_block("milestone_interval", |block, data| {
                    let mut vd = Validator::new(block, data);
                    vd.field_integer("every_level");
                    validate_modifs(block, data, ModifKinds::Character, vd);
                });
                vd.field_validated_block("levels", |block, data| {
                    let mut vd = Validator::new(block, data);
                    vd.unknown_block_fields(|_, level| {
                        let mut vd = Validator::new(level, data);
                        vd.field_validated_block("character_modifier", |block, data| {
                            validate_modifs(
                                block,
                                data,
                                ModifKinds::Character,
                                Validator::new(block, data),
                            );
                        });
                    });
                });
            }
            Self::Potential => {
                data.verify_exists(Item::TradeGoodType, key);
                vd.field_list_items("counties", Item::Title);
                if let Some(counties) = block.get_field_block("counties") {
                    for county in counties.iter_values() {
                        if Tier::try_from(county) != Ok(Tier::County) {
                            err(ErrorKey::Validation)
                                .msg("expected a county title")
                                .loc(county)
                                .push();
                        }
                    }
                }
            }
            Self::Toll => {
                vd.field_numeric_range("route_owner_toll_rate", 0.0..=1.0);
                vd.field_numeric_range("market_owner_toll_rate", 0.0..=1.0);
                let mut sc = ScopeContext::new(Scopes::Character, key);
                sc.define_name("trade_market", Scopes::TradeMarket, key);
                vd.field_script_value("ai_market_owner_desire", &mut sc);
            }
            Self::Task => {
                vd.field_bool("default");
                vd.field_script_value_rooted("aptitude", Scopes::Character);
                vd.field_list_integers_exactly("aptitude_level_breakpoints", 4);
                vd.field_item("icon", Item::File);
                vd.field_value("animation");
                vd.field_validated_block("scaling_modifiers", |block, data| {
                    let mut vd = Validator::new(block, data);
                    for tier in ["terrible", "poor", "average", "good", "excellent"] {
                        vd.field_validated_block(tier, |block, data| {
                            validate_modifs(
                                block,
                                data,
                                ModifKinds::TradeRoute,
                                Validator::new(block, data),
                            );
                        });
                    }
                });
            }
        }
    }
}
