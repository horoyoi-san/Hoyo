use super::*;

use common::resources::PROFILE_CATALOG;
use common::structs::avatar::MultiPathAvatar;
use std::collections::{BTreeMap, BTreeSet};

fn profile_head_icons(resource_icons: &BTreeSet<u32>) -> BTreeSet<u32> {
    let mut icons = resource_icons.clone();
    icons.extend(
        super::BASE_AVATAR_IDS
            .into_iter()
            .chain(
                MultiPathAvatar::to_vec()
                    .into_iter()
                    .map(|avatar| avatar as u32),
            )
            .map(|avatar_id| 200_000 + avatar_id),
    );
    icons
}
const UI_TEXT_CONFIG_PATH: &str = "UID_Custom.json";

#[derive(serde::Deserialize, serde::Serialize)]
#[serde(default)]
struct UiTextConfig {
    beta_text: String,
    version_text: String,
}

impl Default for UiTextConfig {
    fn default() -> Self {
        Self {
            beta_text: String::from(
                "<color=#0bffe0>Horoyoi-san ඞ</color> | <color=#efff66>Stellaron Hunters</color>",
            ),
            version_text: String::from(
                "เวอร์ชันปัจจุบันคือเวอร์ชันทดสอบ ซึ่งไม่ได้บ่งบอกถึงคุณภาพสุดท้ายของเกม <color=#FF0000>Ho</color><color=#FF7F00>nk</color><color=#FFFF00>ai</color> <color=#00FF00>St</color><color=#0000FF>ar</color> <color=#ff0be1>GAY</color>",
            ),
        }
    }
}

fn lua_string_literal(value: &str) -> String {
    let mut literal = String::from("\"");
    for character in value.chars() {
        match character {
            '\\' => literal.push_str("\\\\"),
            '"' => literal.push_str("\\\""),
            '\n' => literal.push_str("\\n"),
            '\r' => literal.push_str("\\r"),
            '\t' => literal.push_str("\\t"),
            character if character.is_control() && (character as u32) <= 255 => {
                literal.push_str(&format!("\\{:03}", character as u32));
            }
            character => literal.push(character),
        }
    }
    literal.push('"');
    literal
}

fn build_ui_text_script(config: &UiTextConfig) -> String {
    let beta_text = lua_string_literal(&config.beta_text);
    let version_text = lua_string_literal(&config.version_text);
    format!(
        r#"local function beta_text(obj)
    local gameObject = CS.UnityEngine.GameObject.Find("UIRoot/AboveDialog/BetaHintDialog(Clone)")
    if gameObject then
        local textComponent = gameObject:GetComponentInChildren(typeof(CS.RPG.Client.LocalizedText))
        if textComponent then
            textComponent.text = {beta_text}
        end
    end
end

local function version_text(obj)
    local gameObject = CS.UnityEngine.GameObject.Find("VersionText")
    if gameObject then
        local textComponent = gameObject:GetComponentInChildren(typeof(CS.RPG.Client.LocalizedText))
        if textComponent then
            textComponent.text = {version_text}
        end
    end
end

version_text()
beta_text()"#
    )
}

// Pure Fiction has no round after 2026-12-22 in the 4.8.51 tables. 2031-01-01.
const ENDGAME_ROUND_EXTENDED_END_TIME: u64 = 1_924_992_000;
const ENDGAME_SCHEDULE_SCRIPT: &str = include_str!("endgame_schedule.lua");
const AA_ROUND_SYNC_SCRIPT: &str = include_str!("aa_round_sync.lua");

fn build_aa_round_sync_script(desired_group: u32, deferred: bool) -> String {
    let revision = lua_string_literal(&format!("aa-group-{desired_group}"));
    format!(
        "\n_G.__GAC_AA_ROUND_REFRESH={{desired_group={desired_group},revision={revision},deferred={deferred}}}\n{AA_ROUND_SYNC_SCRIPT}"
    )
}

