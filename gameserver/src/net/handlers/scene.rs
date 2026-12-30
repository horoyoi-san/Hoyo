use std::collections::{BTreeMap, HashMap, HashSet};

use common::{
    resources::{
        CHEST_REWARD_CONFIG, MAP_ENTRANCE_CONFIG, PROP_INTERACTION_CONFIG, PlaneType,
        PropInteractionRule, PropState, load_main_scene_config, main_game_data_dir,
    },
    structs::{AvatarJson, Position},
};
use scene_entity_info::Entity;

use crate::net::ScenePropEntity;
use crate::util::{self};

use super::*;

const SCENE_CLIENT_POS_VERSION: u32 = 1;
const PLAYER_SCENE_ENTITY_ID: u32 = 1;

fn lighten_sections(sections: &[u32]) -> Vec<u32> {
    if !sections.is_empty() {
        return sections.to_vec();
    }

    (0..=100)
        .chain(10_000..=10_050)
        .chain([20_000])
        .chain(30_000..=30_019)
        .collect()
}

fn scene_game_mode_type(plane_type: u32) -> u32 {
    match plane_type {
        plane_type
            if plane_type == PlaneType::Town as u32
                || plane_type == PlaneType::Maze as u32
                || plane_type == PlaneType::Train as u32 =>
        {
            1
        }
        plane_type if plane_type == PlaneType::Challenge as u32 => 4,
        other => other,
    }
}

fn scene_group_initial_state(has_state_transitions: bool) -> u32 {
    if has_state_transitions { 0 } else { 1 }
}

fn first_scene_teleport(
    scene: &common::resources::LevelOutputConfig,
) -> Option<&common::resources::TeleportInfo> {
    scene
        .scenes
        .iter()
        .filter_map(|(group_id, group)| {
            group
                .teleports
                .iter()
                .min_by_key(|(teleport_id, _)| *teleport_id)
                .map(|(_, teleport)| (*group_id, teleport))
        })
        .min_by_key(|(group_id, _)| *group_id)
        .map(|(_, teleport)| teleport)
}

fn scene_teleport(
    scene: &common::resources::LevelOutputConfig,
    teleport_id: u32,
) -> Option<&common::resources::TeleportInfo> {
    scene
        .scenes
        .iter()
        .filter_map(|(group_id, group)| {
            group
                .teleports
                .get(&teleport_id)
                .map(|teleport| (*group_id, teleport))
        })
        .min_by_key(|(group_id, _)| *group_id)
        .map(|(_, teleport)| teleport)
}

fn sorted_scene_group_ids(scene: &common::resources::LevelOutputConfig) -> Vec<u32> {
    let mut group_ids = scene.scenes.keys().copied().collect::<Vec<_>>();
    group_ids.sort_unstable();
    group_ids
}

fn first_scene_prop(
    scene: &common::resources::LevelOutputConfig,
) -> Option<&common::resources::ScenePropInfo> {
    scene
        .scenes
        .iter()
        .filter_map(|(group_id, group)| {
            group
                .props
                .iter()
                .min_by_key(|prop| prop.inst_id)
                .map(|prop| (*group_id, prop))
        })
        .min_by_key(|(group_id, prop)| (*group_id, prop.inst_id))
        .map(|(_, prop)| prop)
}

fn set_scene_position(position: &mut Position, x: i32, y: i32, z: i32, rot_y: i32) {
    position.x = x;
    position.y = y;
    position.z = z;
    position.rot_y = rot_y;
}

fn entry_for_floor(floor_id: u32) -> Option<u32> {
    MAP_ENTRANCE_CONFIG
        .values()
        .filter(|entrance| entrance.floor_id == floor_id)
        .map(|entrance| entrance.id)
        .min()
}

fn resolve_enter_scene_entry(req: &EnterSceneCsReq) -> Option<u32> {
    if MAP_ENTRANCE_CONFIG.contains_key(&req.entry_id) {
        return Some(req.entry_id);
    }

    req.scene_identifier
        .as_ref()
        .map(|identifier| identifier.floor_id)
        .filter(|floor_id| *floor_id != 0)
        .or_else(|| (req.entry_id != 0).then_some(req.entry_id))
        .and_then(entry_for_floor)
}

fn resolve_enter_scene_teleport(req: &EnterSceneCsReq, entry_id: u32) -> Option<u32> {
    let entry_floor_id = MAP_ENTRANCE_CONFIG
        .get(&entry_id)
        .map(|entrance| entrance.floor_id);
    let scene_identifier_teleport = req
        .scene_identifier
        .as_ref()
        .and_then(|identifier| identifier.mdaidppkopo.as_ref())
        .map(|teleport| teleport.plidnbmcijh)
        .filter(|teleport_id| *teleport_id != 0);

    for teleport_id in [Some(req.teleport_id), scene_identifier_teleport]
        .into_iter()
        .flatten()
    {
        if teleport_id == 0
            || teleport_id == req.entry_id
            || teleport_id == entry_id
            || entry_floor_id == Some(teleport_id)
            || MAP_ENTRANCE_CONFIG.contains_key(&teleport_id)
        {
            continue;
        }
        return Some(teleport_id);
    }
    None
}

pub(crate) fn get_unlock_teleport_ids(entry_ids: &[u32]) -> Vec<u32> {
    let mut teleport_ids = std::collections::BTreeSet::new();
    for entry_id in entry_ids {
        teleport_ids.insert(*entry_id);
        match load_main_scene_config(*entry_id) {
            Ok(scene) => teleport_ids.extend(
                scene
                    .scenes
                    .values()
                    .flat_map(|group| group.teleports.keys().copied())
                    .filter(|teleport_id| *teleport_id != 0),
            ),
            Err(error) => tracing::warn!(
                "Unable to load teleport data for requested entry {entry_id}: {error:#}"
            ),
        }
    }
    teleport_ids.into_iter().collect()
}

