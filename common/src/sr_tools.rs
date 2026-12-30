use proto::{Avatar, AvatarPathData};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap, HashSet};

use crate::resources::{AVATAR_SKINS, PROP_INTERACTION_CONFIG, resolve_endgame_node};
use crate::structs::{
    // AllowedLanguages,
    avatar::{AvatarJson, MultiPathAvatar},
    battle::BattleConfig,
    lightcone::Lightcone,
    outfit::{default_player_outfits, validate_player_outfits},
    persistent::{GachaState, Persistent, ProfileAppearance, ScenePropStates},
    relic::Relic,
    scene::{Position, Scene},
};

fn ensure_main_login_location(scene: &mut Scene, position: &mut Position) -> bool {
    let main_scene = Scene::default();
    if scene.entry_id == main_scene.entry_id
        && scene.plane_id == main_scene.plane_id
        && scene.floor_id == main_scene.floor_id
    {
        return false;
    }

    *scene = main_scene;
    *position = Position::default();
    true
}

#[derive(Debug, Serialize, Deserialize)]
pub struct FreesrData {
    #[serde(skip_serializing, skip_deserializing)]
    pub profile_appearance: ProfileAppearance,
    pub lightcones: Vec<Lightcone>,
    pub relics: Vec<Relic>,
    pub avatars: HashMap<u32, AvatarJson>,
    #[serde(default)]
    pub battle_config: BattleConfig,

    // Non freesr-data.json fields
    #[serde(skip_serializing, skip_deserializing)]
    pub lineups: BTreeMap<u32, u32>,
    #[serde(skip_serializing, skip_deserializing)]
    pub position: Position,
    #[serde(skip_serializing, skip_deserializing)]
    pub scene: Scene,
    #[serde(skip_serializing, skip_deserializing)]
    pub main_character: MultiPathAvatar,
    #[serde(skip_serializing, skip_deserializing)]
    pub march_type: MultiPathAvatar,
    #[serde(skip_serializing, skip_deserializing)]
    pub enable_sw_global: Option<bool>,
    #[serde(skip_serializing, skip_deserializing)]
    pub enable_castorice_global: Option<bool>,
    #[serde(skip_serializing, skip_deserializing)]
    pub enable_ex_rank: Option<bool>,
    #[serde(skip_serializing, skip_deserializing)]
    pub challenge_progress:
        BTreeMap<u32, BTreeMap<u32, crate::structs::persistent::ChallengeProgress>>,
    #[serde(skip_serializing, skip_deserializing)]
    pub peak_lineups: BTreeMap<u32, Vec<u32>>,
    #[serde(skip_serializing, skip_deserializing)]
    pub tierce_lineups: BTreeMap<u32, Vec<crate::structs::persistent::SavedChallengeTierceLineup>>,
    #[serde(skip_serializing, skip_deserializing)]
    pub peak_hard_modes: BTreeMap<u32, bool>,
    #[serde(skip_serializing, skip_deserializing)]
    pub active_peak_id: u32,
    #[serde(skip_serializing, skip_deserializing)]
    pub currency_wars_active: bool,
    #[serde(skip_serializing, skip_deserializing)]
    pub currency_wars_division_id: u32,
    #[serde(skip_serializing, skip_deserializing)]
    pub currency_wars_is_overlock: bool,
    #[serde(skip_serializing, skip_deserializing)]
    pub currency_wars_unique_id: u32,
    #[serde(skip_serializing, skip_deserializing)]
    pub challenge_origin_scene: Option<Scene>,
    #[serde(skip_serializing, skip_deserializing)]
    pub challenge_origin_position: Option<Position>,
    #[serde(skip_serializing, skip_deserializing)]
    pub challenge_origin_lineups: Option<BTreeMap<u32, u32>>,
    #[serde(skip_serializing, skip_deserializing)]
    pub challenge_origin_battle_config: Option<BattleConfig>,
    #[serde(skip_serializing, skip_deserializing)]
    pub challenge_active_battle_config: Option<BattleConfig>,
    #[serde(skip_serializing, skip_deserializing)]
    pub spawned_monsters: Vec<crate::structs::persistent::SpawnedMonster>,
    #[serde(skip_serializing, skip_deserializing)]
    pub spawned_battle_config: Option<BattleConfig>,
    #[serde(skip_serializing, skip_deserializing)]
    pub spawned_battle_active: bool,
    #[serde(skip_serializing, skip_deserializing)]
    pub player_outfits: Vec<u32>,
    #[serde(skip_serializing, skip_deserializing)]
    pub scene_prop_states: ScenePropStates,
    #[serde(skip_serializing, skip_deserializing)]
    pub materials: BTreeMap<u32, u32>,
    #[serde(skip_serializing, skip_deserializing)]
    pub material_inventory_initialized: bool,
    #[serde(skip_serializing, skip_deserializing)]
    pub gacha_state: GachaState,
}

