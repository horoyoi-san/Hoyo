use std::collections::{BTreeMap, BTreeSet};

use common::structs::outfit::player_outfit_item_ids;
use common::{resources::RELIC_AVATAR_RECOMMEND, sr_tools::FreesrData};
use prost::Message;
use proto::{get_big_data_all_recommend_sc_rsp::RecommendType, *};

use crate::net::{NetPacket, PlayerSession};

use super::BASE_AVATAR_IDS;

pub const GET_BAG_45_REQUEST_CMD_ID: u16 = 534;
pub const GET_AVATAR_DATA_45_REQUEST_CMD_ID: u16 = 334;

#[derive(Clone, PartialEq, Message)]
struct RelicAffix45 {
    #[prost(uint32, tag = "1")]
    affix_id: u32,
    #[prost(uint32, tag = "2")]
    cnt: u32,
    #[prost(uint32, tag = "3")]
    step: u32,
}

#[derive(Clone, PartialEq, Message)]
struct Relic45 {
    #[prost(uint32, tag = "1")]
    unique_id: u32,
    #[prost(uint32, tag = "2")]
    dress_avatar_id: u32,
    #[prost(message, repeated, tag = "3")]
    sub_affix_list: Vec<RelicAffix45>,
    #[prost(uint32, tag = "4")]
    level: u32,
    #[prost(message, repeated, tag = "5")]
    preview_sub_affix_list: Vec<RelicAffix45>,
    #[prost(uint32, tag = "6")]
    exp: u32,
    #[prost(bool, tag = "7")]
    is_protected: bool,
    #[prost(message, repeated, tag = "8")]
    reforge_sub_affix_list: Vec<RelicAffix45>,
    #[prost(uint32, tag = "10")]
    reforge_block_sub_affix_id: u32,
    #[prost(uint32, tag = "11")]
    tid: u32,
    #[prost(bool, tag = "14")]
    is_discarded: bool,
    #[prost(uint32, tag = "15")]
    main_affix_id: u32,
}

#[derive(Clone, PartialEq, Message)]
struct Material45 {
    #[prost(uint32, tag = "3")]
    num: u32,
    #[prost(uint32, tag = "8")]
    tid: u32,
    #[prost(uint64, tag = "15")]
    expire_time: u64,
}

#[derive(Clone, PartialEq, Message)]
struct Equipment45 {
    #[prost(uint32, tag = "1")]
    level: u32,
    #[prost(uint32, tag = "3")]
    unique_id: u32,
    #[prost(uint32, tag = "6")]
    exp: u32,
    #[prost(uint32, tag = "7")]
    promotion: u32,
    #[prost(bool, tag = "8")]
    is_protected: bool,
    #[prost(uint32, tag = "9")]
    dress_avatar_id: u32,
    #[prost(uint32, tag = "14")]
    rank: u32,
    #[prost(uint32, tag = "15")]
    tid: u32,
}

#[derive(Clone, PartialEq, Message)]
struct GetBag45ScRsp {
    #[prost(message, repeated, tag = "4")]
    material_list: Vec<Material45>,
    #[prost(message, repeated, tag = "9")]
    relic_list: Vec<Relic45>,
    #[prost(message, repeated, tag = "10")]
    equipment_list: Vec<Equipment45>,
    #[prost(uint32, tag = "3")]
    retcode: u32,
}

#[derive(Clone, PartialEq, Message)]
struct GetAvatarData45CsReq {
    #[prost(bool, tag = "8")]
    is_get_all: bool,
    #[prost(uint32, repeated, tag = "12")]
    requested_avatar_ids: Vec<u32>,
}

#[derive(Clone, PartialEq, Message)]
struct AvatarPathSkillTree45 {
    #[prost(uint32, tag = "8")]
    point_id: u32,
    #[prost(uint32, tag = "11")]
    level: u32,
}

#[derive(Clone, PartialEq, Message)]
struct EquipRelic45 {
    #[prost(uint32, tag = "5")]
    relic_type: u32,
    #[prost(uint32, tag = "15")]
    relic_unique_id: u32,
}

#[derive(Clone, PartialEq, Message)]
struct Avatar45 {
    #[prost(uint32, tag = "2")]
    cur_multi_path_avatar_type: u32,
    #[prost(uint32, tag = "4")]
    level: u32,
    #[prost(uint32, tag = "7")]
    equipment_unique_id: u32,
    #[prost(uint64, tag = "9")]
    first_met_time_stamp: u64,
    #[prost(bool, tag = "10")]
    is_marked: bool,
    #[prost(uint32, repeated, tag = "12")]
    has_taken_promotion_reward_list: Vec<u32>,
    #[prost(uint32, tag = "13")]
    promotion: u32,
    #[prost(uint32, tag = "14")]
    exp: u32,
    #[prost(uint32, tag = "15")]
    base_avatar_id: u32,
}

