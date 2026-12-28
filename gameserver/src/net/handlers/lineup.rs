use std::collections::{BTreeMap, HashSet};

use common::structs::AvatarJson;
use scene_entity_info::Entity;
use scene_entity_refresh_info::RefreshType;

use super::*;

fn replace_lineup_slots(
    lineups: &mut BTreeMap<u32, u32>,
    requested: &[LineupSlotData],
    owned_avatars: &HashSet<u32>,
) -> bool {
    let mut selected_slots = BTreeMap::new();
    let mut selected_avatars = HashSet::new();
    for slot in requested {
        if slot.slot >= 4
            || (slot.id != 0
                && (!owned_avatars.contains(&slot.id) || !selected_avatars.insert(slot.id)))
            || selected_slots.insert(slot.slot, slot.id).is_some()
        {
            return false;
        }
    }

    for (slot, avatar_id) in lineups {
        *avatar_id = selected_slots.get(slot).copied().unwrap_or_default();
    }
    true
}

pub async fn on_get_all_lineup_data_cs_req(
    session: &mut PlayerSession,
    _body: &GetAllLineupDataCsReq,
    res: &mut GetAllLineupDataScRsp,
) {
    let Some(player) = session.json_data.get() else {
        tracing::error!("data is not set!");
        return;
    };

    res.lineup_list = vec![LineupInfo {
        extra_lineup_type: ExtraLineupType::LineupNone.into(),
        name: "Squad 1".to_string(),
        mp: 5,
        max_mp: 5,
        avatar_list: AvatarJson::to_lineup_avatars(player),
        index: 0,
        ..Default::default()
    }];
    res.cur_index = 0;
}

pub async fn on_get_cur_lineup_data_cs_req(
    session: &mut PlayerSession,
    _body: &GetCurLineupDataCsReq,
    res: &mut GetCurLineupDataScRsp,
) {
    let Some(player) = session.json_data.get() else {
        tracing::error!("data is not set!");
        return;
    };

    let lineup = LineupInfo {
        extra_lineup_type: ExtraLineupType::LineupNone.into(),
        name: "Squad 1".to_string(),
        mp: 5,
        max_mp: 5,
        avatar_list: AvatarJson::to_lineup_avatars(player),
        is_virtual: false,
        plane_id: 0,
        index: 0,
        ..Default::default()
    };

    res.lineup = Some(lineup);
}

pub async fn on_join_lineup_cs_req(
    session: &mut PlayerSession,
    body: &JoinLineupCsReq,
    res: &mut JoinLineupScRsp,
) {
    let Some(player) = session.json_data.get_mut() else {
        tracing::error!("data is not set!");
        res.retcode = 2806;
        return;
    };

    if body.slot >= 4
        || !player.avatars.contains_key(&body.base_avatar_id)
        || player
            .lineups
            .iter()
            .any(|(slot, avatar_id)| *slot != body.slot && *avatar_id == body.base_avatar_id)
    {
        res.retcode = 2805;
        return;
    }
    let lineups = &mut player.lineups;
    lineups.insert(body.slot, body.base_avatar_id);
    player.save_persistent().await;
    if let Err(error) = refresh_lineup(session).await {
        tracing::error!("Failed to refresh lineup after joining avatar: {error:#}");
        res.retcode = 2801;
    }
}

pub async fn on_replace_lineup_cs_req(
    session: &mut PlayerSession,
    req: &ReplaceLineupCsReq,
    res: &mut ReplaceLineupScRsp,
) {
    let Some(player) = session.json_data.get_mut() else {
        tracing::error!("data is not set!");
        res.retcode = 2806;
        return;
    };

    let owned_avatars = player.avatars.keys().copied().collect::<HashSet<_>>();
    if !replace_lineup_slots(&mut player.lineups, &req.lineup_slot_list, &owned_avatars) {
        res.retcode = 2805;
        return;
    }
    player.save_persistent().await;
    if let Err(error) = refresh_lineup(session).await {
        tracing::error!("Failed to refresh lineup after replacement: {error:#}");
        res.retcode = 2801;
    }
}