fn next_prop_state(current_state: u32, rule: &PropInteractionRule) -> Option<u32> {
    let chest_revealed = rule.source_state == PropState::ChestClosed as u32
        && (current_state == PropState::Hidden as u32
            || current_state == PropState::ChestLocked as u32);
    if current_state != rule.source_state && !chest_revealed {
        return None;
    }
    (current_state != rule.target_state).then_some(rule.target_state)
}

fn prop_interaction_cost_type_is_supported(rule: &PropInteractionRule) -> bool {
    (rule.interact_cost_type.is_empty() && rule.item_costs.is_empty())
        || rule.interact_cost_type == "CheckItem"
        || rule.interact_cost_type == "CostItem"
}

fn player_item_count(player: &common::sr_tools::FreesrData, item_id: u32) -> u32 {
    match item_id {
        1 => player.gacha_state.stellar_jade,
        101 => player.gacha_state.regular_passes,
        102 => player.gacha_state.special_passes,
        _ => player.materials.get(&item_id).copied().unwrap_or_default(),
    }
}

fn set_player_item_count(player: &mut common::sr_tools::FreesrData, item_id: u32, count: u32) {
    match item_id {
        1 => {
            player.materials.remove(&item_id);
            player.gacha_state.stellar_jade = count;
        }
        101 => {
            player.materials.remove(&item_id);
            player.gacha_state.regular_passes = count;
        }
        102 => {
            player.materials.remove(&item_id);
            player.gacha_state.special_passes = count;
        }
        _ => {
            player.materials.insert(item_id, count);
        }
    }
}

fn material_sync(
    player: &common::sr_tools::FreesrData,
    item_ids: &HashSet<u32>,
) -> PlayerSyncScNotify {
    let mut item_ids = item_ids.iter().copied().collect::<Vec<_>>();
    item_ids.sort_unstable();
    PlayerSyncScNotify {
        material_list: item_ids
            .into_iter()
            .map(|tid| Material {
                tid,
                num: player_item_count(player, tid),
                ..Default::default()
            })
            .collect(),
        ..Default::default()
    }
}

pub async fn on_get_cur_scene_info_cs_req(
    session: &mut PlayerSession,
    _body: &GetCurSceneInfoCsReq,
    res: &mut GetCurSceneInfoScRsp,
) {
    let Some(player) = session.json_data.get() else {
        tracing::error!("data is not set!");
        return;
    };
    session.pending_spawned_monsters = player.spawned_monsters.iter().any(|spawned| {
        spawned.entry_id == player.scene.entry_id
            && spawned.plane_id == player.scene.plane_id
            && spawned.floor_id == player.scene.floor_id
    });

    let default_scene = SceneInfo {
        client_pos_version: SCENE_CLIENT_POS_VERSION,
        game_mode_type: 1,
        entry_id: player.scene.entry_id,
        plane_id: player.scene.plane_id,
        floor_id: player.scene.floor_id,
        ..Default::default()
    };

    let scene = load_scene(session, default_scene.entry_id, false, Option::<u32>::None).await;

    res.scene = match scene {
        Ok(scene) => {
            tracing::info!(
                "Loaded login scene: entry_id={}, plane_id={}, floor_id={}, game_mode_type={}, client_pos_version={}, world_id={}, dimension_id={}, groups={}, entities={}",
                scene.entry_id,
                scene.plane_id,
                scene.floor_id,
                scene.game_mode_type,
                scene.client_pos_version,
                scene.world_id,
                scene.dimension_id,
                scene.entity_group_list.len(),
                scene
                    .entity_group_list
                    .iter()
                    .map(|group| group.entity_list.len())
                    .sum::<usize>()
            );
            Some(scene)
        }
        Err(_) => Some(default_scene),
    };
}

pub async fn on_enter_scene_cs_req(
    session: &mut PlayerSession,
    req: &EnterSceneCsReq,
    res: &mut EnterSceneScRsp,
) {
    let Some(entry_id) = resolve_enter_scene_entry(req) else {
        tracing::warn!(
            "Rejecting scene request with unknown entry {} and floor {:?}",
            req.entry_id,
            req.scene_identifier
                .as_ref()
                .map(|identifier| identifier.floor_id)
        );
        res.retcode = 2605;
        return;
    };
    let teleport_id = resolve_enter_scene_teleport(req, entry_id);
    if entry_id != req.entry_id {
        tracing::info!(
            "Resolved scene request entry {} to entry {} from floor {:?}",
            req.entry_id,
            entry_id,
            req.scene_identifier
                .as_ref()
                .map(|identifier| identifier.floor_id)
        );
    }
    if load_scene(session, entry_id, true, teleport_id)
        .await
        .is_err()
    {
        res.retcode = 2605;
    };
}