#[derive(Clone, PartialEq, Message)]
struct AvatarPathData45 {
    #[prost(uint32, tag = "1")]
    unk_enhanced_id: u32,
    #[prost(uint32, tag = "2")]
    path_equipment_id: u32,
    #[prost(uint32, tag = "3")]
    avatar_id: u32,
    #[prost(message, repeated, tag = "9")]
    avatar_path_skill_tree: Vec<AvatarPathSkillTree45>,
    #[prost(uint32, tag = "10")]
    rank: u32,
    #[prost(message, repeated, tag = "12")]
    equip_relic_list: Vec<EquipRelic45>,
    #[prost(uint64, tag = "13")]
    unlock_time: u64,
    #[prost(uint32, tag = "14")]
    dressed_skin_id: u32,
}

#[derive(Clone, PartialEq, Message)]
struct GetAvatarData45ScRsp {
    #[prost(uint32, tag = "1")]
    unknown: u32,
    #[prost(uint32, repeated, tag = "2")]
    basic_type_id_list: Vec<u32>,
    #[prost(uint32, tag = "3")]
    retcode: u32,
    #[prost(message, repeated, tag = "7")]
    avatar_path_data_info_list: Vec<AvatarPathData45>,
    #[prost(message, repeated, tag = "8")]
    avatar_list: Vec<Avatar45>,
    #[prost(uint32, tag = "9")]
    unknown_avatar_data: u32,
    #[prost(uint32, repeated, tag = "10")]
    skin_list: Vec<u32>,
    #[prost(bool, tag = "14")]
    is_get_all: bool,
    #[prost(uint32, repeated, tag = "15")]
    extra_avatar_type_list: Vec<u32>,
}

pub async fn on_get_bag_45_compat(session: &PlayerSession) -> anyhow::Result<()> {
    let Some(player) = session.json_data.get() else {
        return Ok(());
    };

    let response = GetBag45ScRsp {
        material_list: vec![
            Material45 {
                tid: 101,
                num: 67,
                expire_time: 0,
            },
            Material45 {
                tid: 102,
                num: 67,
                expire_time: 0,
            },
        ]
        .into_iter()
        .chain(player_outfit_item_ids().map(|tid| Material45 {
            tid,
            num: 1,
            expire_time: 0,
        }))
        .collect(),
        relic_list: player
            .relics
            .iter()
            .map(|relic| Relic45 {
                unique_id: relic.get_unique_id(),
                dress_avatar_id: relic.equip_avatar,
                sub_affix_list: relic
                    .sub_affixes
                    .iter()
                    .map(|affix| RelicAffix45 {
                        affix_id: affix.sub_affix_id,
                        cnt: affix.count,
                        step: affix.step,
                    })
                    .collect(),
                level: relic.level,
                preview_sub_affix_list: Vec::new(),
                exp: 0,
                is_protected: false,
                reforge_sub_affix_list: Vec::new(),
                reforge_block_sub_affix_id: 0,
                tid: relic.relic_id,
                is_discarded: false,
                main_affix_id: relic.main_affix_id,
            })
            .collect(),
        equipment_list: player
            .lightcones
            .iter()
            .map(|lightcone| Equipment45 {
                level: lightcone.level,
                unique_id: lightcone.get_unique_id(),
                exp: 0,
                promotion: lightcone.promotion,
                is_protected: false,
                dress_avatar_id: lightcone.equip_avatar,
                rank: lightcone.rank,
                tid: lightcone.item_id,
            })
            .collect(),
        retcode: 0,
    };
    let mut body = Vec::new();
    response.encode(&mut body)?;
    session
        .send_raw(NetPacket {
            cmd_type: 525,
            head: Vec::new(),
            body,
        })
        .await
}

