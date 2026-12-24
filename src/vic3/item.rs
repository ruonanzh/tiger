//! Victoria 3 specific [`Item`] functions

use crate::everything::Everything;
use crate::item::Item;

// Only compare identifiers in the loaded database. No filesystem or Workshop
// search: a replacement may deliberately hide a vanilla definition.
pub(crate) fn missing_key_hint(data: &Everything, kind: Item, key: &str) -> Option<String> {
    if !injectable_vic3(kind)
        || !kind.path().starts_with("common/")
        || !(5..=96).contains(&key.len())
        || !identifier(key)
    {
        return None;
    }
    let mut words: Vec<_> = key.split('_').collect();
    let mut matches = Vec::new();
    if words.len() <= 8 {
        for i in 0..words.len() {
            for j in i + 1..words.len() {
                if words[i] == words[j] {
                    continue;
                }
                words.swap(i, j);
                let candidate = words.join("_");
                if data.item_exists(kind, &candidate) {
                    matches.push(candidate);
                }
                words.swap(i, j);
            }
        }
    }
    // Exact word transpositions take precedence over approximate spellings.
    if matches.is_empty() {
        for token in data.iter_keys(kind) {
            let other = token.as_str();
            if key.len().abs_diff(other.len()) <= 1
                && identifier(other)
                && one_edit(key.as_bytes(), other.as_bytes())
                && data.item_exists(kind, other)
            {
                matches.push(other.to_owned());
                if matches.len() > 1 {
                    return None;
                }
            }
        }
    }
    if let [candidate] = matches.as_slice() {
        return Some(format!("Did you mean `{candidate}`?"));
    }
    // A plural terrain name may refer to several distinct crop terrains.
    // List the family without picking one crop as a replacement.
    if kind == Item::Terrain && matches.is_empty() {
        let prefix = format!("{}_", key.strip_suffix('s')?);
        let mut family: Vec<_> = data
            .iter_keys(kind)
            .map(|t| t.as_str())
            .filter(|name| name.starts_with(&prefix) && identifier(name) && name.len() <= 96)
            .take(9)
            .collect();
        if (2..=8).contains(&family.len()) {
            family.sort_unstable();
            return Some(format!("Related terrain keys: {}", family.join(", ")));
        }
    }
    None
}

fn identifier(s: &str) -> bool {
    s.bytes().all(|c| c == b'_' || c.is_ascii_alphabetic())
}

// Bounded to one insertion, deletion, substitution or adjacent transposition.
fn one_edit(a: &[u8], b: &[u8]) -> bool {
    let common = a.iter().zip(b).take_while(|(x, y)| x == y).count();
    let (x, y) = (&a[common..], &b[common..]);
    match (x, y) {
        ([_, rest @ ..], _) if rest == y => true,
        (_, [_, rest @ ..]) if rest == x => true,
        ([_, left @ ..], [_, right @ ..]) if left == right => true,
        ([a, b, left @ ..], [c, d, right @ ..]) => a == d && b == c && left == right,
        _ => false,
    }
}

/// Returns whether an item type uses the REPLACE/INJECT/CREATE prefixes.
pub fn injectable_vic3(itype: Item) -> bool {
    matches!(
        itype,
        Item::AcceptanceStatus
                | Item::Achievement
                | Item::AiStrategy
                | Item::AlertGroup
                | Item::Alert
                | Item::Amendment
                | Item::BattleCondition
                | Item::BuildingGroup
                | Item::BuildingType
                | Item::BuyPackage
                | Item::CharacterInteraction
                | Item::CharacterTemplate
                | Item::CharacterTrait
                | Item::CohesionLevel
                | Item::CombatUnitExperienceLevel
                | Item::CombatUnitGroup
                | Item::CombatUnit
                | Item::CommanderOrder
                | Item::CommanderRank
                | Item::CompanyCharterType
                | Item::CompanyType
                | Item::CountryCreation
                | Item::Country
                | Item::CountryFormation
                | Item::CountryRank
                | Item::CountryType
                | Item::CultureGraphics
                | Item::Culture
                | Item::Decision
                | Item::Decree
                | Item::DiplomaticAction
                | Item::DiplomaticCatalystCategory
                | Item::DiplomaticCatalyst
                | Item::DiplomaticPlay
                | Item::DiscriminationTraitGroup
                | Item::DiscriminationTrait
                | Item::Dna
                | Item::DynamicCompanyName
                | Item::DynamicCountryMapColor
                | Item::DynamicCountryName
                | Item::DynamicTreatyName
                | Item::Ethnicity
                | Item::FlagDefinition
                | Item::GameConcept
                | Item::GeneCategory
                | Item::GeographicRegion
                | Item::Goods
                | Item::GovernmentType
                | Item::HarvestConditionType
                | Item::Ideology
                | Item::Institution
                | Item::InterestGroupTrait
                | Item::InterestGroup
                | Item::JournalEntry
                | Item::JournalEntryGroup
                | Item::TerrainLabel
                | Item::LawGroup
                | Item::LawType
                | Item::LegitimacyLevel
                | Item::LibertyDesireLevel
                | Item::MilitaryFormationFlag
                | Item::MobilizationOptionGroup
                | Item::MobilizationOption
                | Item::ModifierTypeDefinition
                | Item::ObjectiveSubgoalCategory
                | Item::ObjectiveSubgoal
                | Item::Objective
                | Item::Party
                | Item::PoliticalLobby
                | Item::PoliticalLobbyAppeasement
                | Item::PoliticalMovement
                | Item::PoliticalMovementCategory
                | Item::PoliticalMovementPopSupport
                | Item::PopNeed
                | Item::PopType
                | Item::PowerBlocCoaPiece
                | Item::PowerBlocIdentity
                | Item::PowerBlocMapTexture
                | Item::PowerBlocName
                | Item::PrincipleGroup
                | Item::Principle
                | Item::PrestigeGoods
                | Item::ProductionMethodGroup
                | Item::ProductionMethod
                | Item::ProposalType
                | Item::Religion
                | Item::ScriptValue
                | Item::ScriptedButton
                | Item::ScriptedEffect
                | Item::ScriptedGui
                | Item::ScriptedList
                | Item::ScriptedModifier
                | Item::ScriptedProgressBar
                | Item::ScriptedRule
                | Item::ScriptedTrigger
                | Item::SocialClass
                | Item::SocialHierarchy
                | Item::StateTrait
                | Item::StrategicRegion
                | Item::SubjectType
                | Item::Technology
                | Item::Terrain
                | Item::TerrainManipulator
                | Item::Theme
                | Item::TreatyArticle
                | Item::TutorialLessonChain
                | Item::TutorialLesson
                | Item::WarGoalType
                | Item::ArmyDiorama
                | Item::CityBuildingVfx
                | Item::FleetDiorama
                | Item::Accessory
                | Item::PortraitModifierGroup
                | Item::Music
                | Item::MusicPlayerCategory
                // undocumented
                | Item::Modifier
                | Item::PortraitAnimation
    )
}