pub async fn on_interact_prop_cs_req(
    session: &mut PlayerSession,
    req: &InteractPropCsReq,
    res: &mut InteractPropScRsp,
) {
    res.prop_entity_id = req.prop_entity_id;
    let Some(prop) = session
        .scene_prop_entities
        .get(&req.prop_entity_id)
        .cloned()
    else {
        res.retcode = Retcode::RetFail as u32;
        return;
    };
    res.prop_state = prop.state;

    let rules = match PROP_INTERACTION_CONFIG.as_ref() {
        Ok(rules) => rules,
        Err(error) => {
            tracing::error!("Unable to load prop interaction rules: {error:#}");
            res.retcode = Retcode::RetFail as u32;
            return;
        }
    };
    let Some(rule) = rules.get(&req.interact_id2) else {
        tracing::warn!(
            "Unknown prop interaction {} for entity {} (prop {}, group {}, instance {})",
            req.interact_id2,
            req.prop_entity_id,
            prop.prop_id,
            prop.group_id,
            prop.inst_id
        );
        res.retcode = Retcode::RetFail as u32;
        return;
    };
    if !prop_interaction_cost_type_is_supported(rule) {
        tracing::warn!(
            "Rejecting prop interaction {} with unsupported cost type {:?}",
            req.interact_id2,
            rule.interact_cost_type
        );
        res.retcode = Retcode::RetFail as u32;
        return;
    }
    let Some(next_state) = next_prop_state(prop.state, rule) else {
        tracing::debug!(
            "Prop interaction {} does not match state {} for entity {} (prop {})",
            req.interact_id2,
            prop.state,
            req.prop_entity_id,
            prop.prop_id
        );
        res.retcode = Retcode::RetFail as u32;
        return;
    };

    let floor_id = session.current_scene_floor;
    let Some(player) = session.json_data.get_mut() else {
        res.retcode = Retcode::RetPlayerDataError as u32;
        return;
    };

    let mut interaction_costs = BTreeMap::<u32, u32>::new();
    for cost in &rule.item_costs {
        let total = interaction_costs.entry(cost.item_id).or_default();
        *total = total.saturating_add(cost.item_num);
    }
    for (&item_id, &required) in &interaction_costs {
        let available = player_item_count(player, item_id);
        if available < required {
            tracing::debug!(
                "Prop interaction {} requires {} of item {}, player has {}",
                req.interact_id2,
                required,
                item_id,
                available
            );
            res.retcode = Retcode::RetFail as u32;
            return;
        }
    }

    let reward_items = if next_state == PropState::ChestUsed as u32 {
        match CHEST_REWARD_CONFIG.as_ref() {
            Ok(rewards) => match rewards.get(&prop.chest_id).or_else(|| rewards.get(&0)) {
                Some(reward) => reward.items.clone(),
                None => {
                    tracing::error!(
                        "Chest {} for prop {} has no reward configuration",
                        prop.chest_id,
                        prop.inst_id
                    );
                    res.retcode = Retcode::RetFail as u32;
                    return;
                }
            },
            Err(error) => {
                tracing::error!("Unable to load chest rewards: {error:#}");
                res.retcode = Retcode::RetFail as u32;
                return;
            }
        }
    } else {
        Vec::new()
    };

    let old_scene_prop_states = player.scene_prop_states.clone();
    let old_materials = player.materials.clone();
    let old_gacha_state = player.gacha_state.clone();
    let mut synced_material_ids = HashSet::new();
    if rule.interact_cost_type == "CostItem" {
        for (&item_id, &required) in &interaction_costs {
            let remaining = player_item_count(player, item_id).saturating_sub(required);
            set_player_item_count(player, item_id, remaining);
            synced_material_ids.insert(item_id);
        }
    }
    for reward in &reward_items {
        let count = player_item_count(player, reward.item_id).saturating_add(reward.item_num);
        set_player_item_count(player, reward.item_id, count);
        synced_material_ids.insert(reward.item_id);
    }
    player
        .scene_prop_states
        .entry(floor_id)
        .or_default()
        .entry(prop.group_id)
        .or_default()
        .insert(prop.inst_id, next_state);
    if let Err(error) = player.save_persistent_checked().await {
        player.scene_prop_states = old_scene_prop_states;
        player.materials = old_materials;
        player.gacha_state = old_gacha_state;
        tracing::error!("Unable to persist prop interaction: {error:#}");
        res.retcode = Retcode::RetFail as u32;
        return;
    }

    if let Some(live_prop) = session.scene_prop_entities.get_mut(&req.prop_entity_id) {
        live_prop.state = next_state;
    }
    let entity = SceneEntityInfo {
        entity_id: req.prop_entity_id,
        group_id: prop.group_id,
        inst_id: prop.inst_id,
        motion: Some(prop.motion),
        entity: Some(Entity::Prop(ScenePropInfo {
            prop_id: prop.prop_id,
            prop_state: next_state,
            ..Default::default()
        })),
    };
    if let Err(error) = session.queue_response_followup(SceneGroupRefreshScNotify {
        group_refresh_list: vec![GroupRefreshInfo {
            group_id: prop.group_id,
            refresh_type: SceneGroupRefreshType::Loaded.into(),
            refresh_entity: vec![SceneEntityRefreshInfo {
                refresh_type: Some(scene_entity_refresh_info::RefreshType::AddEntity(entity)),
            }],
            ..Default::default()
        }],
        floor_id,
        dimension_id: 0,
    }) {
        tracing::error!("Unable to queue prop interaction update: {error:#}");
    }

    if !synced_material_ids.is_empty() {
        if let Some(sync) = session
            .json_data
            .get()
            .map(|player| material_sync(player, &synced_material_ids))
            && let Err(error) = session.queue_response_followup(sync)
        {
            tracing::error!("Unable to queue prop item cost/reward sync: {error:#}");
        }
    }

    if !reward_items.is_empty() {
        let get_item_list = ItemList {
            item_list: reward_items
                .iter()
                .map(|item| Item {
                    item_id: item.item_id,
                    num: item.item_num,
                    ..Default::default()
                })
                .collect(),
        };
        if let Err(error) = session.queue_response_followup(ScenePlaneEventScNotify {
            get_item_list: Some(get_item_list),
            ..Default::default()
        }) {
            tracing::error!("Unable to queue prop reward notification: {error:#}");
        }
        if prop.chest_id != 0
            && let Err(error) = session.queue_response_followup(OpenChestScNotify {
                chest_id: prop.chest_id,
            })
        {
            tracing::error!(
                "Unable to queue opened chest {} notification: {error:#}",
                prop.chest_id
            );
        }
    }

    res.prop_state = next_state;
}

