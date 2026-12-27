use std::collections::{BTreeMap, BTreeSet, HashMap};

use anyhow::Result;
use rand::RngExt;

use common::{
    resources::{
        AA_CHALLENGE_CONFIG, AAStageConfig, AVATAR_CONFIG, CURRENCY_WARS_CATALOG,
        ENDGAME_CHALLENGE_CONFIG, ENDGAME_STAGE_CONFIG, EndgameNode, EndgameStageConfig,
        EndgameTierceNode, SceneAnchorInfo, resolve_cocoon_stages, resolve_endgame_node,
        resolve_endgame_tierce_node,
    },
    structs::{AvatarJson, BattleBuffJson, BattleConfig, BattleType, Monster, Position, Scene},
};

use super::*;

#[cfg(test)]
fn known_endgame_challenges() -> Vec<(u32, u32)> {
    let mut challenges = ENDGAME_CHALLENGE_CONFIG
        .values()
        .map(|challenge| (challenge.id, challenge.group_id))
        .collect::<Vec<_>>();
    challenges.sort_unstable_by_key(|(challenge_id, _)| *challenge_id);
    challenges
}

fn challenge_lineup(
    avatar_lineup: &[AvatarLineup],
    avatar_ids: &[u32],
    fallback: &std::collections::BTreeMap<u32, u32>,
) -> std::collections::BTreeMap<u32, u32> {
    let ids = if !avatar_ids.is_empty() {
        avatar_ids.to_vec()
    } else if !avatar_lineup.is_empty() {
        avatar_lineup
            .iter()
            .map(|avatar| avatar.id)
            .collect::<Vec<_>>()
    } else {
        fallback.values().copied().collect()
    };

    let mut seen = BTreeSet::new();
    ids.into_iter()
        .filter(|avatar_id| *avatar_id != 0 && seen.insert(*avatar_id))
        .take(4)
        .enumerate()
        .map(|(slot, avatar_id)| (slot as u32, avatar_id))
        .collect()
}

fn challenge_tierce_lineups(
    requested: &[LineupTierce],
    saved: Option<&[common::structs::SavedChallengeTierceLineup]>,
    fallback: &BTreeMap<u32, u32>,
) -> Vec<BTreeMap<u32, u32>> {
    if requested.is_empty() {
        saved
            .unwrap_or_default()
            .iter()
            .map(|lineup| challenge_lineup(&[], &lineup.avatar_ids, fallback))
            .collect()
    } else {
        requested
            .iter()
            .map(|lineup| challenge_lineup(&lineup.tierce_avatar_id_list, &[], fallback))
            .collect()
    }
}

fn set_battle_monster_waves(battle_info: &mut SceneBattleInfo, monsters: &[Vec<Monster>]) {
    battle_info.monster_wave_list = Monster::to_scene_monster_waves(monsters);
    battle_info.jaoiokbbmfc = battle_info.monster_wave_list.len() as u32;
}

fn cocoon_battle_config(
    base_config: &BattleConfig,
    stages: &[&EndgameStageConfig],
) -> Option<BattleConfig> {
    let first_stage = *stages.first()?;
    if stages
        .iter()
        .any(|stage| stage.monster_list.is_empty() || stage.monster_list.iter().any(Vec::is_empty))
    {
        return None;
    }

    let mut config = base_config.clone();
    config.battle_type = BattleType::Default;
    config.stage_id = first_stage.stage_id;
    config.cycle_count = 30;
    config.monsters = stages
        .iter()
        .flat_map(|stage| {
            stage.monster_list.iter().map(|wave| {
                wave.iter()
                    .map(|monster_id| Monster {
                        level: stage.level,
                        monster_id: *monster_id,
                        max_hp: 0,
                    })
                    .collect()
            })
        })
        .collect();
    config.blessings.clear();
    config.challenge_id = None;
    config.challenge_group_id = None;
    config.challenge_node = None;
    config.challenge_second_lineup = None;
    config.scepters.clear();
    config.custom_battle_lineup = None;
    Some(config)
}

async fn create_battle_info_with_config(
    session: &mut PlayerSession,
    config: BattleConfig,
) -> SceneBattleInfo {
    let previous_config = session
        .json_data
        .get_mut()
        .map(|player| std::mem::replace(&mut player.battle_config, config));
    let battle_info = create_battle_info(session, 0, 0).await;
    if let Some(previous_config) = previous_config
        && let Some(player) = session.json_data.get_mut()
    {
        player.battle_config = previous_config;
    }
    battle_info
}

fn cocoon_attempt_count(configured_attempts: u32, wave: u32) -> u32 {
    if configured_attempts != 0 {
        configured_attempts
    } else {
        wave
    }
}

async fn load_challenge_scene(
    session: &mut PlayerSession,
    node: &EndgameNode<'_>,
    lineup: &std::collections::BTreeMap<u32, u32>,
) -> Result<(SceneInfo, Position)> {
    load_challenge_scene_parts(
        session,
        node.entry_id,
        node.group_id,
        node.monster_id,
        node.event_id,
        lineup,
    )
    .await
}

async fn load_tierce_challenge_scene(
    session: &mut PlayerSession,
    node: &EndgameTierceNode<'_>,
    lineup: &std::collections::BTreeMap<u32, u32>,
) -> Result<(SceneInfo, Position)> {
    load_challenge_scene_parts(
        session,
        node.entry_id,
        node.group_id,
        node.monster_id,
        node.event_id,
        lineup,
    )
    .await
}

async fn load_challenge_scene_parts(
    session: &mut PlayerSession,
    entry_id: u32,
    group_id: u32,
    monster_id: u32,
    event_id: u32,
    lineup: &std::collections::BTreeMap<u32, u32>,
) -> Result<(SceneInfo, Position)> {
    let Some(json) = session.json_data.get_mut() else {
        anyhow::bail!("player data is not set");
    };
    let previous_lineups = std::mem::replace(&mut json.lineups, lineup.clone());
    let scene_result = super::scene::load_scene_with_config(session, entry_id, false, None).await;
    if let Some(json) = session.json_data.get_mut() {
        json.lineups = previous_lineups;
    }
    let (mut scene, scene_config) = scene_result?;

    let (monster_position, monster_entity) =
        activate_challenge_scene_monster(&mut scene, group_id, monster_id, event_id)?;
    let monster_entity_id = monster_entity.entity_id;
    session.pending_challenge_monster = Some(monster_entity.clone());
    session.scene_monster_entities.clear();
    session
        .scene_monster_entities
        .insert(monster_entity_id, monster_id);
    session.scene_monster_positions.clear();
    session
        .scene_monster_positions
        .insert(monster_entity_id, monster_position.clone());
    let player_anchor = scene_config
        .scenes
        .get(&group_id)
        .and_then(|group| group.anchors.first());
    let player_position = challenge_player_spawn_position(player_anchor, &monster_position);
    tracing::info!(
        "Challenge scene entry={entry_id} group={group_id} spawn_entity_id={monster_entity_id} inst_id={} event_id={event_id} monster_id={monster_id} monster_position={monster_position:?} player_position={player_position:?}",
        monster_entity.inst_id
    );

    if let Some(player_group) = scene
        .entity_group_list
        .iter_mut()
        .find(|group| group.group_id == 0)
    {
        for entity in &mut player_group.entity_list {
            if matches!(entity.entity, Some(scene_entity_info::Entity::Actor(_))) {
                entity.motion = Some((&player_position).into());
            }
        }
    }

    let mut group_summary = Vec::with_capacity(scene.entity_group_list.len());
    let mut monster_summary = Vec::new();
    for group in &scene.entity_group_list {
        group_summary.push((group.group_id, group.state, group.entity_list.len()));
        for entity in &group.entity_list {
            if let Some(scene_entity_info::Entity::NpcMonster(monster)) = entity.entity.as_ref() {
                monster_summary.push((
                    group.group_id,
                    entity.entity_id,
                    entity.inst_id,
                    monster.monster_id,
                    monster.event_id,
                    monster.world_level,
                ));
            }
        }
    }
    tracing::info!(
        "Challenge scene payload entry={entry_id} groups={group_summary:?} monsters={monster_summary:?}"
    );

    Ok((scene, player_position))
}

fn challenge_player_spawn_position(
    anchor: Option<&SceneAnchorInfo>,
    monster_position: &Position,
) -> Position {
    if let Some(anchor) = anchor {
        return Position {
            x: anchor.pos.x,
            y: anchor.pos.y,
            z: anchor.pos.z,
            rot_y: anchor.rot.y,
        };
    }

    let yaw = (f64::from(monster_position.rot_y) / 1000.0).to_radians();
    Position {
        x: monster_position.x + (yaw.sin() * 8_000.0).round() as i32,
        y: monster_position.y,
        z: monster_position.z + (yaw.cos() * 8_000.0).round() as i32,
        rot_y: monster_position
            .rot_y
            .wrapping_add(180_000)
            .rem_euclid(360_000),
    }
}

fn activate_challenge_scene_monster(
    scene: &mut SceneInfo,
    group_id: u32,
    monster_id: u32,
    event_id: u32,
) -> Result<(Position, SceneEntityInfo)> {
    let mut monster_entity = None;
    let mut found_group = false;
    let mut scene_groups = Vec::new();
    let mut player_group = None;

    for mut group in scene.entity_group_list.drain(..) {
        let is_spawn_group = group.group_id == group_id;
        let had_entities = !group.entity_list.is_empty();
        if is_spawn_group {
            found_group = true;
        }

        let mut entities = Vec::with_capacity(group.entity_list.len());
        for entity in group.entity_list.drain(..) {
            match entity.entity.as_ref() {
                Some(scene_entity_info::Entity::NpcMonster(_))
                    if is_spawn_group && monster_entity.is_none() =>
                {
                    monster_entity = Some(SceneEntityInfo {
                        inst_id: entity.inst_id,
                        group_id,
                        entity_id: 30_001,
                        motion: entity.motion.clone(),
                        entity: Some(scene_entity_info::Entity::NpcMonster(SceneNpcMonsterInfo {
                            monster_id,
                            event_id,
                            world_level: 6,
                            ..Default::default()
                        })),
                        ..Default::default()
                    });
                }
                Some(scene_entity_info::Entity::Prop(_)) => entities.push(entity),
                Some(scene_entity_info::Entity::Actor(_)) if group.group_id == 0 => {
                    entities.push(entity);
                }
                _ => {}
            }
        }
        group.entity_list = entities;
        if group.group_id == 0 {
            player_group = Some(group);
        } else if is_spawn_group {
            group.state = 0;
            scene_groups.push(group);
        } else if had_entities {
            if group.entity_list.is_empty() {
                group.state = 0;
            }
            scene_groups.push(group);
        }
    }

    if !found_group {
        anyhow::bail!("challenge spawn group {group_id} is missing");
    }

    let spawn_entity =
        monster_entity.ok_or_else(|| anyhow::anyhow!("challenge spawn monster is missing"))?;
    scene_groups.sort_unstable_by_key(|group| group.group_id);
    if let Some(spawn_group) = scene_groups
        .iter_mut()
        .find(|group| group.group_id == group_id)
    {
        spawn_group.state = 0;
        spawn_group.entity_list.push(spawn_entity.clone());
    } else {
        scene_groups.push(SceneEntityGroupInfo {
            state: 0,
            group_id,
            entity_list: vec![spawn_entity.clone()],
            ..Default::default()
        });
    }
    if let Some(player_group) = player_group {
        scene_groups.push(player_group);
    }
    scene.entity_group_list = scene_groups;

    let spawn_motion = spawn_entity
        .motion
        .clone()
        .ok_or_else(|| anyhow::anyhow!("challenge spawn position is missing"))?;
    let spawn_pos = spawn_motion
        .pos
        .as_ref()
        .ok_or_else(|| anyhow::anyhow!("challenge spawn position is missing"))?;
    let spawn_rot = spawn_motion.rot.as_ref();
    let spawn_position = Position {
        x: spawn_pos.x,
        y: spawn_pos.y,
        z: spawn_pos.z,
        rot_y: spawn_rot.map(|rot| rot.y).unwrap_or_default(),
    };
    Ok((spawn_position, spawn_entity))
}

fn challenge_mode(challenge_id: u32) -> BattleType {
    if challenge_id >= 30_000 {
        BattleType::AS
    } else if challenge_id >= 20_000 {
        BattleType::PF
    } else {
        BattleType::Moc
    }
}

