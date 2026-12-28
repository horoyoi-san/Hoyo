use std::collections::HashMap;

use common::{
    sr_tools::FreesrData,
    structs::{AvatarJson, GachaState, Lightcone, avatar::AvatarData},
};

use super::*;

const STANDARD_GACHA_ID: u32 = 1001;
const REGULAR_PASS_ID: u32 = 101;
const SPECIAL_PASS_ID: u32 = 102;
const STELLAR_JADE_ID: u32 = 1;
const JADE_PER_PULL: u32 = 160;
const MAX_PULL_COUNT: u32 = 10;
pub const STANDARD_GACHA_TYPE: u32 = 1;

const FIVE_STAR_AVATARS: [u32; 7] = [1003, 1004, 1101, 1104, 1107, 1209, 1211];
const FIVE_STAR_LIGHTCONES: [u32; 13] = [
    23000, 23002, 23003, 23004, 23005, 23012, 23013, 24000, 24001, 24002, 24003, 24004, 24005,
];
const FOUR_STAR_AVATARS: [u32; 17] = [
    1001, 1002, 1008, 1009, 1013, 1103, 1105, 1106, 1108, 1109, 1110, 1111, 1201, 1202, 1206, 1207,
    1210,
];
const FOUR_STAR_LIGHTCONES: [u32; 20] = [
    21000, 21001, 21002, 21003, 21004, 21005, 21006, 21007, 21008, 21009, 21010, 21011, 21012,
    21013, 21014, 21015, 21016, 21017, 21018, 21019,
];
const THREE_STAR_LIGHTCONES: [u32; 16] = [
    20000, 20001, 20002, 20003, 20004, 20005, 20006, 20007, 20008, 20009, 20010, 20011, 20012,
    20013, 20014, 20015,
];

fn standard_pull_cost(state: &GachaState, count: u32) -> Option<(u32, u32)> {
    if !(1..=MAX_PULL_COUNT).contains(&count) {
        return None;
    }

    let pass_cost = state.regular_passes.min(count);
    let jade_cost = count.checked_sub(pass_cost)?.checked_mul(JADE_PER_PULL)?;
    (state.stellar_jade >= jade_cost).then_some((pass_cost, jade_cost))
}

fn pick(pool: &[u32], mut roll: impl FnMut() -> u32) -> u32 {
    pool[roll() as usize % pool.len()]
}

fn roll_standard_item(state: &mut GachaState, mut roll: impl FnMut() -> u32) -> u32 {
    state.standard_five_star_pity = state.standard_five_star_pity.saturating_add(1);
    state.standard_four_star_pity = state.standard_four_star_pity.saturating_add(1);

    let five_star_rate = if state.standard_five_star_pity >= 90 {
        10_000
    } else if state.standard_five_star_pity >= 74 {
        (60 + (state.standard_five_star_pity - 73) * 600).min(10_000)
    } else {
        60
    };
    if roll() % 10_000 < five_star_rate {
        state.standard_five_star_pity = 0;
        state.standard_four_star_pity = 0;
        let pool = FIVE_STAR_AVATARS
            .iter()
            .chain(FIVE_STAR_LIGHTCONES.iter())
            .copied()
            .collect::<Vec<_>>();
        return pick(&pool, roll);
    }

    if state.standard_four_star_pity >= 10 || roll() % 10_000 < 510 {
        state.standard_four_star_pity = 0;
        let pool = FOUR_STAR_AVATARS
            .iter()
            .chain(FOUR_STAR_LIGHTCONES.iter())
            .copied()
            .collect::<Vec<_>>();
        return pick(&pool, roll);
    }

    pick(&THREE_STAR_LIGHTCONES, roll)
}

fn new_avatar(avatar_id: u32) -> AvatarJson {
    AvatarJson {
        avatar_id,
        data: AvatarData {
            rank: 0,
            skills: HashMap::new(),
            skills_by_anchor_type: HashMap::new(),
        },
        level: 1,
        promotion: 0,
        techniques: Vec::new(),
        sp_value: None,
        sp_max: None,
        enhanced_id: None,
        unlocked_enhanced_id: None,
        dressed_skin_id: 0,
    }
}