fn build_endgame_schedule_script(modes: &BTreeMap<String, Vec<u32>>, now: u64) -> String {
    let modes = modes
        .iter()
        .map(|(mode, groups)| {
            let groups = groups
                .iter()
                .map(u32::to_string)
                .collect::<Vec<_>>()
                .join(",");
            format!("[{}]={{{groups}}}", lua_string_literal(mode))
        })
        .collect::<Vec<_>>()
        .join(",");
    format!(
        "\n_G.__ENDGAME_SCHEDULE={{now={now},until_time={ENDGAME_ROUND_EXTENDED_END_TIME},modes={{{modes}}}}}\n{ENDGAME_SCHEDULE_SCRIPT}"
    )
}

async fn load_ui_text_config() -> UiTextConfig {
    match tokio::fs::read_to_string(UI_TEXT_CONFIG_PATH).await {
        Ok(contents) => match serde_json::from_str(&contents) {
            Ok(config) => config,
            Err(err) => {
                tracing::warn!(
                    "Could not parse {UI_TEXT_CONFIG_PATH}; using built-in UI text: {err}"
                );
                UiTextConfig::default()
            }
        },
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => {
            let config = UiTextConfig::default();
            match serde_json::to_string_pretty(&config) {
                Ok(contents) => match tokio::fs::write(UI_TEXT_CONFIG_PATH, contents).await {
                    Ok(()) => tracing::info!("Created default {UI_TEXT_CONFIG_PATH}"),
                    Err(write_err) => tracing::warn!(
                        "Could not create {UI_TEXT_CONFIG_PATH}; using built-in UI text: {write_err}"
                    ),
                },
                Err(serialize_err) => tracing::warn!(
                    "Could not serialize default {UI_TEXT_CONFIG_PATH}: {serialize_err}"
                ),
            }
            config
        }
        Err(err) => {
            tracing::warn!("Could not read {UI_TEXT_CONFIG_PATH}; using built-in UI text: {err}");
            UiTextConfig::default()
        }
    }
}

pub async fn on_get_player_board_data_cs_req(
    session: &mut PlayerSession,
    _req: &GetPlayerBoardDataCsReq,
    res: &mut GetPlayerBoardDataScRsp,
) {
    let Some(player) = session.json_data.get() else {
        res.retcode = Retcode::RetPlayerDataError as u32;
        return;
    };
    let catalog = match PROFILE_CATALOG.as_ref() {
        Ok(catalog) => catalog,
        Err(error) => {
            tracing::error!("Unable to load profile catalog: {error:#}");
            res.retcode = Retcode::RetFail as u32;
            return;
        }
    };
    res.kninldpflma = profile_head_icons(&catalog.head_icons)
        .into_iter()
        .map(|id| HeadIconData { id })
        .collect();
    res.current_head_icon_id = player.profile_appearance.head_icon_id;
    res.current_personal_card_id = player.profile_appearance.personal_card_id;
    res.kjaabdabljj = catalog.head_frames.iter().copied().collect();
    res.jjddekiaofc = catalog.personal_cards.iter().copied().collect();
    tracing::info!(
        head_icons = res.kninldpflma.len(),
        head_frames = res.kjaabdabljj.len(),
        personal_cards = res.jjddekiaofc.len(),
        "Sending profile unlocks"
    );
    res.head_frame_info = Some(Default::default());
    res.nbiejklenob = Some(Default::default());
}

pub async fn on_set_head_icon_cs_req(
    session: &mut PlayerSession,
    req: &SetHeadIconCsReq,
    res: &mut SetHeadIconScRsp,
) {
    let Some(player) = session.json_data.get_mut() else {
        res.retcode = Retcode::RetPlayerDataError as u32;
        return;
    };
    res.current_head_icon_id = player.profile_appearance.head_icon_id;
    let Ok(catalog) = PROFILE_CATALOG.as_ref() else {
        res.retcode = Retcode::RetFail as u32;
        return;
    };
    if !profile_head_icons(&catalog.head_icons).contains(&req.id) {
        res.retcode = Retcode::RetPlayerBoardHeadIconNotExist as u32;
        return;
    }
    let previous = player.profile_appearance.head_icon_id;
    player.profile_appearance.head_icon_id = req.id;
    if let Err(error) = player.save_persistent_checked().await {
        player.profile_appearance.head_icon_id = previous;
        tracing::error!("Unable to save profile icon: {error:#}");
        res.retcode = Retcode::RetFail as u32;
        return;
    }
    res.current_head_icon_id = req.id;
}