fn configure_challenge_battle(
    player: &mut common::sr_tools::FreesrData,
    node: &EndgameNode<'_>,
    lineup: &std::collections::BTreeMap<u32, u32>,
    second_lineup: &std::collections::BTreeMap<u32, u32>,
) {
    let battle_type = challenge_mode(node.challenge.id);
    player.battle_config.battle_type = battle_type.clone();
    player.battle_config.challenge_id = Some(node.challenge.id);
    player.battle_config.challenge_group_id = Some(node.challenge.group_id);
    player.battle_config.challenge_node = Some(node.node);
    player.battle_config.challenge_second_lineup = Some(second_lineup.clone());
    player.battle_config.stage_id = node.stage.stage_id;
    player.battle_config.cycle_count = if battle_type == BattleType::PF { 4 } else { 30 };
    player.battle_config.monsters = node
        .stage
        .monster_list
        .iter()
        .map(|wave| {
            wave.iter()
                .map(|monster_id| Monster {
                    level: node.stage.level,
                    monster_id: *monster_id,
                    max_hp: 0,
                })
                .collect()
        })
        .collect();
    player.battle_config.blessings = vec![BattleBuffJson {
        level: 1,
        id: node.challenge.maze_buff_id,
        ..Default::default()
    }];
    player.battle_config.custom_battle_lineup = Some(lineup.clone());
}

fn configure_tierce_battle(
    battle_config: &mut BattleConfig,
    node: &EndgameTierceNode<'_>,
    stage_index: u32,
    lineup: &BTreeMap<u32, u32>,
    buff_id: u32,
) {
    let battle_type = challenge_mode(node.challenge.id);
    battle_config.battle_type = battle_type.clone();
    battle_config.challenge_id = Some(node.challenge.id);
    battle_config.challenge_group_id = ENDGAME_CHALLENGE_CONFIG
        .get(&node.challenge.pre_challenge_maze_id)
        .map(|challenge| challenge.group_id);
    battle_config.challenge_node = Some(stage_index);
    battle_config.stage_id = node.stage.stage_id;
    battle_config.cycle_count = if battle_type == BattleType::PF { 4 } else { 30 };
    battle_config.monsters = node
        .stage
        .monster_list
        .iter()
        .map(|wave| {
            wave.iter()
                .map(|monster_id| Monster {
                    level: node.stage.level,
                    monster_id: *monster_id,
                    max_hp: 0,
                })
                .collect()
        })
        .collect();
    battle_config.blessings = if buff_id == 0 {
        Vec::new()
    } else {
        vec![BattleBuffJson {
            level: 1,
            id: buff_id,
            ..Default::default()
        }]
    };
    battle_config.custom_battle_lineup = Some(lineup.clone());
}

fn challenge_has_next_phase(challenge_id: u32, current_node: u32) -> bool {
    let next_node = current_node.saturating_add(1);
    resolve_endgame_node(challenge_id, next_node).is_some()
        || resolve_endgame_tierce_node(challenge_id, next_node).is_some()
}

fn challenge_scene_matches_entry(challenge_id: u32, node_id: u32, entry_id: u32) -> bool {
    resolve_endgame_node(challenge_id, node_id).is_some_and(|node| node.entry_id == entry_id)
        || resolve_endgame_tierce_node(challenge_id, node_id)
            .is_some_and(|node| node.entry_id == entry_id)
}

fn peak_event_id(stage: &AAStageConfig) -> Option<u32> {
    (stage.event_id != 0)
        .then_some(stage.event_id)
        .or_else(|| (stage.hard_event_id != 0).then_some(stage.hard_event_id))
}

fn peak_stage_for_event(event_id: u32) -> Option<(&'static AAStageConfig, bool)> {
    AA_CHALLENGE_CONFIG.values().find_map(|stage| {
        if stage.event_id == event_id {
            Some((stage, false))
        } else if stage.hard_event_id == event_id {
            Some((stage, true))
        } else {
            None
        }
    })
}

fn peak_battle_config(
    base_config: &BattleConfig,
    stage: &AAStageConfig,
    event_id: u32,
    is_hard: bool,
    lineup: &BTreeMap<u32, u32>,
    selected_boss_buff_id: u32,
) -> Option<BattleConfig> {
    let stage_config = ENDGAME_STAGE_CONFIG.get(&event_id)?;
    if stage_config.monster_list.is_empty() || stage_config.monster_list.iter().any(Vec::is_empty) {
        return None;
    }

    let buff_ids = if is_hard && selected_boss_buff_id != 0 {
        vec![selected_boss_buff_id]
    } else if is_hard {
        stage.hard_buff_ids.clone()
    } else {
        stage.buff_ids.clone()
    };
    let mut config = base_config.clone();
    config.battle_type = BattleType::AS;
    config.stage_id = stage_config.stage_id;
    config.cycle_count = 30;
    config.challenge_id = None;
    config.challenge_group_id = None;
    config.challenge_node = None;
    config.challenge_second_lineup = None;
    config.scepters.clear();
    config.monsters = stage_config
        .monster_list
        .iter()
        .map(|wave| {
            wave.iter()
                .map(|monster_id| Monster {
                    level: stage_config.level,
                    monster_id: *monster_id,
                    max_hp: 0,
                })
                .collect()
        })
        .collect();
    config.blessings = buff_ids
        .into_iter()
        .map(|id| BattleBuffJson {
            level: 1,
            id,
            ..Default::default()
        })
        .collect();
    config.custom_battle_lineup = Some(lineup.clone());
    Some(config)
}

fn challenge_cur_info(node: &EndgameNode<'_>) -> CurChallenge {
    let battle_type = challenge_mode(node.challenge.id);
    let buff_info = match battle_type {
        BattleType::PF => Some(ChallengeCurBuffInfo {
            kknboacncon: Some(challenge_cur_buff_info::Kknboacncon::CurStoryBuffs(
                ChallengeStoryBuffList {
                    buff_list: vec![node.challenge.maze_buff_id],
                },
            )),
        }),
        BattleType::AS => Some(ChallengeCurBuffInfo {
            kknboacncon: Some(challenge_cur_buff_info::Kknboacncon::CurBossBuffs(
                ChallengeBossBuffList {
                    buff_list: vec![node.challenge.maze_buff_id],
                    challenge_boss_const: 1,
                },
            )),
        }),
        _ => None,
    };

    CurChallenge {
        challenge_id: node.challenge.id,
        score_id: if battle_type == BattleType::PF {
            40_000
        } else {
            0
        },
        status: ChallengeStatus::ChallengeDoing as i32,
        extra_lineup_type: ExtraLineupType::LineupChallenge as i32,
        stage_info: buff_info,
        ..Default::default()
    }
}

fn challenge_lineup_info(
    lineup: &std::collections::BTreeMap<u32, u32>,
    plane_id: u32,
    node: u32,
) -> LineupInfo {
    let mut info = AvatarJson::to_lineup_info(lineup);
    info.extra_lineup_type = match node {
        1 => ExtraLineupType::LineupChallenge as i32,
        2 => ExtraLineupType::LineupChallenge2 as i32,
        _ => ExtraLineupType::LineupChallenge3 as i32,
    };
    info.plane_id = plane_id;
    info
}

fn enter_challenge_battle(
    player: &mut common::sr_tools::FreesrData,
    node: &EndgameNode<'_>,
    lineup: &BTreeMap<u32, u32>,
    second_lineup: &BTreeMap<u32, u32>,
    spawn_position: Position,
    scene: &SceneInfo,
) {
    if player.challenge_origin_scene.is_none() {
        player.challenge_origin_scene = Some(player.scene.clone());
        player.challenge_origin_position = Some(player.position.clone());
        player.challenge_origin_lineups = Some(player.lineups.clone());
        player.challenge_origin_battle_config = Some(player.battle_config.clone());
    }

    player.lineups = lineup.clone();
    player.position = spawn_position;
    player.scene = Scene {
        entry_id: scene.entry_id,
        plane_id: scene.plane_id,
        floor_id: scene.floor_id,
    };
    configure_challenge_battle(player, node, lineup, second_lineup);
}

fn challenge_start_lineups(
    req: &StartChallengeCsReq,
    fallback: &BTreeMap<u32, u32>,
) -> (BTreeMap<u32, u32>, BTreeMap<u32, u32>) {
    let first = challenge_lineup(&req.avatar_lineup_first, &req.first_lineup, fallback);
    let second = challenge_lineup(&req.avatar_lineup_second, &req.second_lineup, &first);
    (first, second)
}

pub async fn on_start_challenge_cs_req(
    session: &mut PlayerSession,
    req: &StartChallengeCsReq,
    res: &mut StartChallengeScRsp,
) {
    let Some(node) = resolve_endgame_node(req.challenge_id, 1) else {
        res.retcode = 2801;
        return;
    };
    let Some(player) = session.json_data.get() else {
        res.retcode = 2801;
        return;
    };
    if player.challenge_origin_scene.is_some() {
        res.retcode = 2803;
        return;
    }

    let (first_lineup, second_lineup) = challenge_start_lineups(req, &player.lineups);
    if first_lineup.is_empty() {
        res.retcode = 2805;
        return;
    }
    tracing::info!(
        "Starting endgame challenge {} with node lineups first={:?} second={:?}",
        req.challenge_id,
        first_lineup,
        second_lineup
    );

    let (mut scene, spawn_position) =
        match load_challenge_scene(session, &node, &first_lineup).await {
            Ok(scene) => scene,
            Err(error) => {
                tracing::warn!("Unable to load challenge {}: {error:#}", req.challenge_id);
                res.retcode = 2801;
                return;
            }
        };

    if let Some(player) = session.json_data.get_mut() {
        enter_challenge_battle(
            player,
            &node,
            &first_lineup,
            &second_lineup,
            spawn_position,
            &scene,
        );
        player.save_persistent().await;
    }

    scene.game_mode_type = 4;
    res.retcode = 0;
    res.scene = Some(scene);
    res.cur_challenge = Some(challenge_cur_info(&node));
    res.lineup_list.push(challenge_lineup_info(
        &first_lineup,
        res.scene
            .as_ref()
            .map(|scene| scene.plane_id)
            .unwrap_or_default(),
        1,
    ));
    res.lineup_list.push(challenge_lineup_info(
        &second_lineup,
        res.scene
            .as_ref()
            .map(|scene| scene.plane_id)
            .unwrap_or_default(),
        2,
    ));
}

pub async fn on_start_challenge_tierce_cs_req(
    session: &mut PlayerSession,
    req: &StartChallengeTierceCsReq,
    res: &mut StartChallengeTierceScRsp,
) {
    let Some(node) = resolve_endgame_tierce_node(req.challenge_id, req.stage_index) else {
        res.retcode = 2801;
        return;
    };
    let stage_index = req.stage_index as usize;
    if node.stage.monster_list.is_empty()
        || node.stage.monster_list.iter().any(|wave| wave.is_empty())
    {
        tracing::warn!(
            "Tierce challenge {} resolved stage_index={} to stage {}, but its monster waves are empty",
            req.challenge_id,
            req.stage_index,
            node.stage.stage_id,
        );
        res.retcode = 2801;
        return;
    }
    tracing::info!(
        "Tierce challenge {} starting stage_index={} entry_id={} group_id={} stage_id={} monsters={:?}",
        req.challenge_id,
        req.stage_index,
        node.entry_id,
        node.group_id,
        node.stage.stage_id,
        node.stage.monster_list
    );
    let Some(player) = session.json_data.get() else {
        res.retcode = 2801;
        return;
    };
    if player.challenge_origin_scene.is_some()
        && player.battle_config.challenge_id != Some(req.challenge_id)
    {
        res.retcode = 2803;
        return;
    }

    let fallback = player.lineups.clone();
    let saved_tierce_lineups = player.tierce_lineups.get(&req.challenge_id).cloned();
    let tierce_lineups = challenge_tierce_lineups(
        &req.lineup_tierce_list,
        saved_tierce_lineups.as_deref(),
        &fallback,
    );
    // stage_index selects the room/team, while wave_index selects the monster
    // data. They are not interchangeable when a room has no dedicated wave.
    let lineup = if tierce_lineups.is_empty() {
        fallback
    } else {
        tierce_lineups
            .get(stage_index)
            .filter(|lineup| !lineup.is_empty())
            .cloned()
            .unwrap_or_default()
    };
    if lineup.is_empty() {
        tracing::warn!(
            "Tierce challenge {} has no lineup for stage_index={} (received {} lineups)",
            req.challenge_id,
            req.stage_index,
            tierce_lineups.len()
        );
        res.retcode = 2805;
        return;
    }
    tracing::info!(
        "Tierce challenge {} selected lineup for stage_index={}: {:?}",
        req.challenge_id,
        req.stage_index,
        lineup
    );

    let (mut scene, spawn_position) =
        match load_tierce_challenge_scene(session, &node, &lineup).await {
            Ok(scene) => scene,
            Err(error) => {
                tracing::warn!(
                    "Unable to load Tierce challenge {}: {error:#}",
                    req.challenge_id
                );
                res.retcode = 2801;
                return;
            }
        };

    if let Some(player) = session.json_data.get_mut() {
        if player.challenge_origin_scene.is_none() {
            player.challenge_origin_scene = Some(player.scene.clone());
            player.challenge_origin_position = Some(player.position.clone());
            player.challenge_origin_lineups = Some(player.lineups.clone());
            player.challenge_origin_battle_config = Some(player.battle_config.clone());
        }
        player.lineups = lineup.clone();
        player.position = spawn_position;
        player.scene = Scene {
            entry_id: scene.entry_id,
            plane_id: scene.plane_id,
            floor_id: scene.floor_id,
        };

        let buff_id = req
            .lineup_tierce_list
            .get(stage_index)
            .or_else(|| req.lineup_tierce_list.first())
            .map(|lineup| lineup.buff_id)
            .or_else(|| {
                saved_tierce_lineups
                    .as_ref()
                    .and_then(|lineups| lineups.get(stage_index).or_else(|| lineups.first()))
                    .map(|lineup| lineup.buff_id)
            })
            .unwrap_or_default();
        configure_tierce_battle(
            &mut player.battle_config,
            &node,
            req.stage_index,
            &lineup,
            buff_id,
        );
        player.save_persistent().await;
    }

    scene.game_mode_type = 4;
    res.retcode = 0;
    res.scene = Some(scene.clone());
    res.cur_tierce_challenge = Some(CurTierceChallenge {
        mpkmikbfehg: req.mpkmikbfehg,
        challenge_id: req.challenge_id,
        stage_index: req.stage_index,
        iihfedlhopi: None,
        lineup_list: vec![challenge_lineup_info(&lineup, scene.plane_id, 1)],
    });
}