pub async fn on_enter_section_cs_req(
    session: &mut PlayerSession,
    _req: &EnterSectionCsReq,
    res: &mut EnterSectionScRsp,
) {
    // Sections are streamed by the client from the scene data already sent in
    // SceneInfo. A successful acknowledgement is all the server needs here.
    res.retcode = 0;

    let restore_saved_monsters = session.pending_spawned_monsters;
    let challenge_monster = session.pending_challenge_monster.take();
    if !restore_saved_monsters && challenge_monster.is_none() {
        return;
    }

    let Some(player) = session.json_data.get() else {
        session.pending_spawned_monsters = false;
        return;
    };
    let entry_id = player.scene.entry_id;
    let plane_id = player.scene.plane_id;
    let floor_id = player.scene.floor_id;
    let scene = match load_main_scene_config(entry_id) {
        Ok(scene) => scene,
        Err(error) => {
            tracing::error!("Unable to load scene entry {entry_id} from main game data: {error:#}");
            session.pending_spawned_monsters = false;
            return;
        }
    };
    let mut next_inst_id = scene
        .scenes
        .values()
        .flat_map(|group| {
            group
                .props
                .iter()
                .map(|entity| entity.inst_id)
                .chain(group.npcs.iter().map(|entity| entity.inst_id))
                .chain(group.monsters.iter().map(|entity| entity.inst_id))
        })
        .max()
        .unwrap_or(0);
    let mut refresh_by_group = HashMap::<u32, Vec<SceneEntityRefreshInfo>>::new();
    let challenge_entity_id = challenge_monster.as_ref().map(|entity| entity.entity_id);
    if let Some(entity) = challenge_monster {
        if scene.scenes.contains_key(&entity.group_id) {
            refresh_by_group
                .entry(entity.group_id)
                .or_default()
                .extend(challenge_monster_refresh(entity));
        } else {
            tracing::warn!(
                "Cannot refresh challenge monster entity {} because group {} is missing in scene entry={entry_id}",
                entity.entity_id,
                entity.group_id
            );
        }
    }

    let mut saved_monster_count = 0;
    if restore_saved_monsters {
        for spawned in player.spawned_monsters.iter().filter(|spawned| {
            spawned.entry_id == entry_id
                && spawned.plane_id == plane_id
                && spawned.floor_id == floor_id
                && scene.scenes.contains_key(&spawned.group_id)
        }) {
            let Some(inst_id) = next_inst_id.checked_add(1) else {
                tracing::warn!("Could not allocate a unique instance ID for saved spawned monster");
                continue;
            };
            next_inst_id = inst_id;
            let entity = SceneEntityInfo {
                inst_id,
                group_id: spawned.group_id,
                entity_id: spawned.entity_id,
                motion: Some((&spawned.position).into()),
                entity: Some(Entity::NpcMonster(SceneNpcMonsterInfo {
                    monster_id: spawned.monster_id,
                    event_id: spawned.event_id,
                    world_level: 6,
                    ..Default::default()
                })),
            };
            refresh_by_group
                .entry(spawned.group_id)
                .or_default()
                .push(SceneEntityRefreshInfo {
                    refresh_type: Some(scene_entity_refresh_info::RefreshType::AddEntity(entity)),
                });
            saved_monster_count += 1;
        }
    }

    session.pending_spawned_monsters = false;
    if refresh_by_group.is_empty() {
        tracing::info!(
            "No challenge or saved spawned monsters to refresh in scene entry={entry_id} floor={floor_id}"
        );
        return;
    }

    tracing::info!(
        "Refreshing challenge entity {:?} and {} saved spawned monster(s) after section entry in scene entry={entry_id} floor={floor_id}",
        challenge_entity_id,
        saved_monster_count
    );

    let mut group_ids = refresh_by_group.keys().copied().collect::<Vec<_>>();
    group_ids.sort_unstable();
    if let Err(error) = session.queue_response_followup(SceneGroupRefreshScNotify {
        group_refresh_list: group_ids
            .into_iter()
            .filter_map(|group_id| {
                refresh_by_group
                    .remove(&group_id)
                    .map(|refresh_entity| GroupRefreshInfo {
                        group_id,
                        refresh_type: SceneGroupRefreshType::Loaded.into(),
                        refresh_entity,
                        ..Default::default()
                    })
            })
            .collect(),
        floor_id,
        dimension_id: 0,
    }) {
        tracing::error!("Failed to prepare spawned monster refresh after section entry: {error:#}");
        res.retcode = Retcode::RetFail as u32;
    }
}

fn challenge_monster_refresh(entity: SceneEntityInfo) -> Vec<SceneEntityRefreshInfo> {
    vec![
        SceneEntityRefreshInfo {
            refresh_type: Some(scene_entity_refresh_info::RefreshType::DeleteEntity(
                entity.entity_id,
            )),
        },
        SceneEntityRefreshInfo {
            refresh_type: Some(scene_entity_refresh_info::RefreshType::AddEntity(entity)),
        },
    ]
}