impl FreesrData {
    pub fn get_avatar_proto(&self, avatar_id: u32, mc_id: u32, march_id: u32) -> Option<Avatar> {
        let avatar = self.avatars.get(&avatar_id)?;
        let lightcone = self.lightcones.iter().find(|l| l.equip_avatar == avatar_id);
        Some(avatar.to_avatar_proto(lightcone, mc_id, march_id))
    }

    pub fn available_avatar_skin_ids(&self) -> Vec<u32> {
        let skins = match AVATAR_SKINS.as_ref() {
            Ok(skins) => skins,
            Err(error) => {
                tracing::error!("Unable to load avatar skin catalog: {error:#}");
                return Vec::new();
            }
        };
        skins
            .iter()
            .filter(|(_, avatar_id)| self.avatars.contains_key(avatar_id))
            .map(|(skin_id, _)| *skin_id)
            .collect()
    }

    pub fn get_avatar_path_data_proto(&self, avatar_id: u32) -> Option<AvatarPathData> {
        let avatar = self.avatars.get(&avatar_id)?;

        Some(
            avatar.to_avatar_path_data_proto(
                self.lightcones.iter().find(|v| v.equip_avatar == avatar_id),
                self.relics
                    .iter()
                    .filter(|relic| relic.equip_avatar == avatar_id)
                    .collect(),
            ),
        )
    }
}