pub async fn on_enter_challenge_next_phase_cs_req(
    session: &mut PlayerSession,
    _req: &EnterChallengeNextPhaseCsReq,
    res: &mut EnterChallengeNextPhaseScRsp,
) {
    let (challenge_id, current_node) = {
        let Some(player) = session.json_data.get() else {
            res.retcode = 2806;
            return;
        };
        let Some(challenge_id) = player.battle_config.challenge_id else {
            res.retcode = 2806;
            return;
        };
        (
            challenge_id,
            player.battle_config.challenge_node.unwrap_or(1),
        )
    };
    let next_tierce_stage = current_node.saturating_add(1);
    if let Some(node) = resolve_endgame_tierce_node(challenge_id, next_tierce_stage) {
        let Some(player) = session.json_data.get() else {
            res.retcode = 2806;
            return;
        };
        let saved_lineups = player.tierce_lineups.get(&challenge_id).cloned();
        let fallback = player.lineups.clone();
        let tierce_lineups = challenge_tierce_lineups(&[], saved_lineups.as_deref(), &fallback);
        let lineup = tierce_lineups
            .get(next_tierce_stage as usize)
            .filter(|lineup| !lineup.is_empty())
            .cloned()
            .unwrap_or_else(|| fallback.clone());
        if lineup.is_empty() {
            res.retcode = 2805;
            return;
        }
        let buff_id = saved_lineups
            .as_ref()
            .and_then(|lineups| lineups.get(next_tierce_stage as usize))
            .map(|lineup| lineup.buff_id)
            .unwrap_or_default();
        let (mut scene, spawn_position) = match load_tierce_challenge_scene(session, &node, &lineup)
            .await
        {
            Ok(scene) => scene,
            Err(error) => {
                tracing::warn!(
                    "Unable to load Tierce challenge {challenge_id} stage_index={next_tierce_stage}: {error:#}"
                );
                res.retcode = 2801;
                return;
            }
        };

        if let Some(player) = session.json_data.get_mut() {
            player.lineups = lineup.clone();
            player.position = spawn_position;
            player.scene = Scene {
                entry_id: scene.entry_id,
                plane_id: scene.plane_id,
                floor_id: scene.floor_id,
            };
            configure_tierce_battle(
                &mut player.battle_config,
                &node,
                next_tierce_stage,
                &lineup,
                buff_id,
            );
            player.save_persistent().await;
        } else {
            res.retcode = 2806;
            return;
        }

        tracing::info!(
            "Tierce challenge {challenge_id} advancing to stage_index={next_tierce_stage}"
        );
        scene.game_mode_type = 4;
        res.retcode = 0;
        res.scene = Some(scene);
        return;
    }

    let Some(player) = session.json_data.get() else {
        res.retcode = 2806;
        return;
    };
    let Some(node) = resolve_endgame_node(challenge_id, 2) else {
        res.retcode = 2801;
        return;
    };
    let lineup = player
        .battle_config
        .challenge_second_lineup
        .clone()
        .unwrap_or_else(|| player.lineups.clone());

    let (mut scene, spawn_position) = match load_challenge_scene(session, &node, &lineup).await {
        Ok(scene) => scene,
        Err(error) => {
            tracing::warn!("Unable to load challenge {challenge_id} node 2: {error:#}");
            res.retcode = 2801;
            return;
        }
    };

    if let Some(player) = session.json_data.get_mut() {
        let second_lineup = player
            .battle_config
            .challenge_second_lineup
            .clone()
            .unwrap_or_else(|| lineup.clone());
        configure_challenge_battle(player, &node, &lineup, &second_lineup);
        player.lineups = lineup;
        player.position = spawn_position;
        player.scene = Scene {
            entry_id: scene.entry_id,
            plane_id: scene.plane_id,
            floor_id: scene.floor_id,
        };
        player.save_persistent().await;
    }

    scene.game_mode_type = 4;
    res.retcode = 0;
    res.scene = Some(scene);
}

pub async fn on_leave_challenge_cs_req(
    session: &mut PlayerSession,
    _req: &LeaveChallengeCsReq,
    res: &mut LeaveChallengeScRsp,
) {
    let Some(player) = session.json_data.get_mut() else {
        res.retcode = 2806;
        return;
    };
    let (Some(origin_scene), Some(origin_position), Some(origin_lineups), Some(origin_battle)) = (
        player.challenge_origin_scene.clone(),
        player.challenge_origin_position.clone(),
        player.challenge_origin_lineups.clone(),
        player.challenge_origin_battle_config.clone(),
    ) else {
        res.retcode = 2806;
        return;
    };

    player.scene = origin_scene.clone();
    player.position = origin_position;
    player.lineups = origin_lineups.clone();
    player.battle_config = origin_battle;
    player.challenge_origin_scene = None;
    player.challenge_origin_position = None;
    player.challenge_origin_lineups = None;
    player.challenge_origin_battle_config = None;
    player.save_persistent().await;

    let scene = match super::scene::load_scene(session, origin_scene.entry_id, false, None).await {
        Ok(scene) => scene,
        Err(error) => {
            tracing::warn!("Unable to restore scene after challenge: {error:#}");
            res.retcode = 2801;
            return;
        }
    };
    let lineup = AvatarJson::to_lineup_info(&origin_lineups);
    if let Err(error) = session
        .send(EnterSceneByServerScNotify {
            lineup: Some(lineup),
            scene: Some(scene),
            ..Default::default()
        })
        .await
    {
        tracing::warn!("Unable to send restored scene after challenge: {error:#}");
        res.retcode = 2801;
        return;
    }
    res.retcode = 0;
}

pub async fn on_leave_challenge_tierce_cs_req(
    session: &mut PlayerSession,
    _req: &LeaveChallengeTierceCsReq,
    res: &mut LeaveChallengeTierceScRsp,
) {
    let mut legacy_res = LeaveChallengeScRsp::default();
    on_leave_challenge_cs_req(session, &LeaveChallengeCsReq {}, &mut legacy_res).await;
    res.retcode = legacy_res.retcode;
}

pub async fn on_start_cocoon_stage_cs_req(
    session: &mut PlayerSession,
    req: &StartCocoonStageCsReq,
    res: &mut StartCocoonStageScRsp,
) {
    let attempts = cocoon_attempt_count(req.heccobfbjfi, req.wave);
    res.prop_entity_id = req.prop_entity_id;
    res.cocoon_id = req.cocoon_id;
    res.wave = req.wave;
    res.challenge_cnt = attempts;
    let Some(stages) = resolve_cocoon_stages(req.cocoon_id, req.world_level, attempts) else {
        tracing::error!(
            "Unable to resolve Cocoon battle stages (cocoon_id={}, world_level={}, attempts={})",
            req.cocoon_id,
            req.world_level,
            attempts
        );
        res.retcode = Retcode::RetBattleStageNotMatch as u32;
        return;
    };
    let Some(player) = session.json_data.get() else {
        res.retcode = Retcode::RetPlayerDataError as u32;
        return;
    };
    let Some(config) = cocoon_battle_config(&player.battle_config, &stages) else {
        tracing::error!(
            "Cocoon stage {} has no configured monster waves",
            stages[0].stage_id
        );
        res.retcode = Retcode::RetBattleStageNotMatch as u32;
        return;
    };
    let mut battle_info = create_battle_info_with_config(session, config).await;
    battle_info.world_level = req.world_level;

    res.battle_info = Some(battle_info);
}

pub async fn on_quick_start_cocoon_stage_cs_req(
    session: &mut PlayerSession,
    req: &QuickStartCocoonStageCsReq,
    res: &mut QuickStartCocoonStageScRsp,
) {
    let attempts = cocoon_attempt_count(req.heccobfbjfi, req.wave);
    res.cocoon_id = req.cocoon_id;
    res.wave = req.wave;
    let Some(stages) = resolve_cocoon_stages(req.cocoon_id, req.world_level, attempts) else {
        tracing::error!(
            "Unable to resolve quick Cocoon battle stages (cocoon_id={}, world_level={}, attempts={})",
            req.cocoon_id,
            req.world_level,
            attempts
        );
        res.retcode = Retcode::RetBattleStageNotMatch as u32;
        return;
    };
    let Some(player) = session.json_data.get() else {
        res.retcode = Retcode::RetPlayerDataError as u32;
        return;
    };
    let Some(config) = cocoon_battle_config(&player.battle_config, &stages) else {
        tracing::error!(
            "Quick Cocoon request has no configured monster waves (cocoon_id={}, attempts={})",
            req.cocoon_id,
            attempts
        );
        res.retcode = Retcode::RetBattleStageNotMatch as u32;
        return;
    };
    let mut battle_info = create_battle_info_with_config(session, config).await;

    battle_info.world_level = req.world_level;
    res.battle_info = Some(battle_info);
}

pub async fn on_scene_enter_stage_cs_req(
    session: &mut PlayerSession,
    req: &SceneEnterStageCsReq,
    res: &mut SceneEnterStageScRsp,
) {
    let peak_stage = session.json_data.get().and_then(|player| {
        peak_stage_for_event(req.event_id)
            .map(|(stage, is_hard)| (stage, req.event_id, is_hard))
            .or_else(|| {
                let stage = AA_CHALLENGE_CONFIG.get(&player.active_peak_id)?;
                let event_id = peak_event_id(stage)?;
                let (_, is_hard) = peak_stage_for_event(event_id)?;
                Some((stage, event_id, is_hard))
            })
    });
    if let Some((stage, event_id, is_hard)) = peak_stage {
        let Some(player) = session.json_data.get_mut() else {
            res.retcode = Retcode::RetPlayerDataError as u32;
            return;
        };
        let fallback = player.lineups.clone();
        let saved_lineup = player
            .peak_lineups
            .get(&stage.id)
            .cloned()
            .unwrap_or_default();
        let lineup = if player.active_peak_id == stage.id
            && player.battle_config.battle_type == BattleType::AS
        {
            player
                .battle_config
                .custom_battle_lineup
                .clone()
                .unwrap_or_else(|| challenge_lineup(&[], &saved_lineup, &fallback))
        } else {
            challenge_lineup(&[], &saved_lineup, &fallback)
        };
        let selected_boss_buff_id = if is_hard
            && player.active_peak_id == stage.id
            && player.battle_config.battle_type == BattleType::AS
        {
            player
                .battle_config
                .blessings
                .first()
                .map(|buff| buff.id)
                .unwrap_or_default()
        } else {
            0
        };
        let Some(config) = peak_battle_config(
            &player.battle_config,
            stage,
            event_id,
            is_hard,
            &lineup,
            selected_boss_buff_id,
        ) else {
            tracing::error!(
                "Unable to resolve AS battle config for peak_id={} event_id={event_id}",
                stage.id
            );
            res.retcode = Retcode::RetBattleStageNotMatch as u32;
            return;
        };
        player.active_peak_id = stage.id;
        player.battle_config = config;
        player.save_persistent().await;
        tracing::info!(
            "Starting AS scene stage peak_id={} event_id={event_id} stage_id={}",
            stage.id,
            player.battle_config.stage_id
        );
        res.battle_info = Some(create_battle_info(session, 0, 0).await);
        return;
    }

    if session
        .json_data
        .get()
        .is_some_and(|player| player.active_peak_id != 0)
    {
        tracing::error!(
            "Unable to resolve AS scene stage for event_id={}",
            req.event_id
        );
        res.retcode = Retcode::RetBattleStageNotMatch as u32;
        return;
    }

    let battle_info = create_battle_info(session, 0, 0).await;

    res.battle_info = Some(battle_info);
}