pub async fn on_quit_lineup_cs_req(
    _session: &mut PlayerSession,
    _: &QuitLineupCsReq,
    _res: &mut QuitLineupScRsp,
) {
}

async fn refresh_lineup(session: &mut PlayerSession) -> anyhow::Result<()> {
    let Some(player) = session.json_data.get() else {
        anyhow::bail!("data is not set");
    };

    let lineup = LineupInfo {
        extra_lineup_type: ExtraLineupType::LineupNone.into(),
        name: "Squad 1".to_string(),
        avatar_list: AvatarJson::to_lineup_avatars(player),
        max_mp: 5,
        mp: 5,
        ..Default::default()
    };

    let new_entities = player
        .lineups
        .iter()
        .filter(|(slot, avatar_id)| {
            **slot < 4 && **avatar_id != 0 && player.avatars.contains_key(*avatar_id)
        })
        .map(|(idx, avatar_id)| SceneEntityRefreshInfo {
            refresh_type: Some(RefreshType::AddEntity(SceneEntityInfo {
                entity: Some(Entity::Actor(SceneActorInfo {
                    avatar_type: AvatarType::AvatarFormalType.into(),
                    base_avatar_id: *avatar_id,
                    map_layer: 0,
                    uid: 67,
                })),
                entity_id: idx + 1,
                group_id: 0,
                inst_id: 0,
                ..Default::default()
            })),
        })
        .collect();

    let floor_id = player.scene.floor_id;

    session
        .send(SceneGroupRefreshScNotify {
            group_refresh_list: vec![GroupRefreshInfo {
                group_id: 0,
                state: 0,
                refresh_type: SceneGroupRefreshType::Loaded.into(),
                refresh_entity: new_entities,
                ..Default::default()
            }],
            floor_id,
            dimension_id: 0,
        })
        .await?;

    session
        .send(SyncLineupNotify {
            lineup: Some(lineup),
            reason_list: vec![],
        })
        .await?;
    Ok(())
}

pub async fn on_change_lineup_leader_cs_req(
    _session: &mut PlayerSession,
    body: &ChangeLineupLeaderCsReq,
    res: &mut ChangeLineupLeaderScRsp,
) {
    res.slot = body.slot;
}

#[cfg(test)]
mod tests {
    use super::replace_lineup_slots;
    use proto::LineupSlotData;
    use std::collections::{BTreeMap, HashSet};

    #[test]
    fn replacement_uses_explicit_slots_not_request_order() {
        let mut lineups = BTreeMap::from([(0, 1001), (1, 1101), (2, 1201), (3, 1301)]);
        let owned = HashSet::from([1101, 1301]);

        assert!(replace_lineup_slots(
            &mut lineups,
            &[
                LineupSlotData {
                    slot: 3,
                    id: 1301,
                    ..Default::default()
                },
                LineupSlotData {
                    slot: 1,
                    id: 1101,
                    ..Default::default()
                },
            ],
            &owned,
        ));

        assert_eq!(
            lineups,
            BTreeMap::from([(0, 0), (1, 1101), (2, 0), (3, 1301)])
        );
    }

    #[test]
    fn invalid_replacement_is_rejected_without_changing_the_team() {
        let mut lineups = BTreeMap::from([(0, 1001), (1, 1101)]);
        let original = lineups.clone();
        let owned = HashSet::from([1001, 1101]);

        assert!(!replace_lineup_slots(
            &mut lineups,
            &[
                LineupSlotData {
                    slot: 0,
                    id: 1001,
                    ..Default::default()
                },
                LineupSlotData {
                    slot: 0,
                    id: 1101,
                    ..Default::default()
                },
            ],
            &owned,
        ));
        assert_eq!(lineups, original);
    }
}