pub async fn on_get_scene_map_info_cs_req(
    session: &mut PlayerSession,
    req: &GetSceneMapInfoCsReq,
    res: &mut GetSceneMapInfoScRsp,
) {
    for floor_id in req.scene_identifiers.iter().map(|v| v.floor_id) {
        let mut map_info = SceneMapInfo {
            floor_id,
            scene_identifier: Some(SceneIdentifier {
                floor_id,
                ..Default::default()
            }),
            ..Default::default()
        };

        let floor_entry = MAP_ENTRANCE_CONFIG
            .values()
            .filter(|entry| entry.floor_id == floor_id)
            .map(|entry| entry.id)
            .min();
        let floor_config = floor_entry.and_then(|entry_id| {
            load_main_scene_config(entry_id)
                .map_err(|error| {
                    tracing::warn!(
                        "Unable to load map data for floor {floor_id} using entry {entry_id}: {error:#}"
                    );
                })
                .ok()
        });

        if let Some(floor_config) = floor_config {
            let mut chest_counts = BTreeMap::<u32, (u32, u32)>::new();
            let mut seen_chests = HashSet::new();
            for group_id in sorted_scene_group_ids(&floor_config) {
                let group = &floor_config.scenes[&group_id];
                map_info.group_list.push(MapInfoGroup {
                    group_id,
                    ..Default::default()
                });

                let mut teleport_ids = group.teleports.keys().copied().collect::<Vec<_>>();
                teleport_ids.sort_unstable();
                for teleport in teleport_ids {
                    map_info.unlock_teleport_list.push(teleport)
                }

                for prop in &group.props {
                    let saved_state = session
                        .json_data
                        .get()
                        .and_then(|player| {
                            player
                                .scene_prop_states
                                .get(&floor_id)
                                .and_then(|groups| groups.get(&prop.group_id))
                                .and_then(|props| props.get(&prop.inst_id))
                        })
                        .copied();
                    let live_state = (session.current_scene_floor == floor_id)
                        .then(|| {
                            session.scene_prop_entities.values().find(|live| {
                                live.group_id == prop.group_id && live.inst_id == prop.inst_id
                            })
                        })
                        .flatten()
                        .map(|live| live.state);
                    let prop_state = live_state.or(saved_state).unwrap_or(prop.prop_state);
                    map_info.map_info_prop_list.push(MazePropState {
                        group_id: prop.group_id,
                        state: prop_state,
                        config_id: prop.inst_id,
                        extra_info: Option::<PropExtraInfo>::None,
                    });
                    if prop.chest_id != 0 && seen_chests.insert(prop.chest_id) {
                        let chest_type = CHEST_REWARD_CONFIG
                            .as_ref()
                            .ok()
                            .and_then(|rewards| rewards.get(&prop.chest_id))
                            .map(|reward| reward.chest_type)
                            .unwrap_or(101);
                        let counts = chest_counts.entry(chest_type).or_default();
                        counts.0 += 1;
                        if prop_state == PropState::ChestUsed as u32 {
                            counts.1 += 1;
                            map_info.opened_chests_list.push(prop.chest_id);
                        }
                    }
                }
            }

            map_info.opened_chests_list.sort_unstable();
            map_info.unlock_teleport_list.sort_unstable();
            map_info.unlock_teleport_list.dedup();
            map_info.chest_list = chest_counts
                .into_iter()
                .map(|(chest_type, (exist_num, opened_num))| ChestInfo {
                    chest_type: chest_type as i32,
                    exist_num,
                    opened_num,
                })
                .collect();
            map_info.lighten_section_list = lighten_sections(&floor_config.sections);
            map_info.floor_saved_value_map = floor_config.saved_values.clone();
            // #TODO!
            // map_info
            //     .chest_unlock_progress_list
            //     .push(ChestUnlockProgress {
            //         r#type: 0,
            //         total_chest_count: 25,
            //         unlocked_chest_count: 25,
            //     });
        }

        res.scene_map_info_list.push(map_info)
    }
}

pub async fn on_scene_entity_move_cs_req(
    session: &mut PlayerSession,
    req: &SceneEntityMoveCsReq,
    _res: &mut SceneEntityMoveScRsp,
) {
    let Some(player) = session.json_data.get_mut() else {
        tracing::error!("data is not set!");
        return;
    };

    if req.entry_id != 0 && req.entry_id != player.scene.entry_id {
        tracing::debug!(
            "Ignoring scene movement for stale entry {} while player is in entry {}",
            req.entry_id,
            player.scene.entry_id
        );
        return;
    }

    let Some(entity_motion) = req.entity_motion_list.iter().find(|entity| {
        (entity.entity_id == 0 || entity.entity_id == PLAYER_SCENE_ENTITY_ID)
            && entity.motion.is_some()
    }) else {
        return;
    };
    let Some(motion) = entity_motion.motion.as_ref() else {
        return;
    };

    if util::cur_timestamp_ms() <= session.next_scene_save {
        return;
    }

    // save every 5 sec
    session.next_scene_save = util::cur_timestamp_ms() + (5 * 1000);

    if let Some(pos) = &motion.pos {
        player.position.x = pos.x;
        player.position.y = pos.y;
        player.position.z = pos.z;
    }
    if let Some(rot) = &motion.rot {
        player.position.rot_y = rot.y;
    }
    if motion.pos.is_some() || motion.rot.is_some() {
        tracing::info!(
            "SCENE_ENTITY_MOVE entry_id={} entity_id={} pos=({}, {}, {}) rot_y={}",
            player.scene.entry_id,
            entity_motion.entity_id,
            player.position.x,
            player.position.y,
            player.position.z,
            player.position.rot_y
        );
        player.save_persistent().await;
    }
}

pub async fn on_get_entered_scene_cs_req(
    _session: &mut PlayerSession,
    _req: &GetEnteredSceneCsReq,
    res: &mut GetEnteredSceneScRsp,
) {
    let data_root = match main_game_data_dir() {
        Ok(path) => path,
        Err(error) => {
            tracing::error!("Unable to list entered scenes from main game data: {error:#}");
            return;
        }
    };
    let mut entered_scenes = std::collections::BTreeSet::new();
    for entrance in MAP_ENTRANCE_CONFIG.values() {
        let floor_path = data_root.join(format!(
            "Config/LevelOutput/RuntimeFloor/P{}_F{}.json",
            entrance.plane_id, entrance.floor_id
        ));
        if floor_path.is_file() {
            entered_scenes.insert((entrance.plane_id, entrance.floor_id));
        }
    }
    res.entered_scene_info_list = entered_scenes
        .into_iter()
        .map(|(plane_id, floor_id)| EnteredSceneInfo { floor_id, plane_id })
        .collect();
}