fn aa_peak_group(
    group_id: u32,
    hard_mode: bool,
    peak_lineups: &BTreeMap<u32, Vec<u32>>,
) -> ChallengePeakGroup {
    let mut stages = AA_CHALLENGE_CONFIG
        .values()
        .filter(|stage| stage.group_id == group_id)
        .collect::<Vec<_>>();
    stages.sort_unstable_by_key(|stage| stage.id);

    let mut obtained_stars = 0;
    let mut count_of_peaks = 0;
    let mut taken_star_rewards = Vec::new();
    let mut peaks = Vec::new();
    let mut boss = None;

    for stage in stages {
        if stage.is_boss {
            boss = Some(ChallengePeakBoss {
                bfbhckejdig: stage
                    .hard_target_id
                    .checked_add(0)
                    .filter(|target| *target != 0)
                    .map(|_| 1)
                    .unwrap_or_default(),
                finished_target_list: vec![stage.hard_target_id],
                hard_mode: Some(ChallengePeakBossClearance {
                    has_passed: false,
                    buff_id: stage.hard_buff_ids.last().copied().unwrap_or_default(),
                    ..Default::default()
                }),
                easy_mode: Some(ChallengePeakBossClearance::default()),
                hard_mode_has_passed: false,
            });
            continue;
        }

        obtained_stars += stage.target_ids.len() as u32;
        count_of_peaks += 1;
        let stage_number = taken_star_rewards.len() as u32;
        taken_star_rewards.extend(
            stage
                .target_ids
                .iter()
                .enumerate()
                .map(|(index, _)| stage_number + index as u32 + 1),
        );
        peaks.push(ChallengePeak {
            peak_id: stage.id,
            peak_avatar_id_list: peak_lineups.get(&stage.id).cloned().unwrap_or_default(),
            has_passed: true,
            finished_target_list: stage.target_ids.clone(),
            ..Default::default()
        });
    }

    ChallengePeakGroup {
        taken_star_rewards,
        peak_group_id: group_id,
        obtained_stars,
        disable_hard_mode: !hard_mode,
        peaks,
        peak_boss: boss,
        count_of_peaks,
        ..Default::default()
    }
}

pub async fn on_get_challenge_peak_data_cs_req(
    session: &mut PlayerSession,
    _req: &GetChallengePeakDataCsReq,
    res: &mut GetChallengePeakDataScRsp,
) {
    let mut groups = BTreeSet::new();
    for stage in AA_CHALLENGE_CONFIG.values() {
        if stage.group_id != 0 {
            groups.insert(stage.group_id);
        }
    }
    if groups.is_empty() {
        res.retcode = 2801;
        return;
    }

    let peak_lineups = session
        .json_data
        .get()
        .map(|player| player.peak_lineups.clone())
        .unwrap_or_default();
    let peak_hard_modes = session
        .json_data
        .get()
        .map(|player| player.peak_hard_modes.clone())
        .unwrap_or_default();
    res.retcode = 0;
    res.current_peak_group_id = groups.iter().next().copied().unwrap_or_default();
    res.challenge_peak_groups = groups
        .into_iter()
        .map(|group_id| {
            aa_peak_group(
                group_id,
                peak_hard_modes.get(&group_id).copied().unwrap_or_default(),
                &peak_lineups,
            )
        })
        .collect();
}

pub async fn on_set_challenge_peak_mob_lineup_avatar_cs_req(
    session: &mut PlayerSession,
    req: &SetChallengePeakMobLineupAvatarCsReq,
    res: &mut SetChallengePeakMobLineupAvatarScRsp,
) {
    let valid_stage_ids = AA_CHALLENGE_CONFIG
        .values()
        .filter(|stage| stage.group_id == req.peak_group_id)
        .map(|stage| stage.id)
        .collect::<BTreeSet<_>>();
    if valid_stage_ids.is_empty() {
        res.retcode = 2801;
        return;
    }

    let Some(player) = session.json_data.get_mut() else {
        res.retcode = 2801;
        return;
    };
    for lineup in &req.lineup_list {
        if valid_stage_ids.contains(&lineup.peak_id) {
            player
                .peak_lineups
                .insert(lineup.peak_id, lineup.peak_avatar_id_list.clone());
        }
    }
    player.save_persistent().await;
    res.retcode = 0;
}

pub async fn on_set_challenge_peak_boss_hard_mode_cs_req(
    session: &mut PlayerSession,
    req: &SetChallengePeakBossHardModeCsReq,
    res: &mut SetChallengePeakBossHardModeScRsp,
) {
    if let Some(player) = session.json_data.get_mut() {
        player
            .peak_hard_modes
            .insert(req.peak_group_id, req.is_hard_mode);
        player.save_persistent().await;
    }
    res.retcode = 0;
    res.peak_group_id = req.peak_group_id;
    res.is_hard_mode = req.is_hard_mode;
}

pub async fn on_get_cur_challenge_peak_cs_req(
    session: &mut PlayerSession,
    _req: &GetCurChallengePeakCsReq,
    res: &mut GetCurChallengePeakScRsp,
) {
    let player = session.json_data.get();
    res.retcode = 0;
    res.peak_id = player
        .map(|player| player.active_peak_id)
        .unwrap_or_default();
}

pub async fn on_start_challenge_peak_cs_req(
    session: &mut PlayerSession,
    req: &StartChallengePeakCsReq,
    res: &mut StartChallengePeakScRsp,
) {
    let Some(stage) = AA_CHALLENGE_CONFIG.get(&req.peak_id) else {
        res.retcode = 2801;
        return;
    };
    if stage.event_id == 0 && stage.hard_event_id == 0 {
        res.retcode = 2801;
        return;
    }
    let preferred_event_id = if req.boss_buff_id != 0 && stage.hard_event_id != 0 {
        Some(stage.hard_event_id)
    } else {
        peak_event_id(stage)
    };
    let Some(event_id) = preferred_event_id else {
        res.retcode = 2801;
        return;
    };
    let Some((_, is_hard)) = peak_stage_for_event(event_id) else {
        res.retcode = 2801;
        return;
    };

    if session
        .json_data
        .get()
        .is_some_and(|player| player.challenge_origin_scene.is_some())
    {
        let mut leave_res = LeaveChallengeScRsp::default();
        on_leave_challenge_cs_req(session, &LeaveChallengeCsReq {}, &mut leave_res).await;
        if leave_res.retcode != 0 {
            res.retcode = leave_res.retcode;
            return;
        }
    }

    let Some(player) = session.json_data.get_mut() else {
        res.retcode = Retcode::RetPlayerDataError as u32;
        return;
    };
    let lineup_ids = if req.peak_avatar_id_list.is_empty() {
        player
            .peak_lineups
            .get(&req.peak_id)
            .cloned()
            .unwrap_or_default()
    } else {
        req.peak_avatar_id_list.clone()
    };
    let lineup = challenge_lineup(&[], &lineup_ids, &player.lineups);
    let Some(config) = peak_battle_config(
        &player.battle_config,
        stage,
        event_id,
        is_hard,
        &lineup,
        req.boss_buff_id,
    ) else {
        tracing::error!(
            "Unable to resolve AS battle config for peak_id={} event_id={event_id}",
            req.peak_id
        );
        res.retcode = Retcode::RetBattleStageNotMatch as u32;
        return;
    };
    player.active_peak_id = req.peak_id;
    player.battle_config = config;
    player.save_persistent().await;
    tracing::info!(
        "Selected AS peak_id={} event_id={event_id} stage_id={}",
        req.peak_id,
        player.battle_config.stage_id
    );
    res.retcode = 0;
}

pub async fn on_leave_challenge_peak_cs_req(
    session: &mut PlayerSession,
    _req: &LeaveChallengePeakCsReq,
    res: &mut LeaveChallengePeakScRsp,
) {
    if let Some(player) = session.json_data.get_mut() {
        player.active_peak_id = 0;
        player.save_persistent().await;
    }
    res.retcode = 0;
}

pub async fn on_re_start_challenge_peak_cs_req(
    _session: &mut PlayerSession,
    _req: &ReStartChallengePeakCsReq,
    res: &mut ReStartChallengePeakScRsp,
) {
    res.retcode = 0;
}

pub async fn on_confirm_challenge_peak_settle_cs_req(
    _session: &mut PlayerSession,
    req: &ConfirmChallengePeakSettleCsReq,
    res: &mut ConfirmChallengePeakSettleScRsp,
) {
    res.peak_id = req.peak_id;
    res.iobcimipeom = req.iobcimipeom;
    res.retcode = 0;
}

pub async fn on_take_challenge_peak_reward_cs_req(
    _session: &mut PlayerSession,
    req: &TakeChallengePeakRewardCsReq,
    res: &mut TakeChallengePeakRewardScRsp,
) {
    res.peak_group_id = req.peak_group_id;
    res.retcode = 0;
}

pub async fn on_grid_fight_get_data_cs_req(
    session: &mut PlayerSession,
    _req: &GridFightGetDataCsReq,
    res: &mut GridFightGetDataScRsp,
) {
    res.retcode = match CURRENCY_WARS_CATALOG.as_ref() {
        Ok(_) => 0,
        Err(error) => {
            tracing::error!("Unable to load Currency Wars catalog: {error:#}");
            2801
        }
    };
    if res.retcode == 0
        && let Some(player) = session.json_data.get()
        && player.currency_wars_active
    {
        res.dhfoflfclah = Some(Mpimaemcefh {
            ljngpckpjlf: player.currency_wars_unique_id,
            mpjplkkjnge: player.currency_wars_unique_id,
            unique_id: player.currency_wars_unique_id,
            division_id: player.currency_wars_division_id,
            is_overlock: player.currency_wars_is_overlock,
        });
    }
}

pub async fn on_grid_fight_start_game_play_cs_req(
    session: &mut PlayerSession,
    req: &GridFightStartGamePlayCsReq,
    res: &mut GridFightStartGamePlayScRsp,
) {
    let catalog = match CURRENCY_WARS_CATALOG.as_ref() {
        Ok(catalog) => catalog,
        Err(error) => {
            tracing::error!("Unable to load Currency Wars catalog: {error:#}");
            res.retcode = 2801;
            return;
        }
    };
    if !catalog
        .divisions
        .iter()
        .any(|division| division.id == req.division_id)
    {
        res.retcode = 2801;
        return;
    }
    let Some(player) = session.json_data.get_mut() else {
        res.retcode = 2801;
        return;
    };
    if player.currency_wars_active {
        res.retcode = 2801;
        return;
    }
    player.currency_wars_active = true;
    player.currency_wars_division_id = req.division_id;
    player.currency_wars_is_overlock = req.is_overlock;
    player.currency_wars_unique_id = player.currency_wars_unique_id.wrapping_add(1).max(1);
    player.save_persistent().await;

    let run = Mpimaemcefh {
        ljngpckpjlf: player.currency_wars_unique_id,
        mpjplkkjnge: player.currency_wars_unique_id,
        unique_id: player.currency_wars_unique_id,
        division_id: req.division_id,
        is_overlock: req.is_overlock,
    };
    res.dhfoflfclah = Some(run);
    res.retcode = 0;
}

pub async fn on_grid_fight_quit_leave_game_play_cs_req(
    session: &mut PlayerSession,
    _req: &GridFightQuitLeaveGamePlayCsReq,
    res: &mut GridFightQuitLeaveGamePlayScRsp,
) {
    if let Some(player) = session.json_data.get_mut() {
        player.currency_wars_active = false;
        player.save_persistent().await;
    }
    res.retcode = 0;
}

pub async fn on_grid_fight_finish_tutorial_cs_req(
    _session: &mut PlayerSession,
    _req: &GridFightFinishTutorialCsReq,
    res: &mut GridFightFinishTutorialScRsp,
) {
    res.retcode = 0;
}

pub async fn on_grid_fight_enter_battle_stage_cs_req(
    session: &mut PlayerSession,
    _req: &GridFightEnterBattleStageCsReq,
    res: &mut GridFightEnterBattleStageScRsp,
) {
    let battle_info = create_battle_info(session, 0, 0).await;
    res.battle_info = Some(battle_info);
    res.retcode = 0;
}

pub async fn on_grid_fight_quit_settle_cs_req(
    session: &mut PlayerSession,
    _req: &GridFightQuitSettleCsReq,
    res: &mut GridFightQuitSettleScRsp,
) {
    if let Some(player) = session.json_data.get_mut() {
        player.currency_wars_active = false;
        player.save_persistent().await;
    }
    res.retcode = 0;
}

fn empty_cur_battle_info_response() -> GetCurBattleInfoScRsp {
    GetCurBattleInfoScRsp {
        battle_info: Some(SceneBattleInfo::default()),
        ..Default::default()
    }
}

