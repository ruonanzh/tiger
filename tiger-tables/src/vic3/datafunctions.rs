use crate::datatype::{Arg, Args, Datatype, Vic3Datatype};
use crate::item::Item;

use Arg::*;
use Datatype::*;
use Vic3Datatype::*;

// The include/ files are converted from the game's data_type_* output files.
pub const GLOBAL_PROMOTES_VIC3: &[(&str, Args, Datatype)] =
    include!("include/data_global_promotes.rs");
pub const GLOBAL_FUNCTIONS_VIC3: &[(&str, Args, Datatype)] =
    include!("include/data_global_functions.rs");
pub const PROMOTES_VIC3: &[(&str, Datatype, Args, Datatype)] = include!("include/data_promotes.rs");
pub const FUNCTIONS_VIC3: &[(&str, Datatype, Args, Datatype)] =
    include!("include/data_functions.rs");

// Victoria 3 1.15.3 dump_data_types. The export supplies arity but not argument
// types. Use the vanilla GUI call sites where available, otherwise Unknown.
pub const FUNCTIONS_VIC3_1_15_3: &[(&str, Datatype, Args, Datatype)] = &[
    ("IsAlwaysPrivatized", Vic3(BuildingBrowserBuildingTypeItem), Args::Args(&[]), bool),
    ("ToggleAlwaysPrivatization", Vic3(BuildingBrowserBuildingTypeItem), Args::Args(&[]), Vic3(Command)),
    ("GetBulkActionNumActive", Vic3(BuildingBrowserPanel), Args::Args(&[DType(Unknown)]), int32),
    ("GetBulkActionNumBuildings", Vic3(BuildingBrowserPanel), Args::Args(&[DType(Unknown)]), int32),
    ("GetBulkActionNumEligible", Vic3(BuildingBrowserPanel), Args::Args(&[DType(CString)]), int32),
    ("GetBulkActionUnavailableReason", Vic3(BuildingBrowserPanel), Args::Args(&[DType(Unknown)]), CString),
    ("GetBulkAlwaysPrivatizationTypesDesc", Vic3(BuildingBrowserPanel), Args::Args(&[]), CString),
    ("IsBulkActionAllActive", Vic3(BuildingBrowserPanel), Args::Args(&[DType(CString)]), bool),
    ("IsBulkActionNoneActive", Vic3(BuildingBrowserPanel), Args::Args(&[DType(CString)]), bool),
    ("IsBulkAlwaysPrivatized", Vic3(BuildingBrowserPanel), Args::Args(&[]), bool),
    ("StartBulkAlwaysPrivatization", Vic3(BuildingBrowserPanel), Args::Args(&[]), Vic3(Command)),
    ("StopBulkAlwaysPrivatization", Vic3(BuildingBrowserPanel), Args::Args(&[]), Vic3(Command)),
    ("ToggleBulkAction", Vic3(BuildingBrowserPanel), Args::Args(&[DType(CString)]), Vic3(Command)),
    ("ToggleBulkPrivatizationMenu", Vic3(BuildingBrowserPanel), Args::Args(&[DType(Vic3(PdxGuiWidget))]), void),
    ("TurnOffBulkAction", Vic3(BuildingBrowserPanel), Args::Args(&[DType(Unknown)]), Vic3(Command)),
    ("TurnOnBulkAction", Vic3(BuildingBrowserPanel), Args::Args(&[DType(Unknown)]), Vic3(Command)),
    ("AccessBottomItems", Vic3(ConstructionAmountMenu), Args::Args(&[]), Unknown),
    ("AccessSelf", Vic3(ConstructionAmountMenu), Args::Args(&[]), Vic3(ConstructionAmountMenu)),
    ("AccessTopItems", Vic3(ConstructionAmountMenu), Args::Args(&[]), Unknown),
    ("GetTitle", Vic3(ConstructionAmountMenu), Args::Args(&[]), CString),
    ("Self", Vic3(ConstructionAmountMenu), Args::Args(&[]), Vic3(ConstructionAmountMenu)),
    ("AccessSelf", Vic3(ConstructionAmountMenuItem), Args::Args(&[]), Vic3(ConstructionAmountMenuItem)),
    ("GetAmount", Vic3(ConstructionAmountMenuItem), Args::Args(&[]), int32),
    ("GetCommand", Vic3(ConstructionAmountMenuItem), Args::Args(&[]), Vic3(Command)),
    ("GetTooltip", Vic3(ConstructionAmountMenuItem), Args::Args(&[]), CString),
    ("Self", Vic3(ConstructionAmountMenuItem), Args::Args(&[]), Vic3(ConstructionAmountMenuItem)),
    ("ClearFilteredConstructionQueue", Vic3(ConstructionPanel), Args::Args(&[]), Vic3(Command)),
    ("GetClearFilteredConstructionQueueInvalidDesc", Vic3(ConstructionPanel), Args::Args(&[]), CString),
    ("GetGDPChangeOverPastYear", Vic3(Country), Args::Args(&[]), CFixedPoint),
    ("GetGDPGrowthOverPastYear", Vic3(Country), Args::Args(&[]), CFixedPoint),
    ("GetGDPGrowthRanking", Vic3(Country), Args::Args(&[]), CString),
    ("HandToAI", Vic3(Country), Args::Args(&[]), Vic3(Command)),
    ("HasYearOfGDPHistory", Vic3(Country), Args::Args(&[]), bool),
    ("IsVacatedByPlayer", Vic3(Country), Args::Args(&[]), bool),
    ("GetNeighborInvolvementDesc", Vic3(InterestTierType), Args::Args(&[]), CString),
    ("GetStraits", Vic3(Market), Args::Args(&[]), Unknown),
    ("IsConstructionAmountMenuOpen", Vic3(RightClickMenuManager), Args::Args(&[]), bool),
    ("IsConstructionAmountMenuOpenFor", Vic3(RightClickMenuManager), Args::Args(&[DType(Vic3(Building))]), bool),
    ("ToggleConstructionAmountMenu", Vic3(RightClickMenuManager), Args::Args(&[DType(Vic3(Building)), DType(Vic3(PdxGuiWidget))]), void),
    ("ToggleMilitaryConstructionAmountMenu", Vic3(RightClickMenuManager), Args::Args(&[DType(Vic3(Building)), DType(Vic3(MilitaryFormation)), DType(Vic3(CombatUnitType)), DType(Vic3(PdxGuiWidget))]), void),
    ("GetIDString", Vic3(Strait), Args::Args(&[]), CString),
];

