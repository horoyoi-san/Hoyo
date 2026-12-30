use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::{
    avatar::{AvatarJson, MultiPathAvatar},
    battle::BattleConfig,
    lightcone::Lightcone,
    outfit::default_player_outfits,
    scene::{Position, Scene},
};

pub type ScenePropStates = BTreeMap<u32, BTreeMap<u32, BTreeMap<u32, u32>>>;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct ProfileAppearance {
    pub head_icon_id: u32,
    pub personal_card_id: u32,
    pub chat_bubble_id: u32,
    pub phone_theme_id: u32,
}

impl Default for ProfileAppearance {
    fn default() -> Self {
        Self {
            head_icon_id: 208012,
            personal_card_id: 253000,
            chat_bubble_id: 220000,
            phone_theme_id: 221000,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct GachaState {
    pub regular_passes: u32,
    pub special_passes: u32,
    pub stellar_jade: u32,
    pub standard_five_star_pity: u32,
    pub standard_four_star_pity: u32,
    pub awarded_avatars: BTreeMap<u32, AvatarJson>,
    pub awarded_lightcones: BTreeMap<u32, Lightcone>,
}

impl Default for GachaState {
    fn default() -> Self {
        Self {
            regular_passes: 67,
            special_passes: 67,
            stellar_jade: 0,
            standard_five_star_pity: 0,
            standard_four_star_pity: 0,
            awarded_avatars: BTreeMap::new(),
            awarded_lightcones: BTreeMap::new(),
        }
    }
}

// #[derive(Serialize, Deserialize, Clone, Debug, Copy, PartialEq, Eq, Default)]
// #[repr(u32)]
// pub enum AllowedLanguages {
//     #[default]
//     En,
//     Jp,
//     Kr,
//     Cn,
// }

// impl FromStr for AllowedLanguages {
//     type Err = ();

//     fn from_str(input: &str) -> Result<AllowedLanguages, Self::Err> {
//         match input {
//             "en" => Ok(AllowedLanguages::En),
//             "kr" => Ok(AllowedLanguages::Kr),
//             "jp" => Ok(AllowedLanguages::Jp),
//             "cn" => Ok(AllowedLanguages::Cn),
//             _ => Ok(AllowedLanguages::En),
//         }
//     }
// }

#[derive(Debug, Serialize, Deserialize)]
pub struct Persistent {
    #[serde(default)]
    pub profile_appearance: ProfileAppearance,
    #[serde(default)]
    pub lineups: BTreeMap<u32, u32>,
    #[serde(default)]
    pub challenge_progress: BTreeMap<u32, BTreeMap<u32, ChallengeProgress>>,
    #[serde(default)]
    pub peak_lineups: BTreeMap<u32, Vec<u32>>,
    #[serde(default)]
    pub tierce_lineups: BTreeMap<u32, Vec<SavedChallengeTierceLineup>>,
    #[serde(default)]
    pub peak_hard_modes: BTreeMap<u32, bool>,
    #[serde(default)]
    pub active_peak_id: u32,
    #[serde(default)]
    pub selected_peak_group_id: u32,
    #[serde(default)]
    pub currency_wars_active: bool,
    #[serde(default)]
    pub currency_wars_division_id: u32,
    #[serde(default)]
    pub currency_wars_is_overlock: bool,
    #[serde(default)]
    pub currency_wars_unique_id: u32,
    #[serde(default)]
    pub challenge_origin_scene: Option<Scene>,
    #[serde(default)]
    pub challenge_origin_position: Option<Position>,
    #[serde(default)]
    pub challenge_origin_lineups: Option<BTreeMap<u32, u32>>,
    #[serde(default)]
    pub challenge_origin_battle_config: Option<BattleConfig>,
    #[serde(default)]
    pub challenge_active_battle_config: Option<BattleConfig>,
    #[serde(default)]
    pub spawned_monsters: Vec<SpawnedMonster>,
    #[serde(default)]
    pub position: Position,
    #[serde(default)]
    pub scene: Scene,
    pub main_character: MultiPathAvatar,
    pub march_type: MultiPathAvatar,
    // pub game_language: AllowedLanguages,
    // pub voice_language: AllowedLanguages,
    #[serde(default = "default_true")]
    pub enable_sw_global: Option<bool>,
    #[serde(default = "default_true")]
    pub enable_castorice_global: Option<bool>,
    #[serde(default = "default_true")]
    pub enable_ex_rank: Option<bool>,
    #[serde(default)]
    pub unlocked_ex_ranks: BTreeMap<u32, u32>,
    #[serde(default)]
    pub dressed_skins: BTreeMap<u32, u32>,
    #[serde(default = "default_player_outfits")]
    pub player_outfits: Vec<u32>,
    #[serde(default)]
    pub scene_prop_states: ScenePropStates,
    #[serde(default)]
    pub materials: BTreeMap<u32, u32>,
    #[serde(default)]
    pub material_inventory_initialized: bool,
    #[serde(default)]
    pub gacha_state: GachaState,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpawnedMonster {
    pub entry_id: u32,
    pub plane_id: u32,
    pub floor_id: u32,
    pub group_id: u32,
    pub inst_id: u32,
    pub entity_id: u32,
    pub monster_id: u32,
    pub event_id: u32,
    pub position: Position,
}

pub fn spawned_monster_position(origin: &Position, index: usize) -> Position {
    // Keep spawned monsters in a compact three-column formation in front of
    // the player, instead of stacking every entity at one coordinate.
    let yaw = (f64::from(origin.rot_y) / 1000.0).to_radians();
    let forward = 800.0 + (index / 3) as f64 * 800.0;
    let sideways = match index % 3 {
        0 => -600.0,
        1 => 0.0,
        _ => 600.0,
    };

    Position {
        x: origin.x + (yaw.cos() * forward + yaw.sin() * sideways).round() as i32,
        y: origin.y,
        z: origin.z + (-yaw.sin() * forward + yaw.cos() * sideways).round() as i32,
        rot_y: origin.rot_y,
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ChallengeProgress {
    pub stage_id: u32,
    pub star: u32,
    #[serde(default)]
    pub group_id: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SavedChallengeTierceLineup {
    #[serde(default)]
    pub avatar_ids: Vec<u32>,
    #[serde(default)]
    pub buff_id: u32,
}

fn default_true() -> Option<bool> {
    Some(true)
}

impl Default for Persistent {
    fn default() -> Self {
        Self {
            profile_appearance: ProfileAppearance::default(),
            lineups: BTreeMap::from([(0, 1601), (1, 1507), (2, 1506), (3, 1005)]),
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
            position: Default::default(),
            main_character: MultiPathAvatar::FemaleFinality,
            scene: Default::default(),
            march_type: MultiPathAvatar::MarchHunt,
            // game_language: AllowedLanguages::En,
            // voice_language: AllowedLanguages::Jp,
            enable_sw_global: Some(true),
            enable_castorice_global: Some(true),
            enable_ex_rank: Some(true),
            unlocked_ex_ranks: BTreeMap::new(),
            dressed_skins: BTreeMap::new(),
            player_outfits: default_player_outfits(),
            scene_prop_states: BTreeMap::new(),
            materials: BTreeMap::new(),
            material_inventory_initialized: false,
            gacha_state: GachaState::default(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dressed_skins_persist_and_legacy_state_defaults_empty() {
        let mut persistent = Persistent::default();
        persistent.dressed_skins.insert(1502, 1150201);

        let serialized = serde_json::to_value(&persistent).unwrap();
        let loaded: Persistent = serde_json::from_value(serialized.clone()).unwrap();
        assert_eq!(loaded.dressed_skins.get(&1502), Some(&1150201));

        let mut legacy_state = serialized;
        legacy_state
            .as_object_mut()
            .unwrap()
            .remove("dressed_skins");
        let loaded: Persistent = serde_json::from_value(legacy_state).unwrap();
        assert!(loaded.dressed_skins.is_empty());
    }

    #[test]
    fn tierce_lineups_persist_and_legacy_state_defaults_empty() {
        let mut persistent = Persistent::default();
        persistent.tierce_lineups.insert(
            5813,
            vec![SavedChallengeTierceLineup {
                avatar_ids: vec![1601, 8001],
                buff_id: 501,
            }],
        );

        let serialized = serde_json::to_value(&persistent).unwrap();
        let loaded: Persistent = serde_json::from_value(serialized.clone()).unwrap();
        assert_eq!(
            loaded.tierce_lineups.get(&5813).unwrap()[0].avatar_ids,
            vec![1601, 8001]
        );
        assert_eq!(loaded.tierce_lineups.get(&5813).unwrap()[0].buff_id, 501);

        let mut legacy_state = serialized;
        legacy_state
            .as_object_mut()
            .unwrap()
            .remove("tierce_lineups");
        let loaded: Persistent = serde_json::from_value(legacy_state).unwrap();
        assert!(loaded.tierce_lineups.is_empty());
    }

    #[test]
    fn player_outfits_persist_and_legacy_state_uses_defaults() {
        let mut persistent = Persistent::default();
        persistent.player_outfits = vec![1000, 2000, 2100, 2200, 2300, 2400, 2500, 3001, 4001];

        let serialized = serde_json::to_value(&persistent).unwrap();
        let loaded: Persistent = serde_json::from_value(serialized.clone()).unwrap();
        assert_eq!(loaded.player_outfits, persistent.player_outfits);

        let mut legacy_state = serialized;
        legacy_state
            .as_object_mut()
            .unwrap()
            .remove("player_outfits");
        let loaded: Persistent = serde_json::from_value(legacy_state).unwrap();
        assert_eq!(loaded.player_outfits, default_player_outfits());
    }

    #[test]
    fn scene_prop_states_persist_and_legacy_state_defaults_empty() {
        let mut persistent = Persistent::default();
        persistent
            .scene_prop_states
            .entry(30150003)
            .or_default()
            .entry(14)
            .or_default()
            .insert(200001, 1);

        let serialized = serde_json::to_value(&persistent).unwrap();
        let loaded: Persistent = serde_json::from_value(serialized.clone()).unwrap();
        assert_eq!(
            loaded
                .scene_prop_states
                .get(&30150003)
                .and_then(|groups| groups.get(&14))
                .and_then(|props| props.get(&200001)),
            Some(&1)
        );

        let mut legacy_state = serialized;
        legacy_state
            .as_object_mut()
            .unwrap()
            .remove("scene_prop_states");
        let loaded: Persistent = serde_json::from_value(legacy_state).unwrap();
        assert!(loaded.scene_prop_states.is_empty());
    }

    #[test]
    fn legacy_persistent_state_gets_default_gacha_inventory() {
        let mut saved = serde_json::to_value(Persistent::default()).unwrap();
        saved.as_object_mut().unwrap().remove("gacha_state");

        let loaded: Persistent = serde_json::from_value(saved).unwrap();

        assert_eq!(loaded.gacha_state.regular_passes, 67);
        assert_eq!(loaded.gacha_state.special_passes, 67);
        assert_eq!(loaded.gacha_state.stellar_jade, 0);
    }

    #[test]
    fn selected_peak_group_id_persists_and_legacy_state_defaults_zero() {
        let mut persistent = Persistent::default();
        persistent.selected_peak_group_id = 3;

        let serialized = serde_json::to_value(&persistent).unwrap();
        let loaded: Persistent = serde_json::from_value(serialized.clone()).unwrap();
        assert_eq!(loaded.selected_peak_group_id, 3);

        let mut legacy_state = serialized;
        legacy_state
            .as_object_mut()
            .unwrap()
            .remove("selected_peak_group_id");
        let loaded: Persistent = serde_json::from_value(legacy_state).unwrap();
        assert_eq!(loaded.selected_peak_group_id, 0);
    }

    #[test]
    fn phone_theme_id_persists_and_legacy_profile_defaults_nameless_journey() {
        let mut persistent = Persistent::default();
        persistent.profile_appearance.phone_theme_id = 221013;

        let serialized = serde_json::to_value(&persistent).unwrap();
        let loaded: Persistent = serde_json::from_value(serialized.clone()).unwrap();
        assert_eq!(loaded.profile_appearance.phone_theme_id, 221013);

        let mut legacy_state = serialized;
        legacy_state["profile_appearance"]
            .as_object_mut()
            .unwrap()
            .remove("phone_theme_id");
        let loaded: Persistent = serde_json::from_value(legacy_state).unwrap();
        assert_eq!(loaded.profile_appearance.phone_theme_id, 221000);
    }
}