pub async fn on_get_cur_battle_info_cs_req(
    _session: &mut PlayerSession,
    _req: &GetCurBattleInfoCsReq,
    res: &mut GetCurBattleInfoScRsp,
) {
    *res = empty_cur_battle_info_response();
}

pub async fn on_pve_battle_result_cs_req(
    session: &mut PlayerSession,
    req: &PveBattleResultCsReq,
    res: &mut PveBattleResultScRsp,
) {
    res.end_status = req.end_status;
    res.battle_id = req.battle_id;
    res.stage_id = req.stage_id;

    let Some(player) = session.json_data.get_mut() else {
        return;
    };

    // Restore after wins, losses, or retreats. Retain the snapshot to allow
    // another fight with the still-spawned scene entity later.
    if player.spawned_battle_active {
        if let Some(original_config) = player.spawned_battle_config.clone() {
            player.battle_config = original_config;
        }
        player.spawned_battle_active = false;
        tracing::info!("Restored battle config after scene monster encounter");
    }

    if req.end_status != BattleEndStatus::BattleEndWin as i32 {
        return;
    }
    let battle_config = &player.battle_config;
    let (Some(mode_id), Some(challenge_id)) = (
        battle_config.battle_type.endgame_key(),
        battle_config.challenge_id,
    ) else {
        return;
    };
    if req.stage_id != battle_config.stage_id {
        return;
    }
    if challenge_has_next_phase(challenge_id, battle_config.challenge_node.unwrap_or(1)) {
        return;
    }

    let group_id = battle_config.challenge_group_id.unwrap_or_default();
    let progress = player
        .challenge_progress
        .entry(mode_id)
        .or_default()
        .entry(challenge_id)
        .or_default();
    progress.stage_id = req.stage_id;
    progress.star = progress.star.max(7);
    if group_id != 0 {
        progress.group_id = group_id;
    }
    player.save_persistent().await;
}

pub async fn on_get_challenge_cs_req(
    session: &mut PlayerSession,
    _req: &GetChallengeCsReq,
    res: &mut GetChallengeScRsp,
) {
    let Some(player) = session.json_data.get() else {
        return;
    };

    // Return only the active cycle's stages. Historical cycles were all being
    // marked complete, and max_level_list was repeated once per stage; that
    // malformed response can leave the endgame page showing empty nodes.
    let mut latest_group_by_mode = BTreeMap::new();
    for challenge in ENDGAME_CHALLENGE_CONFIG.values() {
        let mode_id = challenge_mode(challenge.id)
            .endgame_key()
            .unwrap_or_default();
        latest_group_by_mode
            .entry(mode_id)
            .and_modify(|group_id: &mut u32| *group_id = (*group_id).max(challenge.group_id))
            .or_insert(challenge.group_id);
    }

    let mut active_challenges = ENDGAME_CHALLENGE_CONFIG
        .values()
        .filter(|challenge| {
            let mode_id = challenge_mode(challenge.id)
                .endgame_key()
                .unwrap_or_default();
            latest_group_by_mode.get(&mode_id) == Some(&challenge.group_id)
        })
        .collect::<Vec<_>>();
    active_challenges.sort_unstable_by_key(|challenge| challenge.id);

    // Newer endgame floors are represented by ChallengeMazeTierceConfig and
    // extend a legacy floor via PreChallengeMazeID. Include only the Tierce
    // records whose parent belongs to the active cycle for that mode.
    let active_legacy_ids = active_challenges
        .iter()
        .map(|challenge| challenge.id)
        .collect::<BTreeSet<_>>();

    for challenge in active_challenges {
        let mode_id = challenge_mode(challenge.id)
            .endgame_key()
            .unwrap_or_default();
        let progress = player
            .challenge_progress
            .get(&mode_id)
            .and_then(|records| records.get(&challenge.id));
        let (score_id, score_two) = if mode_id == 2 {
            (40_000, 40_000)
        } else {
            (0, 0)
        };
        res.challenge_list.push(Challenge {
            challenge_id: challenge.id,
            star: progress.map(|progress| progress.star).unwrap_or_default(),
            score_id,
            score_two,
            ..Default::default()
        });
    }

    let mut active_tierce_challenges = common::resources::ENDGAME_TIERCE_CHALLENGE_CONFIG
        .values()
        .filter(|challenge| active_legacy_ids.contains(&challenge.pre_challenge_maze_id))
        .collect::<Vec<_>>();
    active_tierce_challenges.sort_unstable_by_key(|challenge| challenge.id);
    for challenge in active_tierce_challenges {
        let mode_id = challenge_mode(challenge.id)
            .endgame_key()
            .unwrap_or_default();
        let progress = player
            .challenge_progress
            .get(&mode_id)
            .and_then(|records| records.get(&challenge.id));
        let (score_id, score_two) = if mode_id == 2 {
            (40_000, 40_000)
        } else {
            (0, 0)
        };
        res.challenge_list.push(Challenge {
            challenge_id: challenge.id,
            star: progress.map(|progress| progress.star).unwrap_or_default(),
            score_id,
            score_two,
            ..Default::default()
        });
    }

    // Memory of Chaos is gated by the 15 Last Vestiges of Towering Citadel
    // stages. The client derives that gate from these legacy challenge records.
    // Expose those prerequisite clears explicitly so the newer modes are usable
    // on fresh server profiles that do not have legacy challenge history.
    for challenge_id in 1..=15 {
        if ENDGAME_CHALLENGE_CONFIG.contains_key(&challenge_id) {
            res.challenge_list.push(Challenge {
                challenge_id,
                star: 7,
                taken_reward: 42,
                ..Default::default()
            });
        }
    }

    let mut challenge_group_ids = latest_group_by_mode
        .values()
        .copied()
        .collect::<BTreeSet<_>>();
    challenge_group_ids.insert(100);
    res.challenge_group_list = challenge_group_ids
        .into_iter()
        .map(|group_id| ChallengeGroup {
            group_id,
            ..Default::default()
        })
        .collect();

    append_challenge_max_levels(res);
}

fn append_challenge_max_levels(res: &mut GetChallengeScRsp) {
    for (level, reward_display_type) in [(15, 1), (6, 2), (12, 3), (4, 4), (4, 5), (6, 6)] {
        for unlocked in [true, false] {
            res.max_level_list.push(ChallengeHistoryMaxLevel {
                level,
                reward_display_type,
                hnhcfjjnjce: unlocked,
                ..Default::default()
            });
        }
    }

    for (level, start, end) in [
        (15, 101_001, 101_015),
        (6, 101_016, 101_021),
        (12, 101_201, 101_212),
        (4, 101_401, 101_404),
    ] {
        for reward_display_type in start..=end {
            res.max_level_list.push(ChallengeHistoryMaxLevel {
                level,
                reward_display_type,
                hnhcfjjnjce: true,
                ..Default::default()
            });
        }
    }
    for reward_display_type in [101_713, 101_913, 102_113] {
        res.max_level_list.push(ChallengeHistoryMaxLevel {
            level: 4,
            reward_display_type,
            hnhcfjjnjce: true,
            ..Default::default()
        });
    }
}

#[cfg(test)]
mod tests {
    use super::{
        activate_challenge_scene_monster, append_challenge_max_levels, challenge_has_next_phase,
        challenge_player_spawn_position, challenge_scene_matches_entry, challenge_start_lineups,
        challenge_tierce_lineups, cocoon_battle_config, empty_cur_battle_info_response,
        known_endgame_challenges, peak_battle_config, peak_stage_for_event, resolve_endgame_node,
        resolve_endgame_tierce_node, set_battle_monster_waves,
    };
    use common::resources::{
        AA_CHALLENGE_CONFIG, ENDGAME_CHALLENGE_CONFIG, ENDGAME_TIERCE_CHALLENGE_CONFIG,
        MAP_ENTRANCE_CONFIG, load_main_scene_config, resolve_cocoon_stages,
    };
    use common::structs::{
        BattleConfig, BattleType, Monster, Position, SavedChallengeTierceLineup,
    };
    use prost::Message;
    use proto::{
        AvatarLineup, GetChallengeScRsp, SceneBattleInfo, SceneEntityGroupInfo, SceneEntityInfo,
        SceneInfo, SceneNpcMonsterInfo, StartChallengeCsReq, StartChallengeTierceCsReq,
    };
    use std::collections::{BTreeMap, HashSet};

    #[test]
    fn decodes_tierce_teams_from_the_client_packet() {
        let payload = [
            0x60, 0xb5, 0x2d, 0x6a, 0x07, 0x22, 0x05, 0x58, 0x03, 0x60, 0xc1, 0x0c, 0x6a, 0x07,
            0x22, 0x05, 0x58, 0x03, 0x60, 0xc5, 0x09, 0x6a, 0x07, 0x22, 0x05, 0x58, 0x03, 0x60,
            0xe3, 0x0b,
        ];
        let req = StartChallengeTierceCsReq::decode(payload.as_slice()).unwrap();

        assert_eq!(req.challenge_id, 5813);
        assert_eq!(req.lineup_tierce_list.len(), 3);
        assert_eq!(
            req.lineup_tierce_list
                .iter()
                .map(|lineup| {
                    lineup
                        .tierce_avatar_id_list
                        .iter()
                        .map(|avatar| avatar.id)
                        .collect::<Vec<_>>()
                })
                .collect::<Vec<_>>(),
            [vec![1601], vec![1221], vec![1507]]
        );
    }

    #[test]
    fn tierce_start_reuses_saved_lineups_when_the_request_omits_them() {
        let saved = vec![
            SavedChallengeTierceLineup {
                avatar_ids: vec![1601, 8001],
                buff_id: 501,
            },
            SavedChallengeTierceLineup {
                avatar_ids: vec![1602],
                buff_id: 502,
            },
        ];
        let fallback = BTreeMap::from([(0, 1313)]);

        assert_eq!(
            challenge_tierce_lineups(&[], Some(&saved), &fallback),
            vec![
                BTreeMap::from([(0, 1601), (1, 8001)]),
                BTreeMap::from([(0, 1602)])
            ]
        );
        assert_eq!(saved[1].buff_id, 502);
    }

    #[test]
    fn challenge_scene_uses_the_stage_event_and_original_spawn_instance() {
        let spawn = Position {
            x: -194_474,
            y: 14_680,
            z: 10,
            rot_y: 270_000,
        };
        let mut scene = SceneInfo {
            entity_group_list: vec![
                SceneEntityGroupInfo {
                    group_id: 14,
                    entity_list: vec![SceneEntityInfo {
                        inst_id: 200_001,
                        group_id: 14,
                        entity_id: 30_001,
                        motion: Some((&spawn).into()),
                        entity: Some(proto::scene_entity_info::Entity::NpcMonster(
                            SceneNpcMonsterInfo {
                                monster_id: 1_002_040,
                                event_id: 99_999_011,
                                ..Default::default()
                            },
                        )),
                        ..Default::default()
                    }],
                    ..Default::default()
                },
                SceneEntityGroupInfo {
                    group_id: 15,
                    entity_list: vec![SceneEntityInfo {
                        entity_id: 30_002,
                        entity: Some(proto::scene_entity_info::Entity::NpcMonster(
                            SceneNpcMonsterInfo {
                                monster_id: 1_002_041,
                                ..Default::default()
                            },
                        )),
                        ..Default::default()
                    }],
                    ..Default::default()
                },
            ],
            ..Default::default()
        };

        let (monster_position, monster_entity) =
            activate_challenge_scene_monster(&mut scene, 14, 6_024_010, 30_129_121).unwrap();

        assert_eq!(monster_position.x, spawn.x);
        assert_eq!(monster_position.y, spawn.y);
        assert_eq!(monster_position.z, spawn.z);
        assert_eq!(monster_entity.inst_id, 200_001);
        assert_eq!(monster_entity.entity_id, 30_001);
        let spawn_group = scene
            .entity_group_list
            .iter()
            .find(|group| group.group_id == 14)
            .expect("challenge spawn group should remain in the scene");
        assert_eq!(spawn_group.state, 0);
        assert_eq!(spawn_group.entity_list.len(), 1);
        assert_eq!(spawn_group.entity_list[0], monster_entity);
        let Some(proto::scene_entity_info::Entity::NpcMonster(monster)) =
            monster_entity.entity.as_ref()
        else {
            panic!("challenge refresh should contain its boss trigger");
        };
        assert_eq!(monster.monster_id, 6_024_010);
        assert_eq!(monster.event_id, 30_129_121);
        assert_eq!(monster_entity.group_id, 14);
        let inactive_group = scene
            .entity_group_list
            .iter()
            .find(|group| group.group_id == 15)
            .expect("other scene monster groups should remain in the scene");
        assert_eq!(inactive_group.state, 0);
        assert!(inactive_group.entity_list.is_empty());
    }

