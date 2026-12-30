use anyhow::Result;
use paste::paste;
use std::collections::HashMap;
use tracing::Instrument;

use proto::*;

use super::PlayerSession;
use super::handlers::*;

async fn send_profile_selection_response<M: prost::Message>(
    session: &mut PlayerSession,
    response: M,
    cmd_id_env: &str,
) -> Result<()> {
    let cmd_id = std::env::var(cmd_id_env)
        .ok()
        .and_then(|id| id.parse::<u16>().ok())
        .filter(|id| *id != 0);
    let Some(cmd_id) = cmd_id else {
        tracing::warn!(
            "Profile selection processed but response ID is unavailable; set {cmd_id_env} for this client version"
        );
        return Ok(());
    };
    let mut body = Vec::new();
    response.encode(&mut body)?;
    session
        .send_raw(NetPacket {
            cmd_type: cmd_id,
            head: Vec::new(),
            body,
        })
        .await
}

const HEAD_MAGIC: u32 = 0x9D74C714;
const TAIL_MAGIC: u32 = 0xD7A152C8;
const SET_CLIENT_PAUSED_CS_REQ_CMD_ID: u16 = 1426;
const SET_CLIENT_PAUSED_SC_RSP_CMD_ID: u16 = 1455;
const SCENE_UPDATE_POSITION_VERSION_NOTIFY_CMD_ID: u16 = 1474;
const SCENE_CAST_SKILL_COST_MP_CS_REQ_CMD_ID: u16 = 1437;
const SCENE_CAST_SKILL_COST_MP_SC_RSP_CMD_ID: u16 = 1454;
const QUICK_START_COCOON_STAGE_CS_REQ_CMD_ID: u16 = 1360;
const QUICK_START_COCOON_STAGE_SC_RSP_CMD_ID: u16 = 1304;
const GET_UNLOCK_TELEPORT_CS_REQ_CMD_ID: u16 = 1489;
const GET_UNLOCK_TELEPORT_SC_RSP_CMD_ID: u16 = 1448;
const GET_LINEUP_AVATAR_DATA_CS_REQ_CMD_ID: u16 = 774;
const GET_LINEUP_AVATAR_DATA_SC_RSP_CMD_ID: u16 = 735;
const GET_GACHA_CEILING_CS_REQ_COMPAT_CMD_ID: u16 = 1960;
const GET_GACHA_CEILING_SC_RSP_COMPAT_CMD_ID: u16 = 1904;
const DO_GACHA_CS_REQ_COMPAT_CMD_ID: u16 = 1916;
const DO_GACHA_SC_RSP_COMPAT_CMD_ID: u16 = 1988;
const GET_MAIN_MISSION_CUSTOM_VALUE_CS_REQ_CMD_ID: u16 = 1294;
const GET_MAIN_MISSION_CUSTOM_VALUE_SC_RSP_CMD_ID: u16 = 1272;
const UPDATE_SERVER_PREFS_CS_REQ_CMD_ID: u16 = 6160;
const UPDATE_SERVER_PREFS_SC_RSP_CMD_ID: u16 = 6104;
const GET_SHOP_LIST_CS_REQ_CMD_ID: u16 = 1508;
const GET_SHOP_LIST_SC_RSP_CMD_ID: u16 = 1501;
const GET_TUTORIAL_CS_REQ_CMD_ID: u16 = 1608;
const GET_TUTORIAL_SC_RSP_CMD_ID: u16 = 1601;
const GET_TUTORIAL_GUIDE_CS_REQ_CMD_ID: u16 = 1616;
const GET_TUTORIAL_GUIDE_SC_RSP_CMD_ID: u16 = 1688;
const GET_SWITCH_HAND_DATA_CS_REQ_CMD_ID: u16 = 8119;
const GET_SWITCH_HAND_DATA_SC_RSP_CMD_ID: u16 = 8114;
const COMMON_ROGUE_QUERY_CS_REQ_CMD_ID: u16 = 5634;
const COMMON_ROGUE_QUERY_SC_RSP_CMD_ID: u16 = 5640;
const GET_ROGUE_COMMON_DIALOGUE_DATA_CS_REQ_CMD_ID: u16 = 5630;
const GET_ROGUE_COMMON_DIALOGUE_DATA_SC_RSP_CMD_ID: u16 = 5669;
const GET_ROGUE_HANDBOOK_DATA_CS_REQ_CMD_ID: u16 = 5633;
const GET_ROGUE_HANDBOOK_DATA_SC_RSP_CMD_ID: u16 = 5629;
const GET_ALLEY_INFO_CS_REQ_CMD_ID: u16 = 4708;
const GET_ALLEY_INFO_SC_RSP_CMD_ID: u16 = 4701;
const TRAIN_PARTY_GET_DATA_CS_REQ_CMD_ID: u16 = 8008;
const TRAIN_PARTY_GET_DATA_SC_RSP_CMD_ID: u16 = 8001;
const SET_CHALLENGE_TIERCE_LINEUP_CS_REQ_CMD_ID: u16 = 8999;
const SET_CHALLENGE_TIERCE_LINEUP_SC_RSP_CMD_ID: u16 = 9000;
const GET_DRINK_MAKER_DATA_CS_REQ_CMD_ID: u16 = 6999;
const GET_DRINK_MAKER_DATA_SC_RSP_CMD_ID: u16 = 6994;
const TRAIN_PARTY_DEFAULT_PROGRESS_ID: u32 = 1;

#[derive(Clone, PartialEq, prost::Message)]
struct GetLineupAvatarDataCsReqCompat {}

#[derive(Clone, PartialEq, prost::Message)]
struct LineupAvatarDataCompat {
    #[prost(enumeration = "proto::AvatarType", tag = "4")]
    avatar_type: i32,
    #[prost(uint32, tag = "7")]
    hp: u32,
    #[prost(uint32, tag = "14")]
    id: u32,
}

#[derive(Clone, PartialEq, prost::Message)]
struct GetLineupAvatarDataScRspCompat {
    #[prost(message, repeated, tag = "10")]
    avatar_data_list: Vec<LineupAvatarDataCompat>,
    #[prost(uint32, tag = "7")]
    retcode: u32,
}

fn lineup_avatar_data(
    avatars: &HashMap<u32, common::structs::AvatarJson>,
) -> Vec<LineupAvatarDataCompat> {
    let mut avatar_data = avatars
        .values()
        .map(|avatar| {
            let lineup_avatar = avatar.to_lineup_avatar_proto(0);
            LineupAvatarDataCompat {
                avatar_type: lineup_avatar.avatar_type,
                hp: lineup_avatar.hp,
                id: lineup_avatar.id,
            }
        })
        .collect::<Vec<_>>();
    avatar_data.sort_unstable_by_key(|avatar| avatar.id);
    avatar_data
}

#[derive(Clone, PartialEq, prost::Message)]
struct GetGachaCeilingCsReqCompat {
    #[prost(uint32, tag = "1")]
    gacha_type: u32,
}

#[derive(Clone, PartialEq, prost::Message)]
struct GetGachaCeilingScRspCompat {
    #[prost(message, optional, tag = "1")]
    gacha_ceiling: Option<proto::GachaCeiling>,
    #[prost(uint32, tag = "2")]
    gacha_type: u32,
    #[prost(uint32, tag = "7")]
    retcode: u32,
}

#[derive(Clone, PartialEq, prost::Message)]
struct GetMainMissionCustomValueCsReqCompat {
    #[prost(uint32, repeated, tag = "15")]
    sub_mission_id_list: Vec<u32>,
}

#[derive(Clone, PartialEq, prost::Message)]
struct GetMainMissionCustomValueScRspCompat {
    #[prost(uint32, tag = "14")]
    retcode: u32,
    #[prost(message, repeated, tag = "10")]
    main_mission_list: Vec<proto::MainMission>,
}

#[derive(Clone, PartialEq, prost::Message)]
struct ServerPrefsCompat {
    #[prost(bytes = "vec", tag = "14")]
    data: Vec<u8>,
    #[prost(uint32, tag = "13")]
    server_prefs_id: u32,
}

#[derive(Clone, PartialEq, prost::Message)]
struct UpdateServerPrefsCsReqCompat {
    #[prost(message, optional, tag = "6")]
    server_prefs: Option<ServerPrefsCompat>,
}

#[derive(Clone, PartialEq, prost::Message)]
struct UpdateServerPrefsScRspCompat {
    #[prost(uint32, tag = "10")]
    server_prefs_id: u32,
    #[prost(uint32, tag = "11")]
    retcode: u32,
}

#[derive(Clone, PartialEq, prost::Message)]
struct GetShopListCsReqCompat {
    #[prost(uint32, tag = "8")]
    shop_type: u32,
}

