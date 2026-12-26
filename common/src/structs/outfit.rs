use std::collections::HashSet;

#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq)]
pub enum PlayerOutfitSlot {
    HeadDecor,
    WeaponWarrior,
    WeaponKnight,
    WeaponShaman,
    WeaponMemory,
    WeaponElation,
    WeaponFinality,
    Coat,
    BackDecor,
}

#[derive(Clone, Copy, Debug)]
pub struct PlayerOutfitDefinition {
    pub id: u32,
    pub item_id: Option<u32>,
    pub slot: PlayerOutfitSlot,
}

pub const DEFAULT_PLAYER_OUTFITS: [u32; 9] = [1000, 2000, 2100, 2200, 2300, 2400, 2500, 3000, 4000];

pub const PLAYER_OUTFITS: [PlayerOutfitDefinition; 30] = [
    PlayerOutfitDefinition {
        id: 1000,
        item_id: None,
        slot: PlayerOutfitSlot::HeadDecor,
    },
    PlayerOutfitDefinition {
        id: 1001,
        item_id: Some(227001),
        slot: PlayerOutfitSlot::HeadDecor,
    },
    PlayerOutfitDefinition {
        id: 1002,
        item_id: Some(227002),
        slot: PlayerOutfitSlot::HeadDecor,
    },
    PlayerOutfitDefinition {
        id: 1003,
        item_id: Some(227003),
        slot: PlayerOutfitSlot::HeadDecor,
    },
    PlayerOutfitDefinition {
        id: 1004,
        item_id: Some(227004),
        slot: PlayerOutfitSlot::HeadDecor,
    },
    PlayerOutfitDefinition {
        id: 1005,
        item_id: Some(227005),
        slot: PlayerOutfitSlot::HeadDecor,
    },
    PlayerOutfitDefinition {
        id: 1006,
        item_id: Some(227006),
        slot: PlayerOutfitSlot::HeadDecor,
    },
    PlayerOutfitDefinition {
        id: 1007,
        item_id: Some(227007),
        slot: PlayerOutfitSlot::HeadDecor,
    },
    PlayerOutfitDefinition {
        id: 1008,
        item_id: Some(227008),
        slot: PlayerOutfitSlot::HeadDecor,
    },
    PlayerOutfitDefinition {
        id: 1009,
        item_id: Some(227009),
        slot: PlayerOutfitSlot::HeadDecor,
    },
    PlayerOutfitDefinition {
        id: 1010,
        item_id: Some(227010),
        slot: PlayerOutfitSlot::HeadDecor,
    },
    PlayerOutfitDefinition {
        id: 1012,
        item_id: Some(227012),
        slot: PlayerOutfitSlot::HeadDecor,
    },
    PlayerOutfitDefinition {
        id: 1013,
        item_id: Some(227013),
        slot: PlayerOutfitSlot::HeadDecor,
    },
    PlayerOutfitDefinition {
        id: 1016,
        item_id: Some(227016),
        slot: PlayerOutfitSlot::HeadDecor,
    },
    PlayerOutfitDefinition {
        id: 1017,
        item_id: Some(227017),
        slot: PlayerOutfitSlot::HeadDecor,
    },
    PlayerOutfitDefinition {
        id: 1018,
        item_id: Some(227018),
        slot: PlayerOutfitSlot::HeadDecor,
    },
    PlayerOutfitDefinition {
        id: 1019,
        item_id: Some(227019),
        slot: PlayerOutfitSlot::HeadDecor,
    },
    PlayerOutfitDefinition {
        id: 1020,
        item_id: Some(227021),
        slot: PlayerOutfitSlot::HeadDecor,
    },
    PlayerOutfitDefinition {
        id: 2000,
        item_id: None,
        slot: PlayerOutfitSlot::WeaponWarrior,
    },
    PlayerOutfitDefinition {
        id: 2100,
        item_id: None,
        slot: PlayerOutfitSlot::WeaponKnight,
    },
    PlayerOutfitDefinition {
        id: 2200,
        item_id: None,
        slot: PlayerOutfitSlot::WeaponShaman,
    },
    PlayerOutfitDefinition {
        id: 2300,
        item_id: None,
        slot: PlayerOutfitSlot::WeaponMemory,
    },
    PlayerOutfitDefinition {
        id: 2400,
        item_id: None,
        slot: PlayerOutfitSlot::WeaponElation,
    },
    PlayerOutfitDefinition {
        id: 2500,
        item_id: None,
        slot: PlayerOutfitSlot::WeaponFinality,
    },
    PlayerOutfitDefinition {
        id: 3000,
        item_id: None,
        slot: PlayerOutfitSlot::Coat,
    },
    PlayerOutfitDefinition {
        id: 3001,
        item_id: Some(229001),
        slot: PlayerOutfitSlot::Coat,
    },
    PlayerOutfitDefinition {
        id: 3002,
        item_id: Some(227022),
        slot: PlayerOutfitSlot::Coat,
    },
    PlayerOutfitDefinition {
        id: 4000,
        item_id: None,
        slot: PlayerOutfitSlot::BackDecor,
    },
    PlayerOutfitDefinition {
        id: 4001,
        item_id: Some(227015),
        slot: PlayerOutfitSlot::BackDecor,
    },
    PlayerOutfitDefinition {
        id: 4002,
        item_id: Some(227020),
        slot: PlayerOutfitSlot::BackDecor,
    },
];

pub fn validate_player_outfits(outfits: &[u32]) -> Result<(), PlayerOutfitValidationError> {
    let mut selected_slots = HashSet::new();

    for outfit_id in outfits {
        let Some(outfit) = PLAYER_OUTFITS.iter().find(|outfit| outfit.id == *outfit_id) else {
            return Err(PlayerOutfitValidationError::UnknownOutfit);
        };
        if !selected_slots.insert(outfit.slot) {
            return Err(PlayerOutfitValidationError::SlotConflict);
        }
    }

    Ok(())
}

pub fn player_outfit_item_ids() -> impl Iterator<Item = u32> {
    PLAYER_OUTFITS.iter().filter_map(|outfit| outfit.item_id)
}

pub fn default_player_outfits() -> Vec<u32> {
    DEFAULT_PLAYER_OUTFITS.to_vec()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlayerOutfitValidationError {
    UnknownOutfit,
    SlotConflict,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn outfit_catalog_accepts_defaults_and_multiple_path_weapons() {
        let outfits = [1000, 2000, 2100, 2200, 2300, 2400, 2500, 3001, 4001];
        assert_eq!(validate_player_outfits(&outfits), Ok(()));
    }

    #[test]
    fn outfit_catalog_rejects_unknown_ids_and_conflicting_slots() {
        assert_eq!(
            validate_player_outfits(&[9999]),
            Err(PlayerOutfitValidationError::UnknownOutfit)
        );
        assert_eq!(
            validate_player_outfits(&[1000, 1001]),
            Err(PlayerOutfitValidationError::SlotConflict)
        );
    }

    #[test]
    fn outfit_item_ids_match_all_unlockable_catalog_items() {
        assert_eq!(player_outfit_item_ids().count(), 21);
        assert_eq!(PLAYER_OUTFITS.len(), 30);
    }
}