    #[test]
    fn tierce_challenge_scene_has_a_monster_on_its_entrance_floor() {
        let node = resolve_endgame_tierce_node(5813, 0)
            .expect("Tierce challenge should resolve its first stage");
        let scene = load_main_scene_config(node.entry_id)
            .expect("Tierce challenge should load its floor from main game data");
        let group = scene
            .scenes
            .get(&node.group_id)
            .expect("Tierce challenge spawn group should exist on its entrance floor");

        assert!(
            group
                .monsters
                .iter()
                .any(|monster| monster.group_id == node.group_id && monster.inst_id != 0),
            "Tierce challenge spawn group should have a monster placement"
        );
        for (entry_id, group_ids) in [(3015003, [14, 15]), (3014802, [5, 6])] {
            let scene = load_main_scene_config(entry_id)
                .expect("MoC/PF challenge floors should load from main game data");
            assert!(group_ids.into_iter().all(|group_id| {
                scene.scenes.values().any(|group| {
                    group
                        .monsters
                        .iter()
                        .any(|monster| monster.group_id == group_id)
                })
            }));
        }
    }

    #[test]
    fn tierce_third_stage_uses_its_group_spawn_anchor() {
        let node = resolve_endgame_tierce_node(5813, 2)
            .expect("Tierce challenge should resolve its third stage");
        let scene = load_main_scene_config(node.entry_id)
            .expect("Tierce challenge should load its floor from main game data");
        let group = scene
            .scenes
            .get(&node.group_id)
            .expect("Tierce third-stage group should exist on its entrance floor");
        let anchor = group
            .anchors
            .first()
            .expect("Tierce third-stage group should have a player spawn anchor");
        let monster_position = Position {
            x: -194_475,
            y: 14_680,
            z: 10,
            rot_y: 270_000,
        };

        let spawn = challenge_player_spawn_position(Some(anchor), &monster_position);
        assert_eq!(spawn.x, -212_474);
        assert_eq!(spawn.y, 14_680);
        assert_eq!(spawn.z, -3);
        assert_eq!(spawn.rot_y, 90_000);
    }

    #[test]
    fn tierce_memory_of_chaos_advances_through_three_stages() {
        for stage_index in 0..3 {
            assert!(
                resolve_endgame_tierce_node(5813, stage_index).is_some(),
                "Tierce stage_index={stage_index} should resolve"
            );
        }
        assert!(challenge_has_next_phase(5813, 0));
        assert!(challenge_has_next_phase(5813, 1));
        assert!(!challenge_has_next_phase(5813, 2));
        assert!(challenge_has_next_phase(12, 1));
        assert!(!challenge_has_next_phase(12, 2));
    }

    #[test]
    fn challenge_fallback_only_applies_inside_its_resolved_scene() {
        assert!(challenge_scene_matches_entry(5813, 0, 3015003));
        assert!(!challenge_scene_matches_entry(5813, 0, 100000104));
    }

    #[test]
    fn peak_stage_config_replaces_an_unrelated_active_battle() {
        let stage = AA_CHALLENGE_CONFIG
            .get(&101)
            .expect("AS peak stage 101 should load from game data");
        let event_id = stage.event_id;
        let (_, is_hard) =
            peak_stage_for_event(event_id).expect("AS event should map to its peak stage");
        let lineup = BTreeMap::from([(0, 1601)]);
        let config = peak_battle_config(
            &BattleConfig::default(),
            stage,
            event_id,
            is_hard,
            &lineup,
            0,
        )
        .expect("AS stage should resolve to a battle config");

        assert_eq!(config.battle_type, BattleType::AS);
        assert_eq!(config.challenge_id, None);
        assert_eq!(config.stage_id, event_id);
        assert_eq!(config.custom_battle_lineup, Some(lineup));
        assert!(
            config
                .monsters
                .iter()
                .flatten()
                .all(|monster| monster.monster_id != 6_024_010)
        );
    }

    #[test]
    fn selected_challenge_teams_override_avatar_lineup_fallbacks() {
        let req = StartChallengeCsReq {
            first_lineup: vec![1510, 1409, 1510, 0, 1601, 1602],
            second_lineup: vec![1301, 1302],
            avatar_lineup_first: vec![AvatarLineup {
                id: 8001,
                ..Default::default()
            }],
            avatar_lineup_second: vec![AvatarLineup {
                id: 8002,
                ..Default::default()
            }],
            ..Default::default()
        };
        let fallback = BTreeMap::from([(0, 1001)]);
        let (first, second) = challenge_start_lineups(&req, &fallback);

        assert_eq!(
            first.values().copied().collect::<Vec<_>>(),
            [1510, 1409, 1601, 1602]
        );
        assert_eq!(second.values().copied().collect::<Vec<_>>(), [1301, 1302]);

        let req = StartChallengeCsReq {
            avatar_lineup_first: vec![AvatarLineup {
                id: 8001,
                ..Default::default()
            }],
            ..Default::default()
        };
        let (first, _) = challenge_start_lineups(&req, &fallback);
        assert_eq!(first.values().copied().collect::<Vec<_>>(), [8001]);
    }

    #[test]
    fn battle_info_reports_configured_monster_wave_count() {
        let mut battle_info = SceneBattleInfo::default();
        set_battle_monster_waves(
            &mut battle_info,
            &[
                vec![Monster {
                    level: 95,
                    monster_id: 6002010,
                    max_hp: 0,
                }],
                vec![Monster {
                    level: 95,
                    monster_id: 6024010,
                    max_hp: 0,
                }],
            ],
        );

        assert_eq!(battle_info.jaoiokbbmfc, 2);
        assert_eq!(battle_info.monster_wave_list.len(), 2);
        assert_eq!(
            battle_info.monster_wave_list[0].monster_list[0].monster_id,
            6002010
        );
        assert_eq!(
            battle_info.monster_wave_list[1].monster_list[0].monster_id,
            6024010
        );
    }

    #[test]
    fn get_cur_battle_info_response_has_non_null_battle_info() {
        let response = empty_cur_battle_info_response();
        let mut payload = Vec::new();
        response.encode(&mut payload).unwrap();
        let decoded = proto::GetCurBattleInfoScRsp::decode(payload.as_slice()).unwrap();

        assert_eq!(decoded.retcode, 0);
        assert!(decoded.battle_info.is_some());
    }

    #[test]
    fn cocoon_battle_uses_the_selected_stage_monsters() {
        let stages = resolve_cocoon_stages(1001, 6, 1).unwrap();
        let config = cocoon_battle_config(&BattleConfig::default(), &stages).unwrap();

        assert_eq!(config.stage_id, 1022016);
        assert_eq!(
            config.monsters[0]
                .iter()
                .map(|monster| monster.monster_id)
                .collect::<Vec<_>>(),
            vec![8_001_010, 8_001_020, 8_001_010, 8_001_020]
        );
        assert_eq!(config.monsters[0][0].level, 80);

        let repeated_stages = resolve_cocoon_stages(1001, 6, 2).unwrap();
        let repeated_config =
            cocoon_battle_config(&BattleConfig::default(), &repeated_stages).unwrap();
        assert_eq!(repeated_config.stage_id, 1022016);
        assert_eq!(repeated_config.monsters.len(), 2);
        assert_eq!(
            repeated_config.monsters[1]
                .iter()
                .map(|monster| monster.monster_id)
                .collect::<Vec<_>>(),
            vec![8_001_020, 8_001_010, 8_001_020, 8_001_020]
        );
    }

    #[test]
    fn includes_all_configured_moc_pf_and_as_rooms() {
        let challenges = known_endgame_challenges();
        let ids = challenges.iter().map(|(id, _)| *id).collect::<HashSet<_>>();

        assert_eq!(challenges.len(), 879);
        assert_eq!(ids.len(), 879);
        assert!(ids.contains(&1));
        assert!(ids.contains(&5812));
        assert!(ids.contains(&20011));
        assert!(ids.contains(&20294));
        assert!(ids.contains(&30011));
        assert!(MAP_ENTRANCE_CONFIG.contains_key(&3015003));
        assert!(MAP_ENTRANCE_CONFIG.contains_key(&3014802));

        let mut resolved_nodes = 0;
        for challenge in ENDGAME_CHALLENGE_CONFIG.values() {
            for node_id in [1, 2] {
                let Some(node) = resolve_endgame_node(challenge.id, node_id) else {
                    continue;
                };
                resolved_nodes += 1;
                assert!(!node.stage.monster_list.is_empty());
                assert!(node.stage.monster_list.iter().all(|wave| !wave.is_empty()));
            }
        }
        assert_eq!(resolved_nodes, 1748);

        assert_eq!(ENDGAME_TIERCE_CHALLENGE_CONFIG.len(), 21);
        let first_tierce_node = resolve_endgame_tierce_node(5813, 0)
            .expect("the first Tierce node should resolve from its parent challenge");
        assert_eq!(first_tierce_node.event_id, 30129121);
        assert_eq!(first_tierce_node.group_id, 14);
        assert_eq!(first_tierce_node.monster_id, 6024010);
        assert_eq!(first_tierce_node.stage.stage_id, 30129121);

        let second_tierce_node = resolve_endgame_tierce_node(5813, 1)
            .expect("the second Tierce node should resolve from its parent challenge");
        assert_eq!(second_tierce_node.event_id, 30129122);
        assert_eq!(second_tierce_node.group_id, 15);
        assert_eq!(second_tierce_node.monster_id, 5014030);

        let tierce = resolve_endgame_tierce_node(5813, 2)
            .expect("the final Tierce node should resolve from Tierce config");
        assert_eq!(tierce.challenge.pre_challenge_maze_id, 5812);
        assert_eq!(tierce.event_id, 30129123);
        assert_eq!(tierce.group_id, 15);
        assert!(!tierce.stage.monster_list.is_empty());
    }

    #[test]
    fn challenge_max_levels_advertise_all_endgame_modes() {
        let mut response = GetChallengeScRsp::default();
        append_challenge_max_levels(&mut response);

        for display_type in 1..=6 {
            assert!(
                response.max_level_list.iter().any(|entry| {
                    entry.reward_display_type == display_type && entry.hnhcfjjnjce
                })
            );
            assert!(
                response.max_level_list.iter().any(|entry| {
                    entry.reward_display_type == display_type && !entry.hnhcfjjnjce
                })
            );
        }
    }
}

pub async fn on_get_cur_challenge_cs_req(
    session: &mut PlayerSession,
    _req: &GetCurChallengeCsReq,
    res: &mut GetCurChallengeScRsp,
) {
    let Some(player) = session.json_data.get() else {
        res.retcode = 2806;
        return;
    };
    let (Some(challenge_id), Some(node_id)) = (
        player.battle_config.challenge_id,
        player.battle_config.challenge_node,
    ) else {
        return;
    };
    let Some(node) = resolve_endgame_node(challenge_id, node_id) else {
        res.retcode = 2801;
        return;
    };

    res.cur_challenge = Some(challenge_cur_info(&node));
    res.lineup_list.push(challenge_lineup_info(
        &player.lineups,
        player.scene.plane_id,
        node_id,
    ));
}