pub async fn on_get_avatar_data_45_compat(
    session: &PlayerSession,
    payload: &[u8],
) -> anyhow::Result<()> {
    let request = GetAvatarData45CsReq::decode(payload)?;
    let Some(player) = session.json_data.get() else {
        return Ok(());
    };

    let avatar_list = BASE_AVATAR_IDS
        .into_iter()
        .map(|id| {
            let avatar = player
                .avatars
                .get(&id)
                .map(|avatar| {
                    avatar.to_avatar_proto(
                        player
                            .lightcones
                            .iter()
                            .find(|lightcone| lightcone.equip_avatar == id),
                        player.main_character as u32,
                        player.march_type as u32,
                    )
                })
                .unwrap_or(Avatar {
                    base_avatar_id: id,
                    level: 80,
                    promotion: 6,
                    first_met_time_stamp: 1_712_924_677,
                    cur_multi_path_avatar_type: 0,
                    equipment_unique_id: 0,
                    has_taken_promotion_reward_list: vec![1, 3, 5],
                    is_marked: false,
                    exp: 0,
                });

            Avatar45 {
                cur_multi_path_avatar_type: avatar.cur_multi_path_avatar_type,
                level: avatar.level,
                equipment_unique_id: avatar.equipment_unique_id,
                first_met_time_stamp: avatar.first_met_time_stamp,
                is_marked: avatar.is_marked,
                has_taken_promotion_reward_list: avatar.has_taken_promotion_reward_list,
                promotion: avatar.promotion,
                exp: avatar.exp,
                base_avatar_id: avatar.base_avatar_id,
            }
        })
        .collect();

    let avatar_path_data_info_list = player
        .avatars
        .values()
        .map(|avatar| {
            let path_data = avatar.to_avatar_path_data_proto(
                player
                    .lightcones
                    .iter()
                    .find(|lightcone| lightcone.equip_avatar == avatar.avatar_id),
                player
                    .relics
                    .iter()
                    .filter(|relic| relic.equip_avatar == avatar.avatar_id)
                    .collect(),
            );
            AvatarPathData45 {
                unk_enhanced_id: path_data.unk_enhanced_id,
                path_equipment_id: path_data.path_equipment_id,
                avatar_id: path_data.avatar_id,
                avatar_path_skill_tree: path_data
                    .avatar_path_skill_tree
                    .into_iter()
                    .map(|skill| AvatarPathSkillTree45 {
                        point_id: skill.anchor_type,
                        level: skill.level,
                    })
                    .collect(),
                rank: path_data.rank,
                equip_relic_list: path_data
                    .equip_relic_list
                    .into_iter()
                    .map(|relic| EquipRelic45 {
                        relic_type: relic.r#type,
                        relic_unique_id: relic.relic_unique_id,
                    })
                    .collect(),
                unlock_time: path_data.unlock_timestamp,
                dressed_skin_id: path_data.dressed_skin_id,
            }
        })
        .collect();

    let response = GetAvatarData45ScRsp {
        unknown: 0,
        basic_type_id_list: Vec::new(),
        retcode: 0,
        avatar_path_data_info_list,
        avatar_list,
        unknown_avatar_data: 0,
        skin_list: player.available_avatar_skin_ids(),
        is_get_all: request.is_get_all,
        extra_avatar_type_list: Vec::new(),
    };
    let mut body = Vec::new();
    response.encode(&mut body)?;
    session
        .send_raw(NetPacket {
            cmd_type: 325,
            head: Vec::new(),
            body,
        })
        .await
}

pub async fn on_get_bag_cs_req(
    session: &mut PlayerSession,
    _req: &GetBagCsReq,
    res: &mut GetBagScRsp,
) {
    let Some(player) = session.json_data.get() else {
        tracing::error!("data is not set!");
        return;
    };

    res.equipment_list = player.lightcones.iter().map(|v| v.into()).collect();
    res.relic_list = player.relics.iter().map(|v| v.into()).collect();
    let mut material_counts = std::collections::BTreeMap::from([
        (101, player.gacha_state.regular_passes),
        (102, player.gacha_state.special_passes),
        (1, player.gacha_state.stellar_jade),
    ]);
    for (&item_id, &item_num) in &player.materials {
        if matches!(item_id, 1 | 101 | 102) {
            continue;
        }
        let existing = material_counts.entry(item_id).or_default();
        *existing = existing.saturating_add(item_num);
    }
    res.material_list = material_counts
        .into_iter()
        .filter(|(item_id, item_num)| *item_num > 0 || *item_id == 101 || *item_id == 102)
        .map(|(tid, num)| Material {
            tid,
            num,
            ..Default::default()
        })
        .collect();
    res.material_list
        .extend(player_outfit_item_ids().map(|tid| Material {
            tid,
            num: 1,
            ..Default::default()
        }));
}

pub async fn on_get_archive_data_cs_req(
    _session: &mut PlayerSession,
    _: &GetArchiveDataCsReq,
    res: &mut GetArchiveDataScRsp,
) {
    res.archive_data = Some(ArchiveData::default());
}

pub async fn on_dress_relic_avatar_cs_req(
    session: &mut PlayerSession,
    req: &DressRelicAvatarCsReq,
    res: &mut DressRelicAvatarScRsp,
) {
    res.avatar_id = req.avatar_id;
    let outcome = {
        let Some(player) = session.json_data.get_mut() else {
            tracing::error!("data is not set!");
            res.retcode = Retcode::RetPlayerDataError as u32;
            return;
        };
        let Some((pkt, previous_owners)) = equip_relic(player, req) else {
            return;
        };
        let changed_owners = changed_relic_owners(player, &previous_owners);
        if let Err(error) = player
            .save_equipment_assignments(&BTreeMap::new(), &changed_owners)
            .await
        {
            restore_relic_owners(player, &previous_owners);
            Err(error)
        } else {
            Ok(pkt)
        }
    };
    match outcome {
        Ok(pkt) => {
            session.refresh_freesr_data_signature().await;
            let _ = session.send(pkt).await;
        }
        Err(error) => {
            tracing::error!("Failed to persist relic switch: {error:#}");
            res.retcode = Retcode::RetFail as u32;
        }
    }
}

pub async fn on_take_off_relic_cs_req(
    session: &mut PlayerSession,
    req: &TakeOffRelicCsReq,
    res: &mut TakeOffRelicScRsp,
) {
    let outcome = {
        let Some(player) = session.json_data.get_mut() else {
            tracing::error!("data is not set!");
            res.retcode = Retcode::RetPlayerDataError as u32;
            return;
        };
        let Some((pkt, previous_owners)) = unequip_relic(player, req) else {
            return;
        };
        let changed_owners = changed_relic_owners(player, &previous_owners);
        if let Err(error) = player
            .save_equipment_assignments(&BTreeMap::new(), &changed_owners)
            .await
        {
            restore_relic_owners(player, &previous_owners);
            Err(error)
        } else {
            Ok(pkt)
        }
    };
    match outcome {
        Ok(pkt) => {
            session.refresh_freesr_data_signature().await;
            let _ = session.send(pkt).await;
        }
        Err(error) => {
            tracing::error!("Failed to persist relic unequip: {error:#}");
            res.retcode = Retcode::RetFail as u32;
        }
    }
}