#[derive(Clone, PartialEq, prost::Message)]
struct GetShopListScRspCompat {
    #[prost(message, repeated, tag = "3")]
    shop_list: Vec<EmptyCompat>,
    #[prost(uint32, tag = "11")]
    retcode: u32,
    #[prost(uint32, tag = "13")]
    shop_type: u32,
}

#[derive(Clone, PartialEq, prost::Message)]
struct GetTutorialScRspCompat {
    #[prost(message, repeated, tag = "13")]
    tutorial_list: Vec<TutorialCompat>,
    #[prost(uint32, tag = "3")]
    retcode: u32,
}

#[derive(Clone, PartialEq, prost::Message)]
struct TutorialCompat {
    #[prost(int32, tag = "8")]
    status: i32,
    #[prost(uint32, tag = "2")]
    id: u32,
}

#[derive(Clone, PartialEq, prost::Message)]
struct GetTutorialGuideScRspCompat {
    #[prost(message, repeated, tag = "5")]
    tutorial_guide_list: Vec<TutorialGuideCompat>,
    #[prost(uint32, tag = "4")]
    retcode: u32,
}

#[derive(Clone, PartialEq, prost::Message)]
struct TutorialGuideCompat {
    #[prost(int32, tag = "14")]
    status: i32,
    #[prost(uint32, tag = "12")]
    id: u32,
    #[prost(int32, tag = "8")]
    guide_type: i32,
}

#[derive(Clone, PartialEq, prost::Message)]
struct GetSwitchHandDataCsReqCompat {
    #[prost(uint32, tag = "15")]
    config_id: u32,
}

#[derive(Clone, PartialEq, prost::Message)]
struct GetSwitchHandDataScRspCompat {
    #[prost(uint32, tag = "5")]
    retcode: u32,
    #[prost(uint32, tag = "11")]
    state: u32,
    #[prost(uint32, tag = "2")]
    progress: u32,
    #[prost(message, repeated, tag = "4")]
    hand_data_list: Vec<EmptyCompat>,
}

#[derive(Clone, PartialEq, prost::Message)]
struct CommonRogueQueryCsReqCompat {
    #[prost(uint32, repeated, tag = "5")]
    query_type_list: Vec<u32>,
}

#[derive(Clone, PartialEq, prost::Message)]
struct CommonRogueQueryScRspCompat {
    #[prost(uint32, tag = "12")]
    unknown_value: u32,
    #[prost(uint32, tag = "1")]
    retcode: u32,
    #[prost(message, repeated, tag = "9")]
    data_list: Vec<EmptyCompat>,
}

#[derive(Clone, PartialEq, prost::Message)]
struct GetRogueCommonDialogueDataScRspCompat {
    #[prost(uint32, tag = "11")]
    retcode: u32,
    #[prost(message, repeated, tag = "10")]
    dialogue_data_list: Vec<EmptyCompat>,
}

#[derive(Clone, PartialEq, prost::Message)]
struct GetRogueHandbookDataScRspCompat {
    #[prost(message, optional, tag = "15")]
    handbook_data: Option<EmptyCompat>,
    #[prost(uint32, tag = "5")]
    retcode: u32,
}

#[derive(Clone, PartialEq, prost::Message)]
struct EmptyCompat {}

#[derive(Clone, PartialEq, prost::Message)]
struct GetAlleyInfoScRspCompat {
    #[prost(message, optional, tag = "9")]
    shipment_event_effects: Option<EmptyCompat>,
    #[prost(message, optional, tag = "10")]
    order_info: Option<EmptyCompat>,
    #[prost(message, optional, tag = "11")]
    logistics_info: Option<EmptyCompat>,
    #[prost(uint32, tag = "5")]
    retcode: u32,
}

#[derive(Clone, PartialEq, prost::Message)]
struct TrainPartyGetDataScRspCompat {
    #[prost(uint32, tag = "8")]
    retcode: u32,
    #[prost(message, optional, tag = "2")]
    data: Option<TrainPartyDataCompat>,
}

#[derive(Clone, PartialEq, prost::Message)]
struct TrainPartyDataCompat {
    #[prost(uint32, tag = "9")]
    progress_id: u32,
    #[prost(message, optional, tag = "12")]
    build_info: Option<TrainPartyBuildInfoCompat>,
}

#[derive(Clone, PartialEq, prost::Message)]
struct TrainPartyBuildInfoCompat {
    #[prost(uint32, tag = "13")]
    taken_build_level: u32,
    #[prost(uint32, tag = "3")]
    build_level: u32,
}

#[derive(Clone, PartialEq, prost::Message)]
struct GetDrinkMakerDataScRspCompat {
    #[prost(uint32, tag = "3")]
    day_id: u32,
    #[prost(uint32, tag = "9")]
    guest_sequence_id: u32,
    #[prost(uint32, tag = "12")]
    chat_id: u32,
    #[prost(message, optional, tag = "13")]
    gameplay_data: Option<EmptyCompat>,
    #[prost(uint32, tag = "6")]
    retcode: u32,
}

#[derive(Clone, PartialEq, prost::Message)]
struct SetChallengeTierceLineupCsReqCompat {
    #[prost(message, repeated, tag = "4")]
    lineup_tierce_list: Vec<proto::LineupTierce>,
    #[prost(uint32, tag = "15")]
    challenge_id: u32,
}

#[derive(Clone, PartialEq, prost::Message)]
struct SetChallengeTierceLineupScRspCompat {
    #[prost(uint32, tag = "5")]
    retcode: u32,
}

fn tutorial_resource_ids() -> Result<&'static (Vec<u32>, Vec<u32>)> {
    match common::resources::TUTORIAL_RESOURCE_IDS.as_ref() {
        Ok(ids) => Ok(ids),
        Err(error) => {
            tracing::error!("Unable to load tutorial resources: {error:#}");
            Err(anyhow::anyhow!(
                "Unable to load tutorial resources: {error:#}"
            ))
        }
    }
}

#[derive(Clone, PartialEq, prost::Message)]
struct GetUnlockTeleportCsReqCompat {
    #[prost(uint32, repeated, tag = "5")]
    entry_id_list: Vec<u32>,
}

#[derive(Clone, PartialEq, prost::Message)]
struct GetUnlockTeleportScRspCompat {
    #[prost(uint32, repeated, tag = "8")]
    unlocked_teleport_list: Vec<u32>,
    #[prost(uint32, tag = "6")]
    retcode: u32,
}

#[derive(Clone, PartialEq, prost::Message)]
struct SetClientPausedCsReq {
    #[prost(bool, tag = "12")]
    paused: bool,
}

#[derive(Clone, PartialEq, prost::Message)]
struct SceneUpdatePositionVersionNotifyCompat {
    #[prost(uint32, tag = "12")]
    position_version: u32,
}

#[derive(Clone, PartialEq, prost::Message)]
struct SceneCastSkillCostMpCsReqCompat {
    #[prost(uint32, tag = "13")]
    skill_index: u32,
    #[prost(uint32, tag = "9")]
    attacked_by_entity_id: u32,
    #[prost(uint32, tag = "7")]
    cast_entity_id: u32,
}

#[derive(Clone, PartialEq, prost::Message)]
struct SceneCastSkillCostMpScRspCompat {
    #[prost(uint32, tag = "8")]
    cast_entity_id: u32,
    #[prost(uint32, tag = "3")]
    retcode: u32,
}

#[derive(Clone, PartialEq, prost::Message)]
struct SetClientPausedScRsp {
    #[prost(bool, tag = "1")]
    paused: bool,
    #[prost(uint32, tag = "8")]
    retcode: u32,
}

fn is_set_client_paused_request(cmd_id: u16) -> bool {
    cmd_id == SET_CLIENT_PAUSED_CS_REQ_CMD_ID
}

#[derive(Debug)]
pub struct NetOperation {
    pub head: u32,
    pub param1: u32,
    pub param2: u32,
    pub data: u32,
    pub tail: u32,
}

#[derive(Debug)]
pub struct NetPacket {
    pub cmd_type: u16,
    pub head: Vec<u8>,
    pub body: Vec<u8>,
}

impl From<NetPacket> for Vec<u8> {
    fn from(value: NetPacket) -> Self {
        let mut out = Self::new();

        out.extend(HEAD_MAGIC.to_be_bytes());
        out.extend(value.cmd_type.to_be_bytes());
        out.extend((value.head.len() as u16).to_be_bytes());
        out.extend((value.body.len() as u32).to_be_bytes());
        out.extend(value.head);
        out.extend(value.body);
        out.extend(TAIL_MAGIC.to_be_bytes());
        out
    }
}

