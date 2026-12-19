#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum NoteIcon {
    Cart,
    Home,
    Heart,
    Star,
    Gift,
    Book,
    Pencil,
    Check,
    Calendar,
    Plane,
    Car,
    Food,
    Coffee,
    Wrench,
    Dumbbell,
    Pill,
    Coin,
    Music,
    Paw,
    Tree,
}

impl NoteIcon {
    pub(crate) const ALL: [Self; 20] = [
        Self::Cart,
        Self::Home,
        Self::Heart,
        Self::Star,
        Self::Gift,
        Self::Book,
        Self::Pencil,
        Self::Check,
        Self::Calendar,
        Self::Plane,
        Self::Car,
        Self::Food,
        Self::Coffee,
        Self::Wrench,
        Self::Dumbbell,
        Self::Pill,
        Self::Coin,
        Self::Music,
        Self::Paw,
        Self::Tree,
    ];

    pub(crate) fn from_storage_key(key: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|icon: &Self| icon.storage_key() == key)
    }

    pub(crate) const fn storage_key(self) -> &'static str {
        match self {
            Self::Cart => "cart",
            Self::Home => "home",
            Self::Heart => "heart",
            Self::Star => "star",
            Self::Gift => "gift",
            Self::Book => "book",
            Self::Pencil => "pencil",
            Self::Check => "check",
            Self::Calendar => "calendar",
            Self::Plane => "plane",
            Self::Car => "car",
            Self::Food => "food",
            Self::Coffee => "coffee",
            Self::Wrench => "wrench",
            Self::Dumbbell => "dumbbell",
            Self::Pill => "pill",
            Self::Coin => "coin",
            Self::Music => "music",
            Self::Paw => "paw",
            Self::Tree => "tree",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_icon_round_trips_through_a_unique_storage_key() {
        for icon in NoteIcon::ALL {
            assert_eq!(NoteIcon::from_storage_key(icon.storage_key()), Some(icon));
        }
        let mut keys: Vec<&str> = NoteIcon::ALL.map(NoteIcon::storage_key).to_vec();
        keys.sort_unstable();
        keys.dedup();
        assert_eq!(keys.len(), NoteIcon::ALL.len());
    }
}