pub async fn on_get_phone_data_cs_req(
    session: &mut PlayerSession,
    _req: &GetPhoneDataCsReq,
    res: &mut GetPhoneDataScRsp,
) {
    let Some(player) = session.json_data.get() else {
        res.retcode = Retcode::RetPlayerDataError as u32;
        return;
    };
    let Ok(catalog) = PROFILE_CATALOG.as_ref() else {
        res.retcode = Retcode::RetFail as u32;
        return;
    };
    res.cur_chat_bubble = player.profile_appearance.chat_bubble_id;
    res.owned_chat_bubbles = catalog.chat_bubbles.iter().copied().collect();
    res.cur_phone_theme = player.profile_appearance.phone_theme_id;
    res.owned_phone_themes = catalog.phone_themes.iter().copied().collect();
    tracing::info!(
        chat_bubbles = res.owned_chat_bubbles.len(),
        phone_themes = res.owned_phone_themes.len(),
        "Sending phone customization unlocks"
    );
}

pub async fn on_set_personal_card_cs_req(
    session: &mut PlayerSession,
    req: &SetPersonalCardCsReq,
    res: &mut SetPersonalCardScRsp,
) {
    let Some(player) = session.json_data.get_mut() else {
        res.retcode = Retcode::RetPlayerDataError as u32;
        return;
    };
    res.current_personal_card_id = player.profile_appearance.personal_card_id;
    let Ok(catalog) = PROFILE_CATALOG.as_ref() else {
        res.retcode = Retcode::RetFail as u32;
        return;
    };
    if !catalog.personal_cards.contains(&req.id) {
        res.retcode = Retcode::RetPlayerBoardPersonalCardNotExist as u32;
        return;
    }
    let previous = player.profile_appearance.personal_card_id;
    player.profile_appearance.personal_card_id = req.id;
    if let Err(error) = player.save_persistent_checked().await {
        player.profile_appearance.personal_card_id = previous;
        tracing::error!("Unable to save personal card: {error:#}");
        res.retcode = Retcode::RetFail as u32;
        return;
    }
    res.current_personal_card_id = req.id;
}

pub async fn on_select_chat_bubble_cs_req(
    session: &mut PlayerSession,
    req: &SelectChatBubbleCsReq,
    res: &mut SelectChatBubbleScRsp,
) {
    let Some(player) = session.json_data.get_mut() else {
        res.retcode = Retcode::RetPlayerDataError as u32;
        return;
    };
    res.cur_chat_bubble = player.profile_appearance.chat_bubble_id;
    let Ok(catalog) = PROFILE_CATALOG.as_ref() else {
        res.retcode = Retcode::RetFail as u32;
        return;
    };
    if !catalog.chat_bubbles.contains(&req.bubble_id) {
        res.retcode = Retcode::RetChatBubbleIdError as u32;
        return;
    }
    let previous = player.profile_appearance.chat_bubble_id;
    player.profile_appearance.chat_bubble_id = req.bubble_id;
    if let Err(error) = player.save_persistent_checked().await {
        player.profile_appearance.chat_bubble_id = previous;
        tracing::error!("Unable to save chat bubble: {error:#}");
        res.retcode = Retcode::RetFail as u32;
        return;
    }
    res.cur_chat_bubble = req.bubble_id;
}

pub async fn on_select_phone_theme_cs_req(
    session: &mut PlayerSession,
    req: &SelectPhoneThemeCsReq,
    res: &mut SelectPhoneThemeScRsp,
) {
    let Some(player) = session.json_data.get_mut() else {
        res.retcode = Retcode::RetPlayerDataError as u32;
        return;
    };
    res.cur_phone_theme = player.profile_appearance.phone_theme_id;
    let Ok(catalog) = PROFILE_CATALOG.as_ref() else {
        res.retcode = Retcode::RetFail as u32;
        return;
    };
    if !catalog.phone_themes.contains(&req.theme_id) {
        res.retcode = Retcode::RetPhoneThemeIdError as u32;
        return;
    }
    let previous = player.profile_appearance.phone_theme_id;
    player.profile_appearance.phone_theme_id = req.theme_id;
    if let Err(error) = player.save_persistent_checked().await {
        player.profile_appearance.phone_theme_id = previous;
        tracing::error!("Unable to save phone theme: {error:#}");
        res.retcode = Retcode::RetFail as u32;
        return;
    }
    res.cur_phone_theme = req.theme_id;
}