impl From<&[u8]> for NetPacket {
    fn from(value: &[u8]) -> Self {
        assert_eq!(
            u32::from_be_bytes(value[0..4].try_into().unwrap()),
            HEAD_MAGIC
        );

        let cmd_type = u16::from_be_bytes(value[4..6].try_into().unwrap());

        let head_length = usize::from(u16::from_be_bytes(value[6..8].try_into().unwrap()));

        let body_length = u32::from_be_bytes(value[8..12].try_into().unwrap()) as usize;

        let head_start = 12;
        let head_end = head_start + head_length;
        let head = value[head_start..head_end].to_vec();

        let body_start = head_end;
        let body_end = body_start + body_length;
        let body = value[body_start..body_end].to_vec();

        assert_eq!(
            u32::from_be_bytes(value[body_end..body_end + 4].try_into().unwrap()),
            TAIL_MAGIC
        );

        Self {
            cmd_type,
            head,
            body,
        }
    }
}

impl From<&[u8]> for NetOperation {
    fn from(value: &[u8]) -> Self {
        Self {
            head: u32::from_be_bytes(value[..4].try_into().unwrap()),
            param1: u32::from_be_bytes(value[4..8].try_into().unwrap()),
            param2: u32::from_be_bytes(value[8..12].try_into().unwrap()),
            data: u32::from_be_bytes(value[12..16].try_into().unwrap()),
            tail: u32::from_be_bytes(value[16..20].try_into().unwrap()),
        }
    }
}

impl From<NetOperation> for Vec<u8> {
    fn from(value: NetOperation) -> Self {
        let mut buf = Self::with_capacity(20);
        buf.extend(value.head.to_be_bytes());
        buf.extend(value.param1.to_be_bytes());
        buf.extend(value.param2.to_be_bytes());
        buf.extend(value.data.to_be_bytes());
        buf.extend(value.tail.to_be_bytes());

        buf
    }
}

// คำขอ 4.8.51 ที่ยังไม่มี handler: ตอบ body เปล่าเพื่อไม่ให้ client รอจนหมดเวลา
// (CmdID จากคอมเมนต์ใน StarRail4_8_51.proto ต้องสร้างใหม่เมื่อเปลี่ยนเวอร์ชัน)
fn empty_rsp_cmd_id(cmd_id: u16) -> Option<u16> {
    match cmd_id {
        _ => None,
    }
}