pub async fn on_dress_avatar_cs_req(
    session: &mut PlayerSession,
    req: &DressAvatarCsReq,
    res: &mut DressAvatarScRsp,
) {
    let outcome = {
        let Some(player) = session.json_data.get_mut() else {
            tracing::error!("data is not set!");
            res.retcode = Retcode::RetPlayerDataError as u32;
            return;
        };
        let Some((pkt, previous_owners)) =
            set_lightcone_equipper(player, req.avatar_id, req.equipment_unique_id)
        else {
            return;
        };
        let changed_owners = changed_lightcone_owners(player, &previous_owners);
        if let Err(error) = player
            .save_equipment_assignments(&changed_owners, &BTreeMap::new())
            .await
        {
            restore_lightcone_owners(player, &previous_owners);
            Err(error)
        } else {
            Ok(pkt)
        }
    };
    match outcome {
        Ok(pkt) => {
            session.refresh_freesr_data_signature().await;
            let _ = session.send(pkt).await;
        }
        Err(error) => {
            tracing::error!("Failed to persist light cone switch: {error:#}");
            res.retcode = Retcode::RetFail as u32;
        }
    }
}

pub async fn on_take_off_equipment_cs_req(
    session: &mut PlayerSession,
    req: &TakeOffEquipmentCsReq,
    res: &mut TakeOffEquipmentScRsp,
) {
    let outcome = {
        let Some(player) = session.json_data.get_mut() else {
            tracing::error!("data is not set!");
            res.retcode = Retcode::RetPlayerDataError as u32;
            return;
        };
        let Some((pkt, previous_owners)) = set_lightcone_equipper(player, req.avatar_id, 0) else {
            return;
        };
        let changed_owners = changed_lightcone_owners(player, &previous_owners);
        if let Err(error) = player
            .save_equipment_assignments(&changed_owners, &BTreeMap::new())
            .await
        {
            restore_lightcone_owners(player, &previous_owners);
            Err(error)
        } else {
            Ok(pkt)
        }
    };
    match outcome {
        Ok(pkt) => {
            session.refresh_freesr_data_signature().await;
            let _ = session.send(pkt).await;
        }
        Err(error) => {
            tracing::error!("Failed to persist light cone unequip: {error:#}");
            res.retcode = Retcode::RetFail as u32;
        }
    }
}

pub async fn on_get_big_data_recommend_cs_req(
    _: &mut PlayerSession,
    req: &GetBigDataRecommendCsReq,
    res: &mut GetBigDataRecommendScRsp,
) {
    res.equip_avatar = req.equip_avatar;
    res.big_data_recommend_type = req.big_data_recommend_type;
    res.has_recommand = false;
    res.retcode = 0;
}

pub async fn on_relic_smart_wear_get_pin_relic_cs_req(
    _: &mut PlayerSession,
    req: &RelicSmartWearGetPinRelicCsReq,
    res: &mut RelicSmartWearGetPinRelicScRsp,
) {
    res.avatar_id = req.avatar_id;
    res.retcode = 0;
}

pub async fn on_relic_smart_wear_get_plan_cs_req(
    _: &mut PlayerSession,
    req: &RelicSmartWearGetPlanCsReq,
    res: &mut RelicSmartWearGetPlanScRsp,
) {
    res.avatar_id = req.avatar_id;
    res.retcode = 0;
}

pub async fn on_relic_preset_get_plan_cs_req(
    _: &mut PlayerSession,
    req: &RelicPresetGetPlanCsReq,
    res: &mut RelicPresetGetPlanScRsp,
) {
    res.avatar_id = req.avatar_id;
    res.retcode = 0;
}

pub async fn on_get_big_data_all_recommend_cs_req(
    _: &mut PlayerSession,
    req: &GetBigDataAllRecommendCsReq,
    res: &mut GetBigDataAllRecommendScRsp,
) {
    res.big_data_recommend_type = req.big_data_recommend_type;

    match req.big_data_recommend_type() {
        BigDataRecommendType::RelicAvatar => {
            res.recommend_type = Some(RecommendType::RelicAvatar(BigDataRecommendRelicAvatar {
                recommended_avatar_info_list: RELIC_AVATAR_RECOMMEND
                    .iter()
                    .map(|(set_id, avatar_list)| RecomendedAvatarInfo {
                        avatar_id_list: avatar_list.clone(),
                        recommend_avatar_id: avatar_list.first().copied().unwrap_or_default(),
                        relic_set_id: *set_id,
                    })
                    .collect(),
            }))
        }
        BigDataRecommendType::AvatarRelic => {
            res.recommend_type = Some(RecommendType::AvatarRelic(BigDataRecommendAvatarRelic {
                recomended_relic_info_list: BASE_AVATAR_IDS
                    .into_iter()
                    .map(|avatar_id| BigDataAvatarRelicRecommend {
                        avatar_id,
                        ..Default::default()
                    })
                    .collect(),
            }))
        }
        _ => {}
    }
}