pub async fn on_scene_cast_skill_cs_req(
    session: &mut PlayerSession,
    req: &SceneCastSkillCsReq,
    res: &mut SceneCastSkillScRsp,
) {
    res.cast_entity_id = req.cast_entity_id;
    let mut selected_monster_entity_id = None;

    let target_position = req
        .target_motion
        .as_ref()
        .and_then(|motion| motion.pos.as_ref());

    let target_ids = scene_cast_target_ids(req);
    let targets = target_ids.iter().collect::<Vec<_>>();

    let position_spawn_target = session.json_data.get().and_then(|player| {
        let target_position = target_position?;
        player
            .spawned_monsters
            .iter()
            .filter(|spawned| {
                spawned.entry_id == player.scene.entry_id
                    && spawned.plane_id == player.scene.plane_id
                    && spawned.floor_id == player.scene.floor_id
            })
            .map(|spawned| {
                let dx = i128::from(target_position.x) - i128::from(spawned.position.x);
                let dy = i128::from(target_position.y) - i128::from(spawned.position.y);
                let dz = i128::from(target_position.z) - i128::from(spawned.position.z);
                (spawned, dx * dx + dy * dy + dz * dz)
            })
            .filter(|(_, distance_squared)| *distance_squared <= 2_500i128 * 2_500)
            .min_by_key(|(_, distance_squared)| *distance_squared)
            .map(|(spawned, _)| (spawned.entity_id, spawned.monster_id))
    });
    // Some clients send nearby map monster IDs in the assist list even when
    // the dynamic entity added by the server is the intended encounter. Since
    // spawn replaces prior command-spawned entities in a scene, there is at
    // most one eligible record here; use it as a final fallback for a cast.
    let scene_spawn_target = session.json_data.get().and_then(|player| {
        let mut spawned = player.spawned_monsters.iter().filter(|spawned| {
            spawned.entry_id == player.scene.entry_id
                && spawned.plane_id == player.scene.plane_id
                && spawned.floor_id == player.scene.floor_id
        });
        let first = spawned.next()?;
        spawned
            .next()
            .is_none()
            .then_some((first.entity_id, first.monster_id))
    });
    let fallback_spawn_target = position_spawn_target.or(scene_spawn_target);
    let is_active_challenge = session.json_data.get().is_some_and(|player| {
        player
            .battle_config
            .challenge_id
            .is_some_and(|challenge_id| {
                challenge_scene_matches_entry(
                    challenge_id,
                    player.battle_config.challenge_node.unwrap_or(1),
                    player.scene.entry_id,
                )
            })
    });
    if targets.is_empty() {
        selected_monster_entity_id = active_challenge_target_entity_id(
            is_active_challenge,
            &target_ids,
            &session.scene_monster_entities,
        );
    }
    let map_scene_target = if is_active_challenge {
        None
    } else {
        scene_monster_battle_target(&targets, &session.scene_monster_entities).or_else(|| {
            scene_monster_battle_target_by_position(
                &targets,
                target_position,
                &session.scene_monster_entities,
                &session.scene_monster_positions,
            )
        })
    };

    if targets.is_empty() && fallback_spawn_target.is_none() {
        if !is_active_challenge {
            tracing::warn!(
                "scene cast skill has no targets (hit_targets={:?}, assist_targets={:?}, assist_groups={:?})",
                req.hit_target_entity_id_list,
                req.assist_monster_entity_id_list,
                req.assist_monster_entity_info
            );
            return;
        }

        // Tierce challenge scenes may send the opening cast before assigning a
        // target entity ID. The active challenge already carries its exact wave
        // in BattleConfig, so start that configured encounter instead of
        // returning an empty response and leaving the client stuck in-scene.
        tracing::warn!(
            "starting active challenge battle from targetless scene cast (challenge_id={:?}, skill_index={})",
            session
                .json_data
                .get()
                .and_then(|player| player.battle_config.challenge_id),
            req.skill_index
        );
    }

    // Scope the temporary config to attacks against scene monsters.
    // Otherwise their custom wave remains active and contaminates every later
    // battle, including battles started after toggling EX-RANK.
    if let Some(player) = session.json_data.get_mut() {
        let selected_monster = player
            .spawned_monsters
            .iter()
            .find(|spawned| {
                spawned.entry_id == player.scene.entry_id
                    && spawned.plane_id == player.scene.plane_id
                    && spawned.floor_id == player.scene.floor_id
                    && targets.iter().any(|target| **target == spawned.entity_id)
            })
            .map(|spawned| (spawned.entity_id, spawned.monster_id))
            .or(map_scene_target)
            .or(fallback_spawn_target);
        if !player.spawned_monsters.is_empty() {
            tracing::info!(
                "Scene cast target resolution: scene=({}, {}, {}), hit_targets={:?}, assist_targets={:?}, target_motion={:?}, attacked_by={}, spawned_targets={:?}",
                player.scene.entry_id,
                player.scene.plane_id,
                player.scene.floor_id,
                req.hit_target_entity_id_list,
                req.assist_monster_entity_id_list,
                target_position.map(|position| (position.x, position.y, position.z)),
                req.attacked_by_entity_id,
                player
                    .spawned_monsters
                    .iter()
                    .filter(|spawned| {
                        spawned.entry_id == player.scene.entry_id
                            && spawned.plane_id == player.scene.plane_id
                            && spawned.floor_id == player.scene.floor_id
                    })
                    .map(|spawned| (spawned.entity_id, spawned.monster_id))
                    .collect::<Vec<_>>()
            );
        }
        if let Some((entity_id, monster_id)) = selected_monster {
            selected_monster_entity_id = Some(entity_id);
            if player.spawned_battle_config.is_none() {
                player.spawned_battle_config = Some(player.battle_config.clone());
            }
            if let Some(original_config) = player.spawned_battle_config.as_ref() {
                let mut spawn_config = original_config.clone();
                spawn_config.battle_type = BattleType::Default;
                spawn_config.challenge_id = None;
                spawn_config.challenge_group_id = None;
                spawn_config.challenge_node = None;
                spawn_config.challenge_second_lineup = None;
                spawn_config.custom_battle_lineup = None;
                spawn_config.stage_id = 201012311;
                spawn_config.cycle_count = 30;
                spawn_config.blessings.clear();
                spawn_config.monsters = vec![vec![Monster {
                    level: 95,
                    monster_id,
                    max_hp: 0,
                }]];
                player.battle_config = spawn_config;
                player.spawned_battle_active = true;
                tracing::info!(
                    "Starting scene monster battle entity_id={entity_id} monster_id={monster_id}"
                );
            }
        } else if !player.spawned_monsters.is_empty() {
            tracing::warn!(
                "Scene cast did not match a saved spawned monster; using configured battle monsters (stage_id={}, monsters={:?})",
                player.battle_config.stage_id,
                player
                    .battle_config
                    .monsters
                    .iter()
                    .flatten()
                    .map(|monster| monster.monster_id)
                    .collect::<Vec<_>>()
            );
        }
    }

    let battle_info = create_battle_info(session, req.attacked_by_entity_id, req.skill_index).await;
    let battle_target_ids = scene_monster_battle_target_ids(&targets, selected_monster_entity_id);
    tracing::info!(
        "Scene cast battle response: stage_id={}, avatar_count={}, waves={:?}, monster_targets={:?}, monster_battle_type={}",
        battle_info.stage_id,
        battle_info.battle_avatar_list.len(),
        battle_info
            .monster_wave_list
            .iter()
            .map(|wave| wave
                .monster_list
                .iter()
                .map(|monster| monster.monster_id)
                .collect::<Vec<_>>())
            .collect::<Vec<_>>(),
        battle_target_ids,
        MONSTER_BATTLE_TYPE_TRIGGER_BATTLE
    );

    res.cast_entity_id = req.cast_entity_id;
    res.battle_info = Some(battle_info);
    res.monster_battle_info = scene_monster_trigger_battle_info(&battle_target_ids);
}

// The schema's enum labels are obfuscated; value 1 is TRIGGER_BATTLE.
const MONSTER_BATTLE_TYPE_TRIGGER_BATTLE: i32 = MonsterBattleType::Dolgjfjblni as i32;

fn scene_monster_trigger_battle_info(target_ids: &[u32]) -> Vec<HitMonsterBattleInfo> {
    target_ids
        .iter()
        .map(|&entity_id| HitMonsterBattleInfo {
            target_monster_entity_id: entity_id,
            monster_battle_type: MONSTER_BATTLE_TYPE_TRIGGER_BATTLE,
        })
        .collect()
}

fn scene_monster_battle_target(
    targets: &[&u32],
    scene_monsters: &HashMap<u32, u32>,
) -> Option<(u32, u32)> {
    targets.iter().find_map(|&&entity_id| {
        let monster_id = *scene_monsters.get(&entity_id)?;
        (monster_id != 0).then_some((entity_id, monster_id))
    })
}

fn active_challenge_target_entity_id(
    is_active_challenge: bool,
    targets: &[u32],
    scene_monsters: &HashMap<u32, u32>,
) -> Option<u32> {
    if is_active_challenge && targets.is_empty() {
        scene_monsters.keys().next().copied()
    } else {
        None
    }
}

fn scene_cast_target_ids(req: &SceneCastSkillCsReq) -> Vec<u32> {
    let mut seen = BTreeSet::new();
    req.hit_target_entity_id_list
        .iter()
        .chain(&req.assist_monster_entity_id_list)
        .chain(
            req.assist_monster_entity_info
                .iter()
                .flat_map(|group| group.entity_id_list.iter()),
        )
        // Entity IDs are allocated by the scene and can fall in the range
        // 1,000..=30,000. These are still valid hit targets; only zero is an
        // unset ID. Filtering by an arbitrary range silently blocked some
        // Tierce rooms from starting combat.
        .filter(|id| **id != 0 && seen.insert(**id))
        .copied()
        .collect()
}

fn scene_monster_battle_target_by_position(
    targets: &[&u32],
    target_position: Option<&Vector>,
    scene_monsters: &HashMap<u32, u32>,
    scene_monster_positions: &HashMap<u32, Position>,
) -> Option<(u32, u32)> {
    if targets.is_empty() {
        return None;
    }
    let target_position = target_position?;
    let (target_entity_id, monster_id) = scene_monster_positions
        .iter()
        .filter_map(|(entity_id, position)| {
            let monster_id = *scene_monsters.get(entity_id)?;
            let dx = i128::from(target_position.x) - i128::from(position.x);
            let dy = i128::from(target_position.y) - i128::from(position.y);
            let dz = i128::from(target_position.z) - i128::from(position.z);
            let distance_squared = dx * dx + dy * dy + dz * dz;
            (distance_squared <= 2_500i128 * 2_500).then_some((
                distance_squared,
                *entity_id,
                monster_id,
            ))
        })
        .min_by_key(|(distance_squared, _, _)| *distance_squared)
        .map(|(_, entity_id, monster_id)| (entity_id, monster_id))?;

    Some((target_entity_id, monster_id))
}

fn scene_monster_battle_target_ids(
    targets: &[&u32],
    spawned_target_entity_id: Option<u32>,
) -> Vec<u32> {
    if let Some(entity_id) = spawned_target_entity_id {
        vec![entity_id]
    } else {
        targets.iter().map(|&&entity_id| entity_id).collect()
    }
}