macro_rules! trait_handler {
    ($($name:tt;)*) => {
        pub trait CommandHandler {
            $(
                paste! {
                    async fn [<on_$name:snake _cs_req>](session: &mut PlayerSession, request: &[<$name CsReq>]) -> Result<()> {
                        let mut response = proto::[<$name ScRsp>]::default();
                        let _ = [<on_$name:snake _cs_req>](session, request, &mut response).await;
                        session.send(response).await?;
                        session.send_response_followups().await?;

                        Ok(())
                    }
                }
            )*

            async fn on_message(session: &mut PlayerSession, cmd_id: u16, payload: Vec<u8>) -> Result<()> {
                use ::prost::Message;
                if cmd_id != 64 {
                    tracing::info!("raw cmd={cmd_id} len={}: {:02x?}", payload.len(), &payload[..payload.len().min(200)]);
                }
                if cmd_id == <SetHeadIconCsReq as proto::CmdID>::CMD_ID {
                    let request = SetHeadIconCsReq::decode(&payload[..])?;
                    let mut response = SetHeadIconScRsp::default();
                    on_set_head_icon_cs_req(session, &request, &mut response).await;
                    return send_profile_selection_response(session, response, "HOYO_SET_HEAD_ICON_RSP_ID").await;
                }
                if cmd_id == <SetPersonalCardCsReq as proto::CmdID>::CMD_ID {
                    let request = SetPersonalCardCsReq::decode(&payload[..])?;
                    let mut response = SetPersonalCardScRsp::default();
                    on_set_personal_card_cs_req(session, &request, &mut response).await;
                    return send_profile_selection_response(session, response, "HOYO_SET_PERSONAL_CARD_RSP_ID").await;
                }
                if cmd_id == GET_BAG_45_REQUEST_CMD_ID {
                    on_get_bag_45_compat(session).await?;
                    return Ok(());
                }
                if cmd_id == GET_AVATAR_DATA_45_REQUEST_CMD_ID {
                    on_get_avatar_data_45_compat(session, &payload).await?;
                    return Ok(());
                }
                if cmd_id == SCENE_UPDATE_POSITION_VERSION_NOTIFY_CMD_ID {
                    let notification =
                        SceneUpdatePositionVersionNotifyCompat::decode(&payload[..])?;
                    tracing::info!(
                        "Handling SceneUpdatePositionVersion notify: version={}",
                        notification.position_version
                    );
                    return Ok(());
                }
                if cmd_id == SCENE_CAST_SKILL_COST_MP_CS_REQ_CMD_ID {
                    let request = SceneCastSkillCostMpCsReqCompat::decode(&payload[..])?;
                    let response = SceneCastSkillCostMpScRspCompat {
                        cast_entity_id: request.cast_entity_id,
                        retcode: 0,
                    };
                    let mut body = Vec::new();
                    response.encode(&mut body)?;
                    session.send_raw(NetPacket {
                        cmd_type: SCENE_CAST_SKILL_COST_MP_SC_RSP_CMD_ID,
                        head: Vec::new(),
                        body,
                    })
                    .await?;
                    tracing::info!(
                        "Handling SceneCastSkillCostMp compat request: cast_entity_id={}, attacked_by_entity_id={}, skill_index={}",
                        request.cast_entity_id,
                        request.attacked_by_entity_id,
                        request.skill_index
                    );
                    return Ok(());
                }
                if is_set_client_paused_request(cmd_id) {
                    let request = SetClientPausedCsReq::decode(&mut &payload[..])?;
                    let response = SetClientPausedScRsp {
                        paused: request.paused,
                        retcode: 0,
                    };
                    let mut body = Vec::new();
                    response.encode(&mut body)?;
                    session.send_raw(NetPacket {
                        cmd_type: SET_CLIENT_PAUSED_SC_RSP_CMD_ID,
                        head: Vec::new(),
                        body,
                    }).await?;
                    tracing::info!("Set client paused state: {}", request.paused);
                    return Ok(());
                }
                if cmd_id == EX_RANK_UNLOCK_CMD_ID {
                    on_ex_rank_unlock(session, &payload).await?;
                    return Ok(());
                }
                if cmd_id == QUICK_START_COCOON_STAGE_CS_REQ_CMD_ID {
                    let request = QuickStartCocoonStageCsReq::decode(&payload[..])?;
                    tracing::info!(
                        "Handling QuickStartCocoonStage compat request: cocoon_id={}, world_level={}, attempts={}, wave={}",
                        request.cocoon_id,
                        request.world_level,
                        request.heccobfbjfi,
                        request.wave
                    );
                    let mut response = QuickStartCocoonStageScRsp::default();
                    on_quick_start_cocoon_stage_cs_req(session, &request, &mut response).await;
                    let mut body = Vec::new();
                    response.encode(&mut body)?;
                    session.send_raw(NetPacket {
                        cmd_type: QUICK_START_COCOON_STAGE_SC_RSP_CMD_ID,
                        head: Vec::new(),
                        body,
                    })
                    .await?;
                    return Ok(());
                }
                if cmd_id == GET_UNLOCK_TELEPORT_CS_REQ_CMD_ID {
                    let request = GetUnlockTeleportCsReqCompat::decode(&payload[..])?;
                    tracing::info!(
                        "Handling GetUnlockTeleport compat request for {} entries",
                        request.entry_id_list.len()
                    );
                    let response = GetUnlockTeleportScRspCompat {
                        unlocked_teleport_list: super::handlers::get_unlock_teleport_ids(
                            &request.entry_id_list,
                        ),
                        retcode: 0,
                    };
                    let mut body = Vec::new();
                    response.encode(&mut body)?;
                    session.send_raw(NetPacket {
                        cmd_type: GET_UNLOCK_TELEPORT_SC_RSP_CMD_ID,
                        head: Vec::new(),
                        body,
                    })
                    .await?;
                    return Ok(());
                }
                if cmd_id == GET_LINEUP_AVATAR_DATA_CS_REQ_CMD_ID {
                    let _request = GetLineupAvatarDataCsReqCompat::decode(&payload[..])?;
                    let mut response = GetLineupAvatarDataScRspCompat::default();
                    if let Some(player) = session.json_data.get() {
                        response.avatar_data_list = lineup_avatar_data(&player.avatars);
                    } else {
                        response.retcode = proto::Retcode::RetPlayerDataError as u32;
                    }
                    let mut body = Vec::new();
                    response.encode(&mut body)?;
                    session.send_raw(NetPacket {
                        cmd_type: GET_LINEUP_AVATAR_DATA_SC_RSP_CMD_ID,
                        head: Vec::new(),
                        body,
                    })
                    .await?;
                    return Ok(());
                }
                if cmd_id == GET_GACHA_CEILING_CS_REQ_COMPAT_CMD_ID {
                    let request = GetGachaCeilingCsReqCompat::decode(&payload[..])?;
                    let mut response = GetGachaCeilingScRspCompat {
                        gacha_type: request.gacha_type,
                        ..Default::default()
                    };
                    match session.json_data.get() {
                        Some(player) if request.gacha_type == STANDARD_GACHA_TYPE => {
                            response.gacha_ceiling =
                                Some(standard_gacha_ceiling(&player.avatars));
                        }
                        Some(_) => response.retcode = 1,
                        None => response.retcode = 2806,
                    }
                    let mut body = Vec::new();
                    response.encode(&mut body)?;
                    tracing::info!(
                        "Handling GetGachaCeiling compat request: gacha_type={}, response_cmd_id={}",
                        request.gacha_type,
                        GET_GACHA_CEILING_SC_RSP_COMPAT_CMD_ID
                    );
                    session
                        .send_raw(NetPacket {
                            cmd_type: GET_GACHA_CEILING_SC_RSP_COMPAT_CMD_ID,
                            head: Vec::new(),
                            body,
                        })
                        .await?;
                    return Ok(());
                }
                if cmd_id == DO_GACHA_CS_REQ_COMPAT_CMD_ID {
                    let request = DoGachaCsReq::decode(&payload[..])?;
                    let mut response = DoGachaScRsp::default();
                    on_do_gacha_cs_req(session, &request, &mut response).await;
                    let mut body = Vec::new();
                    response.encode(&mut body)?;
                    tracing::info!(
                        "Handling DoGacha compat request: gacha_id={}, gacha_num={}, response_cmd_id={}",
                        request.gacha_id,
                        request.gacha_num,
                        DO_GACHA_SC_RSP_COMPAT_CMD_ID
                    );
                    session
                        .send_raw(NetPacket {
                            cmd_type: DO_GACHA_SC_RSP_COMPAT_CMD_ID,
                            head: Vec::new(),
                            body,
                        })
                        .await?;
                    session.send_response_followups().await?;
                    return Ok(());
                }
                if cmd_id == GET_MAIN_MISSION_CUSTOM_VALUE_CS_REQ_CMD_ID {
                    let request = GetMainMissionCustomValueCsReqCompat::decode(&payload[..])?;
                    let response = GetMainMissionCustomValueScRspCompat {
                        retcode: 0,
                        main_mission_list: request
                            .sub_mission_id_list
                            .into_iter()
                            .map(|id| proto::MainMission {
                                id,
                                status: proto::MissionStatus::MissionFinish as i32,
                                ..Default::default()
                            })
                            .collect(),
                    };
                    let mut body = Vec::new();
                    response.encode(&mut body)?;
                    session.send_raw(NetPacket {
                        cmd_type: GET_MAIN_MISSION_CUSTOM_VALUE_SC_RSP_CMD_ID,
                        head: Vec::new(),
                        body,
                    })
                    .await?;
                    return Ok(());
                }
                if cmd_id == UPDATE_SERVER_PREFS_CS_REQ_CMD_ID {
                    let request = UpdateServerPrefsCsReqCompat::decode(&payload[..])?;
                    let response = UpdateServerPrefsScRspCompat {
                        server_prefs_id: request
                            .server_prefs
                            .map_or(0, |prefs| prefs.server_prefs_id),
                        retcode: 0,
                    };
                    tracing::info!(
                        "Handling UpdateServerPrefs compat request: id={}",
                        response.server_prefs_id
                    );
                    let mut body = Vec::new();
                    response.encode(&mut body)?;
                    session.send_raw(NetPacket {
                        cmd_type: UPDATE_SERVER_PREFS_SC_RSP_CMD_ID,
                        head: Vec::new(),
                        body,
                    })
                    .await?;
                    return Ok(());
                }
                if cmd_id == GET_ALLEY_INFO_CS_REQ_CMD_ID {
                    let _request = EmptyCompat::decode(&payload[..])?;
                    let mut body = Vec::new();
                    GetAlleyInfoScRspCompat {
                        shipment_event_effects: Some(EmptyCompat {}),
                        order_info: Some(EmptyCompat {}),
                        logistics_info: Some(EmptyCompat {}),
                        retcode: 0,
                    }
                    .encode(&mut body)?;
                    tracing::info!("Handling GetAlleyInfo compat request");
                    session.send_raw(NetPacket {
                        cmd_type: GET_ALLEY_INFO_SC_RSP_CMD_ID,
                        head: Vec::new(),
                        body,
                    })
                    .await?;
                    return Ok(());
                }
                if cmd_id == TRAIN_PARTY_GET_DATA_CS_REQ_CMD_ID {
                    let _request = EmptyCompat::decode(&payload[..])?;
                    let mut body = Vec::new();
                    TrainPartyGetDataScRspCompat {
                        retcode: 0,
                        data: Some(TrainPartyDataCompat {
                            progress_id: TRAIN_PARTY_DEFAULT_PROGRESS_ID,
                            build_info: Some(TrainPartyBuildInfoCompat {
                                taken_build_level: 0,
                                build_level: 0,
                            }),
                        }),
                    }
                    .encode(&mut body)?;
                    tracing::info!("Handling TrainPartyGetData compat request");
                    session.send_raw(NetPacket {
                        cmd_type: TRAIN_PARTY_GET_DATA_SC_RSP_CMD_ID,
                        head: Vec::new(),
                        body,
                    })
                    .await?;
                    return Ok(());
                }
                if cmd_id == GET_DRINK_MAKER_DATA_CS_REQ_CMD_ID {
                    let _request = EmptyCompat::decode(&payload[..])?;
                    let mut body = Vec::new();
                    GetDrinkMakerDataScRspCompat {
                        day_id: 1,
                        guest_sequence_id: 11,
                        chat_id: 1101,
                        gameplay_data: Some(EmptyCompat {}),
                        retcode: 0,
                    }
                    .encode(&mut body)?;
                    tracing::info!("Handling GetDrinkMakerData compat request");
                    session.send_raw(NetPacket {
                        cmd_type: GET_DRINK_MAKER_DATA_SC_RSP_CMD_ID,
                        head: Vec::new(),
                        body,
                    })
                    .await?;
                    return Ok(());
                }
                if cmd_id == SET_CHALLENGE_TIERCE_LINEUP_CS_REQ_CMD_ID {
                    let request = SetChallengeTierceLineupCsReqCompat::decode(&payload[..])?;
                    let retcode = if let Some(player) = session.json_data.get_mut() {
                        if request.challenge_id != 0
                            && common::resources::ENDGAME_TIERCE_CHALLENGE_CONFIG
                                .contains_key(&request.challenge_id)
                        {
                            player.tierce_lineups.insert(
                                request.challenge_id,
                                request
                                    .lineup_tierce_list
                                    .iter()
                                    .map(|lineup| {
                                        common::structs::SavedChallengeTierceLineup {
                                            avatar_ids: lineup
                                                .tierce_avatar_id_list
                                                .iter()
                                                .map(|avatar| avatar.id)
                                                .collect(),
                                            buff_id: lineup.buff_id,
                                        }
                                    })
                                    .collect(),
                            );
                            player.save_persistent().await;
                            0
                        } else {
                            proto::Retcode::RetBattleStageNotMatch as u32
                        }
                    } else {
                        proto::Retcode::RetPlayerDataError as u32
                    };
                    let mut body = Vec::new();
                    SetChallengeTierceLineupScRspCompat { retcode }.encode(&mut body)?;
                    session
                        .send_raw(NetPacket {
                            cmd_type: SET_CHALLENGE_TIERCE_LINEUP_SC_RSP_CMD_ID,
                            head: Vec::new(),
                            body,
                        })
                        .await?;
                    tracing::info!(
                        "Handling SetChallengeTierceLineup compat request: challenge_id={}, lineups={}, retcode={retcode}",
                        request.challenge_id,
                        request.lineup_tierce_list.len()
                    );
                    return Ok(());
                }
                if cmd_id == GET_SHOP_LIST_CS_REQ_CMD_ID {
                    let request = GetShopListCsReqCompat::decode(&payload[..])?;
                    tracing::info!(
                        "Handling GetShopList compat request: shop_type={}",
                        request.shop_type
                    );
                    let mut body = Vec::new();
                    GetShopListScRspCompat {
                        shop_list: Vec::new(),
                        retcode: 0,
                        shop_type: request.shop_type,
                    }
                    .encode(&mut body)?;
                    session.send_raw(NetPacket {
                        cmd_type: GET_SHOP_LIST_SC_RSP_CMD_ID,
                        head: Vec::new(),
                        body,
                    })
                    .await?;
                    return Ok(());
                }
                if cmd_id == GET_TUTORIAL_CS_REQ_CMD_ID {
                    let _request = EmptyCompat::decode(&payload[..])?;
                    let (tutorial_ids, _) = tutorial_resource_ids()?;
                    let mut body = Vec::new();
                    GetTutorialScRspCompat {
                        tutorial_list: tutorial_ids
                            .iter()
                            .map(|id| TutorialCompat { status: 2, id: *id })
                            .collect(),
                        retcode: 0,
                    }
                    .encode(&mut body)?;
                    tracing::info!(
                        "Handling GetTutorial compat request: tutorials={}",
                        tutorial_ids.len()
                    );
                    session.send_raw(NetPacket {
                        cmd_type: GET_TUTORIAL_SC_RSP_CMD_ID,
                        head: Vec::new(),
                        body,
                    })
                    .await?;
                    return Ok(());
                }
                if cmd_id == GET_TUTORIAL_GUIDE_CS_REQ_CMD_ID {
                    let _request = EmptyCompat::decode(&payload[..])?;
                    let (_, guide_ids) = tutorial_resource_ids()?;
                    let mut body = Vec::new();
                    GetTutorialGuideScRspCompat {
                        tutorial_guide_list: guide_ids
                            .iter()
                            .map(|id| TutorialGuideCompat {
                                status: 2,
                                id: *id,
                                guide_type: 0,
                            })
                            .collect(),
                        retcode: 0,
                    }
                    .encode(&mut body)?;
                    tracing::info!(
                        "Handling GetTutorialGuide compat request: guides={}",
                        guide_ids.len()
                    );
                    session.send_raw(NetPacket {
                        cmd_type: GET_TUTORIAL_GUIDE_SC_RSP_CMD_ID,
                        head: Vec::new(),
                        body,
                    })
                    .await?;
                    return Ok(());
                }
                if cmd_id == GET_SWITCH_HAND_DATA_CS_REQ_CMD_ID {
                    let _request = GetSwitchHandDataCsReqCompat::decode(&payload[..])?;
                    tracing::info!("Handling GetSwitchHandData compat request");
                    let mut body = Vec::new();
                    GetSwitchHandDataScRspCompat {
                        retcode: 0,
                        state: 0,
                        progress: 0,
                        hand_data_list: Vec::new(),
                    }
                    .encode(&mut body)?;
                    session.send_raw(NetPacket {
                        cmd_type: GET_SWITCH_HAND_DATA_SC_RSP_CMD_ID,
                        head: Vec::new(),
                        body,
                    })
                    .await?;
                    return Ok(());
                }
                if cmd_id == COMMON_ROGUE_QUERY_CS_REQ_CMD_ID {
                    let request = CommonRogueQueryCsReqCompat::decode(&payload[..])?;
                    tracing::info!(
                        "Handling CommonRogueQuery compat request: queries={}",
                        request.query_type_list.len()
                    );
                    let mut body = Vec::new();
                    CommonRogueQueryScRspCompat {
                        unknown_value: 0,
                        retcode: 0,
                        data_list: request
                            .query_type_list
                            .into_iter()
                            .map(|_| EmptyCompat {})
                            .collect(),
                    }
                    .encode(&mut body)?;
                    session.send_raw(NetPacket {
                        cmd_type: COMMON_ROGUE_QUERY_SC_RSP_CMD_ID,
                        head: Vec::new(),
                        body,
                    })
                    .await?;
                    return Ok(());
                }
                if cmd_id == GET_ROGUE_COMMON_DIALOGUE_DATA_CS_REQ_CMD_ID {
                    let _request = EmptyCompat::decode(&payload[..])?;
                    tracing::info!("Handling GetRogueCommonDialogueData compat request");
                    let mut body = Vec::new();
                    GetRogueCommonDialogueDataScRspCompat {
                        retcode: 0,
                        dialogue_data_list: Vec::new(),
                    }
                    .encode(&mut body)?;
                    session.send_raw(NetPacket {
                        cmd_type: GET_ROGUE_COMMON_DIALOGUE_DATA_SC_RSP_CMD_ID,
                        head: Vec::new(),
                        body,
                    })
                    .await?;
                    return Ok(());
                }
                if cmd_id == GET_ROGUE_HANDBOOK_DATA_CS_REQ_CMD_ID {
                    let _request = EmptyCompat::decode(&payload[..])?;
                    tracing::info!("Handling GetRogueHandbookData compat request");
                    let mut body = Vec::new();
                    GetRogueHandbookDataScRspCompat {
                        handbook_data: Some(EmptyCompat {}),
                        retcode: 0,
                    }
                    .encode(&mut body)?;
                    session.send_raw(NetPacket {
                        cmd_type: GET_ROGUE_HANDBOOK_DATA_SC_RSP_CMD_ID,
                        head: Vec::new(),
                        body,
                    })
                    .await?;
                    return Ok(());
                }
                if cmd_id == 1775 || cmd_id == 1711 {
                    session.send_raw(NetPacket {
                        cmd_type: 1708,
                        head: Vec::new(),
                        body: Vec::new(),
                    }).await?;
                    return Ok(());
                }

                if let Some(rsp_cmd_id) = empty_rsp_cmd_id(cmd_id) {
                    tracing::info!("empty response: {cmd_id} -> {rsp_cmd_id}");
                    if cmd_id == 108
                        && let Some(player) = session.json_data.get_mut()
                        && player.spawned_battle_active
                    {
                        if let Some(original_config) = player.spawned_battle_config.clone() {
                            player.battle_config = original_config;
                        }
                        player.spawned_battle_active = false;
                    }
                    session.send_raw(NetPacket {
                        cmd_type: rsp_cmd_id,
                        head: Vec::new(),
                        body: Vec::new(),
                    }).await?;
                    return Ok(());
                }

                if PlayerSession::should_send_dummy_rsp(cmd_id) {
                    session.send_dummy_response(cmd_id).await?;
                    return Ok(());
                }


                match cmd_id {
                    $(
                        cmd_id if cmd_id == paste! { <proto::[<$name CsReq>] as proto::CmdID>::CMD_ID } => {
                            let body = paste! { proto::[<$name CsReq>]::decode(&mut &payload[..])? };
                            paste! {
                                Self::[<on_$name:snake _cs_req>](session, &body)
                                    .instrument(tracing::info_span!(stringify!([<on_$name:snake>]), cmd_id = cmd_id))
                                    .await
                            }
                        }
                    )*
                    _ => {
                        tracing::warn!("Unknown command ID: {cmd_id}");
                        Ok(())
                    },
                }
            }
        }
    };
}