impl FreesrData {
    pub async fn load() -> anyhow::Result<Self> {
        let persistent: Persistent = serde_json::from_str(
            &tokio::fs::read_to_string("persistent")
                .await
                .unwrap_or_default(),
        )
        .unwrap_or_default();

        // Inventory and battle setup always come from freesr-data.json.
        // `persistent` stores only server-owned gameplay state.
        let mut freesr_data = tokio::fs::read_to_string("freesr-data.json")
            .await
            .map_err(|e| anyhow::anyhow!("failed to read freesr-data.json: {e}"))
            .and_then(|v| {
                serde_json::from_str::<FreesrData>(&v)
                    .map_err(|e| anyhow::anyhow!("freesr-data.json is broken: {e}, pls redownload"))
            })?;

        freesr_data.profile_appearance = persistent.profile_appearance.clone();
        freesr_data.lineups = persistent.lineups.clone();
        freesr_data.position = persistent.position.clone();
        freesr_data.scene = persistent.scene.clone();
        if ensure_main_login_location(&mut freesr_data.scene, &mut freesr_data.position) {
            tracing::warn!(
                "Saved scene is not the main map; restoring the main-map login location"
            );
        }
        freesr_data.main_character = persistent.main_character;
        freesr_data.march_type = persistent.march_type;
        freesr_data.enable_sw_global = persistent.enable_sw_global;
        freesr_data.enable_castorice_global = persistent.enable_castorice_global;
        freesr_data.enable_ex_rank = persistent.enable_ex_rank;
        freesr_data.challenge_progress = persistent.challenge_progress.clone();
        freesr_data.peak_lineups = persistent.peak_lineups.clone();
        freesr_data.tierce_lineups = persistent.tierce_lineups.clone();
        freesr_data.peak_hard_modes = persistent.peak_hard_modes.clone();
        freesr_data.active_peak_id = persistent.active_peak_id;
        freesr_data.currency_wars_active = persistent.currency_wars_active;
        freesr_data.currency_wars_division_id = persistent.currency_wars_division_id;
        freesr_data.currency_wars_is_overlock = persistent.currency_wars_is_overlock;
        freesr_data.currency_wars_unique_id = persistent.currency_wars_unique_id;
        freesr_data.player_outfits = match validate_player_outfits(&persistent.player_outfits) {
            Ok(()) => persistent.player_outfits.clone(),
            Err(error) => {
                tracing::warn!("Ignoring invalid saved player outfits: {error:?}");
                default_player_outfits()
            }
        };
        freesr_data.scene_prop_states = persistent.scene_prop_states.clone();
        freesr_data.materials = persistent.materials.clone();
        freesr_data.material_inventory_initialized =
            persistent.material_inventory_initialized || !persistent.materials.is_empty();
        if !freesr_data.material_inventory_initialized {
            match PROP_INTERACTION_CONFIG.as_ref() {
                Ok(rules) => {
                    for rule in rules.values() {
                        for cost in &rule.item_costs {
                            freesr_data
                                .materials
                                .entry(cost.item_id)
                                .and_modify(|count| *count = (*count).max(cost.item_num))
                                .or_insert(cost.item_num);
                        }
                    }
                }
                Err(error) => {
                    tracing::warn!("Could not seed prop key items: {error:#}");
                }
            }
            freesr_data.material_inventory_initialized = true;
        }
        freesr_data.gacha_state = persistent.gacha_state.clone();
        for (&avatar_id, avatar) in &freesr_data.gacha_state.awarded_avatars {
            if let Some(existing) = freesr_data.avatars.get_mut(&avatar_id) {
                existing.data.rank = existing.data.rank.max(avatar.data.rank);
            } else {
                freesr_data.avatars.insert(avatar_id, avatar.clone());
            }
        }
        for (&internal_uid, lightcone) in &freesr_data.gacha_state.awarded_lightcones {
            if let Some(existing) = freesr_data
                .lightcones
                .iter_mut()
                .find(|existing| existing.internal_uid == internal_uid)
            {
                existing.rank = existing.rank.max(lightcone.rank);
            } else {
                freesr_data.lightcones.push(lightcone.clone());
            }
        }
        for (&avatar_id, &skin_id) in &persistent.dressed_skins {
            let skin_matches_avatar = AVATAR_SKINS
                .as_ref()
                .map(|skins| skins.get(&skin_id) == Some(&avatar_id))
                .unwrap_or(false);
            if !skin_matches_avatar {
                tracing::warn!(
                    "Ignoring saved unknown avatar skin {skin_id} for avatar {avatar_id}"
                );
                continue;
            }
            let Some(avatar) = freesr_data.avatars.get_mut(&avatar_id) else {
                tracing::warn!("Ignoring saved skin {skin_id}; avatar {avatar_id} is unavailable");
                continue;
            };
            avatar.dressed_skin_id = skin_id;
        }
        freesr_data.challenge_origin_scene = persistent.challenge_origin_scene.clone();
        freesr_data.challenge_origin_position = persistent.challenge_origin_position.clone();
        freesr_data.challenge_origin_lineups = persistent.challenge_origin_lineups.clone();
        freesr_data.challenge_origin_battle_config =
            persistent.challenge_origin_battle_config.clone();
        freesr_data.challenge_active_battle_config =
            persistent.challenge_active_battle_config.clone();
        freesr_data.spawned_monsters = persistent.spawned_monsters.clone();

        // Old server runs restarted the entity counter at 40000, which could
        // duplicate IDs already persisted. Renumber collisions before sending
        // the scene snapshot to the client.
        let mut used_entity_ids = HashSet::new();
        let mut next_entity_id = 40_000;
        for spawned in &mut freesr_data.spawned_monsters {
            if !used_entity_ids.insert(spawned.entity_id) {
                while used_entity_ids.contains(&next_entity_id) {
                    next_entity_id += 1;
                }
                spawned.entity_id = next_entity_id;
                used_entity_ids.insert(next_entity_id);
                next_entity_id += 1;
            }
        }

        // Repair saved monsters that were stacked at the exact same location
        // by older versions. Only migrate the player's current map once.
        let current_scene = &freesr_data.scene;
        let mut has_stacked_monsters = false;
        'pairs: for (index, first) in freesr_data.spawned_monsters.iter().enumerate() {
            if first.entry_id != current_scene.entry_id
                || first.plane_id != current_scene.plane_id
                || first.floor_id != current_scene.floor_id
            {
                continue;
            }
            for second in freesr_data.spawned_monsters.iter().skip(index + 1) {
                if second.entry_id == first.entry_id
                    && second.plane_id == first.plane_id
                    && second.floor_id == first.floor_id
                    && second.position.x == first.position.x
                    && second.position.y == first.position.y
                    && second.position.z == first.position.z
                {
                    has_stacked_monsters = true;
                    break 'pairs;
                }
            }
        }
        if has_stacked_monsters {
            let origin = freesr_data.position.clone();
            let mut index = 0;
            for spawned in &mut freesr_data.spawned_monsters {
                if spawned.entry_id == current_scene.entry_id
                    && spawned.plane_id == current_scene.plane_id
                    && spawned.floor_id == current_scene.floor_id
                {
                    spawned.position =
                        crate::structs::persistent::spawned_monster_position(&origin, index);
                    index += 1;
                }
            }
        }