async fn create_battle_info(
    session: &mut PlayerSession,
    caster_id: u32,
    skill_index: u32,
) -> SceneBattleInfo {
    // if let Some(player) = session.json_data.get_mut() {
    //     let _ = player.refresh_persistent().await;
    // }

    let Some(player) = session.json_data.get() else {
        tracing::error!("data is not set!");
        return SceneBattleInfo::default();
    };

    let mut battle_info = SceneBattleInfo {
        stage_id: player.battle_config.stage_id,
        logic_random_seed: rand::rng().random::<u32>(),
        battle_id: 1,
        rounds_limit: player.battle_config.cycle_count,
        world_level: 6,
        ..Default::default()
    };

    let is_calyx = caster_id == 0 && skill_index == 0;
    let mut has_dahlia = false;
    let mut first_avatar_id = 0;
    let mut first_avatar_idx = 9999;

    let lineup_uwu = if let Some(custom) = &player.battle_config.custom_battle_lineup {
        custom.iter()
    } else {
        player.lineups.iter()
    };

    // avatars
    for (avatar_index, avatar_id) in lineup_uwu {
        if first_avatar_id == 0 {
            first_avatar_id = *avatar_id;
            first_avatar_idx = *avatar_index;
        }
        if !has_dahlia {
            has_dahlia = *avatar_id == 1321;
        }

        let is_trailblazer = *avatar_id == 8001;
        let is_march = *avatar_id == 1001;

        let avatar_id = if is_trailblazer {
            player.main_character as u32
        } else if is_march {
            player.march_type as u32
        } else {
            *avatar_id
        };

        if let Some(avatar) = player.avatars.get(&avatar_id) {
            let (mut battle_avatar, techs) = avatar.to_battle_avatar_proto(
                *avatar_index,
                player
                    .lightcones
                    .iter()
                    .find(|v| v.equip_avatar == avatar.avatar_id),
                player
                    .relics
                    .iter()
                    .filter(|v| v.equip_avatar == avatar.avatar_id)
                    .collect::<Vec<_>>(),
            );

            if avatar.unlocked_enhanced_id.is_some() {
                if !player.enable_ex_rank.unwrap_or(true) {
                    battle_avatar.igdehgikfja.clear();
                }
            }

            if !battle_avatar.igdehgikfja.is_empty() {
                tracing::info!(
                    "[EX-RANK] BattleAvatar id={} enhanced_id={} ex_rank_ids={:?}",
                    battle_avatar.id,
                    battle_avatar.enhanced_id,
                    battle_avatar.igdehgikfja
                );
            }

            battle_info.buff_list.extend(techs);

            if caster_id > 0
                && *avatar_index == (caster_id - 1)
                && let Some(avatar_config) = AVATAR_CONFIG.get(&avatar_id)
                && !avatar.techniques.contains(&1000119)
            {
                battle_info.buff_list.push(BattleBuff {
                    id: avatar_config.weakness_buff_id,
                    level: 1,
                    owner_index: *avatar_index,
                    wave_flag: 0xffffffff,
                    dynamic_values: HashMap::from([(
                        String::from("SkillIndex"),
                        skill_index as f32,
                    )]),
                    ..Default::default()
                });
            }

            battle_info.battle_avatar_list.push(battle_avatar);

            // hardcoded march
            if avatar.avatar_id == 1224 {
                battle_info.buff_list.push(BattleBuff {
                    id: 122401,
                    level: 3,
                    wave_flag: 0xffffffff,
                    owner_index: *avatar_index,
                    dynamic_values: HashMap::from([
                        (String::from("#ADF_1"), 3f32),
                        (String::from("#ADF_2"), 3f32),
                    ]),
                    target_index_list: vec![0],
                });
            }
        };
    }

    // Hardcoded Cerydra & Danheng PT technique
    // and hardcode dahlia dance partner to 1st in lineup
    let first_avatar_attack_id = if let Some(c) = AVATAR_CONFIG.get(&first_avatar_id) {
        c.weakness_buff_id
    } else {
        0
    };

    let len = battle_info.buff_list.len();
    let mut has_replaced = false;
    let mut dahlia_buffs = Vec::new();
    for (i, buff) in battle_info.buff_list.iter_mut().enumerate() {
        let is_last = i == len - 1;

        if buff.id == 141202 || buff.id == 141403 {
            buff.owner_index = first_avatar_idx;
            continue;
        }

        // this is actually useless because there is 0 attack buff id in calyx but idc
        if has_dahlia
            && is_calyx
            && let 1000111..=1000117 = buff.id
            && !has_replaced
            && first_avatar_attack_id != 0
        {
            buff.id = first_avatar_attack_id;
            buff.owner_index = first_avatar_idx;
            has_replaced = true;
        }

        if has_dahlia && is_calyx && !has_replaced && first_avatar_attack_id != 0 && is_last {
            dahlia_buffs.push(BattleBuff {
                id: 1000121,
                level: 1,
                wave_flag: u32::MAX,
                target_index_list: vec![first_avatar_idx],
                ..Default::default()
            });

            dahlia_buffs.push(BattleBuff {
                id: first_avatar_attack_id,
                level: 1,
                wave_flag: u32::MAX,
                target_index_list: vec![first_avatar_idx],
                dynamic_values: HashMap::from([(
                    String::from("SkillIndex"),
                    first_avatar_idx as f32,
                )]),
                ..Default::default()
            });
        }
    }

    if !dahlia_buffs.is_empty() {
        battle_info.buff_list.extend(dahlia_buffs);
    }

    // custom stats for avatars
    for stat in &player.battle_config.custom_stats {
        for avatar in &mut battle_info.battle_avatar_list {
            if avatar.relic_list.is_empty() {
                avatar.relic_list.push(BattleRelic {
                    id: 61011,
                    main_affix_id: 1,
                    level: 1,
                    ..Default::default()
                })
            }

            if let Some(sub_affix) = avatar.relic_list[0]
                .sub_affix_list
                .iter_mut()
                .find(|v| v.affix_id == stat.sub_affix_id)
            {
                sub_affix.cnt = stat.count;
            } else {
                avatar.relic_list[0].sub_affix_list.push(RelicAffix {
                    affix_id: stat.sub_affix_id,
                    cnt: stat.count,
                    step: stat.step,
                })
            }
        }
    }

    // blessings
    for blessing in &player.battle_config.blessings {
        let mut buffs = BattleBuff {
            id: blessing.id,
            level: blessing.level,
            wave_flag: 0xffffffff,
            owner_index: 0xffffffff,
            ..Default::default()
        };

        if let Some(dynamic_value) = &blessing.dynamic_key {
            buffs
                .dynamic_values
                .insert(dynamic_value.key.clone(), dynamic_value.value as f32);
        };

        for dynamic_value in &blessing.dynamic_values {
            if buffs.dynamic_values.contains_key(&dynamic_value.key) {
                continue;
            };
            buffs
                .dynamic_values
                .insert(dynamic_value.key.clone(), dynamic_value.value as f32);
        }

        battle_info.buff_list.push(buffs);
    }

    // pf score object
    if player.battle_config.battle_type == BattleType::PF {
        if battle_info.stage_id >= 30309011 {
            battle_info.battle_target_info.insert(
                1,
                BattleTargetList {
                    battle_target_list: vec![BattleTarget {
                        id: 10003,
                        progress: 0,
                        ..Default::default()
                    }],
                },
            );
        } else {
            battle_info.battle_target_info.insert(
                1,
                BattleTargetList {
                    battle_target_list: vec![BattleTarget {
                        id: 10002,
                        progress: 0,
                        ..Default::default()
                    }],
                },
            );
        }

        for i in 2..=4 {
            battle_info
                .battle_target_info
                .insert(i, BattleTargetList::default());
        }

        battle_info.battle_target_info.insert(
            5,
            BattleTargetList {
                battle_target_list: vec![
                    BattleTarget {
                        id: 2001,
                        progress: 0,
                        ..Default::default()
                    },
                    BattleTarget {
                        id: 2002,
                        progress: 0,
                        ..Default::default()
                    },
                ],
            },
        );
    }

    // Apocalyptic Shadow
    if player.battle_config.battle_type == BattleType::AS {
        battle_info.battle_target_info.insert(
            1,
            BattleTargetList {
                battle_target_list: vec![BattleTarget {
                    id: 90005,
                    progress: 0,
                    ..Default::default()
                }],
            },
        );
    }

    //  SU
    if player.battle_config.battle_type == BattleType::SU {
        battle_info.battle_event.push(BattleEventBattleInfo {
            battle_event_id: player.battle_config.path_resonance_id,
            status: Some(BattleEventProperty {
                sp_bar: Some(SpBarInfo {
                    cur_sp: 10_000,
                    max_sp: 10_000,
                }),
            }),
            skill_info: Vec::with_capacity(0),
            ..Default::default()
        })
    }

    // Monsters
    set_battle_monster_waves(&mut battle_info, &player.battle_config.monsters);

    // Rogue Magic
    // TODO: i dont need these shit
    if !player.battle_config.scepters.is_empty() {
        // battle_info.battle_rogue_magic_info = Some(BattleRogueMagicInfo {
        //     detail_info: Some(BattleRogueMagicDetailInfo {
        //         paiigoggofj: Some(Item::BattleRogueMagicData(BattleRogueMagicData {
        //             round_cnt: Some(BattleRogueMagicRoundCount {
        //                 gpojenhaiba: 3,
        //                 kljklbmlefo: 0,
        //             }),
        //             battle_scepter_list: player
        //                 .battle_config
        //                 .scepters
        //                 .iter()
        //                 .map(|scepter| {
        //                     let mut battle_scepter = BattleRogueMagicScepter {
        //                         level: scepter.level,
        //                         scepter_id: scepter.id,
        //                         magic_list: Vec::new(),
        //                         trench_count: HashMap::from([(3, 0), (4, 0), (5, 0)]),
        //                     };
        //
        //                     let mut index = [0u32; 3];
        //
        //                     for component in &scepter.components {
        //                         let (slot_type, locked) = match component.component_type {
        //                             RogueMagicComponentType::Passive => (3u32, false),
        //                             RogueMagicComponentType::Active => (4, true),
        //                             RogueMagicComponentType::Attach => (5, false),
        //                         };
        //
        //                         let slot_index = &mut index[slot_type as usize - 3];
        //                         battle_scepter.magic_list.push(BattleRogueMagicUnit {
        //                             level: component.level,
        //                             unit_id: component.id,
        //                             slot_id: *slot_index,
        //                             locked,
        //                             counter_map: Default::default(),
        //                         });
        //                         *slot_index += 1;
        //                         *battle_scepter.trench_count.get_mut(&slot_type).unwrap() += 1;
        //                     }
        //
        //                     battle_scepter
        //                 })
        //                 .collect(),
        //         })),
        //     }),
        //     modifier_content: Some(BattleRogueMagicModifierInfo {
        //         rogue_magic_battle_const: 5,
        //     }),
        // });
    }

    // Global buffs
    let (mut has_castorice_global_buff, mut has_silver_wolf_global_buff) = (false, false);
    for buff in &battle_info.buff_list {
        if buff.id == 140703 {
            has_castorice_global_buff = true;
        }
        if buff.id == 150602 {
            has_silver_wolf_global_buff = true;
        }
    }

    if !has_castorice_global_buff && player.enable_castorice_global.unwrap_or(true) {
        battle_info.buff_list.push(BattleBuff {
            id: 140703,
            level: 1,
            owner_index: u32::MAX,
            wave_flag: u32::MAX,
            target_index_list: Vec::with_capacity(0),
            dynamic_values: HashMap::with_capacity(0),
        });
    }

    if !has_silver_wolf_global_buff && player.enable_sw_global.unwrap_or(true) {
        battle_info.buff_list.push(BattleBuff {
            id: 150602,
            level: 1,
            owner_index: u32::MAX,
            wave_flag: u32::MAX,
            target_index_list: Vec::with_capacity(0),
            dynamic_values: HashMap::with_capacity(0),
        });
    }

    battle_info
}

#[cfg(test)]
mod scene_cast_tests {
    use super::{
        active_challenge_target_entity_id, scene_cast_target_ids, scene_monster_battle_target,
        scene_monster_battle_target_by_position, scene_monster_battle_target_ids,
        scene_monster_trigger_battle_info,
    };
    use common::structs::Position;
    use proto::{AssistMonsterEntityInfo, SceneCastSkillCsReq, Vector};
    use std::collections::HashMap;

    #[test]
    fn map_monster_target_uses_the_matching_scene_monster_id() {
        let hit_target = 30_017;
        let assist_target = 30_018;
        let scene_monsters = HashMap::from([(30_017, 1_002_040), (30_018, 1_002_041)]);

        assert_eq!(
            scene_monster_battle_target(&[&hit_target, &assist_target], &scene_monsters),
            Some((30_017, 1_002_040))
        );
    }

    #[test]
    fn map_monster_target_falls_back_to_resource_position() {
        let client_target = 1366;
        let scene_monsters = HashMap::from([(30_017, 6_012_010), (30_018, 6_012_011)]);
        let scene_positions = HashMap::from([
            (
                30_017,
                Position {
                    x: 10_000,
                    y: 0,
                    z: 0,
                    rot_y: 0,
                },
            ),
            (
                30_018,
                Position {
                    x: 20_000,
                    y: 0,
                    z: 0,
                    rot_y: 0,
                },
            ),
        ]);
        let target_position = Vector {
            x: 10_100,
            y: 0,
            z: 0,
        };

        assert_eq!(
            scene_monster_battle_target_by_position(
                &[&client_target],
                Some(&target_position),
                &scene_monsters,
                &scene_positions,
            ),
            Some((30_017, 6_012_010))
        );

        let distant_target_position = Vector {
            x: 50_000,
            y: 0,
            z: 0,
        };
        assert_eq!(
            scene_monster_battle_target_by_position(
                &[&client_target],
                Some(&distant_target_position),
                &scene_monsters,
                &scene_positions,
            ),
            None
        );
    }

    #[test]
    fn spawned_monster_target_replaces_unrelated_assist_targets() {
        let assist_target = 30_017;
        assert_eq!(
            scene_monster_battle_target_ids(&[&assist_target], Some(30_019)),
            vec![30_019]
        );
    }

    #[test]
    fn scene_cast_reports_all_requested_targets_without_a_spawned_monster() {
        let hit_target = 30_017;
        let assist_target = 30_018;
        assert_eq!(
            scene_monster_battle_target_ids(&[&hit_target, &assist_target], None),
            vec![30_017, 30_018]
        );
    }

    #[test]
    fn targetless_active_challenge_cast_uses_its_scene_monster_entity() {
        let scene_monsters = HashMap::from([(30_001, 6_024_010)]);

        assert_eq!(
            active_challenge_target_entity_id(true, &[], &scene_monsters),
            Some(30_001)
        );
        assert_eq!(
            active_challenge_target_entity_id(false, &[], &scene_monsters),
            None
        );
        assert_eq!(
            active_challenge_target_entity_id(true, &[30_002], &scene_monsters),
            None
        );
    }

    #[test]
    fn scene_cast_marks_monster_targets_as_trigger_battle() {
        let battle_info = scene_monster_trigger_battle_info(&[30_017, 30_018]);

        assert_eq!(
            battle_info
                .iter()
                .map(|info| info.target_monster_entity_id)
                .collect::<Vec<_>>(),
            vec![30_017, 30_018]
        );
        assert!(battle_info.iter().all(|info| info.monster_battle_type == 1));
    }

    #[test]
    fn scene_cast_collects_nested_assist_group_targets() {
        let request = SceneCastSkillCsReq {
            hit_target_entity_id_list: vec![30_017, 0],
            assist_monster_entity_id_list: vec![30_018, 30_017],
            assist_monster_entity_info: vec![AssistMonsterEntityInfo {
                entity_id_list: vec![30_019, 30_018],
            }],
            ..Default::default()
        };

        assert_eq!(
            scene_cast_target_ids(&request),
            vec![30_017, 30_018, 30_019]
        );
    }
}