trait_handler! {
    PlayerGetToken;
    PlayerLogin;
    GetMissionStatus;
    GetMissionData;
    GetQuestData;
    GetBasicInfo;
    GetAvatarData;
    GetPlayerBoardData;
    GetPhoneData;
    SelectChatBubble;
    SelectPhoneTheme;
    SetAvatarPath;
    GetAllLineupData;
    GetCurLineupData;
    GetCurSceneInfo;
    PlayerHeartBeat;
    SetAvatarEnhancedId;
    TakePromotionReward;
    GetActivityScheduleConfig;

    // Entity move (dummy!)
    SceneEntityMove;
    EnterSection;
    InteractProp;

    // Inventory (dummy!)
    GetBag;
    GetArchiveData;
    DressAvatar;
    DressAvatarSkin;
    TakeOffAvatarSkin;
    SetPlayerOutfit;
    TakeOffEquipment;
    DressRelicAvatar;
    TakeOffRelic;
    GetBigDataRecommend;
    RelicSmartWearGetPinRelic;
    RelicSmartWearGetPlan;
    RelicPresetGetPlan;
    RankUpAvatar;

    // Chat (dummy!)
    SendMsg;
    GetPrivateChatHistory;
    GetFriendListInfo;
    GetFriendLoginInfo;

    // In-game lineup
    JoinLineup;
    ChangeLineupLeader;
    ReplaceLineup;
    QuitLineup;

    // Battle
    StartCocoonStage;
    PveBattleResult;
    GetCurBattleInfo;
    SceneCastSkill;
    QuickStartCocoonStage;
    SceneEnterStage;
    GetChallenge;
    GetCurChallenge;
    StartChallenge;
    StartChallengeTierce;
    EnterChallengeNextPhase;
    LeaveChallenge;
    LeaveChallengeTierce;
    GetChallengePeakData;
    StartChallengePeak;
    LeaveChallengePeak;
    GetCurChallengePeak;
    SetChallengePeakBossHardMode;
    SetChallengePeakMobLineupAvatar;
    TakeChallengePeakReward;
    ConfirmChallengePeakSettle;
    ReStartChallengePeak;
    GridFightGetData;
    GridFightStartGamePlay;
    GridFightQuitLeaveGamePlay;
    GridFightEnterBattleStage;
    GridFightFinishTutorial;
    GridFightQuitSettle;

    // Teleport
    GetEnteredScene;
    GetSceneMapInfo;
    EnterScene;

    // Optional
    GetMail;
    GetGachaInfo;
    DoGacha;
    PlayerLoginFinish;
    GetBigDataAllRecommend;
    // SetClientPaused;
}

