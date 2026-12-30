use super::*;

/// Quests the client checks before it shows or opens Anomaly Arbitration (`ConstValueClient`):
/// - 2200506 `ChallengePeak_Pre_Quest` and 2200512 `ChallengePeak_Pre_Quest_After_Horiz`: the mode is unlocked.
/// - 4080203 `ChallengePeak_Pre_GameplayGuide_Quest`: the mode is listed under Treasures Lightward.
const AA_UNLOCK_QUEST_IDS: [u32; 3] = [2200506, 2200512, 4080203];

fn finished_main_mission_ids(requested_ids: &[u32]) -> Vec<u32> {
    let mut ids = requested_ids.to_vec();
    match common::resources::CONTENT_PACKAGE_MAIN_MISSION_IDS.as_ref() {
        Ok(package_mission_ids) => ids.extend_from_slice(package_mission_ids),
        Err(error) => {
            tracing::error!("Unable to load content package mission IDs: {error:#}");
        }
    }
    match common::resources::UNLOCK_MAIN_MISSION_IDS.as_ref() {
        Ok(unlock_mission_ids) => ids.extend_from_slice(unlock_mission_ids),
        Err(error) => {
            tracing::error!("Unable to load map and endgame unlock mission IDs: {error:#}");
        }
    }
    ids.retain(|id| *id != 0);
    ids.sort_unstable();
    ids.dedup();
    ids
}

fn finished_quest_data() -> Vec<Quest> {
    AA_UNLOCK_QUEST_IDS
        .into_iter()
        .map(|id| Quest {
            id,
            progress: 1,
            status: QuestStatus::QuestFinish.into(),
            ..Default::default()
        })
        .collect()
}

pub async fn on_get_mission_status_cs_req(
    _session: &mut PlayerSession,
    body: &GetMissionStatusCsReq,
    res: &mut GetMissionStatusScRsp,
) {
    res.finished_main_mission_id_list = finished_main_mission_ids(&body.main_mission_id_list);
    res.curversion_finished_main_mission_id_list = res.finished_main_mission_id_list.clone();
    res.sub_mission_status_list = body
        .sub_mission_id_list
        .iter()
        .filter(|id| **id != 0)
        .map(|id| Mission {
            id: *id,
            progress: 1,
            status: MissionStatus::MissionFinish.into(),
        })
        .collect();
}

// The client reads unlock conditions it never asks about in GetMissionStatus from
// this response, so an empty one keeps maps and endgame modes locked.
pub async fn on_get_mission_data_cs_req(
    _session: &mut PlayerSession,
    _body: &GetMissionDataCsReq,
    res: &mut GetMissionDataScRsp,
) {
    res.finished_main_mission_id_list = finished_main_mission_ids(&[]);
}

pub async fn on_get_quest_data_cs_req(
    _session: &mut PlayerSession,
    _body: &GetQuestDataCsReq,
    res: &mut GetQuestDataScRsp,
) {
    res.quest_list = finished_quest_data();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finished_missions_include_package_missions_and_deduplicate_requests() {
        let ids = finished_main_mission_ids(&[1054600, 1234, 1234]);

        assert!(ids.windows(2).all(|pair| pair[0] < pair[1]));
        assert_eq!(ids.iter().filter(|id| **id == 1234).count(), 1);
        assert!(ids.contains(&1054600));
        assert!(ids.contains(&1054800));
        assert!(ids.contains(&4020103), "endgame modes should be unlocked");
    }

    #[test]
    fn quest_data_marks_aa_prerequisites_finished() {
        let quest_list = finished_quest_data();

        let ids = quest_list.iter().map(|quest| quest.id).collect::<Vec<_>>();
        assert_eq!(ids, [2200506, 2200512, 4080203]);
        assert!(
            quest_list
                .iter()
                .all(|quest| quest.status == QuestStatus::QuestFinish as i32)
        );
    }
}