pub async fn on_rank_up_avatar_cs_req(
    session: &mut PlayerSession,
    req: &RankUpAvatarCsReq,
    _: &mut RankUpAvatarScRsp,
) -> Option<()> {
    let player = session.json_data.get_mut()?;
    let avatar = player.avatars.get_mut(&req.avatar_id)?;

    let mut is_ex_rank = req.rank > 6;
    if let Some(cost_data) = &req.cost_data {
        for item in &cost_data.item_list {
            if let Some(item_cost::Item::PileItem(pile)) = &item.item {
                if pile.item_id == 131204 || pile.item_id == 131213 || pile.item_id == 131308 {
                    is_ex_rank = true;
                    break;
                }
            }
        }
    }

    if is_ex_rank {
        let eid = req.avatar_id * 100 + 1;
        avatar.unlocked_enhanced_id = Some(eid);
        tracing::info!(
            "[EX-RANK] Unlocked avatar {} with ex_rank_id={}",
            req.avatar_id,
            eid
        );
    } else {
        avatar.data.rank = req.rank;
    }

    let avatar_id = avatar.avatar_id;

    let mut ret = PlayerSyncScNotify::default();

    build_sync(
        player,
        &mut ret,
        vec![avatar_id],
        Vec::with_capacity(0),
        Vec::with_capacity(0),
    );

    player.save_persistent().await;

    let _ = session.send(ret).await;

    Some(())
}

// TODO: move these somewhere else?

fn changed_lightcone_owners(
    player: &FreesrData,
    previous_owners: &BTreeMap<u32, u32>,
) -> BTreeMap<u32, u32> {
    player
        .lightcones
        .iter()
        .filter_map(|lc| {
            let previous = previous_owners.get(&lc.internal_uid)?;
            (*previous != lc.equip_avatar).then_some((lc.internal_uid, lc.equip_avatar))
        })
        .collect()
}

fn restore_lightcone_owners(player: &mut FreesrData, previous_owners: &BTreeMap<u32, u32>) {
    for lc in &mut player.lightcones {
        if let Some(&owner) = previous_owners.get(&lc.internal_uid) {
            lc.equip_avatar = owner;
        }
    }
}

fn changed_relic_owners(
    player: &FreesrData,
    previous_owners: &BTreeMap<u32, u32>,
) -> BTreeMap<u32, u32> {
    player
        .relics
        .iter()
        .filter_map(|relic| {
            let previous = previous_owners.get(&relic.internal_uid)?;
            (*previous != relic.equip_avatar).then_some((relic.internal_uid, relic.equip_avatar))
        })
        .collect()
}

fn restore_relic_owners(player: &mut FreesrData, previous_owners: &BTreeMap<u32, u32>) {
    for relic in &mut player.relics {
        if let Some(&owner) = previous_owners.get(&relic.internal_uid) {
            relic.equip_avatar = owner;
        }
    }
}

fn is_active_base_avatar(avatar_id: u32, mc_id: u32, march_id: u32) -> bool {
    if avatar_id > 8000 {
        avatar_id == mc_id
    } else if avatar_id == 1001 || avatar_id == 1224 {
        avatar_id == march_id
    } else {
        true
    }
}

fn set_lightcone_equipper(
    player: &mut FreesrData,
    target_avatar: u32,
    target_lightcone_uid: u32,
) -> Option<(PlayerSyncScNotify, BTreeMap<u32, u32>)> {
    let mut ret = PlayerSyncScNotify::default();
    let target_avatar_id = player.avatars.get(&target_avatar)?.avatar_id;

    let cur_avatar_lc_idx = player
        .lightcones
        .iter()
        .position(|l| l.equip_avatar == target_avatar_id);

    // undress
    if target_lightcone_uid == 0 {
        let cur_avatar_lc_idx = cur_avatar_lc_idx?;
        let mut previous_owners = BTreeMap::new();
        previous_owners.insert(
            player.lightcones[cur_avatar_lc_idx].internal_uid,
            player.lightcones[cur_avatar_lc_idx].equip_avatar,
        );
        player.lightcones[cur_avatar_lc_idx].equip_avatar = 0;

        build_sync(
            player,
            &mut ret,
            vec![target_avatar_id],
            vec![cur_avatar_lc_idx],
            Vec::with_capacity(0),
        );

        return Some((ret, previous_owners));
    }

    let target_lightcone_idx = player
        .lightcones
        .iter()
        .position(|l| l.get_unique_id() == target_lightcone_uid)?;
    if cur_avatar_lc_idx == Some(target_lightcone_idx) {
        return None;
    }

    let mut previous_owners = BTreeMap::new();
    let previous_target_owner = player.lightcones[target_lightcone_idx].equip_avatar;
    previous_owners.insert(
        player.lightcones[target_lightcone_idx].internal_uid,
        previous_target_owner,
    );

    // Swap owners when the target avatar already holds a light cone.
    if let Some(cur_avatar_lc_idx) = cur_avatar_lc_idx {
        previous_owners.insert(
            player.lightcones[cur_avatar_lc_idx].internal_uid,
            player.lightcones[cur_avatar_lc_idx].equip_avatar,
        );
        player.lightcones[cur_avatar_lc_idx].equip_avatar = previous_target_owner;
    }

    player.lightcones[target_lightcone_idx].equip_avatar = target_avatar_id;

    build_sync(
        player,
        &mut ret,
        vec![previous_target_owner, target_avatar_id],
        [cur_avatar_lc_idx, Some(target_lightcone_idx)]
            .into_iter()
            .flatten()
            .collect(),
        Vec::with_capacity(0),
    );

    Some((ret, previous_owners))
}