#[cfg(test)]
mod tests {
    use super::{
        COMMON_ROGUE_QUERY_CS_REQ_CMD_ID, COMMON_ROGUE_QUERY_SC_RSP_CMD_ID,
        CommonRogueQueryCsReqCompat, CommonRogueQueryScRspCompat, EmptyCompat,
        GET_ALLEY_INFO_CS_REQ_CMD_ID, GET_ALLEY_INFO_SC_RSP_CMD_ID,
        GET_DRINK_MAKER_DATA_CS_REQ_CMD_ID, GET_DRINK_MAKER_DATA_SC_RSP_CMD_ID,
        GET_LINEUP_AVATAR_DATA_CS_REQ_CMD_ID, GET_LINEUP_AVATAR_DATA_SC_RSP_CMD_ID,
        GET_MAIN_MISSION_CUSTOM_VALUE_CS_REQ_CMD_ID, GET_MAIN_MISSION_CUSTOM_VALUE_SC_RSP_CMD_ID,
        GET_ROGUE_COMMON_DIALOGUE_DATA_CS_REQ_CMD_ID, GET_ROGUE_COMMON_DIALOGUE_DATA_SC_RSP_CMD_ID,
        GET_ROGUE_HANDBOOK_DATA_CS_REQ_CMD_ID, GET_ROGUE_HANDBOOK_DATA_SC_RSP_CMD_ID,
        GET_SHOP_LIST_CS_REQ_CMD_ID, GET_SHOP_LIST_SC_RSP_CMD_ID,
        GET_SWITCH_HAND_DATA_CS_REQ_CMD_ID, GET_SWITCH_HAND_DATA_SC_RSP_CMD_ID,
        GET_TUTORIAL_CS_REQ_CMD_ID, GET_TUTORIAL_GUIDE_CS_REQ_CMD_ID,
        GET_TUTORIAL_GUIDE_SC_RSP_CMD_ID, GET_TUTORIAL_SC_RSP_CMD_ID,
        GET_UNLOCK_TELEPORT_CS_REQ_CMD_ID, GET_UNLOCK_TELEPORT_SC_RSP_CMD_ID,
        GetAlleyInfoScRspCompat, GetDrinkMakerDataScRspCompat, GetLineupAvatarDataCsReqCompat,
        GetLineupAvatarDataScRspCompat, GetMainMissionCustomValueCsReqCompat,
        GetMainMissionCustomValueScRspCompat, GetRogueHandbookDataScRspCompat,
        GetShopListCsReqCompat, GetShopListScRspCompat, GetTutorialGuideScRspCompat,
        GetTutorialScRspCompat, GetUnlockTeleportCsReqCompat, GetUnlockTeleportScRspCompat,
        LineupAvatarDataCompat, QUICK_START_COCOON_STAGE_CS_REQ_CMD_ID,
        QUICK_START_COCOON_STAGE_SC_RSP_CMD_ID, QuickStartCocoonStageCsReq,
        SCENE_CAST_SKILL_COST_MP_CS_REQ_CMD_ID, SCENE_CAST_SKILL_COST_MP_SC_RSP_CMD_ID,
        SCENE_UPDATE_POSITION_VERSION_NOTIFY_CMD_ID, SET_CHALLENGE_TIERCE_LINEUP_CS_REQ_CMD_ID,
        SET_CHALLENGE_TIERCE_LINEUP_SC_RSP_CMD_ID, SET_CLIENT_PAUSED_CS_REQ_CMD_ID,
        SET_CLIENT_PAUSED_SC_RSP_CMD_ID, SceneCastSkillCostMpCsReqCompat,
        SceneCastSkillCostMpScRspCompat, SceneUpdatePositionVersionNotifyCompat,
        SetChallengeTierceLineupCsReqCompat, SetChallengeTierceLineupScRspCompat,
        SetClientPausedCsReq, SetClientPausedScRsp, TRAIN_PARTY_DEFAULT_PROGRESS_ID,
        TRAIN_PARTY_GET_DATA_CS_REQ_CMD_ID, TRAIN_PARTY_GET_DATA_SC_RSP_CMD_ID,
        TrainPartyBuildInfoCompat, TrainPartyDataCompat, TrainPartyGetDataScRspCompat,
        TutorialCompat, TutorialGuideCompat, UPDATE_SERVER_PREFS_CS_REQ_CMD_ID,
        UPDATE_SERVER_PREFS_SC_RSP_CMD_ID, UpdateServerPrefsCsReqCompat,
        UpdateServerPrefsScRspCompat, empty_rsp_cmd_id, is_set_client_paused_request,
    };
    use prost::Message;
    use std::collections::HashMap;

    #[test]
    fn quit_battle_request_gets_a_response() {
        assert_eq!(empty_rsp_cmd_id(108), Some(187));
    }

    #[test]
    fn get_cur_battle_info_uses_a_typed_response() {
        assert!(!super::PlayerSession::should_send_dummy_rsp(160));
    }

    #[test]
    fn observed_activity_login_requests_get_client_compatible_responses() {
        let alley_response = GetAlleyInfoScRspCompat {
            shipment_event_effects: Some(EmptyCompat {}),
            order_info: Some(EmptyCompat {}),
            logistics_info: Some(EmptyCompat {}),
            retcode: 0,
        };
        let mut payload = Vec::new();
        alley_response.encode(&mut payload).unwrap();
        let decoded = GetAlleyInfoScRspCompat::decode(payload.as_slice()).unwrap();
        assert!(decoded.shipment_event_effects.is_some());
        assert!(decoded.order_info.is_some());
        assert!(decoded.logistics_info.is_some());
        assert_eq!(GET_ALLEY_INFO_CS_REQ_CMD_ID, 4708);
        assert_eq!(GET_ALLEY_INFO_SC_RSP_CMD_ID, 4701);

        let train_response = TrainPartyGetDataScRspCompat {
            retcode: 0,
            data: Some(TrainPartyDataCompat {
                progress_id: TRAIN_PARTY_DEFAULT_PROGRESS_ID,
                build_info: Some(TrainPartyBuildInfoCompat {
                    taken_build_level: 0,
                    build_level: 0,
                }),
            }),
        };
        payload.clear();
        train_response.encode(&mut payload).unwrap();
        let decoded = TrainPartyGetDataScRspCompat::decode(payload.as_slice()).unwrap();
        let data = decoded.data.unwrap();
        assert_eq!(data.progress_id, TRAIN_PARTY_DEFAULT_PROGRESS_ID);
        assert!(data.build_info.is_some());
        assert_eq!(TRAIN_PARTY_GET_DATA_CS_REQ_CMD_ID, 8008);
        assert_eq!(TRAIN_PARTY_GET_DATA_SC_RSP_CMD_ID, 8001);

        let drink_response = GetDrinkMakerDataScRspCompat {
            day_id: 1,
            guest_sequence_id: 11,
            chat_id: 1101,
            gameplay_data: Some(EmptyCompat {}),
            retcode: 0,
        };
        payload.clear();
        drink_response.encode(&mut payload).unwrap();
        let decoded = GetDrinkMakerDataScRspCompat::decode(payload.as_slice()).unwrap();
        assert_eq!(decoded.day_id, 1);
        assert_eq!(decoded.guest_sequence_id, 11);
        assert_eq!(decoded.chat_id, 1101);
        assert!(decoded.gameplay_data.is_some());
        assert_eq!(GET_DRINK_MAKER_DATA_CS_REQ_CMD_ID, 6999);
        assert_eq!(GET_DRINK_MAKER_DATA_SC_RSP_CMD_ID, 6994);

        for (request_id, response_id) in [
            (1042, 1012),
            (2708, 2701),
            (4106, 4157),
            (6608, 6601),
            (7175, 7180),
            (7418, 7450),
            (8978, 8991),
            (9179, 9170),
            (9300, 9278),
            (9349, 9350),
            (9979, 9980),
            (10019, 10014),
            (10080, 10073),
            (10239, 10234),
            (10249, 10246),
            (10279, 10274),
            (10299, 10294),
            (10679, 10674),
        ] {
            assert_eq!(empty_rsp_cmd_id(request_id), Some(response_id));
        }
    }

