use proto::ItemType;

pub mod avatar;
pub mod battle;
pub mod lightcone;
pub mod monster;
pub mod outfit;
pub mod persistent;
pub mod relic;
pub mod scene;

pub use avatar::*;
pub use battle::*;
pub use lightcone::*;
pub use monster::*;
pub use persistent::*;
pub use scene::*;

pub fn get_item_unique_id(internal_uid: u32, item_type: ItemType) -> u32 {
    // freesr-data.json may start internal_uid from 0, while the client reserves
    // unique_id 0 to mean empty/unequipped. Keep relics in 1..=3000 and light
    // cones in 3001..=3500+ to match sync_player deletion ranges.
    if item_type == ItemType::ItemEquipment {
        3001u32.saturating_add(internal_uid)
    } else {
        1u32.saturating_add(internal_uid)
    }
}

#[cfg(test)]
mod tests {
    use super::get_item_unique_id;
    use proto::ItemType;

    #[test]
    fn item_unique_ids_never_collide_with_empty_zero() {
        assert_eq!(get_item_unique_id(0, ItemType::ItemRelic), 1);
        assert_eq!(get_item_unique_id(1, ItemType::ItemRelic), 2);
        assert_eq!(get_item_unique_id(0, ItemType::ItemEquipment), 3001);
        assert_eq!(get_item_unique_id(1, ItemType::ItemEquipment), 3002);
    }
}

#[macro_export]
macro_rules! impl_from {
    ($from:ty, $to:ty, |$param:ident| $body:block) => {
        impl From<$from> for $to {
            fn from($param: $from) -> Self {
                $body
            }
        }

        impl From<&$from> for $to {
            fn from($param: &$from) -> Self {
                $body
            }
        }

        impl From<&mut $from> for $to {
            fn from($param: &mut $from) -> Self {
                $body
            }
        }
    };
}