fn grant_gacha_item(player: &mut FreesrData, item_id: u32) -> bool {
    if FIVE_STAR_AVATARS.contains(&item_id) || FOUR_STAR_AVATARS.contains(&item_id) {
        let is_new = !player.avatars.contains_key(&item_id);
        let avatar = player
            .avatars
            .entry(item_id)
            .or_insert_with(|| new_avatar(item_id));
        if !is_new {
            avatar.data.rank = avatar.data.rank.saturating_add(1).min(6);
        }
        player
            .gacha_state
            .awarded_avatars
            .insert(item_id, avatar.clone());
        return is_new;
    }

    if let Some(lightcone) = player
        .lightcones
        .iter_mut()
        .find(|lightcone| lightcone.item_id == item_id)
    {
        lightcone.rank = lightcone.rank.saturating_add(1).min(5);
        player
            .gacha_state
            .awarded_lightcones
            .insert(lightcone.internal_uid, lightcone.clone());
        return false;
    }

    let internal_uid = player
        .lightcones
        .iter()
        .map(|lightcone| lightcone.internal_uid)
        .max()
        .unwrap_or_default()
        .saturating_add(1)
        .max(1);
    let lightcone = Lightcone {
        level: 1,
        item_id,
        equip_avatar: 0,
        rank: 1,
        promotion: 0,
        internal_uid,
    };
    player.lightcones.push(lightcone.clone());
    player
        .gacha_state
        .awarded_lightcones
        .insert(internal_uid, lightcone);
    false
}

fn gacha_player_sync(player: &FreesrData) -> PlayerSyncScNotify {
    PlayerSyncScNotify {
        material_list: vec![
            Material {
                tid: REGULAR_PASS_ID,
                num: player.gacha_state.regular_passes,
                ..Default::default()
            },
            Material {
                tid: SPECIAL_PASS_ID,
                num: player.gacha_state.special_passes,
                ..Default::default()
            },
            Material {
                tid: STELLAR_JADE_ID,
                num: player.gacha_state.stellar_jade,
                ..Default::default()
            },
        ],
        equipment_list: player.lightcones.iter().map(Into::into).collect(),
        avatar_sync: Some(AvatarSync {
            avatar_list: player
                .avatars
                .values()
                .map(|avatar| {
                    avatar.to_avatar_proto(
                        player
                            .lightcones
                            .iter()
                            .find(|lightcone| lightcone.equip_avatar == avatar.avatar_id),
                        player.main_character as u32,
                        player.march_type as u32,
                    )
                })
                .collect(),
            avatar_path_data_info_list: player
                .avatars
                .values()
                .map(|avatar| {
                    avatar.to_avatar_path_data_proto(
                        player
                            .lightcones
                            .iter()
                            .find(|lightcone| lightcone.equip_avatar == avatar.avatar_id),
                        player
                            .relics
                            .iter()
                            .filter(|relic| relic.equip_avatar == avatar.avatar_id)
                            .collect(),
                    )
                })
                .collect(),
        }),
        ..Default::default()
    }
}

pub fn standard_gacha_ceiling(avatars: &HashMap<u32, AvatarJson>) -> GachaCeiling {
    GachaCeiling {
        ceiling_num: 300,
        avatar_list: FIVE_STAR_AVATARS
            .iter()
            .map(|avatar_id| GachaCeilingAvatar {
                avatar_id: *avatar_id,
                repeated_cnt: avatars
                    .get(avatar_id)
                    .map(|avatar| avatar.data.rank)
                    .unwrap_or_default(),
            })
            .collect(),
        ..Default::default()
    }
}

pub async fn on_get_gacha_info_cs_req(
    session: &mut PlayerSession,
    _req: &GetGachaInfoCsReq,
    res: &mut GetGachaInfoScRsp,
) {
    let Some(player) = session.json_data.get() else {
        res.retcode = 2806;
        return;
    };

    res.gacha_random = rand::random_range(1..u32::MAX);
    res.gacha_info_list = vec![GachaInfo {
        end_time: 1_924_992_000,
        begin_time: 0,
        gacha_ceiling: Some(standard_gacha_ceiling(&player.avatars)),
        prize_item_list: FIVE_STAR_AVATARS.to_vec(),
        item_detail_list: FIVE_STAR_AVATARS
            .iter()
            .chain(FIVE_STAR_LIGHTCONES.iter())
            .chain(FOUR_STAR_AVATARS.iter())
            .chain(FOUR_STAR_LIGHTCONES.iter())
            .chain(THREE_STAR_LIGHTCONES.iter())
            .copied()
            .collect(),
        gacha_id: STANDARD_GACHA_ID,
        ..Default::default()
    }];
}