    #[test]
    fn set_client_paused_response_preserves_requested_state() {
        assert_eq!(SET_CLIENT_PAUSED_CS_REQ_CMD_ID, 1426);
        assert_eq!(SET_CLIENT_PAUSED_SC_RSP_CMD_ID, 1455);
        assert!(is_set_client_paused_request(1426));
        assert!(!is_set_client_paused_request(1474));

        for paused in [false, true] {
            let request = SetClientPausedCsReq { paused };
            let mut encoded = Vec::new();
            request.encode(&mut encoded).unwrap();
            let decoded = SetClientPausedCsReq::decode(&encoded[..]).unwrap();
            let response = SetClientPausedScRsp {
                paused: decoded.paused,
                retcode: 0,
            };
            assert_eq!(response.paused, paused);
            assert_eq!(response.retcode, 0);
        }
    }

    #[test]
    fn scene_position_version_notification_is_not_a_pause_request() {
        let notification =
            SceneUpdatePositionVersionNotifyCompat::decode(&[0x60, 0x01][..]).unwrap();

        assert_eq!(SCENE_UPDATE_POSITION_VERSION_NOTIFY_CMD_ID, 1474);
        assert_eq!(notification.position_version, 1);
        assert!(!is_set_client_paused_request(
            SCENE_UPDATE_POSITION_VERSION_NOTIFY_CMD_ID
        ));
    }

    #[test]
    fn observed_scene_cast_skill_cost_request_gets_a_compatible_response() {
        let payload = [0x38, 0x0b, 0x48, 0x02, 0x68, 0x01];
        let request = SceneCastSkillCostMpCsReqCompat::decode(payload.as_slice()).unwrap();
        assert_eq!(request.cast_entity_id, 11);
        assert_eq!(request.attacked_by_entity_id, 2);
        assert_eq!(request.skill_index, 1);

        let response = SceneCastSkillCostMpScRspCompat {
            cast_entity_id: request.cast_entity_id,
            retcode: 0,
        };
        let mut encoded = Vec::new();
        response.encode(&mut encoded).unwrap();
        let decoded = SceneCastSkillCostMpScRspCompat::decode(encoded.as_slice()).unwrap();

        assert_eq!(SCENE_CAST_SKILL_COST_MP_CS_REQ_CMD_ID, 1437);
        assert_eq!(SCENE_CAST_SKILL_COST_MP_SC_RSP_CMD_ID, 1454);
        assert_eq!(decoded.cast_entity_id, 11);
        assert_eq!(decoded.retcode, 0);
    }

    #[test]
    fn observed_quick_cocoon_packet_decodes_with_compat_command_id() {
        let payload = [
            0x0a, 0x04, 0x08, 0x01, 0x70, 0x01, 0x58, 0x06, 0x68, 0x9d, 0x0a, 0x78, 0x01,
        ];
        let request = QuickStartCocoonStageCsReq::decode(payload.as_slice()).unwrap();

        assert_eq!(QUICK_START_COCOON_STAGE_CS_REQ_CMD_ID, 1360);
        assert_eq!(QUICK_START_COCOON_STAGE_SC_RSP_CMD_ID, 1304);
        assert_eq!(request.world_level, 6);
        assert_eq!(request.cocoon_id, 1309);
        assert_eq!(request.heccobfbjfi, 1);
    }

    #[test]
    fn unlock_teleport_compat_messages_preserve_entry_and_response_fields() {
        let request = GetUnlockTeleportCsReqCompat {
            entry_id_list: vec![2060101, 2060201],
        };
        let mut payload = Vec::new();
        request.encode(&mut payload).unwrap();
        let decoded = GetUnlockTeleportCsReqCompat::decode(payload.as_slice()).unwrap();
        assert_eq!(decoded.entry_id_list, request.entry_id_list);

        let response = GetUnlockTeleportScRspCompat {
            unlocked_teleport_list: vec![2060101, 2240],
            retcode: 0,
        };
        payload.clear();
        response.encode(&mut payload).unwrap();
        let decoded = GetUnlockTeleportScRspCompat::decode(payload.as_slice()).unwrap();
        assert_eq!(
            decoded.unlocked_teleport_list,
            response.unlocked_teleport_list
        );
        assert_eq!(decoded.retcode, 0);
        assert_eq!(GET_UNLOCK_TELEPORT_CS_REQ_CMD_ID, 1489);
        assert_eq!(GET_UNLOCK_TELEPORT_SC_RSP_CMD_ID, 1448);
    }

    #[test]
    fn lineup_avatar_compat_response_uses_the_client_command_ids() {
        let request = GetLineupAvatarDataCsReqCompat::decode(&[][..]).unwrap();
        let response = GetLineupAvatarDataScRspCompat {
            avatar_data_list: vec![LineupAvatarDataCompat {
                avatar_type: proto::AvatarType::AvatarFormalType as i32,
                hp: 10_000,
                id: 1001,
            }],
            retcode: 0,
        };
        let mut payload = Vec::new();
        response.encode(&mut payload).unwrap();
        let decoded = GetLineupAvatarDataScRspCompat::decode(payload.as_slice()).unwrap();

        assert_eq!(request, GetLineupAvatarDataCsReqCompat {});
        assert_eq!(decoded.avatar_data_list.len(), 1);
        assert_eq!(decoded.avatar_data_list[0].id, 1001);
        assert_eq!(decoded.avatar_data_list[0].hp, 10_000);
        assert_eq!(GET_LINEUP_AVATAR_DATA_CS_REQ_CMD_ID, 774);
        assert_eq!(GET_LINEUP_AVATAR_DATA_SC_RSP_CMD_ID, 735);
    }