fn equip_relic(
    player: &mut FreesrData,
    req: &DressRelicAvatarCsReq,
) -> Option<(PlayerSyncScNotify, BTreeMap<u32, u32>)> {
    let mut ret = PlayerSyncScNotify::default();
    let target_avatar_id = player.avatars.get(&req.avatar_id)?.avatar_id;

    let mut avatar_ids_to_sync = Vec::new();
    let mut relic_index_to_sync = Vec::new();
    let mut previous_owners = BTreeMap::new();

    for param in &req.switch_list {
        if param.relic_unique_id == 0 {
            let unequip_indexes: Vec<usize> = player
                .relics
                .iter()
                .enumerate()
                .filter(|(_, r)| {
                    r.equip_avatar == target_avatar_id && r.get_slot() == param.relic_type
                })
                .map(|(i, _)| i)
                .collect();
            for idx in unequip_indexes {
                previous_owners
                    .entry(player.relics[idx].internal_uid)
                    .or_insert(player.relics[idx].equip_avatar);
                player.relics[idx].equip_avatar = 0;
                avatar_ids_to_sync.push(target_avatar_id);
                relic_index_to_sync.push(idx);
            }
            continue;
        }

        let Some(target_relic_idx) = player
            .relics
            .iter()
            .position(|v| v.get_unique_id() == param.relic_unique_id)
        else {
            continue;
        };

        let slot = player.relics[target_relic_idx].get_slot();
        if param.relic_type != 0 && slot != param.relic_type {
            continue;
        }

        let cur_avatar_relic_idx = player
            .relics
            .iter()
            .position(|r| r.equip_avatar == target_avatar_id && r.get_slot() == slot);
        if cur_avatar_relic_idx == Some(target_relic_idx) {
            continue;
        }

        let previous_target_owner = player.relics[target_relic_idx].equip_avatar;
        previous_owners
            .entry(player.relics[target_relic_idx].internal_uid)
            .or_insert(previous_target_owner);

        // Swap owners when the target avatar already wears a relic in this slot.
        if let Some(cur_avatar_relic_idx) = cur_avatar_relic_idx {
            let previous_cur_owner = player.relics[cur_avatar_relic_idx].equip_avatar;
            previous_owners
                .entry(player.relics[cur_avatar_relic_idx].internal_uid)
                .or_insert(previous_cur_owner);
            avatar_ids_to_sync.push(previous_cur_owner);
            player.relics[cur_avatar_relic_idx].equip_avatar = previous_target_owner;
            relic_index_to_sync.push(cur_avatar_relic_idx);
        }

        avatar_ids_to_sync.push(previous_target_owner);
        player.relics[target_relic_idx].equip_avatar = target_avatar_id;
        avatar_ids_to_sync.push(target_avatar_id);
        relic_index_to_sync.push(target_relic_idx);
    }

    if relic_index_to_sync.is_empty() {
        return None;
    }

    build_sync(
        player,
        &mut ret,
        avatar_ids_to_sync,
        Vec::with_capacity(0),
        relic_index_to_sync,
    );

    Some((ret, previous_owners))
}

fn unequip_relic(
    player: &mut FreesrData,
    req: &TakeOffRelicCsReq,
) -> Option<(PlayerSyncScNotify, BTreeMap<u32, u32>)> {
    let mut ret = PlayerSyncScNotify::default();
    let target_avatar_id = player.avatars.get(&req.avatar_id)?.avatar_id;

    let mut relic_index_to_sync = Vec::new();
    let mut previous_owners = BTreeMap::new();

    for slot in &req.relic_type_list {
        let relics = player
            .relics
            .iter()
            .enumerate()
            .filter(|(_, r)| r.equip_avatar == target_avatar_id && r.get_slot() == *slot)
            .map(|(i, _)| i)
            .collect::<Vec<_>>();

        for relic_idx in &relics {
            previous_owners
                .entry(player.relics[*relic_idx].internal_uid)
                .or_insert(player.relics[*relic_idx].equip_avatar);
            player.relics[*relic_idx].equip_avatar = 0;
        }

        relic_index_to_sync.extend(relics);
    }

    if relic_index_to_sync.is_empty() {
        return None;
    }

    build_sync(
        player,
        &mut ret,
        vec![target_avatar_id],
        Vec::with_capacity(0),
        relic_index_to_sync,
    );

    Some((ret, previous_owners))
}