pub(super) async fn load_scene(
    session: &mut PlayerSession,
    entry_id: u32,
    is_enter_scene: bool,
    teleport_id: Option<u32>,
) -> Result<SceneInfo> {
    load_scene_with_config(session, entry_id, is_enter_scene, teleport_id)
        .await
        .map(|(scene_info, _)| scene_info)
}

pub(super) async fn load_scene_with_config(
    session: &mut PlayerSession,
    entry_id: u32,
    is_enter_scene: bool,
    teleport_id: Option<u32>,
) -> Result<(SceneInfo, common::resources::LevelOutputConfig)> {
    session.scene_monster_entities.clear();
    session.scene_monster_positions.clear();
    let Some(json) = session.json_data.get_mut() else {
        tracing::error!("data is not set!");
        return Err(anyhow::format_err!("data is not set!"));
    };

    session.pending_challenge_monster = None;
    let entrance = MAP_ENTRANCE_CONFIG.get(&entry_id).ok_or_else(|| {
        tracing::error!("Map Entrance Not Found {}", entry_id);
        anyhow::format_err!("Map Entrance Not Found {}", entry_id)
    })?;
    let scene = load_main_scene_config(entry_id).map_err(|error| {
        tracing::error!("Unable to load scene entry {entry_id} from main game data: {error:#}");
        error
    })?;
    let (plane_id, floor_id) = (entrance.plane_id, entrance.floor_id);

    let mut json_pos = json.position.clone();
    if let Some(teleport_id) = teleport_id {
        if let Some(teleport) = scene_teleport(&scene, teleport_id) {
            set_scene_position(
                &mut json_pos,
                teleport.pos.x,
                teleport.pos.y,
                teleport.pos.z,
                teleport.rot.y,
            );
        } else if let Some(anchor) = scene.start_anchor.as_ref() {
            tracing::warn!(
                "Map entry {entry_id} does not contain requested teleport {teleport_id}; using its configured start anchor"
            );
            set_scene_position(
                &mut json_pos,
                anchor.pos.x,
                anchor.pos.y,
                anchor.pos.z,
                anchor.rot.y,
            );
        } else if let Some(teleport) = first_scene_teleport(&scene) {
            tracing::warn!(
                "Map entry {entry_id} does not contain requested teleport {teleport_id} or a start anchor; using its first loaded teleport"
            );
            set_scene_position(
                &mut json_pos,
                teleport.pos.x,
                teleport.pos.y,
                teleport.pos.z,
                teleport.rot.y,
            );
        } else if let Some(prop) = first_scene_prop(&scene) {
            tracing::warn!(
                "Map entry {entry_id} does not contain requested teleport {teleport_id}, a start anchor, or a teleport; using its first loaded prop position"
            );
            set_scene_position(
                &mut json_pos,
                prop.pos.x,
                prop.pos.y,
                prop.pos.z,
                prop.rot.y,
            );
        } else {
            tracing::warn!(
                "Map entry {entry_id} has no matching teleport, scene anchor, or prop for requested teleport {teleport_id}; preserving saved position"
            );
        }
    } else if is_enter_scene {
        if let Some(anchor) = scene.start_anchor.as_ref() {
            set_scene_position(
                &mut json_pos,
                anchor.pos.x,
                anchor.pos.y,
                anchor.pos.z,
                anchor.rot.y,
            );
        } else if let Some(teleport) = first_scene_teleport(&scene) {
            set_scene_position(
                &mut json_pos,
                teleport.pos.x,
                teleport.pos.y,
                teleport.pos.z,
                teleport.rot.y,
            );
        } else if let Some(prop) = first_scene_prop(&scene) {
            set_scene_position(
                &mut json_pos,
                prop.pos.x,
                prop.pos.y,
                prop.pos.z,
                prop.rot.y,
            );
        } else {
            tracing::warn!(
                "Map entry {entry_id} has no start anchor, teleport, or prop; preserving saved position"
            );
        }
    }

    let mut opened_chests_list = Vec::new();
    let mut finished_main_mission_ids = Vec::new();
    let mut finished_sub_mission_ids = Vec::new();
    for group_id in sorted_scene_group_ids(&scene) {
        let group = &scene.scenes[&group_id];
        for prop in &group.props {
            let prop_state = json
                .scene_prop_states
                .get(&floor_id)
                .and_then(|groups| groups.get(&prop.group_id))
                .and_then(|props| props.get(&prop.inst_id))
                .copied()
                .unwrap_or(prop.prop_state);
            if prop.chest_id != 0 && prop_state == PropState::ChestUsed as u32 {
                opened_chests_list.push(prop.chest_id);
            }
        }
        finished_main_mission_ids.extend_from_slice(&group.finished_main_missions);
        finished_sub_mission_ids.extend_from_slice(&group.finished_sub_missions);
    }
    opened_chests_list.sort_unstable();
    opened_chests_list.dedup();
    finished_main_mission_ids.sort_unstable();
    finished_main_mission_ids.dedup();
    finished_sub_mission_ids.sort_unstable();
    finished_sub_mission_ids.dedup();

    let mut scene_info = SceneInfo {
        client_pos_version: SCENE_CLIENT_POS_VERSION,
        floor_id,
        plane_id,
        entry_id,
        game_mode_type: scene_game_mode_type(scene.plane_type),
        leader_entity_id: PLAYER_SCENE_ENTITY_ID,
        world_id: if scene.world_id == 100 {
            501
        } else {
            scene.world_id
        },
        lighten_section_list: lighten_sections(&scene.sections),
        opened_chests_list,
        scene_mission_info: Some(MissionStatusBySceneInfo {
            finished_main_mission_id_list: finished_main_mission_ids,
            sub_mission_status_list: finished_sub_mission_ids
                .into_iter()
                .map(|id| Mission {
                    id,
                    status: MissionStatus::MissionFinish.into(),
                    progress: 0,
                })
                .collect::<Vec<_>>(),
            ..Default::default()
        }),
        floor_saved_value_map: scene.saved_values.clone(),
        scene_identifier: Some(SceneIdentifier {
            floor_id,
            ..Default::default()
        }),
        ..Default::default()
    };

    let lineup_info = AvatarJson::to_lineup_info(&json.lineups);
    let player_pos = MotionInfo {
        rot: Some(Vector {
            x: 0,
            y: json_pos.rot_y,
            z: 0,
        }),
        pos: Some(Vector {
            x: json_pos.x,
            y: json_pos.y,
            z: json_pos.z,
        }),
    };

    let mut loaded_npc: Vec<u32> = vec![];
    let mut loaded_prop_entities = HashMap::new();
    let mut loaded_monster_entities = HashMap::new();
    let mut loaded_monster_positions = HashMap::new();
    let mut prop_entity_id = 1_000;
    let mut npc_entity_id = 20_000;
    let mut monster_entity_id = 30_000;

    for group_id in sorted_scene_group_ids(&scene) {
        let group = &scene.scenes[&group_id];
        let mut group_info = SceneEntityGroupInfo {
            state: scene_group_initial_state(group.has_state_transitions),
            group_id,
            ..Default::default()
        };

        // Load Props
        for prop in &group.props {
            prop_entity_id += 1;
            let prop_state = json
                .scene_prop_states
                .get(&floor_id)
                .and_then(|groups| groups.get(&prop.group_id))
                .and_then(|props| props.get(&prop.inst_id))
                .copied()
                .unwrap_or(prop.prop_state);

            let prop_position = Position {
                x: (prop.pos.x),
                y: (prop.pos.y),
                z: (prop.pos.z),
                rot_y: (prop.rot.y),
            };
            let prop_motion: MotionInfo = (&prop_position).into();

            let entity_info = SceneEntityInfo {
                inst_id: prop.inst_id,
                group_id: prop.group_id,
                motion: Some(prop_motion.clone()),
                entity: Some(Entity::Prop(ScenePropInfo {
                    prop_state,
                    prop_id: prop.prop_id,
                    ..Default::default()
                })),
                entity_id: prop_entity_id,
            };

            group_info.entity_list.push(entity_info);
            loaded_prop_entities.insert(
                prop_entity_id,
                ScenePropEntity {
                    group_id: prop.group_id,
                    inst_id: prop.inst_id,
                    chest_id: prop.chest_id,
                    prop_id: prop.prop_id,
                    state: prop_state,
                    motion: prop_motion,
                },
            );
        }

        // Load NPCs
        for npc in &group.npcs {
            if loaded_npc.contains(&(npc.npc_id)) || json.avatars.contains_key(&(npc.npc_id)) {
                continue;
            }
            npc_entity_id += 1;
            loaded_npc.push(npc.npc_id);

            let npc_position = Position {
                x: npc.pos.x,
                y: npc.pos.y,
                z: npc.pos.z,
                rot_y: npc.rot.y,
            };

            let info = SceneEntityInfo {
                inst_id: npc.inst_id,
                group_id: npc.group_id,
                entity_id: npc_entity_id,
                motion: Some(npc_position.into()),
                entity: Some(Entity::Npc(SceneNpcInfo {
                    npc_id: npc.npc_id,
                    ..Default::default()
                })),
            };

            group_info.entity_list.push(info);
        }

        // Load Monsters
        for monster in &group.monsters {
            monster_entity_id += 1;
            let monster_position = Position {
                x: monster.pos.x,
                y: monster.pos.y,
                z: monster.pos.z,
                rot_y: monster.rot.y,
            };

            let npc_monster = SceneNpcMonsterInfo {
                monster_id: monster.monster_id,
                event_id: monster.event_id,
                world_level: 6,
                ..Default::default()
            };

            let info = SceneEntityInfo {
                inst_id: monster.inst_id,
                group_id: monster.group_id,
                entity_id: monster_entity_id,
                motion: Some((&monster_position).into()),
                entity: Some(Entity::NpcMonster(npc_monster)),
            };

            if monster.monster_id != 0 {
                loaded_monster_entities.insert(monster_entity_id, monster.monster_id);
                loaded_monster_positions.insert(monster_entity_id, monster_position);
            }
            group_info.entity_list.push(info);
        }

        // TODO: for now don't load group that have nothing in it
        if group.props.is_empty() && group.npcs.is_empty() && group.monsters.is_empty() {
            continue;
        }

        scene_info.entity_group_list.push(group_info);

        // TODO: ?
        // scene_info.group_state_list.push(SceneGroupState {
        //     group_id: *group_id,
        //     is_default: true,
        //     state: 0,
        // });
    }

    // load player entity
    scene_info.entity_group_list.push(SceneEntityGroupInfo {
        state: 0,
        group_id: 0,
        property_map: HashMap::with_capacity(0),
        entity_list: json
            .lineups
            .iter()
            .map(|(slot, avatar_id)| SceneEntityInfo {
                inst_id: 0,
                entity_id: (*slot) + PLAYER_SCENE_ENTITY_ID,
                motion: Some(player_pos),
                entity: Some(Entity::Actor(SceneActorInfo {
                    avatar_type: AvatarType::AvatarFormalType.into(),
                    base_avatar_id: *avatar_id,
                    map_layer: 0,
                    uid: 67,
                })),
                ..Default::default()
            })
            .collect(),
    });

    if is_enter_scene {
        tracing::info!(
            "LOAD_SCENE_TELEPORT entry_id={entry_id} teleport_id={teleport_id:?} pos=({}, {}, {}, rot_y={}) leader_entity_id={} world_id={}",
            json_pos.x,
            json_pos.y,
            json_pos.z,
            json_pos.rot_y,
            scene_info.leader_entity_id,
            scene_info.world_id
        );
    }

    if is_enter_scene {
        json.scene.entry_id = entry_id;
        json.scene.floor_id = floor_id;
        json.scene.plane_id = plane_id;
        json.position.x = json_pos.x;
        json.position.y = json_pos.y;
        json.position.z = json_pos.z;
        json.position.rot_y = json_pos.rot_y;

        json.save_persistent().await;

        // Restore custom entities after the client confirms section entry,
        // not during the scene transition while it is still loading.
        session.pending_spawned_monsters = true;
        session
            .send(EnterSceneByServerScNotify {
                scene: Some(scene_info.clone()),
                lineup: Some(lineup_info),
                ..Default::default()
            })
            .await?;
    }

    session.current_scene_floor = floor_id;
    session.scene_prop_entities = loaded_prop_entities;
    session.scene_monster_entities = loaded_monster_entities;
    session.scene_monster_positions = loaded_monster_positions;

    Ok((scene_info, scene))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scene_entry_resolution_uses_floor_only_when_entry_is_unknown() {
        let floor_only = EnterSceneCsReq {
            scene_identifier: Some(SceneIdentifier {
                floor_id: 10000003,
                ..Default::default()
            }),
            ..Default::default()
        };
        assert_eq!(resolve_enter_scene_entry(&floor_only), Some(1000003));

        let direct_entry = EnterSceneCsReq {
            entry_id: 100000352,
            scene_identifier: Some(SceneIdentifier {
                floor_id: 10000000,
                ..Default::default()
            }),
            ..Default::default()
        };
        assert_eq!(resolve_enter_scene_entry(&direct_entry), Some(100000352));
    }

    #[test]
    fn maze_planes_use_adventure_mode_and_challenge_planes_keep_challenge_mode() {
        assert_eq!(
            scene_game_mode_type(PlaneType::Maze as u32),
            1,
            "MazePlane.PlaneType is not SceneInfo.GameModeType"
        );
        assert_eq!(scene_game_mode_type(PlaneType::Challenge as u32), 4);
    }

    #[test]
    fn scene_groups_without_state_transitions_start_active() {
        assert_eq!(scene_group_initial_state(false), 1);
        assert_eq!(scene_group_initial_state(true), 0);
    }

    #[test]
    fn challenge_monster_refresh_replaces_the_scene_entity() {
        let entity = SceneEntityInfo {
            entity_id: 30_001,
            ..Default::default()
        };

        assert_eq!(
            challenge_monster_refresh(entity.clone()),
            vec![
                SceneEntityRefreshInfo {
                    refresh_type: Some(scene_entity_refresh_info::RefreshType::DeleteEntity(
                        30_001
                    )),
                },
                SceneEntityRefreshInfo {
                    refresh_type: Some(scene_entity_refresh_info::RefreshType::AddEntity(entity)),
                },
            ]
        );
    }

    #[test]
    fn unlock_teleports_include_requested_entries_and_map_teleports() {
        let teleport_ids = get_unlock_teleport_ids(&[100000104]);

        assert!(teleport_ids.contains(&100000104));
        assert!(teleport_ids.contains(&2240));
        assert!(teleport_ids.contains(&2243));
    }

    #[test]
    fn prop_interactions_require_matching_state_and_allow_chest_reveal() {
        let rules = PROP_INTERACTION_CONFIG
            .as_ref()
            .expect("4.8.51 InteractConfig should load");
        let open = rules.get(&1010).expect("open interaction should exist");
        assert_eq!(next_prop_state(PropState::Closed as u32, open), Some(1));
        assert_eq!(next_prop_state(PropState::Locked as u32, open), None);

        let reveal = rules
            .get(&120120)
            .expect("chest reveal interaction should exist");
        assert_eq!(
            next_prop_state(PropState::Hidden as u32, reveal),
            Some(PropState::ChestClosed as u32)
        );

        assert!(prop_interaction_cost_type_is_supported(open));
        assert!(prop_interaction_cost_type_is_supported(
            rules.get(&3011).expect("costed interaction should exist")
        ));
        assert!(prop_interaction_cost_type_is_supported(
            rules.get(&112131).expect("chest interaction should exist")
        ));
    }

    #[test]
    fn prop_interaction_uses_the_4_8_51_field_tags() {
        use prost::Message;

        // OBOAHKMABIJ and LBGHIJGFAFD in the 4.8.51 client dump.
        let req = InteractPropCsReq::decode(&[0x08, 0xe9, 0x07, 0x20, 0xf2, 0x07][..]).unwrap();
        assert_eq!((req.prop_entity_id, req.interact_id2), (1001, 1010));

        let rsp = InteractPropScRsp {
            retcode: 1,
            prop_state: 8,
            prop_entity_id: 1001,
        };
        assert_eq!(
            rsp.encode_to_vec(),
            [0x10, 0x01, 0x18, 0x08, 0x40, 0xe9, 0x07]
        );
    }
}