pub async fn on_do_gacha_cs_req(
    session: &mut PlayerSession,
    req: &DoGachaCsReq,
    res: &mut DoGachaScRsp,
) {
    res.gacha_id = req.gacha_id;
    res.gacha_num = req.gacha_num;
    if req.gacha_id != STANDARD_GACHA_ID {
        res.retcode = 1;
        return;
    }

    let sync = {
        let Some(player) = session.json_data.get_mut() else {
            res.retcode = 2806;
            return;
        };
        let Some((pass_cost, jade_cost)) = standard_pull_cost(&player.gacha_state, req.gacha_num)
        else {
            res.retcode = 1;
            return;
        };

        player.gacha_state.regular_passes -= pass_cost;
        player.gacha_state.stellar_jade -= jade_cost;
        for _ in 0..req.gacha_num {
            let item_id =
                roll_standard_item(&mut player.gacha_state, || rand::random_range(0..10_000));
            let is_new = grant_gacha_item(player, item_id);
            res.gacha_item_list.push(GachaItem {
                is_new,
                gacha_item: Some(Item {
                    item_id,
                    num: 1,
                    ..Default::default()
                }),
                token_item: Some(ItemList::default()),
                transfer_item_list: Some(ItemList::default()),
            });
        }
        player.save_persistent().await;
        gacha_player_sync(player)
    };

    if let Err(error) = session.queue_response_followup(sync) {
        tracing::error!("Unable to queue gacha inventory sync: {error:#}");
    }
}

#[cfg(test)]
mod tests {
    use super::{
        FIVE_STAR_AVATARS, FIVE_STAR_LIGHTCONES, FOUR_STAR_AVATARS, new_avatar, roll_standard_item,
        standard_gacha_ceiling, standard_pull_cost,
    };
    use common::structs::GachaState;
    use std::collections::HashMap;

    #[test]
    fn standard_pulls_consume_passes_before_jade() {
        let mut state = GachaState::default();
        assert_eq!(standard_pull_cost(&state, 10), Some((10, 0)));

        state.regular_passes = 2;
        state.stellar_jade = 1_280;
        assert_eq!(standard_pull_cost(&state, 10), Some((2, 1_280)));
        assert_eq!(standard_pull_cost(&state, 11), None);
        assert_eq!(standard_pull_cost(&state, 10), Some((2, 1_280)));
    }

    #[test]
    fn standard_hard_pity_guarantees_a_five_star() {
        let mut state = GachaState {
            standard_five_star_pity: 89,
            ..Default::default()
        };

        let item_id = roll_standard_item(&mut state, || 9_999);

        assert!(FIVE_STAR_AVATARS.contains(&item_id) || FIVE_STAR_LIGHTCONES.contains(&item_id));
        assert_eq!(state.standard_five_star_pity, 0);
    }

    #[test]
    fn standard_four_star_guarantee_resets_its_counter() {
        let mut state = GachaState {
            standard_four_star_pity: 9,
            ..Default::default()
        };

        let item_id = roll_standard_item(&mut state, || 9_999);

        assert!(FOUR_STAR_AVATARS.contains(&item_id) || (21_000..22_000).contains(&item_id));
        assert_eq!(state.standard_four_star_pity, 0);
    }

    #[test]
    fn standard_ceiling_lists_five_star_avatar_duplicates() {
        let mut avatars = HashMap::from([(1003, new_avatar(1003))]);
        let avatar = avatars.get_mut(&1003).unwrap();
        avatar.data.rank = 2;

        let ceiling = standard_gacha_ceiling(&avatars);

        assert_eq!(ceiling.ceiling_num, 300);
        assert_eq!(
            ceiling
                .avatar_list
                .iter()
                .find(|avatar| avatar.avatar_id == 1003)
                .unwrap()
                .repeated_cnt,
            2
        );
    }
}
