use crate::block::Block;
use crate::ck3::modif::ModifKinds;
use crate::db::{Db, DbKind};
use crate::everything::Everything;
use crate::game::GameFlags;
use crate::item::{Item, ItemLoader};
use crate::modif::validate_modifs;
use crate::token::Token;
use crate::validator::Validator;

#[derive(Clone, Debug)]
struct Road;

#[derive(Clone, Debug)]
struct RoadModifiers;

inventory::submit! {
    ItemLoader::Normal(GameFlags::Ck3, Item::Ck3Road, Road::add)
}
inventory::submit! {
    ItemLoader::Normal(GameFlags::Ck3, Item::RoadModifiers, RoadModifiers::add)
}

impl Road {
    fn add(db: &mut Db, key: Token, block: Block) {
        db.add(Item::Ck3Road, key, block, Box::new(Self));
    }
}

impl DbKind for Road {
    fn validate(&self, _key: &Token, block: &Block, data: &Everything) {
        let mut vd = Validator::new(block, data);
        vd.field_integer_range("tier", 0..=5);
        vd.field_integer_range("spline_asset_id", 0..=1);
        vd.req_field("provinces");
        vd.field_list_items("provinces", Item::Province);
    }
}

impl RoadModifiers {
    fn add(db: &mut Db, key: Token, block: Block) {
        db.add(Item::RoadModifiers, key, block, Box::new(Self));
    }
}

impl DbKind for RoadModifiers {
    fn validate(&self, _key: &Token, block: &Block, data: &Everything) {
        let mut vd = Validator::new(block, data);
        vd.field_list_items("type", Item::Ck3Road);
        validate_shared_modifiers(&mut vd);
        for tier in ["tier_0", "tier_1", "tier_2", "tier_3", "tier_4", "tier_5"] {
            vd.field_validated_block(tier, |block, data| {
                let mut vd = Validator::new(block, data);
                validate_shared_modifiers(&mut vd);
                validate_modifier_field(&mut vd, "travel_modifier", ModifKinds::TravelPlan);
                validate_modifier_field(&mut vd, "character_modifier", ModifKinds::Character);
            });
        }
    }
}

fn validate_shared_modifiers(vd: &mut Validator) {
    validate_modifier_field(vd, "modifier", ModifKinds::Road);
    validate_modifier_field(vd, "province_modifier", ModifKinds::Province);
    validate_modifier_field(vd, "trade_route_modifier", ModifKinds::TradeRoute);
}

fn validate_modifier_field(vd: &mut Validator, field: &str, kinds: ModifKinds) {
    vd.field_validated_block(field, |block, data| {
        validate_modifs(block, data, kinds, Validator::new(block, data));
    });
}