fn build_sync(
    player: &mut FreesrData,
    ret: &mut PlayerSyncScNotify,
    avatar_ids: Vec<u32>,
    lightcone_indexes: Vec<usize>,
    relic_indexes: Vec<usize>,
) {
    let mut seen_avatars = BTreeSet::new();
    let unique_avatar_ids: Vec<u32> = avatar_ids
        .into_iter()
        .filter(|&id| id != 0 && seen_avatars.insert(id))
        .collect();

    let mc_id = player.main_character as u32;
    let march_id = player.march_type as u32;
    let avatar_list = unique_avatar_ids
        .iter()
        .filter(|&&id| is_active_base_avatar(id, mc_id, march_id))
        .filter_map(|id| player.get_avatar_proto(*id, mc_id, march_id))
        .collect::<Vec<_>>();

    let avatar_path_data_info_list = unique_avatar_ids
        .into_iter()
        .filter_map(|id| player.get_avatar_path_data_proto(id))
        .collect();

    let mut seen_relics = BTreeSet::new();
    let relic_list = relic_indexes
        .into_iter()
        .filter(|&idx| seen_relics.insert(idx))
        .filter_map(|idx| player.relics.get(idx))
        .map(Into::into)
        .collect();

    let mut seen_lightcones = BTreeSet::new();
    let equipment_list = lightcone_indexes
        .into_iter()
        .filter(|&idx| seen_lightcones.insert(idx))
        .filter_map(|idx| player.lightcones.get(idx))
        .map(Into::into)
        .collect();

    ret.avatar_sync = Some(AvatarSync {
        avatar_list,
        avatar_path_data_info_list,
    });
    ret.relic_list = relic_list;
    ret.equipment_list = equipment_list;
}

#[cfg(test)]
mod tests {
    use super::*;
    use common::structs::{
        AvatarData, AvatarJson, BattleConfig, GachaState, Lightcone, MultiPathAvatar, Position,
        Scene, relic::Relic,
    };
    use std::collections::HashMap;

    fn sample_player() -> FreesrData {
        let avatar = |avatar_id: u32| AvatarJson {
            avatar_id,
            data: AvatarData {
                rank: 0,
                skills: HashMap::new(),
                skills_by_anchor_type: HashMap::new(),
            },
            level: 80,
            promotion: 6,
            techniques: Vec::new(),
            sp_value: None,
            sp_max: None,
            enhanced_id: None,
            unlocked_enhanced_id: None,
            dressed_skin_id: 0,
        };
        FreesrData {
            profile_appearance: Default::default(),
            lightcones: vec![
                Lightcone {
                    level: 80,
                    item_id: 23001,
                    equip_avatar: 1201,
                    rank: 1,
                    promotion: 6,
                    internal_uid: 0,
                },
                Lightcone {
                    level: 80,
                    item_id: 23002,
                    equip_avatar: 1202,
                    rank: 1,
                    promotion: 6,
                    internal_uid: 1,
                },
            ],
            relics: vec![
                Relic {
                    level: 15,
                    relic_id: 61151,
                    main_affix_id: 1,
                    sub_affixes: Vec::new(),
                    internal_uid: 0,
                    equip_avatar: 1201,
                },
                Relic {
                    level: 15,
                    relic_id: 61161,
                    main_affix_id: 1,
                    sub_affixes: Vec::new(),
                    internal_uid: 1,
                    equip_avatar: 1202,
                },
            ],
            avatars: HashMap::from([
                (1201, avatar(1201)),
                (1202, avatar(1202)),
                (8006, avatar(8006)),
                (8012, avatar(8012)),
            ]),
            battle_config: BattleConfig::default(),
            lineups: BTreeMap::new(),
            position: Position::default(),
            scene: Scene::default(),
            main_character: MultiPathAvatar::FemaleFinality,
            march_type: MultiPathAvatar::MarchHunt,
            enable_sw_global: Some(true),
            enable_castorice_global: Some(true),
            enable_ex_rank: Some(true),
            challenge_progress: BTreeMap::new(),
            peak_lineups: BTreeMap::new(),
            tierce_lineups: BTreeMap::new(),
            peak_hard_modes: BTreeMap::new(),
            active_peak_id: 0,
            selected_peak_group_id: 0,
            currency_wars_active: false,
            currency_wars_division_id: 0,
            currency_wars_is_overlock: false,
            currency_wars_unique_id: 0,
            challenge_origin_scene: None,
            challenge_origin_position: None,
            challenge_origin_lineups: None,
            challenge_origin_battle_config: None,
            challenge_active_battle_config: None,
            spawned_monsters: Vec::new(),
            spawned_battle_config: None,
            spawned_battle_active: false,
            player_outfits: Vec::new(),
            scene_prop_states: BTreeMap::new(),
            materials: BTreeMap::new(),
            material_inventory_initialized: true,
            gacha_state: GachaState::default(),
        }
    }