        for (&avatar_id, &enhanced_id) in &persistent.unlocked_ex_ranks {
            if let Some(avatar) = freesr_data.avatars.get_mut(&avatar_id) {
                avatar.unlocked_enhanced_id = Some(enhanced_id);
            }
        }
        // Force the known EX ranks reported by the client to stay unlocked
        // across sessions, even if the client's unlock request is repeated.
        for (avatar_id, ex_rank_id) in [(1204, 120401), (1213, 121301), (1308, 130801)] {
            if let Some(avatar) = freesr_data.avatars.get_mut(&avatar_id) {
                avatar.unlocked_enhanced_id = Some(ex_rank_id);
            }
        }

        if let Some(active_battle_config) = persistent.challenge_active_battle_config.clone() {
            freesr_data.battle_config = active_battle_config;
        }
        freesr_data.challenge_active_battle_config = persistent.challenge_active_battle_config;

        // Challenge IDs are tied to the resource version. If a saved active
        // challenge no longer exists, the client cannot reconstruct its UI on
        // login. Restore the pre-challenge state saved when it was entered.
        if let Some(challenge_id) = freesr_data.battle_config.challenge_id {
            let challenge_node = freesr_data.battle_config.challenge_node.unwrap_or(1);
            // Login resumes through GetCurChallenge (the legacy challenge
            // protocol). A Tierce-only ID cannot be resumed through that
            // response even if it exists in ChallengeMazeTierceConfig.
            let challenge_is_supported =
                resolve_endgame_node(challenge_id, challenge_node).is_some();
            if !challenge_is_supported {
                if let (
                    Some(origin_scene),
                    Some(origin_position),
                    Some(origin_lineups),
                    Some(origin_battle_config),
                ) = (
                    freesr_data.challenge_origin_scene.clone(),
                    freesr_data.challenge_origin_position.clone(),
                    freesr_data.challenge_origin_lineups.clone(),
                    freesr_data.challenge_origin_battle_config.clone(),
                ) {
                    tracing::warn!(
                        "Discarding stale challenge state {challenge_id}; restoring saved origin scene"
                    );
                    freesr_data.scene = origin_scene;
                    freesr_data.position = origin_position;
                    freesr_data.lineups = origin_lineups;
                    freesr_data.battle_config = origin_battle_config;
                    freesr_data.challenge_origin_scene = None;
                    freesr_data.challenge_origin_position = None;
                    freesr_data.challenge_origin_lineups = None;
                    freesr_data.challenge_origin_battle_config = None;
                    freesr_data.challenge_active_battle_config = None;
                }
            }
        }
        // freesr_data.game_language = persistent.game_language;
        // freesr_data.voice_langauge = persistent.voice_language;

        // remove unequipped lightcones
        if freesr_data.lightcones.len() > 1500 {
            freesr_data.lightcones.retain(|v| v.equip_avatar != 0);
        }

        // remove unequipped relics
        if freesr_data.relics.len() > 3000 {
            freesr_data.relics.retain(|v| v.equip_avatar != 0);
        }

        freesr_data.verify_lineup().await;

        if freesr_data.march_type as u32 > 8000 {
            freesr_data.march_type = MultiPathAvatar::MarchHunt;
        }

