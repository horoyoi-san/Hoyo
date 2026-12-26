use anyhow::Result;
use paste::paste;
use tracing::Instrument;

use proto::*;

use super::PlayerSession;
use super::handlers::*;

const HEAD_MAGIC: u32 = 0x9D74C714;
const TAIL_MAGIC: u32 = 0xD7A152C8;
const SET_CLIENT_PAUSED_CS_REQ_CMD_ID: u16 = 1466;
const SET_CLIENT_PAUSED_SC_RSP_CMD_ID: u16 = 1490;

#[derive(Clone, PartialEq, prost::Message)]
struct SetClientPausedCsReq {
    #[prost(bool, tag = "12")]
    paused: bool,
}

#[derive(Clone, PartialEq, prost::Message)]
struct SetClientPausedScRsp {
    #[prost(bool, tag = "1")]
    paused: bool,
    #[prost(uint32, tag = "8")]
    retcode: u32,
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
    Some(match cmd_id {
        //108 => 187, // QuitBattle request observed from this client
        //131 => 187, // QuitBattle
        //594 => 572, // GetMarkItemList
        //1233 => 1229, // UpdateTrackMainMission
        //1294 => 1272, // GetMainMissionCustomValue
        //1808 => 1801, // GetRogueInfo
        //2236 => 2211, // GetAllSaveRaid
        //2271 => 2264, // GetFiveDimMoneyData
        //2275 => 2256, // GetFiveDimGameData
        //2700 => 2621, // GetMaterialSubmitActivityData
        //2708 => 2701, // GetNpcMessageGroup
        //2712 => 2774, // GetMissionMessage
        //3416 => 3488, // DailyFirstMeetPam
        //3746 => 3795, // GetTrainVisitorRegister
        //3816 => 3888, // TextJoinQuery
        //3903 => 3942, // GetChatEmojiList
        //3946 => 3995, // GetChatFriendHistory
        //3954 => 3975, // GetLoginChatInfo
        //4116 => 4188, // GetShareData
        //4117 => 4122, // CycleScoreRewardGetData
        //4123 => 4107, // GetPlayerForbid
        //4125 => 4151, // DifficultyAdjustmentGetData
        //4129 => 4165, // GetSwitchMascotData
        //4208 => 4201, // GetBoxingClubInfo
        //4308 => 4301, // GetMuseumInfo
        //4412 => 4474, // GetTreasureDungeonActivityData
        //4503 => 4542, // PlayerReturnInfoQuery
        //4608 => 4601, // GetMultipleDropInfo
        //4688 => 4660, // GetPlayerReturnMultiDropInfo
        //4829 => 4813, // GetAetherDivideChallengeInfo
        //4849 => 4803, // GetAetherDivideInfo
        //5492 => 5469, // GetChessRogueNousStoryInfo
        //5555 => 5531, // ChessRogueQuery
        //5708 => 5701, // GetBattleCollegeData
        //5808 => 5801, // HeliobusActivityData
        //6005 => 6010, // GetRogueEndlessActivityData
        //6013 => 6015, // RogueTournQuery
        //6028 => 6095, // RogueTournGetCurRogueCocoonInfo
        //6108 => 6101, // GetAllServerPrefsData
        //6308 => 6301, // GetHeartDialInfo
        //6408 => 6401, // TravelBrochureGetData
        //6575 => 6556, // GetEraFlipperData
        //6600 => 6581, // GetLocalLegendData
        //6708 => 6701, // SpaceZooData
        //6812 => 6874, // GetMapRotationData
        //6939 => 6934, // GetOfferingInfo
        //6959 => 6954, // RaidCollectionData
        //6979 => 6974, // GetTelevisionActivityData
        //7118 => 7150, // GetEvolveBuildQueryInfo
        //7158 => 7154, // GetFeverTimeActivityData
        //7165 => 7170, // GetStarFightData
        //7218 => 7250, // ClockParkGetInfo
        //7268 => 7300, // GetFightFestData
        //7500 => 7459, // GetSwordTrainingData
        //7555 => 7560, // GetTrackPhotoActivityData
        //7565 => 7570, // GetSummonActivityData
        //7599 => 7600, // MusicRhythmData
        //7625 => 7606, // GetPetData
        //7682 => 7659, // RogueArcadeGetInfo
        //7745 => 7711, // RogueMagicQuery
        //8139 => 8134, // GetPamSkinData
        //8159 => 8154, // TarotBookGetData
        //8199 => 8194, // GetMarkChest
        //8289 => 8284, // MarbleGetData
        //8380 => 8368, // GetRechargeBenefitInfo
        //8543 => 8704, // GridFightGetData
        //8918 => 8950, // GetChallengePeakData
        //8949 => 8903, // GetCurChallengePeak
        //8969 => 8964, // GetRelicBoxData
        ////8978 => 8991, // GetChallengeTierceController
        //8986 => 8979, // GetChallengeTierceData
        //9018 => 9050, // GetHipplenData
        //9069 => 9087, // GetFiveDimMiniGameData
        //9086 => 9061, // GetFiveDimFluteData
        //9115 => 9120, // GetActivityHotData
        //9228 => 9260, // ChimeraDuelGetData
        //9499 => 9494, // ChooseDeliveryGetData
        //9524 => 9549, // GetAiPamChatInfo
        //9569 => 9564, // GetActiveActivityData
        //9588 => 9620, // ChenLingGetData
        //9685 => 9687, // SocialPlayGetData
        //9746 => 9716, // SocialPlayGetOnlineRoomData
        //9788 => 9820, // PixAirGetData
        //9900 => 9878, // FateRinGetData
        //10059 => 10060, // BlindBoxGetData
        //10199 => 10194, // PetMarbleGetData
        _ => return None,
    })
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

                        Ok(())
                    }
                }
            )*

            async fn on_message(session: &mut PlayerSession, cmd_id: u16, payload: Vec<u8>) -> Result<()> {
                use ::prost::Message;
                if cmd_id != 64 {
                    tracing::info!("raw cmd={cmd_id} len={}: {:02x?}", payload.len(), &payload[..payload.len().min(200)]);
                }
                if cmd_id == GET_BAG_45_REQUEST_CMD_ID {
                    on_get_bag_45_compat(session).await?;
                    return Ok(());
                }
                if cmd_id == GET_AVATAR_DATA_45_REQUEST_CMD_ID {
                    on_get_avatar_data_45_compat(session, &payload).await?;
                    return Ok(());
                }
                if cmd_id == SET_CLIENT_PAUSED_CS_REQ_CMD_ID {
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
    GetBasicInfo;
    GetAvatarData;
    GetPlayerBoardData;
    SetHeadIcon;
    GetAllLineupData;
    GetCurLineupData;
    GetCurSceneInfo;
    PlayerHeartBeat;
    SetAvatarEnhancedId;
    TakePromotionReward;

    // Entity move (dummy!)
    SceneEntityMove;
    EnterSection;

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
    use super::{SetClientPausedCsReq, SetClientPausedScRsp, empty_rsp_cmd_id};
    use prost::Message;

    #[test]
    fn quit_battle_request_gets_a_response() {
        assert_eq!(empty_rsp_cmd_id(108), Some(187));
    }

    #[test]
    fn set_client_paused_response_preserves_requested_state() {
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
}