    #[test]
    fn lightcone_swap_self_noop_and_unequip_sync_cleanly() {
        let mut player = sample_player();

        // LC internal_uid=0 has non-zero unique_id 3001; internal_uid=1 is 3002.
        assert!(set_lightcone_equipper(&mut player, 1201, 3001).is_none());

        let (pkt, previous) = set_lightcone_equipper(&mut player, 1201, 3002).unwrap();
        assert_eq!(player.lightcones[0].equip_avatar, 1202);
        assert_eq!(player.lightcones[1].equip_avatar, 1201);
        assert_eq!(changed_lightcone_owners(&player, &previous).len(), 2);
        assert_eq!(pkt.equipment_list.len(), 2);
        assert_eq!(pkt.avatar_sync.unwrap().avatar_list.len(), 2);

        let (pkt, previous) = set_lightcone_equipper(&mut player, 1201, 0).unwrap();
        assert_eq!(player.lightcones[1].equip_avatar, 0);
        assert_eq!(changed_lightcone_owners(&player, &previous), BTreeMap::from([(1, 0)]));
        assert_eq!(pkt.equipment_list.len(), 1);
        assert!(set_lightcone_equipper(&mut player, 1201, 0).is_none());
    }

    #[test]
    fn relic_swap_validates_slot_handles_zero_uid_and_dedups_sync() {
        let mut player = sample_player();

        // Relic internal_uid=0 has non-zero unique_id 1; internal_uid=1 is 2.
        assert!(
            equip_relic(
                &mut player,
                &DressRelicAvatarCsReq {
                    avatar_id: 1201,
                    switch_list: vec![DressRelicParam {
                        relic_type: 2, // wrong slot (actual is 1)
                        relic_unique_id: 2,
                    }],
                },
            )
            .is_none()
        );

        // Self-equip is a no-op.
        assert!(
            equip_relic(
                &mut player,
                &DressRelicAvatarCsReq {
                    avatar_id: 1201,
                    switch_list: vec![DressRelicParam {
                        relic_type: 1,
                        relic_unique_id: 1,
                    }],
                },
            )
            .is_none()
        );

        let (pkt, previous) = equip_relic(
            &mut player,
            &DressRelicAvatarCsReq {
                avatar_id: 1201,
                switch_list: vec![DressRelicParam {
                    relic_type: 1,
                    relic_unique_id: 2,
                }],
            },
        )
        .unwrap();
        assert_eq!(player.relics[0].equip_avatar, 1202);
        assert_eq!(player.relics[1].equip_avatar, 1201);
        assert_eq!(changed_relic_owners(&player, &previous).len(), 2);
        assert_eq!(pkt.relic_list.len(), 2);
        let sync = pkt.avatar_sync.unwrap();
        assert_eq!(sync.avatar_list.len(), 2);
        assert_eq!(sync.avatar_path_data_info_list.len(), 2);

        // Passing relic_unique_id == 0 clears that slot in real time.
        let (pkt, previous) = equip_relic(
            &mut player,
            &DressRelicAvatarCsReq {
                avatar_id: 1201,
                switch_list: vec![DressRelicParam {
                    relic_type: 1,
                    relic_unique_id: 0,
                }],
            },
        )
        .unwrap();
        assert_eq!(player.relics[1].equip_avatar, 0);
        assert_eq!(changed_relic_owners(&player, &previous), BTreeMap::from([(1, 0)]));
        assert_eq!(pkt.relic_list.len(), 1);
    }

    #[test]
    fn inactive_multipath_does_not_overwrite_base_avatar_entry() {
        let mut player = sample_player();
        player.lightcones[0].equip_avatar = 8006;
        player.lightcones[1].equip_avatar = 8012;

        let mut pkt = PlayerSyncScNotify::default();
        build_sync(&mut player, &mut pkt, vec![0, 8006, 8012, 8006], vec![0, 1, 0], vec![]);
        let sync = pkt.avatar_sync.unwrap();
        assert_eq!(sync.avatar_list.len(), 1);
        assert_eq!(sync.avatar_list[0].equipment_unique_id, 3002);
        assert_eq!(sync.avatar_path_data_info_list.len(), 2);
        assert_eq!(pkt.equipment_list.len(), 2);
    }

    #[test]
    fn get_big_data_recommend_decodes_observed_4851_lc_switch_packet() {
        let raw = [0x28, 0x01, 0x58, 0xc1, 0x0c];
        let req = GetBigDataRecommendCsReq::decode(&raw[..]).unwrap();
        assert_eq!(req.big_data_recommend_type, 1);
        assert_eq!(req.equip_avatar, 1601);
        assert_eq!(GetBigDataRecommendCsReq::CMD_ID, 2426);
        assert_eq!(GetBigDataRecommendScRsp::CMD_ID, 2402);
        assert_eq!(RelicSmartWearGetPinRelicCsReq::CMD_ID, 8268);
        assert_eq!(RelicSmartWearGetPinRelicScRsp::CMD_ID, 8252);
        assert_eq!(RelicSmartWearGetPlanCsReq::CMD_ID, 8269);
        assert_eq!(RelicSmartWearGetPlanScRsp::CMD_ID, 8264);
        assert_eq!(RelicPresetGetPlanCsReq::CMD_ID, 9859);
        assert_eq!(RelicPresetGetPlanScRsp::CMD_ID, 9854);
    }
}