        Ok(freesr_data)
    }

    pub async fn update(&mut self) -> anyhow::Result<()> {
        *self = Self::load().await?;
        Ok(())
    }

    // pub async fn refresh_persistent(&mut self) -> anyhow::Result<()> {
    //     let persistent: Persistent = serde_json::from_str(
    //         &tokio::fs::read_to_string("persistent")
    //             .await
    //             .unwrap_or_default(),
    //     )
    //     .unwrap_or_default();

    //     self.lineups = persistent.lineups;
    //     self.position = persistent.position;
    //     self.scene = persistent.scene;
    //     self.main_character = persistent.main_character;
    //     self.march_type = persistent.march_type;
    //     self.enable_sw_global = persistent.enable_sw_global;
    //     self.enable_castorice_global = persistent.enable_castorice_global;

    //     Ok(())
    // }

    async fn verify_lineup(&mut self) {
        if self.lineups.is_empty() {
            self.lineups = BTreeMap::<u32, u32>::from([(0, 8001), (1, 0), (2, 0), (3, 0)])
        } else if self.lineups.len() < 4 {
            for i in self.lineups.len()..4 {
                self.lineups.insert(i as u32, 0);
            }
        }
        self.save_persistent().await;
    }

    pub async fn save_persistent(&self) {
        if let Err(error) = self.save_persistent_checked().await {
            tracing::error!("Failed to save persistent state: {error:#}");
        }
    }

    pub async fn save_persistent_checked(&self) -> anyhow::Result<()> {
        let data = serde_json::to_string_pretty(&Persistent {
            profile_appearance: self.profile_appearance.clone(),
            lineups: self.lineups.clone(),
            main_character: self.main_character,
            position: self.position.clone(),
            scene: self.scene.clone(),
            march_type: self.march_type,
            enable_sw_global: self.enable_sw_global,
            enable_castorice_global: self.enable_castorice_global,
            enable_ex_rank: self.enable_ex_rank,
            challenge_progress: self.challenge_progress.clone(),
            peak_lineups: self.peak_lineups.clone(),
            tierce_lineups: self.tierce_lineups.clone(),
            peak_hard_modes: self.peak_hard_modes.clone(),
            active_peak_id: self.active_peak_id,
            currency_wars_active: self.currency_wars_active,
            currency_wars_division_id: self.currency_wars_division_id,
            currency_wars_is_overlock: self.currency_wars_is_overlock,
            currency_wars_unique_id: self.currency_wars_unique_id,
            challenge_origin_scene: self.challenge_origin_scene.clone(),
            challenge_origin_position: self.challenge_origin_position.clone(),
            challenge_origin_lineups: self.challenge_origin_lineups.clone(),
            challenge_origin_battle_config: self.challenge_origin_battle_config.clone(),
            challenge_active_battle_config: self
                .battle_config
                .challenge_id
                .map(|_| self.battle_config.clone()),
            spawned_monsters: self.spawned_monsters.clone(),
            unlocked_ex_ranks: self
                .avatars
                .iter()
                .filter_map(|(&avatar_id, avatar)| {
                    avatar.unlocked_enhanced_id.map(|id| (avatar_id, id))
                })
                .collect(),
            dressed_skins: self
                .avatars
                .iter()
                .filter_map(|(&avatar_id, avatar)| {
                    (avatar.dressed_skin_id != 0).then_some((avatar_id, avatar.dressed_skin_id))
                })
                .collect(),
            player_outfits: self.player_outfits.clone(),
            scene_prop_states: self.scene_prop_states.clone(),
            materials: self.materials.clone(),
            material_inventory_initialized: self.material_inventory_initialized,
            gacha_state: self.gacha_state.clone(),
            // game_language: self.game_language,
            // voice_language: self.voice_langauge,
        })?;
        tokio::fs::write("persistent", data).await?;
        tracing::info!("persistent saved");
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saved_non_main_scene_starts_at_the_main_map() {
        let mut scene = Scene {
            plane_id: 20322,
            floor_id: 20322001,
            entry_id: 2032202,
        };
        let mut position = Position {
            x: 670,
            y: -12475,
            z: -596658,
            rot_y: 358223,
        };

        assert!(ensure_main_login_location(&mut scene, &mut position));
        assert_eq!(scene.entry_id, 2060101);
        assert_eq!(scene.plane_id, 20601);
        assert_eq!(scene.floor_id, 20601001);
        assert_eq!(position.x, -88);
        assert_eq!(position.y, -12463);
        assert_eq!(position.z, -593309);
        assert_eq!(position.rot_y, 0);
    }

    #[test]
    fn main_map_login_location_preserves_the_saved_position() {
        let mut scene = Scene {
            plane_id: 20601,
            floor_id: 20601001,
            entry_id: 2060101,
        };
        let mut position = Position {
            x: 1,
            y: 2,
            z: 3,
            rot_y: 4,
        };

        assert!(!ensure_main_login_location(&mut scene, &mut position));
        assert_eq!(scene.entry_id, 2060101);
        assert_eq!(position.x, 1);
    }

    #[test]
    fn scene_with_main_entry_but_inconsistent_plane_resets_to_main_map() {
        let mut scene = Scene {
            plane_id: 20322,
            floor_id: 20322001,
            entry_id: 2060101,
        };
        let mut position = Position {
            x: 1,
            y: 2,
            z: 3,
            rot_y: 4,
        };

        assert!(ensure_main_login_location(&mut scene, &mut position));
        assert_eq!(scene.plane_id, 20601);
        assert_eq!(scene.floor_id, 20601001);
        assert_eq!(position.x, -88);
    }
}