pub const GLOBAL_FUNCTIONS_VIC3_1_15_2: &[(&str, Args, Datatype)] =
    &[("GetNumSelectedFleetsMissionSeaRegions", Args::Args(&[]), int32)];
pub const PROMOTES_VIC3_1_15_2: &[(&str, Datatype, Args, Datatype)] = &[
    ("AccessWarParticipant", Vic3(BattleParticipant), Args::Args(&[]), Vic3(WarParticipant)),
];
pub const FUNCTIONS_VIC3_1_15_2: &[(&str, Datatype, Args, Datatype)] = &[
    ("GetTargetInvolvementTooltipTagIn", Vic3(Country), Args::Args(&[DType(Unknown)]), CString),
    ("GetSelectionEditNavalMissionDescriptiveText", Vic3(MapInteractionManager), Args::Args(&[]), CString),
    ("GetSelectionEditNavalMissionExtraText", Vic3(MapInteractionManager), Args::Args(&[]), CString),
    ("Check", Vic3(MilitaryFormation), Args::Args(&[]), void),
    ("CancelSelectedFleetMissions", Vic3(Province), Args::Args(&[]), Vic3(Command)),
    ("GetSelectionEditNavalMissionTitle", Vic3(Province), Args::Args(&[]), CString),
    ("GetSelectionEditNavalMissionTooltip", Vic3(Province), Args::Args(&[]), CString),
    ("IsSelectionEditingNavalMission", Vic3(Province), Args::Args(&[]), bool),
    ("ToggleSelectNavalMissionTypeForSeaNode", Vic3(RightClickMenuManager), Args::Args(&[DType(Unknown), DType(Unknown)]), void),
    ("GetMaxConscriptBattalions", Vic3(Country), Args::Args(&[]), int32),
    ("GetNumStationSelectionsCapped", Vic3(MilitaryFormation), Args::Args(&[]), int32),
    ("GetWorldMarketHubTradingStates", Vic3(State), Args::Args(&[]), Unknown),
    ("HasCheckedMilitaryPanelFleets", Vic3(SeaNodeMovementMarker), Args::Args(&[]), bool),
    ("HasExports", Vic3(MarketPanel), Args::Args(&[]), bool),
    ("HasImports", Vic3(MarketPanel), Args::Args(&[]), bool),
    ("HasSelectionEditNavalMissionInteraction", Vic3(MapInteractionManager), Args::Args(&[]), bool),
    ("IsChecked", Vic3(MilitaryFormation), Args::Args(&[]), bool),
    ("IsNumStationSelectionsCapped", Vic3(MilitaryFormation), Args::Args(&[]), bool),
    ("IsSelectNavalMissionTypeForSeaNodeOpen", Vic3(RightClickMenuManager), Args::Args(&[]), bool),
    // The 1.15.2 export lists one argument without its type.
    ("OnSelectedFleetsRightClick", Vic3(Province), Args::Args(&[DType(Unknown)]), void),
    ("ToggleChecked", Vic3(MilitaryFormation), Args::Args(&[]), void),
    ("WouldCancelSelectedFleetMissions", Vic3(Province), Args::Args(&[]), bool),
    ("WouldRemoveSeaRegionFromSelectedFleetMissions", Vic3(Province), Args::Args(&[]), bool),
    ("WouldSelectNewMissionForSelectedFleets", Vic3(Province), Args::Args(&[]), bool),
];
