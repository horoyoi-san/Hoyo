use serde::{Deserialize, de::DeserializeOwned};
use serde_json::Value;
use std::{
    collections::{BTreeMap, BTreeSet, HashMap, HashSet},
    fs,
    path::{Component, Path, PathBuf},
    sync::LazyLock,
};

#[derive(Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Vector {
    pub x: i32,
    pub y: i32,
    pub z: i32,
}

#[derive(Deserialize, Copy, PartialEq, Clone)]
#[serde(rename_all = "camelCase")]
#[repr(u32)]
pub enum PropState {
    Closed = 0,
    Open = 1,
    Locked = 2,
    BridgeState1 = 3,
    BridgeState2 = 4,
    BridgeState3 = 5,
    BridgeState4 = 6,
    CheckPointDisable = 7,
    CheckPointEnable = 8,
    TriggerDisable = 9,
    TriggerEnable = 10,
    ChestLocked = 11,
    ChestClosed = 12,
    ChestUsed = 13,
    Elevator1 = 14,
    Elevator2 = 15,
    Elevator3 = 16,
    WaitActive = 17,
    EventClose = 18,
    EventOpen = 19,
    Hidden = 20,
    TeleportGate0 = 21,
    TeleportGate1 = 22,
    TeleportGate2 = 23,
    TeleportGate3 = 24,
    Destructed = 25,
    CustomState01 = 101,
    CustomState02 = 102,
    CustomState03 = 103,
    CustomState04 = 104,
    CustomState05 = 105,
    CustomState06 = 106,
    CustomState07 = 107,
    CustomState08 = 108,
    CustomState09 = 109,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PropItemCost {
    pub item_id: u32,
    pub item_num: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PropInteractionRule {
    pub source_state: u32,
    pub target_state: u32,
    pub interact_cost_type: String,
    pub item_costs: Vec<PropItemCost>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChestRewardInfo {
    pub chest_type: u32,
    pub items: Vec<PropItemCost>,
}

#[derive(Deserialize)]
struct InteractConfigRow {
    #[serde(rename = "InteractID")]
    interact_id: u32,
    #[serde(rename = "SrcState", default)]
    source_state: String,
    #[serde(rename = "TargetState", default)]
    target_state: String,
    #[serde(rename = "InteractCostType", default)]
    interact_cost_type: String,
    #[serde(rename = "ItemCostList", default)]
    item_costs: Vec<InteractConfigItemCost>,
}

#[derive(Deserialize)]
struct InteractConfigItemCost {
    #[serde(rename = "ItemID")]
    item_id: u32,
    #[serde(rename = "ItemNum")]
    item_num: u32,
}

fn parse_prop_state(name: &str) -> Option<u32> {
    let state = match name {
        "" | "Closed" => PropState::Closed,
        "Open" => PropState::Open,
        "Locked" => PropState::Locked,
        "BridgeState1" => PropState::BridgeState1,
        "BridgeState2" => PropState::BridgeState2,
        "BridgeState3" => PropState::BridgeState3,
        "BridgeState4" => PropState::BridgeState4,
        "CheckPointDisable" => PropState::CheckPointDisable,
        "CheckPointEnable" => PropState::CheckPointEnable,
        "TriggerDisable" => PropState::TriggerDisable,
        "TriggerEnable" => PropState::TriggerEnable,
        "ChestLocked" => PropState::ChestLocked,
        "ChestClosed" => PropState::ChestClosed,
        "ChestUsed" => PropState::ChestUsed,
        "Elevator1" => PropState::Elevator1,
        "Elevator2" => PropState::Elevator2,
        "Elevator3" => PropState::Elevator3,
        "WaitActive" => PropState::WaitActive,
        "EventClose" => PropState::EventClose,
        "EventOpen" => PropState::EventOpen,
        "Hidden" => PropState::Hidden,
        "TeleportGate0" => PropState::TeleportGate0,
        "TeleportGate1" => PropState::TeleportGate1,
        "TeleportGate2" => PropState::TeleportGate2,
        "TeleportGate3" => PropState::TeleportGate3,
        "Destructed" => PropState::Destructed,
        "CustomState01" => PropState::CustomState01,
        "CustomState02" => PropState::CustomState02,
        "CustomState03" => PropState::CustomState03,
        "CustomState04" => PropState::CustomState04,
        "CustomState05" => PropState::CustomState05,
        "CustomState06" => PropState::CustomState06,
        "CustomState07" => PropState::CustomState07,
        "CustomState08" => PropState::CustomState08,
        "CustomState09" => PropState::CustomState09,
        _ => return None,
    };
    Some(state as u32)
}

fn load_prop_interaction_config() -> anyhow::Result<HashMap<u32, PropInteractionRule>> {
    let data_root = main_game_data_dir()?;
    let rows = read_main_json::<Vec<InteractConfigRow>>(
        &data_root,
        Path::new("ExcelOutput/InteractConfig.json"),
    )?;
    let mut rules = HashMap::with_capacity(rows.len());
    for row in rows {
        let source_state = parse_prop_state(&row.source_state).ok_or_else(|| {
            anyhow::anyhow!(
                "InteractConfig interaction {} has unknown source state {:?}",
                row.interact_id,
                row.source_state
            )
        })?;
        let target_state = parse_prop_state(&row.target_state).ok_or_else(|| {
            anyhow::anyhow!(
                "InteractConfig interaction {} has unknown target state {:?}",
                row.interact_id,
                row.target_state
            )
        })?;
        let rule = PropInteractionRule {
            source_state,
            target_state,
            interact_cost_type: row.interact_cost_type,
            item_costs: row
                .item_costs
                .into_iter()
                .map(|cost| PropItemCost {
                    item_id: cost.item_id,
                    item_num: cost.item_num,
                })
                .collect(),
        };
        if rules.insert(row.interact_id, rule).is_some() {
            anyhow::bail!(
                "InteractConfig contains duplicate interaction {}",
                row.interact_id
            );
        }
    }
    Ok(rules)
}

pub static PROP_INTERACTION_CONFIG: LazyLock<anyhow::Result<HashMap<u32, PropInteractionRule>>> =
    LazyLock::new(load_prop_interaction_config);

#[derive(Deserialize)]
struct MazeChestRow {
    #[serde(rename = "ID")]
    id: u32,
    #[serde(rename = "ChestType", default)]
    chest_types: Vec<String>,
}

#[derive(Deserialize)]
struct PlaneEventChestReward {
    #[serde(rename = "EventID")]
    event_id: u32,
    #[serde(rename = "Reward", default)]
    reward_id: u32,
}

#[derive(Deserialize)]
struct ChestDropRandom {
    item: u32,
    min: u32,
    max: u32,
}

#[derive(Deserialize)]
struct ChestDropWorld {
    #[serde(rename = "item")]
    item_id: u32,
    #[serde(flatten)]
    counts: HashMap<String, u32>,
}

#[derive(Deserialize)]
struct ChestDropAmounts {
    default_level: String,
    levels: HashMap<String, HashMap<u32, u32>>,
    random: Vec<ChestDropRandom>,
    worlds: HashMap<String, ChestDropWorld>,
}

fn merge_reward_item(items: &mut HashMap<u32, u32>, item_id: u32, item_num: u32) {
    if item_id != 0 && item_num != 0 {
        *items.entry(item_id).or_default() += item_num;
    }
}

fn reward_data_items(row: &Value) -> HashMap<u32, u32> {
    let mut items = HashMap::new();
    if let Some(hcoin) = row.get("Hcoin").and_then(Value::as_u64) {
        merge_reward_item(&mut items, 1, hcoin.min(u32::MAX as u64) as u32);
    }
    let Some(fields) = row.as_object() else {
        return items;
    };
    for (name, item) in fields {
        let Some(index) = name.strip_prefix("ItemID_") else {
            continue;
        };
        let Some(item_id) = item.as_u64().map(|value| value as u32) else {
            continue;
        };
        let Some(item_num) = fields
            .get(&format!("Count_{index}"))
            .and_then(Value::as_u64)
            .map(|value| value as u32)
        else {
            continue;
        };
        merge_reward_item(&mut items, item_id, item_num);
    }
    items
}

fn load_chest_reward_config() -> anyhow::Result<HashMap<u32, ChestRewardInfo>> {
    let data_root = main_game_data_dir()?;
    let chests =
        read_main_json::<Vec<MazeChestRow>>(&data_root, Path::new("ExcelOutput/MazeChest.json"))?;
    let plane_events = read_main_json::<Vec<PlaneEventChestReward>>(
        &data_root,
        Path::new("ExcelOutput/PlaneEvent.json"),
    )?;
    let reward_rows =
        read_main_json::<Vec<Value>>(&data_root, Path::new("ExcelOutput/RewardData.json"))?;
    let drop_path = project_path("resources/ChestDropAmounts.json");
    let drop_text = fs::read_to_string(&drop_path)
        .map_err(|error| anyhow::anyhow!("Could not read {}: {error}", drop_path.display()))?;
    let drop_amounts: ChestDropAmounts = serde_json::from_str(&drop_text)?;

    let mut reward_id_by_chest = HashMap::new();
    for row in plane_events {
        if row.reward_id != 0 {
            reward_id_by_chest
                .entry(row.event_id)
                .or_insert(row.reward_id);
        }
    }
    let reward_items_by_id = reward_rows
        .iter()
        .filter_map(|row| {
            Some((
                row.get("RewardID")?.as_u64()? as u32,
                reward_data_items(row),
            ))
        })
        .collect::<HashMap<_, _>>();

    let mut rewards = HashMap::with_capacity(chests.len());
    for chest in chests {
        let world = chest
            .chest_types
            .iter()
            .find_map(|kind| kind.strip_prefix("CHEST_WORLD_"))
            .unwrap_or("");
        let level = chest
            .chest_types
            .iter()
            .find_map(|kind| {
                kind.strip_prefix("CHEST_")
                    .and_then(|kind| kind.strip_suffix("_LEVEL"))
            })
            .unwrap_or(&drop_amounts.default_level);
        let level = if drop_amounts.levels.contains_key(level) {
            level
        } else {
            &drop_amounts.default_level
        };

        let mut items = HashMap::new();
        if let Some(level_items) = drop_amounts.levels.get(level) {
            for (&item_id, &item_num) in level_items {
                merge_reward_item(&mut items, item_id, item_num);
            }
        }
        for random in &drop_amounts.random {
            let span = random.max.saturating_sub(random.min).saturating_add(1);
            let item_num = random.min + chest.id % span.max(1);
            merge_reward_item(&mut items, random.item, item_num);
        }
        if let Some(world_drop) = drop_amounts.worlds.get(world) {
            if let Some(&item_num) = world_drop.counts.get(level) {
                merge_reward_item(&mut items, world_drop.item_id, item_num);
            }
        }
        if let Some(&reward_id) = reward_id_by_chest.get(&chest.id) {
            if let Some(reward_items) = reward_items_by_id.get(&reward_id) {
                for (&item_id, &item_num) in reward_items {
                    merge_reward_item(&mut items, item_id, item_num);
                }
            }
        }

        let chest_type = if chest
            .chest_types
            .iter()
            .any(|kind| kind.contains("TREASURE_CHALLENGE"))
        {
            102
        } else if chest
            .chest_types
            .iter()
            .any(|kind| kind.contains("TREASURE_PUZZLE"))
        {
            104
        } else {
            101
        };
        rewards.insert(
            chest.id,
            ChestRewardInfo {
                chest_type,
                items: items
                    .into_iter()
                    .map(|(item_id, item_num)| PropItemCost { item_id, item_num })
                    .collect(),
            },
        );
    }

    if !rewards.contains_key(&0) {
        let mut items = HashMap::new();
        if let Some(level_items) = drop_amounts.levels.get(&drop_amounts.default_level) {
            for (&item_id, &item_num) in level_items {
                merge_reward_item(&mut items, item_id, item_num);
            }
        }
        for random in &drop_amounts.random {
            merge_reward_item(&mut items, random.item, random.min);
        }
        rewards.insert(
            0,
            ChestRewardInfo {
                chest_type: 101,
                items: items
                    .into_iter()
                    .map(|(item_id, item_num)| PropItemCost { item_id, item_num })
                    .collect(),
            },
        );
    }
    Ok(rewards)
}

pub static CHEST_REWARD_CONFIG: LazyLock<anyhow::Result<HashMap<u32, ChestRewardInfo>>> =
    LazyLock::new(load_chest_reward_config);

#[derive(Deserialize)]
struct RawTutorialData {
    #[serde(rename = "TutorialID")]
    id: u32,
}

#[derive(Deserialize)]
struct RawTutorialGuideGroup {
    #[serde(rename = "GroupID")]
    id: u32,
}

fn load_tutorial_resource_ids() -> anyhow::Result<(Vec<u32>, Vec<u32>)> {
    let data_root = main_game_data_dir()?;
    let mut tutorials = read_main_json::<Vec<RawTutorialData>>(
        &data_root,
        Path::new("ExcelOutput/TutorialData.json"),
    )?
    .into_iter()
    .map(|row| row.id)
    .filter(|id| *id != 0)
    .collect::<Vec<_>>();
    let mut guides = read_main_json::<Vec<RawTutorialGuideGroup>>(
        &data_root,
        Path::new("ExcelOutput/TutorialGuideGroup.json"),
    )?
    .into_iter()
    .map(|row| row.id)
    .filter(|id| *id != 0)
    .collect::<Vec<_>>();
    tutorials.sort_unstable();
    tutorials.dedup();
    guides.sort_unstable();
    guides.dedup();
    if tutorials.is_empty() || guides.is_empty() {
        anyhow::bail!("TutorialData or TutorialGuideGroup contains no IDs");
    }
    Ok((tutorials, guides))
}

pub static TUTORIAL_RESOURCE_IDS: LazyLock<anyhow::Result<(Vec<u32>, Vec<u32>)>> =
    LazyLock::new(load_tutorial_resource_ids);

#[derive(Deserialize)]
struct RawContentPackageConfig {
    #[serde(rename = "ContentID")]
    id: u32,
    #[serde(rename = "MainMissionIDList", default)]
    main_mission_ids: Vec<u32>,
}

fn load_content_package_config() -> anyhow::Result<Vec<RawContentPackageConfig>> {
    let data_root = main_game_data_dir()?;
    let packages = read_main_json::<Vec<RawContentPackageConfig>>(
        &data_root,
        Path::new("ExcelOutput/ContentPackageConfig.json"),
    )?;
    if packages.is_empty() {
        anyhow::bail!("ContentPackageConfig contains no rows");
    }
    Ok(packages)
}

fn load_content_package_ids() -> anyhow::Result<Vec<u32>> {
    let mut ids = load_content_package_config()?
        .into_iter()
        .map(|row| row.id)
        .filter(|id| *id != 0)
        .collect::<Vec<_>>();
    ids.sort_unstable();
    ids.dedup();
    if ids.is_empty() {
        anyhow::bail!("ContentPackageConfig contains no IDs");
    }
    Ok(ids)
}

pub static CONTENT_PACKAGE_IDS: LazyLock<anyhow::Result<Vec<u32>>> =
    LazyLock::new(load_content_package_ids);

fn load_content_package_main_mission_ids() -> anyhow::Result<Vec<u32>> {
    let mut ids = load_content_package_config()?
        .into_iter()
        .filter(|row| row.id != 0)
        .flat_map(|row| row.main_mission_ids)
        .filter(|id| *id != 0)
        .collect::<Vec<_>>();
    ids.sort_unstable();
    ids.dedup();
    if ids.is_empty() {
        anyhow::bail!("ContentPackageConfig contains no main mission IDs");
    }
    Ok(ids)
}

pub static CONTENT_PACKAGE_MAIN_MISSION_IDS: LazyLock<anyhow::Result<Vec<u32>>> =
    LazyLock::new(load_content_package_main_mission_ids);

/// Collects the main missions named by `[RealFinishMainMission:X]` terms.
fn unlock_expression_main_missions(expression: &str) -> impl Iterator<Item = u32> + '_ {
    expression
        .split('[')
        .filter_map(|term| term.split_once(']').map(|(term, _)| term))
        .filter_map(|term| term.split_once(':'))
        .filter(|(kind, _)| matches!(*kind, "RealFinishMainMission" | "FinishMainMission"))
        .filter_map(|(_, id)| id.parse().ok())
}

/// Main missions the client requires before it shows a map, opens a system or
/// opens an endgame mode (Pure Fiction, Apocalyptic Shadow, Anomaly Arbitration).
fn load_unlock_main_mission_ids() -> anyhow::Result<Vec<u32>> {
    let data_root = main_game_data_dir()?;
    let table =
        |name: &str| read_main_json::<Vec<Value>>(&data_root, &Path::new("ExcelOutput").join(name));
    let mut ids = BTreeSet::new();

    for name in [
        "NavMapSubTab.json",
        "MazeFloorUnlock.json",
        "MapEntranceUnlock.json",
    ] {
        for row in table(name)? {
            if let Some(expression) = row.get("UnlockConditionExpression").and_then(Value::as_str) {
                ids.extend(unlock_expression_main_missions(expression));
            }
        }
    }
    for name in [
        "ChallengeGroupConfig.json",
        "ChallengeStoryGroupConfig.json",
        "ChallengeBossGroupConfig.json",
    ] {
        ids.extend(
            table(name)?
                .iter()
                .filter_map(|row| row.get("PreMissionID")?.as_u64())
                .filter_map(|id| u32::try_from(id).ok()),
        );
    }
    for (name, columns) in [
        ("FuncUnlockData.json", &["Conditions"][..]),
        (
            "ChallengeGeneralConfig.json",
            &["PreConditions", "GuideConditions"][..],
        ),
        (
            "ActivityPanelCondition.json",
            &["PreConditions", "GuideConditions"][..],
        ),
    ] {
        for row in table(name)? {
            ids.extend(
                columns
                    .iter()
                    .filter_map(|column| row.get(*column)?.as_array())
                    .flatten()
                    .filter(|condition| {
                        condition.get("Type").and_then(Value::as_str) == Some("FinishMainMission")
                    })
                    .filter_map(|condition| condition.get("Param")?.as_str()?.parse::<u32>().ok()),
            );
        }
    }

    // The client looks every reported mission up, so drop IDs it does not have.
    let known = table("MainMission.json")?
        .iter()
        .filter_map(|row| row.get("MainMissionID")?.as_u64())
        .filter_map(|id| u32::try_from(id).ok())
        .collect::<HashSet<_>>();
    ids.retain(|id| known.contains(id));
    if ids.is_empty() {
        anyhow::bail!("Unlock tables contain no main mission IDs");
    }
    Ok(ids.into_iter().collect())
}

pub static UNLOCK_MAIN_MISSION_IDS: LazyLock<anyhow::Result<Vec<u32>>> =
    LazyLock::new(load_unlock_main_mission_ids);

/// Scheduled challenge groups by mode (`Memory`, `Story`, `Boss`).
fn load_scheduled_challenge_groups() -> anyhow::Result<BTreeMap<String, Vec<u32>>> {
    #[derive(Deserialize)]
    struct Row {
        #[serde(rename = "GroupID")]
        group_id: u32,
        #[serde(rename = "ChallengeGroupType", default)]
        mode: String,
        #[serde(rename = "ScheduleDataID", default)]
        schedule_id: u32,
    }

    let data_root = main_game_data_dir()?;
    let mut modes = BTreeMap::<String, Vec<u32>>::new();
    for name in [
        "ChallengeGroupConfig.json",
        "ChallengeStoryGroupConfig.json",
        "ChallengeBossGroupConfig.json",
    ] {
        let rows: Vec<Row> = read_main_json(&data_root, &Path::new("ExcelOutput").join(name))?;
        for row in rows {
            if row.schedule_id != 0 && !row.mode.is_empty() {
                modes.entry(row.mode).or_default().push(row.group_id);
            }
        }
    }
    Ok(modes)
}

pub static SCHEDULED_CHALLENGE_GROUPS: LazyLock<anyhow::Result<BTreeMap<String, Vec<u32>>>> =
    LazyLock::new(load_scheduled_challenge_groups);

#[derive(Deserialize, Copy, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
#[repr(u32)]
pub enum PlaneType {
    Unknown = 0,
    Maze = 2,
    Train = 3,
    Challenge = 4,
    Rogue = 5,
    Raid = 6,
    AetherDivide = 7,
    TrialActivity = 8,
    Town = 1,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SceneMonsterInfo {
    pub pos: Vector,
    pub rot: Vector,
    pub group_id: u32,
    pub inst_id: u32,
    pub monster_id: u32,
    pub event_id: u32,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SceneNpcInfo {
    pub pos: Vector,
    pub rot: Vector,
    pub group_id: u32,
    pub inst_id: u32,
    pub npc_id: u32,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScenePropInfo {
    pub pos: Vector,
    pub rot: Vector,
    pub group_id: u32,
    pub inst_id: u32,
    pub chest_id: u32,
    pub prop_state: u32,
    pub prop_id: u32,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TeleportInfo {
    pub pos: Vector,
    pub rot: Vector,
    // pub group_id: u32,
    // pub inst_id: u32,
    // pub anchor_id: u32,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SceneAnchorInfo {
    #[serde(default)]
    pub anchor_id: u32,
    pub pos: Vector,
    pub rot: Vector,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SceneData {
    pub npcs: Vec<SceneNpcInfo>,
    pub props: Vec<ScenePropInfo>,
    pub monsters: Vec<SceneMonsterInfo>,
    pub anchors: Vec<SceneAnchorInfo>,
    pub teleports: HashMap<u32, TeleportInfo>,
    pub has_state_transitions: bool,
    pub finished_sub_missions: Vec<u32>,
    pub finished_main_missions: Vec<u32>,
    pub chests: Vec<u32>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LevelOutputConfig {
    pub is_entered_scene_info: bool,
    pub scenes: HashMap<u32, SceneData>,
    pub start_anchor: Option<SceneAnchorInfo>,
    pub plane_type: u32,
    pub world_id: u32,
    pub sections: Vec<u32>,
    #[serde(default, deserialize_with = "deserialize_saved_values")]
    pub saved_values: HashMap<String, i32>,
}

const MAIN_GAME_DATA_DIR_ENV: &str = "HOYO_GAME_DATA_DIR";

pub fn main_game_data_dir() -> anyhow::Result<PathBuf> {
    let path = std::env::var_os(MAIN_GAME_DATA_DIR_ENV)
        .map(PathBuf::from)
        .unwrap_or_else(|| project_path("resources"));
    if !path.join("ExcelOutput").is_dir()
        || !path
            .join("Config")
            .join("LevelOutput")
            .join("RuntimeFloor")
            .is_dir()
        || !path
            .join("ExcelOutputGameCore")
            .join("StageConfig.json")
            .is_file()
        || !path
            .join("ExcelOutputGameCore")
            .join("AvatarConfig.json")
            .is_file()
        || !path.join("ExcelOutput").join("CocoonConfig.json").is_file()
    {
        anyhow::bail!(
            "{} must point to the Akivili game-data root containing ExcelOutput/CocoonConfig.json, AvatarConfig.json, StageConfig.json, and Config/LevelOutput/RuntimeFloor",
            path.display()
        );
    }
    Ok(path)
}

pub fn load_main_scene_config(entry_id: u32) -> anyhow::Result<LevelOutputConfig> {
    load_main_scene_config_from(&main_game_data_dir()?, entry_id)
}

fn load_main_scene_config_from(
    data_root: &Path,
    entry_id: u32,
) -> anyhow::Result<LevelOutputConfig> {
    let entrance = MAP_ENTRANCE_CONFIG
        .get(&entry_id)
        .ok_or_else(|| anyhow::anyhow!("Map entrance {entry_id} is missing"))?;
    let plane = MAZE_PLANE_CONFIG
        .get(&entrance.plane_id)
        .ok_or_else(|| anyhow::anyhow!("Maze plane {} is missing", entrance.plane_id))?;
    let plane_type = match plane.plane_type.as_str() {
        "Town" => PlaneType::Town as u32,
        "Maze" => PlaneType::Maze as u32,
        "Train" => PlaneType::Train as u32,
        "Challenge" => PlaneType::Challenge as u32,
        "Rogue" => PlaneType::Rogue as u32,
        "Raid" => PlaneType::Raid as u32,
        "AetherDivide" => PlaneType::AetherDivide as u32,
        "TrialActivity" => PlaneType::TrialActivity as u32,
        value => anyhow::bail!("Unknown plane type {value:?} for plane {}", plane.plane_id),
    };

    let floor_path = PathBuf::from(format!(
        "Config/LevelOutput/RuntimeFloor/P{}_F{}.json",
        entrance.plane_id, entrance.floor_id
    ));
    let floor: RuntimeFloor = read_main_json(data_root, &floor_path)?;
    let saved_value_definitions = floor
        .dimension_list
        .first()
        .map(|dimension| dimension.saved_values.as_slice())
        .filter(|values| !values.is_empty())
        .unwrap_or(floor.saved_values.as_slice());
    let saved_values = saved_value_definitions
        .iter()
        .filter(|saved_value| !saved_value.name.is_empty())
        .map(|saved_value| {
            (
                saved_value.name.clone(),
                saved_value.default_value.unwrap_or_default(),
            )
        })
        .collect::<HashMap<_, _>>();
    let carriers = load_group_carriers(data_root, entrance.floor_id, &floor, &saved_values)?;
    let default_group_indexes = floor.dimension_list.first().map(|dimension| {
        dimension
            .group_index_list
            .iter()
            .copied()
            .collect::<HashSet<_>>()
    });
    let entrance_start_anchor = if entrance.start_group_id != 0 && entrance.start_anchor_id != 0 {
        floor
            .group_instance_list
            .iter()
            .enumerate()
            .find(|(index, instance)| {
                instance.id == entrance.start_group_id
                    && default_group_indexes
                        .as_ref()
                        .is_none_or(|indexes| indexes.contains(index))
            })
            .map(|(index, _)| (index, entrance.start_anchor_id))
    } else {
        floor.dimension_list.first().and_then(|dimension| {
            let anchor_id = if dimension.start_anchor_id != 0 {
                dimension.start_anchor_id
            } else {
                floor.start_anchor_id
            };
            dimension
                .start_group_index
                .filter(|index| {
                    default_group_indexes
                        .as_ref()
                        .is_none_or(|indexes| indexes.contains(index))
                })
                .filter(|_| anchor_id != 0)
                .map(|index| (index, anchor_id))
        })
    };
    let mut groups = Vec::new();
    let mut anchors = HashMap::new();
    let mut start_anchor = None;

    for (index, instance) in floor.group_instance_list.iter().enumerate() {
        if default_group_indexes
            .as_ref()
            .is_some_and(|indexes| !indexes.contains(&index))
        {
            continue;
        }
        let group_path = Path::new(&instance.group_path);
        if group_path.is_absolute()
            || group_path
                .components()
                .any(|component| component == Component::ParentDir)
        {
            anyhow::bail!(
                "Invalid group path {:?} in floor {}",
                instance.group_path,
                entrance.floor_id
            );
        }
        let group: RuntimeSceneGroup = read_main_json(data_root, group_path)?;
        for anchor in group
            .anchor_list
            .iter()
            .filter(|anchor| !anchor.is_deleted())
        {
            if let Ok((pos, rot)) = carried_motion(&carriers, instance.id, anchor) {
                anchors.insert(
                    (instance.id, anchor.id),
                    SceneAnchorInfo {
                        anchor_id: anchor.id,
                        pos,
                        rot,
                    },
                );
            }
        }
        if let Some((_, anchor_id)) =
            entrance_start_anchor.filter(|(start_index, _)| *start_index == index)
        {
            if start_anchor.is_none() {
                if let Some(anchor) = group
                    .anchor_list
                    .iter()
                    .find(|anchor| anchor.id == anchor_id && !anchor.is_deleted())
                {
                    let (pos, rot) = carried_motion(&carriers, instance.id, anchor)?;
                    start_anchor = Some(SceneAnchorInfo {
                        anchor_id: anchor.id,
                        pos,
                        rot,
                    });
                }
            }
        }
        let common = floor
            .group_instance_common_map
            .get(&instance.id.to_string());
        if !group.should_load(common, &saved_values) {
            continue;
        }
        groups.push((instance.id, group));
    }

    let mut scenes = HashMap::with_capacity(groups.len());
    for (group_id, group) in &groups {
        let mut scene = SceneData {
            npcs: Vec::new(),
            props: Vec::new(),
            monsters: Vec::new(),
            anchors: group
                .anchor_list
                .iter()
                .filter(|anchor| !anchor.is_deleted())
                .map(|anchor| {
                    let (pos, rot) = carried_motion(&carriers, *group_id, anchor)?;
                    Ok(SceneAnchorInfo {
                        anchor_id: anchor.id,
                        pos,
                        rot,
                    })
                })
                .collect::<anyhow::Result<Vec<_>>>()?,
            teleports: HashMap::new(),
            has_state_transitions: group
                .group_state_list
                .as_ref()
                .is_some_and(|states| !states.is_empty()),
            finished_sub_missions: Vec::new(),
            finished_main_missions: Vec::new(),
            chests: Vec::new(),
        };

        for prop in group.prop_list.iter().filter(|entity| !entity.is_deleted()) {
            let Some(prop_state) = parse_prop_state(prop.state.as_deref().unwrap_or_default())
            else {
                tracing::warn!(
                    "Skipping prop {} in group {} due to unknown state {:?}",
                    prop.id,
                    group_id,
                    prop.state
                );
                continue;
            };
            let (pos, rot) = carried_motion(&carriers, *group_id, prop)?;
            let prop_state =
                if prop.mapping_info_id != 0 && prop_state == PropState::CheckPointDisable as u32 {
                    PropState::CheckPointEnable as u32
                } else {
                    prop_state
                };

            if prop.mapping_info_id != 0 {
                let anchor = prop
                    .anchor_group_id
                    .zip(prop.anchor_id)
                    .and_then(|key| anchors.get(&key));
                if prop.anchor_group_id.zip(prop.anchor_id).is_some() && anchor.is_none() {
                    tracing::warn!(
                        "Teleport prop {} in group {} references a missing anchor; using its own position",
                        prop.id,
                        group_id
                    );
                }
                let (teleport_pos, teleport_rot) = if let Some(anchor) = anchor {
                    (anchor.pos.clone(), anchor.rot.clone())
                } else {
                    (pos.clone(), rot.clone())
                };
                scene.teleports.insert(
                    prop.mapping_info_id,
                    TeleportInfo {
                        pos: teleport_pos,
                        rot: teleport_rot,
                    },
                );
            }
            scene.props.push(ScenePropInfo {
                pos,
                rot,
                group_id: *group_id,
                inst_id: prop.id,
                chest_id: prop.chest_id,
                prop_state,
                prop_id: prop.prop_id,
            });
        }

        for npc in group.npc_list.iter().filter(|entity| !entity.is_deleted()) {
            let (pos, rot) = carried_motion(&carriers, *group_id, npc)?;
            scene.npcs.push(SceneNpcInfo {
                pos,
                rot,
                group_id: *group_id,
                inst_id: npc.id,
                npc_id: npc.npc_id,
            });
        }

        for monster in group
            .monster_list
            .iter()
            .filter(|entity| !entity.is_deleted())
        {
            let (pos, rot) = carried_motion(&carriers, *group_id, monster)?;
            scene.monsters.push(SceneMonsterInfo {
                pos,
                rot,
                group_id: *group_id,
                inst_id: monster.id,
                monster_id: monster.monster_id,
                event_id: monster.event_id,
            });
        }

        scenes.insert(*group_id, scene);
    }

    let sections = load_main_scene_sections(data_root, entrance.plane_id, entrance.floor_id)?;

    Ok(LevelOutputConfig {
        is_entered_scene_info: true,
        scenes,
        start_anchor,
        plane_type,
        world_id: plane.world_id,
        sections,
        saved_values,
    })
}

fn load_main_scene_sections(
    data_root: &Path,
    plane_id: u32,
    floor_id: u32,
) -> anyhow::Result<Vec<u32>> {
    let path = data_root.join(format!(
        "Config/LevelOutput/Map/MapInfo_P{plane_id}_F{floor_id}.json"
    ));
    if !path.is_file() {
        return Ok(Vec::new());
    }
    let map_info: RuntimeMapInfo = read_main_json(
        data_root,
        Path::new(&format!(
            "Config/LevelOutput/Map/MapInfo_P{plane_id}_F{floor_id}.json"
        )),
    )?;
    Ok(map_info
        .area_list
        .into_iter()
        .flat_map(|area| area.minimap_volume.sections)
        .map(|section| section.id)
        .collect())
}

fn read_main_json<T: DeserializeOwned>(
    data_root: &Path,
    relative_path: &Path,
) -> anyhow::Result<T> {
    let path = data_root.join(relative_path);
    let text = fs::read_to_string(&path)
        .map_err(|error| anyhow::anyhow!("Could not read {}: {error}", path.display()))?;
    serde_json::from_str(text.trim_start_matches('\u{feff}'))
        .map_err(|error| anyhow::anyhow!("Could not parse {}: {error}", path.display()))
}

/// Where a moving part of a floor stands, in game units and degrees.
#[derive(Clone, Copy, Default)]
struct GroupCarrier {
    x: f64,
    y: f64,
    z: f64,
    yaw: f64,
}

/// Places the groups of moving parts, such as the five ships of Mingdi Fleet.
///
/// Those groups are stored in their part's own coordinates and saved values pick
/// where each part stands. The client moves what it loads itself, but takes the
/// server's entities as world coordinates, so they must be moved before sending.
/// Other floors keep unused copies of the file, hence the module check.
fn load_group_carriers(
    data_root: &Path,
    floor_id: u32,
    floor: &RuntimeFloor,
    saved_values: &HashMap<String, i32>,
) -> anyhow::Result<HashMap<u32, GroupCarrier>> {
    if !floor
        .level_feature_modules
        .iter()
        .any(|module| module == "GroupCarrier")
    {
        return Ok(HashMap::new());
    }
    let config: RawGroupCarrierConfig = read_main_json(
        data_root,
        Path::new(&format!(
            "Config/LevelOutput/LevelGroupCarrier/LevelGroupCarrier_Floor_{floor_id}.json"
        )),
    )?;

    let mut states = HashMap::new();
    for binding in &config.bindings {
        for mapping in &binding.state_mappings {
            let conditions = &mapping.condition.conditions;
            if let Some(condition) = conditions.iter().find(|row| row.operation != "Equal") {
                anyhow::bail!(
                    "Unknown group carrier condition {:?} on floor {floor_id}",
                    condition.operation
                );
            }
            if conditions.iter().all(|row| {
                saved_values
                    .get(&row.saved_value_name)
                    .copied()
                    .unwrap_or_default()
                    == row.value
            }) {
                for carrier_id in &binding.carrier_ids {
                    states
                        .entry(*carrier_id)
                        .or_insert(mapping.target_state_index);
                }
            }
        }
    }

    let mut groups = HashMap::new();
    for carrier in &config.carriers {
        let state = states.get(&carrier.id).copied().unwrap_or_default();
        let placed = carrier.states.get(&state.to_string()).ok_or_else(|| {
            anyhow::anyhow!(
                "Group carrier {} on floor {floor_id} has no state {state}",
                carrier.id
            )
        })?;
        if placed.rotation.x != 0.0 || placed.rotation.z != 0.0 {
            anyhow::bail!(
                "Group carrier {} on floor {floor_id} is tilted, which is not supported",
                carrier.id
            );
        }
        for group_id in &carrier.group_ids {
            groups.insert(
                *group_id,
                GroupCarrier {
                    x: placed.position.x,
                    y: placed.position.y,
                    z: placed.position.z,
                    yaw: placed.rotation.y,
                },
            );
        }
    }
    Ok(groups)
}

/// Position and rotation of an entity in world coordinates.
fn carried_motion(
    carriers: &HashMap<u32, GroupCarrier>,
    group_id: u32,
    entity: &RuntimeEntity,
) -> anyhow::Result<(Vector, Vector)> {
    let (pos, rot) = entity_motion(entity)?;
    let Some(carrier) = carriers.get(&group_id) else {
        return Ok((pos, rot));
    };
    let (sin, cos) = carrier.yaw.to_radians().sin_cos();
    let (x, z) = (f64::from(pos.x), f64::from(pos.z));
    Ok((
        Vector {
            x: (x * cos + z * sin + carrier.x * 1000.0).round() as i32,
            y: (f64::from(pos.y) + carrier.y * 1000.0).round() as i32,
            z: (-x * sin + z * cos + carrier.z * 1000.0).round() as i32,
        },
        Vector {
            y: (f64::from(rot.y) + carrier.yaw * 1000.0).round() as i32,
            ..rot
        },
    ))
}

#[derive(Deserialize)]
struct RawGroupCarrierConfig {
    #[serde(rename = "GroupCarriers")]
    carriers: Vec<RawGroupCarrier>,
    #[serde(rename = "FSVBindings", default)]
    bindings: Vec<RawGroupCarrierBinding>,
}

#[derive(Deserialize)]
struct RawGroupCarrier {
    #[serde(rename = "GroupCarrierID")]
    id: u32,
    #[serde(rename = "States")]
    states: HashMap<String, RawGroupCarrierState>,
    #[serde(rename = "GroupIDList", default)]
    group_ids: Vec<u32>,
}

#[derive(Deserialize)]
struct RawGroupCarrierState {
    #[serde(rename = "Position", default)]
    position: RawCarrierVector,
    #[serde(rename = "Rotation", default)]
    rotation: RawCarrierVector,
}

#[derive(Deserialize, Default)]
struct RawCarrierVector {
    #[serde(rename = "X", default)]
    x: f64,
    #[serde(rename = "Y", default)]
    y: f64,
    #[serde(rename = "Z", default)]
    z: f64,
}

#[derive(Deserialize)]
struct RawGroupCarrierBinding {
    #[serde(rename = "GroupCarrierIDList", default)]
    carrier_ids: Vec<u32>,
    #[serde(rename = "StateMappings", default)]
    state_mappings: Vec<RawGroupCarrierMapping>,
}

#[derive(Deserialize)]
struct RawGroupCarrierMapping {
    #[serde(rename = "Condition", default)]
    condition: RawGroupCarrierConditions,
    #[serde(rename = "TargetStateIndex", default)]
    target_state_index: u32,
}

#[derive(Deserialize, Default)]
struct RawGroupCarrierConditions {
    #[serde(rename = "Conditions", default)]
    conditions: Vec<RawGroupCarrierCondition>,
}

#[derive(Deserialize)]
struct RawGroupCarrierCondition {
    #[serde(rename = "SavedValueName")]
    saved_value_name: String,
    #[serde(rename = "Operation", default)]
    operation: String,
    #[serde(rename = "Value", default)]
    value: i32,
}

fn entity_motion(entity: &RuntimeEntity) -> anyhow::Result<(Vector, Vector)> {
    let scale = |value: Option<f64>, name: &str| -> anyhow::Result<i32> {
        let value = value.unwrap_or_default() * 1000.0;
        if !value.is_finite() || value < i32::MIN as f64 || value > i32::MAX as f64 {
            anyhow::bail!("Invalid {name} value {value}");
        }
        Ok(value.round() as i32)
    };
    Ok((
        Vector {
            x: scale(entity.pos_x, "PosX")?,
            y: scale(entity.pos_y, "PosY")?,
            z: scale(entity.pos_z, "PosZ")?,
        },
        Vector {
            x: 0,
            y: scale(entity.rot_y, "RotY")?,
            z: 0,
        },
    ))
}

#[derive(Deserialize, Default)]
struct RuntimeFloor {
    #[serde(rename = "StartAnchorID", default)]
    start_anchor_id: u32,
    #[serde(rename = "GroupInstanceList", default)]
    group_instance_list: Vec<RuntimeGroupInstance>,
    #[serde(rename = "GroupInstanceCommonMap", default)]
    group_instance_common_map: HashMap<String, RuntimeGroupCommon>,
    #[serde(rename = "DimensionList", default)]
    dimension_list: Vec<RuntimeDimension>,
    #[serde(rename = "SavedValues", default)]
    saved_values: Vec<RuntimeSavedValue>,
    #[serde(rename = "LevelFeatureModules", default)]
    level_feature_modules: Vec<String>,
}

#[derive(Deserialize, Default)]
struct RuntimeGroupInstance {
    #[serde(rename = "ID")]
    id: u32,
    #[serde(rename = "GroupPath")]
    group_path: String,
}

#[derive(Deserialize, Default)]
struct RuntimeGroupCommon {
    #[serde(rename = "LoadSide", default)]
    load_side: Option<String>,
    #[serde(rename = "Category", default)]
    category: Option<String>,
}

#[derive(Deserialize, Default)]
struct RuntimeDimension {
    #[serde(rename = "StartGroupIndex", default)]
    start_group_index: Option<usize>,
    #[serde(rename = "StartAnchorID", default)]
    start_anchor_id: u32,
    #[serde(rename = "GroupIndexList", default)]
    group_index_list: Vec<usize>,
    #[serde(rename = "SavedValues", default)]
    saved_values: Vec<RuntimeSavedValue>,
}

#[derive(Deserialize, Default)]
struct RuntimeSavedValue {
    #[serde(rename = "Name", default)]
    name: String,
    #[serde(rename = "DefaultValue", default)]
    default_value: Option<i32>,
}

#[derive(Deserialize, Default)]
struct RuntimeSceneGroup {
    #[serde(rename = "LoadSide", default)]
    load_side: Option<String>,
    #[serde(rename = "Category", default)]
    category: Option<String>,
    #[serde(rename = "OwnerMainMissionID", default)]
    owner_main_mission_id: Option<u32>,
    #[serde(rename = "GroupStateList", default)]
    group_state_list: Option<Vec<Value>>,
    #[serde(rename = "LoadCondition", default)]
    load_condition: Value,
    #[serde(rename = "SavedValueCondition", default)]
    saved_value_condition: Value,
    #[serde(rename = "AnchorList", default)]
    anchor_list: Vec<RuntimeEntity>,
    #[serde(rename = "PropList", default)]
    prop_list: Vec<RuntimeEntity>,
    #[serde(rename = "NPCList", default)]
    npc_list: Vec<RuntimeEntity>,
    #[serde(rename = "MonsterList", default)]
    monster_list: Vec<RuntimeEntity>,
}

impl RuntimeSceneGroup {
    fn should_load(
        &self,
        common: Option<&RuntimeGroupCommon>,
        saved_values: &HashMap<String, i32>,
    ) -> bool {
        let load_side = self
            .load_side
            .as_deref()
            .or_else(|| common.and_then(|info| info.load_side.as_deref()));
        let category = self
            .category
            .as_deref()
            .or_else(|| common.and_then(|info| info.category.as_deref()));
        load_side == Some("Server")
            && category != Some("Mission")
            && self.owner_main_mission_id.is_none()
            && !has_json_content(&self.load_condition)
            && saved_value_condition_matches(&self.saved_value_condition, saved_values)
    }
}

fn saved_value_condition_matches(condition: &Value, saved_values: &HashMap<String, i32>) -> bool {
    let Some(conditions) = condition.get("Conditions").and_then(Value::as_array) else {
        return true;
    };
    if conditions.is_empty() {
        return true;
    }

    let checks = conditions.iter().map(|condition| {
        let Some(name) = condition.get("SavedValueName").and_then(Value::as_str) else {
            return false;
        };
        let Some(actual) = saved_values.get(name) else {
            return false;
        };
        match condition.get("Value") {
            Some(expected) => expected
                .as_i64()
                .and_then(|value| i32::try_from(value).ok())
                .is_some_and(|expected| *actual == expected),
            None => *actual != 0,
        }
    });

    match condition
        .get("Operation")
        .and_then(Value::as_str)
        .unwrap_or("And")
    {
        "And" => checks.into_iter().all(|matches| matches),
        "Or" => checks.into_iter().any(|matches| matches),
        _ => false,
    }
}

fn has_json_content(value: &Value) -> bool {
    match value {
        Value::Null => false,
        Value::Array(values) => !values.is_empty(),
        Value::Object(values) => !values.is_empty(),
        _ => true,
    }
}

#[derive(Deserialize, Default)]
struct RuntimeEntity {
    #[serde(rename = "ID", default)]
    id: u32,
    #[serde(rename = "PosX", default)]
    pos_x: Option<f64>,
    #[serde(rename = "PosY", default)]
    pos_y: Option<f64>,
    #[serde(rename = "PosZ", default)]
    pos_z: Option<f64>,
    #[serde(rename = "RotY", default)]
    rot_y: Option<f64>,
    #[serde(rename = "State", default)]
    state: Option<String>,
    #[serde(rename = "PropID", default)]
    prop_id: u32,
    #[serde(rename = "NPCID", default)]
    npc_id: u32,
    #[serde(rename = "NPCMonsterID", default)]
    monster_id: u32,
    #[serde(rename = "EventID", default)]
    event_id: u32,
    #[serde(rename = "MappingInfoID", default)]
    mapping_info_id: u32,
    #[serde(rename = "ChestID", default)]
    chest_id: u32,
    #[serde(rename = "AnchorGroupID", default)]
    anchor_group_id: Option<u32>,
    #[serde(rename = "AnchorID", default)]
    anchor_id: Option<u32>,
    #[serde(rename = "IsDelete", default)]
    is_delete: bool,
    #[serde(rename = "IsClientOnly", default)]
    is_client_only: bool,
}

impl RuntimeEntity {
    fn is_deleted(&self) -> bool {
        self.is_delete || self.is_client_only
    }
}

#[derive(Deserialize, Default)]
struct RuntimeMapInfo {
    #[serde(rename = "AreaList", default)]
    area_list: Vec<RuntimeMapArea>,
}

#[derive(Deserialize, Default)]
struct RuntimeMapArea {
    #[serde(rename = "MinimapVolume", default)]
    minimap_volume: RuntimeMinimapVolume,
}

#[derive(Deserialize, Default)]
struct RuntimeMinimapVolume {
    #[serde(rename = "Sections", default)]
    sections: Vec<RuntimeMapSection>,
}

#[derive(Deserialize, Default)]
struct RuntimeMapSection {
    #[serde(rename = "ID", default)]
    id: u32,
}

fn deserialize_saved_values<'de, D>(deserializer: D) -> Result<HashMap<String, i32>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let values = HashMap::<String, Option<i32>>::deserialize(deserializer)?;
    Ok(values
        .into_iter()
        .filter_map(|(key, value)| value.map(|value| (key, value)))
        .collect())
}

pub struct AvatarConfig {
    pub weakness_buff_id: u32,
}

#[derive(Deserialize)]
struct RawAvatarSkinConfig {
    #[serde(rename = "ID")]
    skin_id: u32,
    #[serde(rename = "AvatarID")]
    avatar_id: u32,
}

fn load_avatar_skins() -> anyhow::Result<BTreeMap<u32, u32>> {
    let data_root = main_game_data_dir()?;
    let rows = read_main_json::<Vec<RawAvatarSkinConfig>>(
        &data_root,
        Path::new("ExcelOutputGameCore/AvatarSkin.json"),
    )?;
    let mut skins = BTreeMap::new();
    for row in rows {
        if row.skin_id == 0 || row.avatar_id == 0 {
            tracing::warn!(
                "Skipping invalid avatar skin mapping skin_id={} avatar_id={}",
                row.skin_id,
                row.avatar_id
            );
            continue;
        }
        if skins.insert(row.skin_id, row.avatar_id).is_some() {
            anyhow::bail!("AvatarSkin contains duplicate skin ID {}", row.skin_id);
        }
    }
    if skins.is_empty() {
        anyhow::bail!("AvatarSkin.json contains no usable skins");
    }
    Ok(skins)
}

pub static AVATAR_SKINS: LazyLock<anyhow::Result<BTreeMap<u32, u32>>> =
    LazyLock::new(load_avatar_skins);

#[derive(Deserialize)]
struct ProfileIconRow {
    #[serde(rename = "ID")]
    id: u32,
    #[serde(rename = "IsVisible")]
    is_visible: Option<bool>,
}

#[derive(Deserialize)]
struct PersonalCardRow {
    #[serde(rename = "CardID")]
    id: u32,
}

#[derive(Deserialize)]
struct ProfileIdRow {
    #[serde(rename = "ID")]
    id: u32,
}

pub struct ProfileCatalog {
    pub head_icons: BTreeSet<u32>,
    pub personal_cards: BTreeSet<u32>,
    pub chat_bubbles: BTreeSet<u32>,
    pub head_frames: BTreeSet<u32>,
    pub phone_themes: BTreeSet<u32>,
}

fn load_profile_catalog() -> anyhow::Result<ProfileCatalog> {
    let root = main_game_data_dir()?;
    let head_icons =
        read_main_json::<Vec<ProfileIconRow>>(&root, Path::new("ExcelOutput/PlayerIcon.json"))?
            .into_iter()
            .filter(|row| row.is_visible != Some(false) && row.id != 0)
            .map(|row| row.id)
            .collect();
    let personal_cards = read_main_json::<Vec<PersonalCardRow>>(
        &root,
        Path::new("ExcelOutput/PlayerPersonalCard.json"),
    )?
    .into_iter()
    .map(|row| row.id)
    .filter(|id| *id != 0)
    .collect();
    let chat_bubbles =
        read_main_json::<Vec<ProfileIdRow>>(&root, Path::new("ExcelOutput/ChatBubbleConfig.json"))?
            .into_iter()
            .map(|row| row.id)
            .filter(|id| *id != 0)
            .collect();
    let head_frames =
        read_main_json::<Vec<ProfileIdRow>>(&root, Path::new("ExcelOutput/HeadFrameConfig.json"))?
            .into_iter()
            .map(|row| row.id)
            .filter(|id| *id != 0)
            .collect();
    let phone_themes = read_main_json::<Vec<ProfileIdRow>>(
        &root,
        Path::new("ExcelOutput/PhoneThemeConfig.json"),
    )?
    .into_iter()
    .map(|row| row.id)
    .filter(|id| *id != 0)
    .collect();
    Ok(ProfileCatalog {
        head_icons,
        personal_cards,
        chat_bubbles,
        head_frames,
        phone_themes,
    })
}

pub static PROFILE_CATALOG: LazyLock<anyhow::Result<ProfileCatalog>> =
    LazyLock::new(load_profile_catalog);

#[derive(Deserialize)]
struct RawAvatarConfig {
    #[serde(rename = "AvatarID")]
    avatar_id: u32,
    #[serde(rename = "DamageType")]
    damage_type: String,
}

#[derive(Deserialize)]
struct RawAvatarDefaultMazeBuff {
    #[serde(rename = "ID")]
    avatar_id: u32,
}

#[derive(Deserialize)]
struct RawAvatarRelicRecommend {
    #[serde(rename = "AvatarID")]
    avatar_id: u32,
    #[serde(rename = "Set4IDList", default)]
    set4_id_list: Vec<u32>,
    #[serde(rename = "Set2IDList", default)]
    set2_id_list: Vec<u32>,
}

fn weakness_buff_for_damage_type(damage_type: &str) -> Option<u32> {
    match damage_type {
        "Physical" => Some(1000111),
        "Fire" => Some(1000112),
        "Ice" => Some(1000113),
        "Thunder" => Some(1000114),
        "Wind" => Some(1000115),
        "Quantum" => Some(1000116),
        "Imaginary" => Some(1000117),
        _ => None,
    }
}

fn load_avatar_configs() -> HashMap<u32, AvatarConfig> {
    let data_root = match main_game_data_dir() {
        Ok(path) => path,
        Err(error) => {
            tracing::error!("Unable to load main game-data directory for avatars: {error:#}");
            return HashMap::new();
        }
    };
    let mut avatar_types = HashMap::new();
    for table in ["AvatarConfig.json", "AvatarConfigLD.json"] {
        let path = PathBuf::from("ExcelOutputGameCore").join(table);
        let rows = match read_main_json::<Vec<RawAvatarConfig>>(&data_root, &path) {
            Ok(rows) => rows,
            Err(error) => {
                tracing::error!("Unable to load {}: {error:#}", path.display());
                continue;
            }
        };
        for row in rows {
            avatar_types.insert(row.avatar_id, row.damage_type);
        }
    }

    let mut configs = HashMap::new();
    for table in ["AvatarDefaultMazeBuff.json", "AvatarDefaultMazeBuffLD.json"] {
        let path = PathBuf::from("ExcelOutput").join(table);
        let rows = match read_main_json::<Vec<RawAvatarDefaultMazeBuff>>(&data_root, &path) {
            Ok(rows) => rows,
            Err(error) => {
                tracing::error!("Unable to load {}: {error:#}", path.display());
                continue;
            }
        };
        for row in rows {
            let Some(damage_type) = avatar_types.get(&row.avatar_id) else {
                tracing::warn!(
                    "Skipping avatar {}: AvatarConfig has no matching row",
                    row.avatar_id
                );
                continue;
            };
            let Some(weakness_buff_id) = weakness_buff_for_damage_type(damage_type) else {
                tracing::warn!(
                    "Skipping avatar {}: unknown damage type {:?}",
                    row.avatar_id,
                    damage_type
                );
                continue;
            };
            configs.insert(row.avatar_id, AvatarConfig { weakness_buff_id });
        }
    }
    configs
}

fn load_relic_avatar_recommendations() -> HashMap<u32, Vec<u32>> {
    let data_root = match main_game_data_dir() {
        Ok(path) => path,
        Err(error) => {
            tracing::error!(
                "Unable to load main game-data directory for relic recommendations: {error:#}"
            );
            return HashMap::new();
        }
    };
    let mut recommendations = HashMap::<u32, Vec<u32>>::new();
    for table in ["AvatarRelicRecommend.json", "AvatarRelicRecommendLD.json"] {
        let path = PathBuf::from("ExcelOutput").join(table);
        let rows = match read_main_json::<Vec<RawAvatarRelicRecommend>>(&data_root, &path) {
            Ok(rows) => rows,
            Err(error) => {
                tracing::error!("Unable to load {}: {error:#}", path.display());
                continue;
            }
        };
        for row in rows {
            for set_id in row.set4_id_list.into_iter().chain(row.set2_id_list) {
                let avatars = recommendations.entry(set_id).or_default();
                if !avatars.contains(&row.avatar_id) {
                    avatars.push(row.avatar_id);
                }
            }
        }
    }
    recommendations
}

#[derive(Deserialize)]
pub struct MapEntranceInfo {
    #[serde(rename = "ID")]
    pub id: u32,
    #[serde(rename = "EntranceType")]
    pub entrance_type: String,
    #[serde(rename = "PlaneID")]
    pub plane_id: u32,
    #[serde(rename = "FloorID")]
    pub floor_id: u32,
    #[serde(rename = "StartGroupID", default)]
    pub start_group_id: u32,
    #[serde(rename = "StartAnchorID", default)]
    pub start_anchor_id: u32,
}

#[derive(Deserialize)]
pub struct MazePlaneInfo {
    #[serde(rename = "PlaneID")]
    pub plane_id: u32,
    #[serde(rename = "PlaneType")]
    pub plane_type: String,
    #[serde(rename = "WorldID")]
    pub world_id: u32,
    #[serde(rename = "StartFloorID")]
    pub start_floor_id: u32,
    #[serde(rename = "FloorIDList")]
    pub floor_id_list: Vec<u32>,
}

pub(crate) fn project_path(path: &str) -> PathBuf {
    let path = Path::new(path);
    if path.is_absolute() || path.exists() {
        return path.to_path_buf();
    }

    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap_or_else(|| Path::new("."))
        .join(path)
}

pub static MAP_ENTRANCE_CONFIG: LazyLock<HashMap<u32, MapEntranceInfo>> = LazyLock::new(|| {
    let data_root = match main_game_data_dir() {
        Ok(path) => path,
        Err(error) => {
            tracing::error!("Unable to load main game-data directory for map entrances: {error:#}");
            return HashMap::new();
        }
    };
    let mut entries = HashMap::new();
    for table in ["MapEntrance.json", "MapEntranceLD.json"] {
        let path = PathBuf::from("ExcelOutput").join(table);
        match read_main_json::<Vec<MapEntranceInfo>>(&data_root, &path) {
            Ok(rows) => {
                for entry in rows {
                    entries.insert(entry.id, entry);
                }
            }
            Err(error) => tracing::error!("Unable to load {}: {error:#}", path.display()),
        }
    }
    entries
});

pub static MAZE_PLANE_CONFIG: LazyLock<HashMap<u32, MazePlaneInfo>> = LazyLock::new(|| {
    let data_root = match main_game_data_dir() {
        Ok(path) => path,
        Err(error) => {
            tracing::error!("Unable to load main game-data directory for maze planes: {error:#}");
            return HashMap::new();
        }
    };
    let mut planes = HashMap::new();
    for table in ["MazePlane.json", "MazePlaneLD.json"] {
        let path = PathBuf::from("ExcelOutput").join(table);
        match read_main_json::<Vec<MazePlaneInfo>>(&data_root, &path) {
            Ok(rows) => {
                for plane in rows {
                    planes.insert(plane.plane_id, plane);
                }
            }
            Err(error) => tracing::error!("Unable to load {}: {error:#}", path.display()),
        }
    }
    planes
});

pub static AVATAR_CONFIG: LazyLock<HashMap<u32, AvatarConfig>> = LazyLock::new(load_avatar_configs);

pub static RELIC_AVATAR_RECOMMEND: LazyLock<HashMap<u32, Vec<u32>>> =
    LazyLock::new(load_relic_avatar_recommendations);

#[derive(Deserialize)]
pub struct EndgameChallengeConfig {
    #[serde(rename = "ID")]
    pub id: u32,
    #[serde(rename = "GroupID")]
    pub group_id: u32,
    #[serde(rename = "MapEntranceID")]
    pub map_entrance_id: u32,
    #[serde(rename = "MapEntranceID2")]
    pub map_entrance_id2: u32,
    #[serde(rename = "MazeGroupID1")]
    pub maze_group_id1: u32,
    #[serde(rename = "MazeGroupID2", default)]
    pub maze_group_id2: Option<u32>,
    #[serde(rename = "NpcMonsterIDList1")]
    pub npc_monster_id_list1: Vec<u32>,
    #[serde(rename = "NpcMonsterIDList2", default)]
    pub npc_monster_id_list2: Vec<u32>,
    #[serde(rename = "EventIDList1")]
    pub event_id_list1: Vec<u32>,
    #[serde(rename = "EventIDList2", default)]
    pub event_id_list2: Vec<u32>,
    #[serde(rename = "MazeBuffID")]
    pub maze_buff_id: u32,
}

#[derive(Deserialize)]
pub struct EndgameTierceChallengeConfig {
    #[serde(rename = "ID")]
    pub id: u32,
    #[serde(rename = "PreChallengeMazeID")]
    pub pre_challenge_maze_id: u32,
    #[serde(rename = "MapEntranceID")]
    pub map_entrance_id: u32,
    #[serde(rename = "MazeGroupID")]
    pub maze_group_id: u32,
    #[serde(rename = "NpcMonsterIDList")]
    pub npc_monster_id_list: Vec<u32>,
    #[serde(rename = "EventIDList")]
    pub event_id_list: Vec<u32>,
}

#[derive(Deserialize)]
pub struct EndgameStageConfig {
    pub level: u32,
    pub stage_id: u32,
    pub monster_list: Vec<Vec<u32>>,
}

#[derive(Debug, Deserialize)]
pub struct EndgameStoryGroupConfig {
    pub group_id: u32,
    pub buff_ids: Vec<u32>,
    pub sub_maze_buff_ids: Vec<u32>,
}

#[derive(Debug)]
pub struct CocoonStageConfig {
    pub max_challenge_count: u32,
    pub stage_id_list: Vec<u32>,
}

#[derive(Deserialize)]
struct RawEndgameStageConfig {
    #[serde(rename = "StageID")]
    stage_id: u32,
    #[serde(rename = "Level")]
    level: u32,
    #[serde(rename = "MonsterList", default)]
    monster_list: Option<Vec<Value>>,
}

#[derive(Deserialize)]
struct RawCocoonStageConfig {
    #[serde(rename = "ID")]
    id: u32,
    #[serde(rename = "WorldLevel", default)]
    world_level: Option<u32>,
    #[serde(rename = "MaxChallengeCnt", default)]
    max_challenge_count: u32,
    #[serde(rename = "StageID", default)]
    stage_id: Option<u32>,
    #[serde(rename = "StageIDList", default)]
    stage_id_list: Vec<u32>,
}

#[derive(Deserialize)]
struct RawEndgameTierceChallengeConfig {
    #[serde(rename = "PHFMCACHFIJ")]
    id: u32,
    #[serde(rename = "DLCKKJFMJOB")]
    pre_challenge_maze_id: u32,
    #[serde(rename = "EMNJGCPDIFF")]
    map_entrance_id: u32,
    #[serde(rename = "PHOIICMCGIH")]
    maze_group_id: u32,
    #[serde(rename = "JEBMBCLBIOI")]
    npc_monster_id_list: Vec<u32>,
    #[serde(rename = "HFIAAGAKFMD")]
    event_id_list: Vec<u32>,
}

#[derive(Deserialize)]
struct RawEndgameStoryGroupConfig {
    #[serde(rename = "GroupID")]
    group_id: u32,
    #[serde(rename = "BuffList", default)]
    buff_ids: Vec<u32>,
    #[serde(rename = "SubMazeBuffList", default)]
    sub_maze_buff_ids: Vec<u32>,
}

fn parse_stage_monster_wave(wave: Value) -> anyhow::Result<Vec<u32>> {
    match wave {
        Value::Array(monsters) => monsters
            .into_iter()
            .map(|monster| {
                monster
                    .as_u64()
                    .and_then(|id| u32::try_from(id).ok())
                    .ok_or_else(|| anyhow::anyhow!("Invalid monster ID in stage wave"))
            })
            .collect(),
        Value::Object(monsters) => {
            let mut numbered_monsters = Vec::with_capacity(monsters.len());
            for (key, value) in monsters {
                let index = key
                    .strip_prefix("Monster")
                    .and_then(|index| index.parse::<usize>().ok())
                    .ok_or_else(|| anyhow::anyhow!("Invalid monster slot {key:?} in stage wave"))?;
                let id = value
                    .as_u64()
                    .and_then(|id| u32::try_from(id).ok())
                    .ok_or_else(|| {
                        anyhow::anyhow!("Invalid monster ID for slot {key:?} in stage wave")
                    })?;
                numbered_monsters.push((index, id));
            }
            numbered_monsters.sort_unstable_by_key(|(index, _)| *index);
            Ok(numbered_monsters.into_iter().map(|(_, id)| id).collect())
        }
        Value::Null => Ok(Vec::new()),
        _ => anyhow::bail!("Invalid MonsterList wave shape"),
    }
}

fn load_endgame_stages() -> HashMap<u32, EndgameStageConfig> {
    let data_root = match main_game_data_dir() {
        Ok(path) => path,
        Err(error) => {
            tracing::error!("Unable to load main game-data directory for StageConfig: {error:#}");
            return HashMap::new();
        }
    };
    let mut stages = HashMap::new();
    for table in ["StageConfig.json", "StageConfigLD.json"] {
        let path = PathBuf::from("ExcelOutputGameCore").join(table);
        let rows = match read_main_json::<Vec<RawEndgameStageConfig>>(&data_root, &path) {
            Ok(rows) => rows,
            Err(error) => {
                tracing::error!("Unable to load {}: {error:#}", path.display());
                continue;
            }
        };
        for row in rows {
            let monster_list = match row
                .monster_list
                .unwrap_or_default()
                .into_iter()
                .map(parse_stage_monster_wave)
                .collect::<anyhow::Result<Vec<_>>>()
            {
                Ok(monsters) => monsters,
                Err(error) => {
                    tracing::warn!(
                        "Skipping StageConfig stage {} with invalid MonsterList: {error:#}",
                        row.stage_id
                    );
                    continue;
                }
            };
            let stage = EndgameStageConfig {
                level: row.level,
                stage_id: row.stage_id,
                monster_list,
            };
            if stages.insert(stage.stage_id, stage).is_some() {
                tracing::warn!("Duplicate StageConfig stage ID {}", row.stage_id);
            }
        }
    }
    stages
}

fn load_cocoon_stage_configs() -> HashMap<(u32, u32), CocoonStageConfig> {
    let data_root = match main_game_data_dir() {
        Ok(path) => path,
        Err(error) => {
            tracing::error!("Unable to load CocoonConfig game data: {error:#}");
            return HashMap::new();
        }
    };
    let path = Path::new("ExcelOutput/CocoonConfig.json");
    let rows = match read_main_json::<Vec<RawCocoonStageConfig>>(&data_root, path) {
        Ok(rows) => rows,
        Err(error) => {
            tracing::error!("Unable to load {}: {error:#}", path.display());
            return HashMap::new();
        }
    };
    let mut configs = HashMap::new();
    for row in rows {
        let mut stage_id_list = row.stage_id_list;
        if stage_id_list.is_empty()
            && let Some(stage_id) = row.stage_id
        {
            stage_id_list.push(stage_id);
        }
        if stage_id_list.is_empty() {
            tracing::warn!(
                "Skipping CocoonConfig {} at world level {} without stages",
                row.id,
                row.world_level.unwrap_or_default()
            );
            continue;
        }
        let key = (row.id, row.world_level.unwrap_or_default());
        if configs
            .insert(
                key,
                CocoonStageConfig {
                    max_challenge_count: row.max_challenge_count,
                    stage_id_list,
                },
            )
            .is_some()
        {
            tracing::warn!(
                "Duplicate CocoonConfig ID {} at world level {}",
                key.0,
                key.1
            );
        }
    }
    configs
}

fn load_endgame_challenges() -> HashMap<u32, EndgameChallengeConfig> {
    let mut challenges = HashMap::new();
    let data_root = match main_game_data_dir() {
        Ok(path) => path,
        Err(error) => {
            tracing::error!("Unable to load main game-data directory for challenges: {error:#}");
            return challenges;
        }
    };
    for table in [
        "ChallengeMazeConfig.json",
        "ChallengeStoryMazeConfig.json",
        "ChallengeBossMazeConfig.json",
    ] {
        let path = PathBuf::from("ExcelOutput").join(table);
        let rows = match read_main_json::<Vec<EndgameChallengeConfig>>(&data_root, &path) {
            Ok(rows) => rows,
            Err(error) => {
                tracing::error!("Unable to load {}: {error:#}", path.display());
                continue;
            }
        };
        for challenge in rows {
            if challenges.insert(challenge.id, challenge).is_some() {
                tracing::warn!(
                    "Duplicate endgame challenge ID while loading {}",
                    path.display()
                );
            }
        }
    }
    challenges
}

fn load_endgame_tierce_challenges() -> HashMap<u32, EndgameTierceChallengeConfig> {
    let mut challenges = HashMap::new();
    let data_root = match main_game_data_dir() {
        Ok(path) => path,
        Err(error) => {
            tracing::error!("Unable to load main game-data directory for Tierce: {error:#}");
            return challenges;
        }
    };
    for table in [
        "ChallengeMazeTierce.json",
        "ChallengeStoryMazeTierce.json",
        "ChallengeBossMazeTierce.json",
    ] {
        let path = PathBuf::from("ExcelOutput").join(table);
        let rows = match read_main_json::<Vec<RawEndgameTierceChallengeConfig>>(&data_root, &path) {
            Ok(rows) => rows,
            Err(error) => {
                tracing::error!("Unable to load {}: {error:#}", path.display());
                continue;
            }
        };
        for row in rows {
            let challenge = EndgameTierceChallengeConfig {
                id: row.id,
                pre_challenge_maze_id: row.pre_challenge_maze_id,
                map_entrance_id: row.map_entrance_id,
                maze_group_id: row.maze_group_id,
                npc_monster_id_list: row.npc_monster_id_list,
                event_id_list: row.event_id_list,
            };
            if challenges.insert(challenge.id, challenge).is_some() {
                tracing::warn!(
                    "Duplicate Tierce challenge ID while loading {}",
                    path.display()
                );
            }
        }
    }
    challenges
}

fn load_endgame_story_groups() -> HashMap<u32, EndgameStoryGroupConfig> {
    let data_root = match main_game_data_dir() {
        Ok(path) => path,
        Err(error) => {
            tracing::error!(
                "Unable to load main game-data directory for story challenge groups: {error:#}"
            );
            return HashMap::new();
        }
    };
    let path = PathBuf::from("ExcelOutput").join("ChallengeStoryGroupExtra.json");
    let rows = match read_main_json::<Vec<RawEndgameStoryGroupConfig>>(&data_root, &path) {
        Ok(rows) => rows,
        Err(error) => {
            tracing::error!("Unable to load {}: {error:#}", path.display());
            return HashMap::new();
        }
    };
    rows.into_iter()
        .map(|row| {
            (
                row.group_id,
                EndgameStoryGroupConfig {
                    group_id: row.group_id,
                    buff_ids: row.buff_ids,
                    sub_maze_buff_ids: row.sub_maze_buff_ids,
                },
            )
        })
        .collect()
}

pub struct EndgameNode<'a> {
    pub challenge: &'a EndgameChallengeConfig,
    pub stage: &'a EndgameStageConfig,
    pub entry_id: u32,
    pub group_id: u32,
    pub event_id: u32,
    pub monster_id: u32,
    pub node: u32,
}

pub struct EndgameTierceNode<'a> {
    pub challenge: &'a EndgameTierceChallengeConfig,
    pub stage: &'a EndgameStageConfig,
    pub entry_id: u32,
    pub group_id: u32,
    pub event_id: u32,
    pub monster_id: u32,
}

pub static ENDGAME_CHALLENGE_CONFIG: LazyLock<HashMap<u32, EndgameChallengeConfig>> =
    LazyLock::new(load_endgame_challenges);

pub static ENDGAME_TIERCE_CHALLENGE_CONFIG: LazyLock<HashMap<u32, EndgameTierceChallengeConfig>> =
    LazyLock::new(load_endgame_tierce_challenges);

pub static ENDGAME_STORY_GROUP_CONFIG: LazyLock<HashMap<u32, EndgameStoryGroupConfig>> =
    LazyLock::new(load_endgame_story_groups);

pub static ENDGAME_STAGE_CONFIG: LazyLock<HashMap<u32, EndgameStageConfig>> =
    LazyLock::new(load_endgame_stages);

pub static COCOON_STAGE_CONFIG: LazyLock<HashMap<(u32, u32), CocoonStageConfig>> =
    LazyLock::new(load_cocoon_stage_configs);

pub fn resolve_cocoon_stages(
    cocoon_id: u32,
    world_level: u32,
    attempts: u32,
) -> Option<Vec<&'static EndgameStageConfig>> {
    let cocoon = COCOON_STAGE_CONFIG.get(&(cocoon_id, world_level))?;
    if cocoon.stage_id_list.is_empty()
        || (cocoon.max_challenge_count != 0 && attempts > cocoon.max_challenge_count)
    {
        return None;
    }
    let stage_count = usize::try_from(attempts.max(1)).ok()?;
    let mut stages = Vec::new();
    stages.try_reserve(stage_count).ok()?;
    for index in 0..stage_count {
        let stage_index = index % cocoon.stage_id_list.len();
        let stage_id = cocoon.stage_id_list.get(stage_index)?;
        let stage = ENDGAME_STAGE_CONFIG.get(stage_id)?;
        stages.push(stage);
    }
    Some(stages)
}

#[derive(Debug, Clone)]
pub struct AAStageConfig {
    pub id: u32,
    pub group_id: u32,
    pub scene_entry_id: u32,
    pub scene_group_id: u32,
    pub scene_monster_id: u32,
    pub event_id: u32,
    pub buff_ids: Vec<u32>,
    pub target_ids: Vec<u32>,
    pub is_boss: bool,
    pub hard_event_id: u32,
    pub hard_buff_ids: Vec<u32>,
    pub boss_buff_ids: Vec<u32>,
    pub hard_target_id: u32,
}

#[derive(Deserialize)]
struct RawAAStage {
    #[serde(rename = "ID")]
    id: u32,
    #[serde(rename = "EventIDList", default)]
    event_ids: Vec<u32>,
    #[serde(rename = "TagList", default)]
    buff_ids: Vec<u32>,
    #[serde(rename = "NormalTargetList", default)]
    target_ids: Vec<u32>,
}

#[derive(Deserialize)]
struct RawAABossStage {
    #[serde(rename = "ID")]
    id: u32,
    #[serde(rename = "HardEventIDList", default)]
    event_ids: Vec<u32>,
    #[serde(rename = "HardTagList", default)]
    buff_ids: Vec<u32>,
    #[serde(rename = "BuffList", default)]
    boss_buff_ids: Vec<u32>,
    #[serde(rename = "HardTarget", default)]
    target_id: u32,
}

#[derive(Deserialize)]
struct RawAAGroup {
    #[serde(rename = "ID")]
    id: u32,
    #[serde(rename = "ActivityModule", default)]
    activity_module_id: u32,
    #[serde(rename = "PreLevelIDList", default)]
    pre_level_ids: Vec<u32>,
    #[serde(rename = "BossLevelID", default)]
    boss_level_id: u32,
}

#[derive(Deserialize)]
struct RawAAScenePlacement {
    map_entrance_id: u32,
    maze_group_id: u32,
    npc_monster_id: u32,
}

#[derive(Deserialize)]
struct RawAASceneOverrides {
    data: RawAASceneOverridesData,
}

#[derive(Deserialize)]
struct RawAASceneOverridesData {
    challenge_peak_extra_data: Vec<RawAASceneOverrideGroup>,
}

#[derive(Deserialize)]
struct RawAASceneOverrideGroup {
    group_id: u32,
    stages: HashMap<String, RawAAScenePlacement>,
}

#[derive(Deserialize)]
struct RawAASceneDerivedPlacements {
    placeholder: RawAAScenePlaceholder,
    seasons: HashMap<String, RawAASceneDerivedSeason>,
}

#[derive(Deserialize, Default)]
struct RawAAScenePlaceholder {
    #[serde(rename = "monsterId")]
    monster_id: u32,
    #[serde(rename = "eventId")]
    event_id: u32,
    #[serde(rename = "instId")]
    inst_id: u32,
}

#[derive(Deserialize)]
struct RawAASceneDerivedSeason {
    stages: HashMap<String, RawAAScenePlacement>,
}

fn apply_aa_scene_placement(
    stages: &mut HashMap<u32, AAStageConfig>,
    placed_stages: &mut HashSet<u32>,
    stage_id: u32,
    group_id: u32,
    placement: RawAAScenePlacement,
) {
    let Some(stage) = stages.get_mut(&stage_id) else {
        tracing::warn!("Ignoring AA scene placement for unknown stage {stage_id}");
        return;
    };
    if !placed_stages.insert(stage_id)
        || stage.group_id != group_id
        || placement.map_entrance_id == 0
        || placement.maze_group_id == 0
        || placement.npc_monster_id == 0
    {
        tracing::error!("Invalid AA scene placement for stage {stage_id}");
        return;
    }

    stage.scene_entry_id = placement.map_entrance_id;
    stage.scene_group_id = placement.maze_group_id;
    stage.scene_monster_id = placement.npc_monster_id;
}

type AASceneMonsterSignature = (u32, u32, u32);

fn aa_scene_group_monsters(
    cache: &mut HashMap<(u32, u32), Option<Vec<AASceneMonsterSignature>>>,
    entry_id: u32,
    group_id: u32,
) -> Option<Vec<AASceneMonsterSignature>> {
    let key = (entry_id, group_id);
    if let Some(monsters) = cache.get(&key) {
        return monsters.clone();
    }

    let monsters = load_main_scene_config(entry_id).ok().and_then(|scene| {
        scene.scenes.get(&group_id).map(|group| {
            group
                .monsters
                .iter()
                .map(|monster| (monster.monster_id, monster.event_id, monster.inst_id))
                .collect()
        })
    });
    cache.insert(key, monsters.clone());
    monsters
}

fn aa_scene_placement_is_valid(
    placement: &RawAAScenePlacement,
    scene_monsters: &mut HashMap<(u32, u32), Option<Vec<AASceneMonsterSignature>>>,
    placeholder: Option<&RawAAScenePlaceholder>,
) -> bool {
    if placement.map_entrance_id == 0
        || placement.maze_group_id == 0
        || placement.npc_monster_id == 0
    {
        return false;
    }
    let Some(monsters) = aa_scene_group_monsters(
        scene_monsters,
        placement.map_entrance_id,
        placement.maze_group_id,
    ) else {
        tracing::warn!(
            "Ignoring AA stage placement with missing scene entry={} group={}",
            placement.map_entrance_id,
            placement.maze_group_id
        );
        return false;
    };
    if monsters.is_empty() {
        tracing::warn!(
            "Ignoring AA stage placement with no monster in scene entry={} group={}",
            placement.map_entrance_id,
            placement.maze_group_id
        );
        return false;
    }
    if let Some(placeholder) = placeholder {
        let expected = (
            placeholder.monster_id,
            placeholder.event_id,
            placeholder.inst_id,
        );
        if monsters.len() != 1 || monsters.first().copied() != Some(expected) {
            tracing::warn!(
                "Ignoring derived AA placement at entry={} group={} because it does not match the placeholder monster",
                placement.map_entrance_id,
                placement.maze_group_id
            );
            return false;
        }
    }
    true
}

fn load_aa_scene_placements(stages: &mut HashMap<u32, AAStageConfig>) {
    let mut placed_stages = HashSet::new();
    let mut scene_monsters = HashMap::new();
    let overrides_path = project_path("resources/ChallengePeakSceneOverrides.json");
    match fs::read_to_string(&overrides_path)
        .map_err(|error| anyhow::anyhow!("Could not read {}: {error}", overrides_path.display()))
        .and_then(|text| {
            serde_json::from_str::<RawAASceneOverrides>(text.trim_start_matches('\u{feff}'))
                .map_err(|error| {
                    anyhow::anyhow!("Could not parse {}: {error}", overrides_path.display())
                })
        }) {
        Ok(overrides) => {
            for group in overrides.data.challenge_peak_extra_data {
                let mut entries = group.stages.into_iter().collect::<Vec<_>>();
                entries.sort_unstable_by(|left, right| left.0.cmp(&right.0));
                for (stage_key, placement) in entries {
                    let Ok(stage_id) = stage_key.parse::<u32>() else {
                        tracing::warn!(
                            "Ignoring AA scene placement with invalid stage id {stage_key:?}"
                        );
                        continue;
                    };
                    if !stages.contains_key(&stage_id) {
                        tracing::warn!("Ignoring AA scene placement for unknown stage {stage_id}");
                        continue;
                    }
                    if stages[&stage_id].group_id != group.group_id
                        || !aa_scene_placement_is_valid(&placement, &mut scene_monsters, None)
                    {
                        tracing::warn!(
                            "Ignoring invalid captured AA scene placement for stage {stage_id}"
                        );
                        continue;
                    }
                    apply_aa_scene_placement(
                        stages,
                        &mut placed_stages,
                        stage_id,
                        group.group_id,
                        placement,
                    );
                }
            }
        }
        Err(error) => tracing::warn!("Unable to load captured AA scene placements: {error:#}"),
    }
    let captured_placements = placed_stages.len();

    let derived_path = project_path("resources/ChallengePeakDerivedPlacements.json");
    match fs::read_to_string(&derived_path)
        .map_err(|error| anyhow::anyhow!("Could not read {}: {error}", derived_path.display()))
        .and_then(|text| {
            serde_json::from_str::<RawAASceneDerivedPlacements>(text.trim_start_matches('\u{feff}'))
                .map_err(|error| {
                    anyhow::anyhow!("Could not parse {}: {error}", derived_path.display())
                })
        }) {
        Ok(derived) => {
            if derived.placeholder.monster_id == 0
                || derived.placeholder.event_id == 0
                || derived.placeholder.inst_id == 0
            {
                tracing::warn!(
                    "Ignoring derived AA scene placements without a placeholder signature"
                );
                return;
            }
            let mut seasons = derived.seasons.into_iter().collect::<Vec<_>>();
            seasons.sort_unstable_by(|left, right| left.0.cmp(&right.0));
            for (season, data) in seasons {
                let mut entries = data.stages.into_iter().collect::<Vec<_>>();
                entries.sort_unstable_by(|left, right| left.0.cmp(&right.0));
                for (stage_key, placement) in entries {
                    let Ok(stage_id) = stage_key.parse::<u32>() else {
                        tracing::warn!(
                            "Ignoring derived AA scene placement with invalid stage id {stage_key:?}"
                        );
                        continue;
                    };
                    let Some(group_id) = stages.get(&stage_id).map(|stage| stage.group_id) else {
                        continue;
                    };
                    if placed_stages.contains(&stage_id)
                        || !aa_scene_placement_is_valid(
                            &placement,
                            &mut scene_monsters,
                            Some(&derived.placeholder),
                        )
                    {
                        continue;
                    }
                    apply_aa_scene_placement(
                        stages,
                        &mut placed_stages,
                        stage_id,
                        group_id,
                        placement,
                    );
                    tracing::debug!(
                        "Loaded derived AA scene placement for stage {stage_id} from season {season}"
                    );
                }
            }
        }
        Err(error) => tracing::warn!("Unable to load derived AA scene placements: {error:#}"),
    }

    let mut missing = stages
        .values()
        .filter(|stage| {
            stage.scene_entry_id == 0 || stage.scene_group_id == 0 || stage.scene_monster_id == 0
        })
        .map(|stage| stage.id)
        .collect::<Vec<_>>();
    missing.sort_unstable();
    if !missing.is_empty() {
        tracing::warn!("AA scene placements are missing for stages {missing:?}");
    }
    tracing::info!(
        "Loaded {} AA scene placements (captured={}, derived={})",
        placed_stages.len(),
        captured_placements,
        placed_stages.len().saturating_sub(captured_placements)
    );
}

pub static AA_CHALLENGE_CONFIG: LazyLock<HashMap<u32, AAStageConfig>> =
    LazyLock::new(load_aa_challenge_config);

#[derive(Debug, Clone, Deserialize, Default)]
pub struct CurrencyWarsDivision {
    #[serde(rename = "ID", default)]
    pub id: u32,
    #[serde(rename = "SeasonID", default)]
    pub season_id: u32,
}

#[derive(Debug, Clone, Deserialize, Default)]
pub struct CurrencyWarsSeasonModule {
    #[serde(rename = "SeasonID", default)]
    pub season_id: u32,
    #[serde(rename = "SubSeasonID", default)]
    pub sub_season_id: u32,
    #[serde(rename = "ActivityModuleID", default)]
    pub activity_module_id: u32,
}

#[derive(Debug, Clone, Deserialize, Default)]
pub struct CurrencyWarsCatalog {
    #[serde(default)]
    pub active_season_id: u32,
    #[serde(default)]
    pub active_sub_season_id: u32,
    #[serde(default)]
    pub divisions: Vec<CurrencyWarsDivision>,
    #[serde(default)]
    pub season_modules: Vec<CurrencyWarsSeasonModule>,
}

#[derive(Deserialize)]
struct RawActivityConfig {
    #[serde(rename = "ActivityID")]
    activity_id: u32,
    #[serde(rename = "ActivityPanelID", default)]
    activity_panel_id: u32,
    #[serde(rename = "ActivityModuleIDList", default)]
    activity_module_ids: Vec<u32>,
}

#[derive(Deserialize)]
struct RawGridFightConstant {
    #[serde(rename = "ConstValueName")]
    name: String,
    #[serde(rename = "Value")]
    value: Value,
}

pub static CURRENCY_WARS_CATALOG: LazyLock<anyhow::Result<CurrencyWarsCatalog>> =
    LazyLock::new(|| {
        let data_root = main_game_data_dir()?;
        read_main_json(
            &data_root,
            Path::new("currency_wars/CurrencyWarsCatalog.json"),
        )
    });

pub fn load_endgame_activity_schedules() -> anyhow::Result<Vec<(u32, u32)>> {
    const AA_ACTIVITY_PANEL_ID: u32 = 21_001;
    const PF_ACTIVITY_PANEL_ID: u32 = 10_041;

    let data_root = main_game_data_dir()?;
    let activity_rows = read_main_json::<Vec<RawActivityConfig>>(
        &data_root,
        Path::new("ExcelOutput/ActivityConfig.json"),
    )?;
    let mut parents_by_module = HashMap::<u32, BTreeSet<u32>>::new();
    let mut aa_activities = BTreeSet::new();
    let mut pf_activities = BTreeSet::new();
    let mut pf_modules = BTreeSet::new();
    for row in activity_rows {
        if row.activity_panel_id == AA_ACTIVITY_PANEL_ID {
            aa_activities.insert((row.activity_id, row.activity_panel_id));
        }
        if row.activity_panel_id == PF_ACTIVITY_PANEL_ID {
            pf_activities.insert((row.activity_id, row.activity_panel_id));
            pf_modules.extend(row.activity_module_ids.iter().copied());
        }
        for module_id in row.activity_module_ids {
            parents_by_module
                .entry(module_id)
                .or_default()
                .insert(row.activity_id);
        }
    }

    let aa_groups = read_main_json::<Vec<RawAAGroup>>(
        &data_root,
        Path::new("ExcelOutput/ChallengePeakGroupConfig.json"),
    )?;
    let mut schedules = BTreeSet::new();
    schedules.extend(aa_activities);
    schedules.extend(pf_activities);
    schedules.extend(
        pf_modules
            .into_iter()
            .map(|module_id| (module_id, PF_ACTIVITY_PANEL_ID)),
    );
    for group in aa_groups {
        if group.activity_module_id != 0 {
            schedules.insert((group.activity_module_id, AA_ACTIVITY_PANEL_ID));
        }
    }

    let currency_wars_schedules = (|| -> anyhow::Result<BTreeSet<(u32, u32)>> {
        let currency_wars = read_main_json::<CurrencyWarsCatalog>(
            &data_root,
            Path::new("currency_wars/CurrencyWarsCatalog.json"),
        )?;
        let active_modules = currency_wars
            .season_modules
            .iter()
            .filter(|module| {
                module.season_id == currency_wars.active_season_id
                    && module.sub_season_id == currency_wars.active_sub_season_id
            })
            .map(|module| module.activity_module_id)
            .collect::<Vec<_>>();
        if active_modules.len() != 1 || active_modules[0] == 0 {
            anyhow::bail!("Currency Wars catalog must identify exactly one active activity module");
        }

        let constants = read_main_json::<Vec<RawGridFightConstant>>(
            &data_root,
            Path::new("ExcelOutputGameCore/GridFightConstCommon.json"),
        )?;
        let whole_season_module = constants
            .iter()
            .find(|constant| constant.name == "GridFight_WholeSeason_ActivityModuleID")
            .and_then(|constant| constant.value.as_u64())
            .and_then(|value| u32::try_from(value).ok())
            .filter(|module_id| *module_id != 0)
            .ok_or_else(|| {
                anyhow::anyhow!("Currency Wars whole-season activity module is missing")
            })?;

        let mut schedules = BTreeSet::new();
        for module_id in [whole_season_module, active_modules[0]] {
            let parents = parents_by_module.get(&module_id).ok_or_else(|| {
                anyhow::anyhow!("Currency Wars activity module {module_id} has no activity panel")
            })?;
            if parents.len() != 1 {
                anyhow::bail!(
                    "Currency Wars activity module {module_id} maps to multiple activity panels"
                );
            }
            let parent_id = parents.first().copied().unwrap_or_default();
            schedules.insert((module_id, parent_id));
        }
        Ok(schedules)
    })();

    match currency_wars_schedules {
        Ok(currency_wars_schedules) => schedules.extend(currency_wars_schedules),
        Err(error) => tracing::warn!(
            "Unable to load optional Currency Wars activity schedules; preserving AA/PF schedules: {error:#}"
        ),
    }

    Ok(schedules.into_iter().collect())
}

fn last_id(ids: &[u32]) -> u32 {
    ids.last().copied().unwrap_or_default()
}

fn load_aa_challenge_config() -> HashMap<u32, AAStageConfig> {
    let data_root = match main_game_data_dir() {
        Ok(path) => path,
        Err(error) => {
            tracing::error!("Unable to load main game-data directory for AA: {error:#}");
            return HashMap::new();
        }
    };
    let mut stages = HashMap::<u32, AAStageConfig>::new();
    let stage_path = PathBuf::from("ExcelOutput").join("ChallengePeakConfig.json");
    let boss_path = PathBuf::from("ExcelOutput").join("ChallengePeakBossConfig.json");
    let group_path = PathBuf::from("ExcelOutput").join("ChallengePeakGroupConfig.json");

    let rows = match read_main_json::<Vec<RawAAStage>>(&data_root, &stage_path) {
        Ok(rows) => rows,
        Err(error) => {
            tracing::error!("Unable to load {}: {error:#}", stage_path.display());
            Vec::new()
        }
    };
    for row in rows {
        stages.insert(
            row.id,
            AAStageConfig {
                id: row.id,
                group_id: 0,
                scene_entry_id: 0,
                scene_group_id: 0,
                scene_monster_id: 0,
                event_id: last_id(&row.event_ids),
                buff_ids: row.buff_ids,
                target_ids: row.target_ids,
                is_boss: false,
                hard_event_id: 0,
                hard_buff_ids: Vec::new(),
                boss_buff_ids: Vec::new(),
                hard_target_id: 0,
            },
        );
    }

    let rows = match read_main_json::<Vec<RawAABossStage>>(&data_root, &boss_path) {
        Ok(rows) => rows,
        Err(error) => {
            tracing::error!("Unable to load {}: {error:#}", boss_path.display());
            Vec::new()
        }
    };
    for row in rows {
        let stage = stages.entry(row.id).or_insert_with(|| AAStageConfig {
            id: row.id,
            group_id: 0,
            scene_entry_id: 0,
            scene_group_id: 0,
            scene_monster_id: 0,
            event_id: 0,
            buff_ids: Vec::new(),
            target_ids: Vec::new(),
            is_boss: false,
            hard_event_id: 0,
            hard_buff_ids: Vec::new(),
            boss_buff_ids: Vec::new(),
            hard_target_id: 0,
        });
        stage.is_boss = true;
        stage.hard_event_id = last_id(&row.event_ids);
        stage.hard_buff_ids = row.buff_ids;
        stage.boss_buff_ids = row.boss_buff_ids;
        stage.hard_target_id = row.target_id;
    }

    let rows = match read_main_json::<Vec<RawAAGroup>>(&data_root, &group_path) {
        Ok(rows) => rows,
        Err(error) => {
            tracing::error!("Unable to load {}: {error:#}", group_path.display());
            Vec::new()
        }
    };
    for group in rows {
        for stage_id in group.pre_level_ids.into_iter().chain(
            group
                .boss_level_id
                .checked_add(0)
                .filter(|id| *id != 0)
                .into_iter(),
        ) {
            if let Some(stage) = stages.get_mut(&stage_id) {
                stage.group_id = group.id;
            }
        }
    }

    load_aa_scene_placements(&mut stages);
    stages
}

pub fn resolve_endgame_node(challenge_id: u32, node: u32) -> Option<EndgameNode<'static>> {
    let challenge = ENDGAME_CHALLENGE_CONFIG.get(&challenge_id)?;
    let (entry_id, group_id, monster_ids, event_ids) = match node {
        1 => (
            challenge.map_entrance_id,
            challenge.maze_group_id1,
            &challenge.npc_monster_id_list1,
            &challenge.event_id_list1,
        ),
        2 => (
            challenge.map_entrance_id2,
            challenge.maze_group_id2?,
            &challenge.npc_monster_id_list2,
            &challenge.event_id_list2,
        ),
        _ => return None,
    };
    let event_id = *event_ids.last()?;
    let monster_id = *monster_ids.last()?;
    let stage = ENDGAME_STAGE_CONFIG.get(&event_id)?;

    Some(EndgameNode {
        challenge,
        stage,
        entry_id,
        group_id,
        event_id,
        monster_id,
        node,
    })
}

pub fn resolve_endgame_tierce_node(
    challenge_id: u32,
    stage_index: u32,
) -> Option<EndgameTierceNode<'static>> {
    let challenge = ENDGAME_TIERCE_CHALLENGE_CONFIG.get(&challenge_id)?;
    let (entry_id, group_id, event_id, monster_id, stage) = match stage_index {
        0 | 1 => {
            let parent = resolve_endgame_node(challenge.pre_challenge_maze_id, stage_index + 1)?;
            (
                parent.entry_id,
                parent.group_id,
                parent.event_id,
                parent.monster_id,
                parent.stage,
            )
        }
        2 => {
            let event_id = *challenge.event_id_list.last()?;
            let monster_id = *challenge.npc_monster_id_list.last()?;
            (
                challenge.map_entrance_id,
                challenge.maze_group_id,
                event_id,
                monster_id,
                ENDGAME_STAGE_CONFIG.get(&event_id)?,
            )
        }
        _ => return None,
    };

    Some(EndgameTierceNode {
        challenge,
        stage,
        entry_id,
        group_id,
        event_id,
        monster_id,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn runtime_group_state_list_is_optional_and_detected() {
        let with_transitions: RuntimeSceneGroup =
            serde_json::from_str(r#"{"GroupStateList":[{"SrcState":0,"DstState":1}]}"#).unwrap();
        assert_eq!(
            with_transitions.group_state_list.as_ref().map(Vec::len),
            Some(1)
        );

        let without_transitions: RuntimeSceneGroup =
            serde_json::from_str(r#"{"GroupStateList":null}"#).unwrap();
        assert!(without_transitions.group_state_list.is_none());
    }

    #[test]
    fn interaction_config_loads_state_and_cost_rules() {
        let rules = PROP_INTERACTION_CONFIG
            .as_ref()
            .expect("4.8.51 InteractConfig should load");
        assert_eq!(
            rules
                .get(&1010)
                .map(|rule| (rule.source_state, rule.target_state)),
            Some((PropState::Closed as u32, PropState::Open as u32))
        );
        assert_eq!(
            rules.get(&3011).map(|rule| rule.item_costs.as_slice()),
            Some(
                [PropItemCost {
                    item_id: 140037,
                    item_num: 1
                }]
                .as_slice()
            )
        );
    }

    #[test]
    fn tutorial_ids_load_from_main_game_tables() {
        let (tutorials, guides) = TUTORIAL_RESOURCE_IDS
            .as_ref()
            .expect("tutorial tables should load from main game data");

        assert!(tutorials.windows(2).all(|pair| pair[0] < pair[1]));
        assert!(guides.windows(2).all(|pair| pair[0] < pair[1]));
        assert!(tutorials.contains(&1001));
        assert!(guides.contains(&1101));
    }

    #[test]
    fn content_package_ids_include_all_4_8_51_packages() {
        let ids = CONTENT_PACKAGE_IDS
            .as_ref()
            .expect("content package table should load from main game data");

        assert!(ids.windows(2).all(|pair| pair[0] < pair[1]));
        for id in [
            150132, 150134, 150135, 150136, 150137, 150138, 200013, 200014, 200015,
        ] {
            assert!(ids.contains(&id), "missing content package ID {id}");
        }
    }

    #[test]
    fn content_package_main_missions_include_4_8_51_chapters() {
        let ids = CONTENT_PACKAGE_MAIN_MISSION_IDS
            .as_ref()
            .expect("content package mission IDs should load from main game data");

        assert!(ids.windows(2).all(|pair| pair[0] < pair[1]));
        assert!(ids.contains(&1054600));
        assert!(ids.contains(&1054800));
    }

    #[test]
    fn mingdi_fleet_waypoints_stand_on_their_own_ship() {
        let scene = load_main_scene_config(2_060_201).expect("Mingdi Fleet should load");
        let teleports = scene
            .scenes
            .values()
            .flat_map(|group| &group.teleports)
            .map(|(id, teleport)| (*id, (teleport.pos.x, teleport.pos.y, teleport.pos.z)))
            .collect::<HashMap<_, _>>();

        // The first ship stands at the origin; the others are offset from it.
        assert_eq!(teleports[&2_060_201], (-214_852, -8_182, -35_676));
        assert_eq!(teleports[&2_060_202], (646_205, 106_533, 19_380));
        assert_eq!(teleports[&2_060_206], (1_786_539, -21_320, 38));
        assert_eq!(teleports[&2_060_208], (946_062, 60_756, 500_052));
    }

    #[test]
    fn unlock_missions_cover_endgame_modes_and_map_gates() {
        let ids = super::UNLOCK_MAIN_MISSION_IDS
            .as_ref()
            .expect("unlock missions should load from main game data");

        // PreMissionID of Memory of Chaos, then of Pure Fiction and Apocalyptic Shadow.
        assert!(ids.contains(&4_010_134));
        assert!(ids.contains(&4_020_103));
        // NavMapSubTab: [RealFinishMainMission:1000501]|[RealFinishSubMission:100050102]
        assert!(ids.contains(&1_000_501));
        assert!(!ids.contains(&100_050_102));
    }

    #[test]
    fn avatar_and_relic_recommendations_load_from_main_tables() {
        assert_eq!(
            AVATAR_CONFIG
                .get(&1001)
                .map(|config| config.weakness_buff_id),
            Some(1000113)
        );
        assert!(
            RELIC_AVATAR_RECOMMEND
                .get(&103)
                .is_some_and(|avatars| avatars.contains(&1001))
        );
    }

    #[test]
    fn starting_scene_loads_teleports_without_separate_anchors() {
        let scene = load_main_scene_config(100000104)
            .expect("the default login scene should load from raw game data");
        let teleports = scene
            .scenes
            .values()
            .flat_map(|group| group.teleports.keys().copied())
            .collect::<HashSet<_>>();

        assert!(teleports.contains(&2240));
        assert!(teleports.contains(&2243));
    }

    #[test]
    fn entrance_and_floor_start_anchors_load_from_runtime_groups() {
        let conditional_entry = load_main_scene_config(100000102)
            .expect("the train entrance should load from raw game data");
        assert_eq!(
            conditional_entry
                .start_anchor
                .as_ref()
                .map(|anchor| anchor.anchor_id),
            Some(1)
        );

        let floor_default = load_main_scene_config(1000003)
            .expect("the default room entry should load from raw game data");
        assert_eq!(
            floor_default
                .start_anchor
                .as_ref()
                .map(|anchor| anchor.anchor_id),
            Some(1)
        );

        let room_entry = load_main_scene_config(100000302)
            .expect("the room-specific entry should load from raw game data");
        assert_eq!(
            room_entry
                .start_anchor
                .as_ref()
                .map(|anchor| anchor.anchor_id),
            Some(2)
        );
        let default_position = floor_default
            .start_anchor
            .as_ref()
            .map(|anchor| (anchor.pos.x, anchor.pos.y, anchor.pos.z, anchor.rot.y));
        let room_position = room_entry
            .start_anchor
            .as_ref()
            .map(|anchor| (anchor.pos.x, anchor.pos.y, anchor.pos.z, anchor.rot.y));
        assert_ne!(default_position, room_position);
    }

    #[test]
    fn every_map_entrance_ld_record_has_a_loadable_plane_and_scene() {
        let data_root = main_game_data_dir().expect("main game data should be available");
        let entries = read_main_json::<Vec<MapEntranceInfo>>(
            &data_root,
            Path::new("ExcelOutput/MapEntranceLD.json"),
        )
        .expect("MapEntranceLD should load");

        assert!(!entries.is_empty(), "MapEntranceLD should contain rows");
        for entry in entries {
            assert!(
                MAP_ENTRANCE_CONFIG.contains_key(&entry.id),
                "MapEntranceLD entry {} was not merged",
                entry.id
            );
            assert!(
                MAZE_PLANE_CONFIG.contains_key(&entry.plane_id),
                "MazePlane for MapEntranceLD entry {} was not merged",
                entry.id
            );
            load_main_scene_config(entry.id).unwrap_or_else(|error| {
                panic!("MapEntranceLD entry {} failed to load: {error:#}", entry.id)
            });
        }
    }

    #[test]
    fn cocoon_modes_resolve_their_world_level_and_wave_monsters() {
        for (cocoon_id, stage_id) in [
            (1001, 1022016),
            (1004, 1022316),
            (1201, 1043016),
            (1301, 1052016),
            (1309, 1052096),
        ] {
            let stages = resolve_cocoon_stages(cocoon_id, 6, 1)
                .expect("CocoonConfig should resolve a StageConfig entry");
            let stage = stages.first().expect("at least one requested run");
            assert_eq!(stage.stage_id, stage_id);
            assert!(
                !stage.monster_list.is_empty()
                    && stage.monster_list.iter().all(|wave| !wave.is_empty())
            );
        }

        let repeated =
            resolve_cocoon_stages(1001, 6, 2).expect("the second requested run should resolve");
        assert_eq!(
            repeated
                .iter()
                .map(|stage| stage.stage_id)
                .collect::<Vec<_>>(),
            [1022016, 1022026]
        );
        assert!(resolve_cocoon_stages(1001, 6, 25).is_none());
    }

    #[test]
    fn aa_and_currency_wars_catalogs_load_from_main_resources() {
        assert!(
            AA_CHALLENGE_CONFIG.contains_key(&101),
            "raw ChallengePeakConfig should provide AA stage 101"
        );
        let catalog = CURRENCY_WARS_CATALOG
            .as_ref()
            .expect("Currency Wars catalog should load");
        assert_eq!(catalog.active_season_id, 2);
        assert!(!catalog.divisions.is_empty());
    }

    #[test]
    fn aa_challenge_groups_include_all_stages_and_boss_buff_choices() {
        assert_eq!(AA_CHALLENGE_CONFIG.len(), 52);
        assert!(
            AA_CHALLENGE_CONFIG
                .values()
                .all(|stage| stage.group_id != 0)
        );
        assert_eq!(
            AA_CHALLENGE_CONFIG[&104].boss_buff_ids,
            [3_033_006, 3_033_007, 3_033_008]
        );
        assert_eq!(AA_CHALLENGE_CONFIG[&104].event_id, 30_501_021);
        assert_eq!(AA_CHALLENGE_CONFIG[&104].target_ids, [3003, 3004, 3005]);
        assert_eq!(AA_CHALLENGE_CONFIG[&104].hard_event_id, 30_501_022);
        assert_eq!(AA_CHALLENGE_CONFIG[&104].hard_target_id, 3007);
    }

    #[test]
    fn aa_scene_placements_cover_every_peak_stage() {
        assert_eq!(AA_CHALLENGE_CONFIG.len(), 52);
        for stage in AA_CHALLENGE_CONFIG.values() {
            assert_ne!(stage.scene_entry_id, 0);
            assert_ne!(stage.scene_group_id, 0);
            assert_ne!(stage.scene_monster_id, 0);

            let scene = load_main_scene_config(stage.scene_entry_id)
                .unwrap_or_else(|error| panic!("AA stage {} scene failed: {error:#}", stage.id));
            let group = scene
                .scenes
                .get(&stage.scene_group_id)
                .unwrap_or_else(|| panic!("AA stage {} group is missing", stage.id));
            assert!(
                !group.monsters.is_empty(),
                "AA stage {} scene group has no monster placement",
                stage.id
            );
        }
    }

    #[test]
    fn pure_fiction_group_buffs_load_for_every_configured_cycle() {
        let pure_fiction_challenges = ENDGAME_CHALLENGE_CONFIG
            .values()
            .filter(|challenge| (20_000..30_000).contains(&challenge.id))
            .collect::<Vec<_>>();
        let pure_fiction_groups = pure_fiction_challenges
            .iter()
            .map(|challenge| challenge.group_id)
            .collect::<BTreeSet<_>>();

        assert_eq!(pure_fiction_challenges.len(), 116);
        assert_eq!(pure_fiction_groups.len(), 29);
        for group_id in pure_fiction_groups {
            let group = ENDGAME_STORY_GROUP_CONFIG
                .get(&group_id)
                .expect("each Pure Fiction cycle should provide its group buff data");
            assert_eq!(group.group_id, group_id);
            assert_eq!(group.buff_ids.len(), 3);
        }

        let latest_group = ENDGAME_STORY_GROUP_CONFIG
            .get(&2029)
            .expect("latest Pure Fiction group should load");
        assert_eq!(latest_group.buff_ids, [3_031_335, 3_031_336, 3_031_337]);
        assert_eq!(
            latest_group.sub_maze_buff_ids,
            [3_031_212, 3_031_213, 3_031_214]
        );
    }

    #[test]
    fn endgame_activity_schedules_remain_available_without_currency_wars_data() {
        let schedules = load_endgame_activity_schedules()
            .expect("AA/PF schedules should load from main resources");

        for expected in [
            (21_001, 21_001),
            (21_030, 21_001),
            (2_100_101, 21_001),
            (2_101_301, 21_001),
            (1_004_101, 10_041),
        ] {
            assert!(
                schedules.contains(&expected),
                "missing endgame activity schedule {expected:?}"
            );
        }

        let data_root = super::main_game_data_dir().expect("main game-data directory should exist");
        if data_root
            .join("currency_wars")
            .join("CurrencyWarsCatalog.json")
            .is_file()
        {
            for expected in [(7_100_101, 71_001), (7_110_101, 71_101)] {
                assert!(
                    schedules.contains(&expected),
                    "missing Currency Wars activity schedule {expected:?}"
                );
            }
        }
    }
}
