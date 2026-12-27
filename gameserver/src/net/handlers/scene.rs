use std::collections::HashMap;

use common::{
    resources::{
        MAP_ENTRANCE_CONFIG, PROP_INTERACTION_CONFIG, PlaneType, PropInteractionRule, PropState,
        load_main_scene_config, main_game_data_dir,
    },
    structs::{AvatarJson, Position},
};
use scene_entity_info::Entity;

use crate::net::ScenePropEntity;
use crate::util::{self};

use super::*;

const SCENE_CLIENT_POS_VERSION: u32 = 1;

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

fn prop_interaction_is_supported(rule: &PropInteractionRule) -> bool {
    rule.item_costs.is_empty()
        && rule.interact_cost_type.is_empty()
        && rule.target_state != PropState::ChestUsed as u32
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
    if load_scene(session, req.entry_id, true, Some(req.entry_id2))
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
        return;
    };
    if !prop_interaction_is_supported(rule) {
        if rule.target_state == PropState::ChestUsed as u32 {
            tracing::warn!(
                "Rejecting chest interaction {} until chest reward handling is implemented",
                req.interact_id2
            );
        } else {
            tracing::warn!(
                "Rejecting prop interaction {} because item-cost handling is not implemented",
                req.interact_id2
            );
        }
        res.retcode = Retcode::RetFail as u32;
        return;
    }
    let Some(next_state) = next_prop_state(prop.state, rule) else {
        return;
    };

    let floor_id = session.current_scene_floor;
    let Some(player) = session.json_data.get_mut() else {
        res.retcode = Retcode::RetPlayerDataError as u32;
        return;
    };
    let previous_state = player
        .scene_prop_states
        .get(&floor_id)
        .and_then(|groups| groups.get(&prop.group_id))
        .and_then(|props| props.get(&prop.inst_id))
        .copied();
    player
        .scene_prop_states
        .entry(floor_id)
        .or_default()
        .entry(prop.group_id)
        .or_default()
        .insert(prop.inst_id, next_state);
    if let Err(error) = player.save_persistent_checked().await {
        let remove_group = if let Some(groups) = player.scene_prop_states.get_mut(&floor_id) {
            if let Some(props) = groups.get_mut(&prop.group_id) {
                if let Some(previous_state) = previous_state {
                    props.insert(prop.inst_id, previous_state);
                } else {
                    props.remove(&prop.inst_id);
                }
                props.is_empty()
            } else {
                false
            }
        } else {
            false
        };
        if remove_group {
            if let Some(groups) = player.scene_prop_states.get_mut(&floor_id) {
                groups.remove(&prop.group_id);
            }
        }
        if player
            .scene_prop_states
            .get(&floor_id)
            .is_some_and(|groups| groups.is_empty())
        {
            player.scene_prop_states.remove(&floor_id);
        }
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
    if let Err(error) = session
        .send(SceneGroupRefreshScNotify {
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
        })
        .await
    {
        tracing::error!("Unable to notify prop interaction: {error:#}");
        res.retcode = Retcode::RetFail as u32;
        return;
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

    if let Err(error) = session.queue_response_followup(SceneGroupRefreshScNotify {
        group_refresh_list: refresh_by_group
            .into_iter()
            .map(|(group_id, refresh_entity)| GroupRefreshInfo {
                group_id,
                refresh_type: SceneGroupRefreshType::Loaded.into(),
                refresh_entity,
                ..Default::default()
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
    _sesison: &mut PlayerSession,
    req: &GetSceneMapInfoCsReq,
    res: &mut GetSceneMapInfoScRsp,
) {
    for floor_id in req.scene_identifiers.iter().map(|v| v.floor_id) {
        let mut map_info = SceneMapInfo {
            chest_list: vec![
                ChestInfo {
                    chest_type: 101,
                    ..Default::default()
                },
                ChestInfo {
                    chest_type: 102,
                    ..Default::default()
                },
                ChestInfo {
                    chest_type: 104,
                    ..Default::default()
                },
            ],
            floor_id: floor_id,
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
            for (group_id, group) in floor_config.scenes.iter() {
                map_info.group_list.push(MapInfoGroup {
                    group_id: *group_id,
                    ..Default::default()
                });

                for teleport in group.teleports.keys() {
                    map_info.unlock_teleport_list.push(*teleport)
                }

                for prop in &group.props {
                    map_info.map_info_prop_list.push(MazePropState {
                        group_id: prop.group_id,
                        state: prop.prop_state,
                        config_id: prop.inst_id,
                        extra_info: Option::<PropExtraInfo>::None,
                    });
                    // map_info.maze_group_list.push(MazeGroup {
                    //     group_id: prop.group_id,
                    //     state: prop.prop_state,
                    //     config_id: prop.inst_id,
                    //     extra_info: Option::None,
                    // });
                }
            }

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

    if util::cur_timestamp_ms() <= session.next_scene_save {
        return;
    }

    // save every 5 sec
    session.next_scene_save = util::cur_timestamp_ms() + (5 * 1000);

    for entity in &req.entity_motion_list {
        if entity.entity_id != 0 {
            continue;
        }

        if let Some(motion) = &entity.motion {
            if let Some(pos) = &motion.pos {
                player.position.x = pos.x;
                player.position.y = pos.y;
                player.position.z = pos.z;
            }
            if let Some(rot) = &motion.rot {
                player.position.rot_y = rot.y;
            }
        }
    }

    player.save_persistent().await;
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
        if let Some(teleport) = scene
            .scenes
            .iter()
            .find_map(|(_, v)| v.teleports.get(&teleport_id))
        {
            json_pos.x = teleport.pos.x;
            json_pos.y = teleport.pos.y;
            json_pos.z = teleport.pos.z;
            json_pos.rot_y = teleport.rot.y;
        } else if let Some((_, teleport)) = scene
            .scenes
            .iter()
            .find_map(|v| v.1.teleports.iter().next())
        {
            json_pos.x = teleport.pos.x;
            json_pos.y = teleport.pos.y;
            json_pos.z = teleport.pos.z;
            json_pos.rot_y = teleport.rot.y;
        }
    }

    let mut scene_info = SceneInfo {
        client_pos_version: SCENE_CLIENT_POS_VERSION,
        floor_id,
        plane_id,
        entry_id,
        game_mode_type: scene_game_mode_type(scene.plane_type),
        leader_entity_id: 1,
        world_id: if scene.world_id == 100 {
            501
        } else {
            scene.world_id
        },
        lighten_section_list: lighten_sections(&scene.sections),
        opened_chests_list: scene
            .scenes
            .values()
            .flat_map(|v| v.chests.clone())
            .collect::<Vec<_>>(),
        scene_mission_info: Some(MissionStatusBySceneInfo {
            finished_main_mission_id_list: scene
                .scenes
                .values()
                .flat_map(|s| s.finished_main_missions.clone())
                .collect::<Vec<_>>(),
            sub_mission_status_list: scene
                .scenes
                .values()
                .flat_map(|s| {
                    s.finished_sub_missions.iter().map(|sm| Mission {
                        id: *sm,
                        status: MissionStatus::MissionFinish.into(),
                        progress: 0,
                    })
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

    for (group_id, group) in &scene.scenes {
        let mut group_info = SceneEntityGroupInfo {
            state: scene_group_initial_state(group.has_state_transitions),
            group_id: *group_id,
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
                entity_id: (*slot) + 1,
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

        assert!(prop_interaction_is_supported(open));
        assert!(!prop_interaction_is_supported(
            rules.get(&3011).expect("costed interaction should exist")
        ));
        assert!(!prop_interaction_is_supported(
            rules.get(&112131).expect("chest interaction should exist")
        ));
    }
}