    #[test]
    fn lineup_avatar_compat_data_contains_the_entire_owned_roster() {
        fn test_avatar(id: u32) -> common::structs::AvatarJson {
            common::structs::AvatarJson {
                avatar_id: id,
                data: common::structs::avatar::AvatarData {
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

        let avatars = HashMap::from([(1101, test_avatar(1101)), (1001, test_avatar(1001))]);

        let data = super::lineup_avatar_data(&avatars);

        assert_eq!(
            data.iter().map(|avatar| avatar.id).collect::<Vec<_>>(),
            [1001, 1101]
        );
    }

    #[test]
    fn gacha_compat_commands_match_the_client_protocol() {
        let ceiling_request = super::GetGachaCeilingCsReqCompat::decode(&[0x08, 0x01][..]).unwrap();
        assert_eq!(ceiling_request.gacha_type, 1);
        assert_eq!(super::GET_GACHA_CEILING_CS_REQ_COMPAT_CMD_ID, 1960);
        assert_eq!(super::GET_GACHA_CEILING_SC_RSP_COMPAT_CMD_ID, 1904);

        let ceiling_response = super::GetGachaCeilingScRspCompat {
            gacha_ceiling: None,
            gacha_type: ceiling_request.gacha_type,
            retcode: 0,
        };
        let mut payload = Vec::new();
        ceiling_response.encode(&mut payload).unwrap();
        assert_eq!(payload, [0x10, 0x01]);

        let do_gacha_request =
            proto::DoGachaCsReq::decode(&[0x68, 0x01, 0x78, 0xe9, 0x07][..]).unwrap();
        assert_eq!(do_gacha_request.gacha_num, 1);
        assert_eq!(do_gacha_request.gacha_id, 1001);
        assert_eq!(super::DO_GACHA_CS_REQ_COMPAT_CMD_ID, 1916);
        assert_eq!(super::DO_GACHA_SC_RSP_COMPAT_CMD_ID, 1988);
    }

    #[test]
    fn main_mission_custom_value_compat_response_preserves_requested_ids() {
        let request = GetMainMissionCustomValueCsReqCompat {
            sub_mission_id_list: vec![1001, 2002],
        };
        let mut payload = Vec::new();
        request.encode(&mut payload).unwrap();
        let decoded = GetMainMissionCustomValueCsReqCompat::decode(payload.as_slice()).unwrap();
        let response = GetMainMissionCustomValueScRspCompat {
            retcode: 0,
            main_mission_list: decoded
                .sub_mission_id_list
                .into_iter()
                .map(|id| proto::MainMission {
                    id,
                    status: proto::MissionStatus::MissionFinish as i32,
                    ..Default::default()
                })
                .collect(),
        };
        payload.clear();
        response.encode(&mut payload).unwrap();
        let decoded = GetMainMissionCustomValueScRspCompat::decode(payload.as_slice()).unwrap();

        assert_eq!(decoded.retcode, 0);
        assert_eq!(
            decoded
                .main_mission_list
                .iter()
                .map(|mission| mission.id)
                .collect::<Vec<_>>(),
            vec![1001, 2002]
        );
        assert!(
            decoded
                .main_mission_list
                .iter()
                .all(|mission| mission.status == proto::MissionStatus::MissionFinish as i32)
        );
        assert_eq!(GET_MAIN_MISSION_CUSTOM_VALUE_CS_REQ_CMD_ID, 1294);
        assert_eq!(GET_MAIN_MISSION_CUSTOM_VALUE_SC_RSP_CMD_ID, 1272);
    }

    #[test]
    fn server_prefs_compat_response_matches_observed_update_packet() {
        let payload = [0x32, 0x05, 0x68, 0x03, 0x72, 0x01, 0x00];
        let request = UpdateServerPrefsCsReqCompat::decode(payload.as_slice()).unwrap();
        let prefs = request.server_prefs.unwrap();
        assert_eq!(prefs.server_prefs_id, 3);
        assert_eq!(prefs.data, [0]);

        let response = UpdateServerPrefsScRspCompat {
            server_prefs_id: prefs.server_prefs_id,
            retcode: 0,
        };
        let mut encoded = Vec::new();
        response.encode(&mut encoded).unwrap();
        let decoded = UpdateServerPrefsScRspCompat::decode(encoded.as_slice()).unwrap();

        assert_eq!(decoded.server_prefs_id, 3);
        assert_eq!(decoded.retcode, 0);
        assert_eq!(UPDATE_SERVER_PREFS_CS_REQ_CMD_ID, 6160);
        assert_eq!(UPDATE_SERVER_PREFS_SC_RSP_CMD_ID, 6104);
    }

    #[test]
    fn observed_login_bootstrap_requests_have_compatible_responses() {
        let request =
            CommonRogueQueryCsReqCompat::decode([0x2a, 0x04, 0x03, 0x04, 0x0c, 0x0d].as_slice())
                .unwrap();
        let response = CommonRogueQueryScRspCompat {
            unknown_value: 0,
            retcode: 0,
            data_list: request
                .query_type_list
                .iter()
                .map(|_| EmptyCompat {})
                .collect(),
        };
        let mut payload = Vec::new();
        response.encode(&mut payload).unwrap();
        let decoded = CommonRogueQueryScRspCompat::decode(payload.as_slice()).unwrap();
        assert_eq!(decoded.data_list.len(), 4);
        assert_eq!(COMMON_ROGUE_QUERY_CS_REQ_CMD_ID, 5634);
        assert_eq!(COMMON_ROGUE_QUERY_SC_RSP_CMD_ID, 5640);

        let shop_request = GetShopListCsReqCompat::decode(&[0x40, 0x02][..]).unwrap();
        let shop_response = GetShopListScRspCompat {
            shop_list: Vec::new(),
            retcode: 0,
            shop_type: shop_request.shop_type,
        };
        payload.clear();
        shop_response.encode(&mut payload).unwrap();
        let decoded = GetShopListScRspCompat::decode(payload.as_slice()).unwrap();
        assert_eq!(decoded.shop_type, 2);
        assert_eq!(GET_SHOP_LIST_CS_REQ_CMD_ID, 1508);
        assert_eq!(GET_SHOP_LIST_SC_RSP_CMD_ID, 1501);

        let handbook = GetRogueHandbookDataScRspCompat {
            handbook_data: Some(EmptyCompat {}),
            retcode: 0,
        };
        payload.clear();
        handbook.encode(&mut payload).unwrap();
        let decoded = GetRogueHandbookDataScRspCompat::decode(payload.as_slice()).unwrap();
        assert_eq!(decoded.handbook_data, Some(EmptyCompat {}));
        assert_eq!(GET_ROGUE_HANDBOOK_DATA_CS_REQ_CMD_ID, 5633);
        assert_eq!(GET_ROGUE_HANDBOOK_DATA_SC_RSP_CMD_ID, 5629);

        let (tutorial_ids, guide_ids) = common::resources::TUTORIAL_RESOURCE_IDS
            .as_ref()
            .expect("tutorial resource IDs should be available");
        let tutorial = GetTutorialScRspCompat {
            tutorial_list: tutorial_ids
                .iter()
                .map(|id| TutorialCompat { status: 2, id: *id })
                .collect(),
            retcode: 0,
        };
        let tutorial_guide = GetTutorialGuideScRspCompat {
            tutorial_guide_list: guide_ids
                .iter()
                .map(|id| TutorialGuideCompat {
                    status: 2,
                    id: *id,
                    guide_type: 0,
                })
                .collect(),
            retcode: 0,
        };
        payload.clear();
        tutorial.encode(&mut payload).unwrap();
        let tutorial_decoded = GetTutorialScRspCompat::decode(payload.as_slice()).unwrap();
        assert_eq!(tutorial_decoded.tutorial_list.len(), tutorial_ids.len());
        assert!(
            tutorial_decoded
                .tutorial_list
                .iter()
                .all(|entry| entry.status == 2)
        );
        payload.clear();
        tutorial_guide.encode(&mut payload).unwrap();
        let guide_decoded = GetTutorialGuideScRspCompat::decode(payload.as_slice()).unwrap();
        assert_eq!(guide_decoded.tutorial_guide_list.len(), guide_ids.len());
        assert!(
            guide_decoded
                .tutorial_guide_list
                .iter()
                .all(|entry| entry.status == 2)
        );
        assert_eq!(GET_TUTORIAL_CS_REQ_CMD_ID, 1608);
        assert_eq!(GET_TUTORIAL_SC_RSP_CMD_ID, 1601);
        assert_eq!(GET_TUTORIAL_GUIDE_CS_REQ_CMD_ID, 1616);
        assert_eq!(GET_TUTORIAL_GUIDE_SC_RSP_CMD_ID, 1688);
        assert_eq!(GET_ROGUE_COMMON_DIALOGUE_DATA_CS_REQ_CMD_ID, 5630);
        assert_eq!(GET_ROGUE_COMMON_DIALOGUE_DATA_SC_RSP_CMD_ID, 5669);
        assert_eq!(GET_SWITCH_HAND_DATA_CS_REQ_CMD_ID, 8119);
        assert_eq!(GET_SWITCH_HAND_DATA_SC_RSP_CMD_ID, 8114);
        assert_eq!(tutorial_decoded.retcode, 0);
        assert_eq!(guide_decoded.retcode, 0);
    }

    #[test]
    fn observed_tierce_lineup_request_gets_a_compatible_response() {
        let payload = [
            0x22, 0x1c, 0x22, 0x05, 0x58, 0x03, 0x60, 0xc1, 0x0c, 0x22, 0x05, 0x58, 0x03, 0x60,
            0xc1, 0x3e, 0x22, 0x05, 0x58, 0x03, 0x60, 0xc2, 0x0c, 0x22, 0x05, 0x58, 0x03, 0x60,
            0xb3, 0x09, 0x22, 0x07, 0x22, 0x05, 0x58, 0x03, 0x60, 0x84, 0x0b, 0x22, 0x07, 0x22,
            0x05, 0x58, 0x03, 0x60, 0xc4, 0x09, 0x78, 0xb5, 0x2d,
        ];
        let request = SetChallengeTierceLineupCsReqCompat::decode(payload.as_slice()).unwrap();
        assert_eq!(SET_CHALLENGE_TIERCE_LINEUP_CS_REQ_CMD_ID, 8999);
        assert_eq!(request.challenge_id, 5813);
        assert_eq!(request.lineup_tierce_list.len(), 3);
        assert_eq!(
            request.lineup_tierce_list[0]
                .tierce_avatar_id_list
                .iter()
                .map(|avatar| avatar.id)
                .collect::<Vec<_>>(),
            vec![1601, 8001, 1602, 1203]
        );

        let response = SetChallengeTierceLineupScRspCompat { retcode: 0 };
        let mut encoded = Vec::new();
        response.encode(&mut encoded).unwrap();
        let decoded = SetChallengeTierceLineupScRspCompat::decode(encoded.as_slice()).unwrap();
        assert_eq!(SET_CHALLENGE_TIERCE_LINEUP_SC_RSP_CMD_ID, 9000);
        assert_eq!(decoded.retcode, 0);
    }
}
