use super::*;

// This local server has no rotating event calendar, so keep supported panels active.
const ENDGAME_ACTIVITY_SCHEDULE_END_TIME: i64 = 4_102_444_800;

fn endgame_activity_schedule_response() -> anyhow::Result<GetActivityScheduleConfigScRsp> {
    let schedule_data = common::resources::load_endgame_activity_schedules()?
        .into_iter()
        .map(|(activity_id, panel_id)| ActivityScheduleData {
            activity_id,
            panel_id,
            begin_time: 0,
            end_time: ENDGAME_ACTIVITY_SCHEDULE_END_TIME,
        })
        .collect();

    Ok(GetActivityScheduleConfigScRsp {
        retcode: 0,
        schedule_data,
    })
}

pub async fn on_get_activity_schedule_config_cs_req(
    _session: &mut PlayerSession,
    _req: &GetActivityScheduleConfigCsReq,
    res: &mut GetActivityScheduleConfigScRsp,
) {
    match endgame_activity_schedule_response() {
        Ok(response) => *res = response,
        Err(error) => {
            tracing::error!("Unable to build endgame activity schedules: {error:#}");
            res.retcode = 2801;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::endgame_activity_schedule_response;

    #[test]
    fn schedule_response_advertises_aa_and_currency_wars() {
        let response = endgame_activity_schedule_response()
            .expect("endgame schedule data should load from resources");
        let schedules = response
            .schedule_data
            .iter()
            .map(|schedule| (schedule.activity_id, schedule.panel_id))
            .collect::<Vec<_>>();

        assert_eq!(response.retcode, 0);
        assert!(schedules.contains(&(2_100_101, 21_001)));
        assert!(schedules.contains(&(2_101_301, 21_001)));
        assert!(schedules.contains(&(7_100_101, 71_001)));
        assert!(schedules.contains(&(7_110_101, 71_101)));
    }
}