pub async fn on_get_basic_info_cs_req(
    _session: &mut PlayerSession,
    _body: &GetBasicInfoCsReq,
    res: &mut GetBasicInfoScRsp,
) {
    res.player_setting_info = Some(PlayerSettingInfo::default());
    res.gender = Gender::Woman as u32;
    res.is_gender_set = true;
}

pub async fn on_player_heart_beat_cs_req(
    session: &mut PlayerSession,
    body: &PlayerHeartBeatCsReq,
    res: &mut PlayerHeartBeatScRsp,
) {
    res.client_time_ms = body.client_time_ms;
    res.server_time_ms = body.client_time_ms;
    let ui_text = load_ui_text_config().await;
    let mut script = build_ui_text_script(&ui_text);
    match common::resources::SCHEDULED_CHALLENGE_GROUPS.as_ref() {
        Ok(modes) => script.push_str(&build_endgame_schedule_script(
            modes,
            res.server_time_ms / 1000,
        )),
        Err(error) => tracing::error!("Unable to load endgame schedules: {error:#}"),
    }
    if let Some(player) = session.json_data.get() {
        let groups = super::battle::configured_peak_group_ids();
        let desired_group = super::battle::resolve_current_peak_group_id(
            &groups,
            player.selected_peak_group_id,
            player.active_peak_id,
        );
        if desired_group != 0 {
            let deferred = player.active_peak_id != 0 || player.challenge_origin_scene.is_some();
            script.push_str(&build_aa_round_sync_script(desired_group, deferred));
        }
    }
    res.download_data = Some(ClientDownloadData {
        version: 51,
        time: res.server_time_ms as i64,
        data: script.into_bytes(),
        ..Default::default()
    });
    if let Err(err) = session.sync_player_if_data_changed().await {
        tracing::error!("Failed to auto-sync changed freesr-data.json: {err:#}");
    }
}

pub async fn on_player_login_finish_cs_req(
    session: &mut PlayerSession,
    _req: &PlayerLoginFinishCsReq,
    _res: &mut PlayerLoginFinishScRsp,
) -> Result<()> {
    let content_package_list: Vec<ContentPackageInfo> = common::resources::CONTENT_PACKAGE_IDS
        .as_ref()
        .map_err(|error| anyhow::anyhow!("Unable to load ContentPackageConfig: {error:#}"))?
        .iter()
        .copied()
        .map(|content_id| ContentPackageInfo {
            status: ContentPackageStatus::Finished.into(),
            content_id,
        })
        .collect();
    tracing::info!(
        "Sending content package sync notification for {} packages",
        content_package_list.len()
    );

    session
        .send(ContentPackageSyncDataScNotify {
            data: Some(ContentPackageData {
                content_package_list,
                ..Default::default()
            }),
        })
        .await?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn endgame_schedule_script_names_every_mode() {
        let modes = common::resources::SCHEDULED_CHALLENGE_GROUPS
            .as_ref()
            .expect("challenge group tables should load");
        let script = build_endgame_schedule_script(modes, 1_798_000_000);

        assert!(
            script.starts_with("\n_G.__ENDGAME_SCHEDULE={now=1798000000,until_time=1924992000,")
        );
        for mode in ["Memory", "Story", "Boss"] {
            assert!(
                script.contains(&format!("[\"{mode}\"]={{")),
                "{mode} is missing"
            );
        }
        assert!(modes["Story"].contains(&2029));
    }

    #[test]
    fn aa_round_sync_script_sets_refresh_payload() {
        let script = build_aa_round_sync_script(3, true);
        assert!(script.starts_with(
            "\n_G.__GAC_AA_ROUND_REFRESH={desired_group=3,revision=\"aa-group-3\",deferred=true}\n"
        ));
        assert!(script.contains("SendModuleInitRequest"));
        assert!(script.contains("CurrentPeakGroupID"));
    }

    #[test]
    fn phone_theme_catalog_contains_default_and_all_themes() {
        let catalog = PROFILE_CATALOG.as_ref().expect("profile catalog should load");
        assert!(catalog.phone_themes.contains(&221000));
        assert!(catalog.phone_themes.len() >= 14);
    }
}
