//! Interface strings (FR / EN), compiled as read-only `&'static` data.
//! Catalog content (exhibits, wings, hall) lives in `data/museum*.json`.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Lang {
    #[default]
    Fr,
    En,
}

impl Lang {
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::Fr => "fr",
            Self::En => "en",
        }
    }

    #[must_use]
    pub const fn other(self) -> Self {
        match self {
            Self::Fr => Self::En,
            Self::En => Self::Fr,
        }
    }

    /// Parses a BCP 47 tag such as `en-GB`; anything else falls back to French.
    #[must_use]
    pub fn from_tag(tag: &str) -> Self {
        if tag.len() >= 2 && tag.as_bytes()[..2].eq_ignore_ascii_case(b"en") {
            Self::En
        } else {
            Self::Fr
        }
    }

    #[must_use]
    pub const fn ui(self) -> &'static Ui {
        match self {
            Self::Fr => &FR,
            Self::En => &EN,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Ui {
    // Lang
    pub lang_switch_aria: &'static str,
    pub lang_switch_label: &'static str,
    // Shell
    pub back: &'static str,
    pub home_aria: &'static str,
    pub map_aria: &'static str,
    pub map_close_aria: &'static str,
    pub map_title: &'static str,
    pub map_hall_item: &'static str,
    pub map_hall_meta: &'static str,
    pub map_permanent_title: &'static str,
    pub map_temporary_title: &'static str,
    pub room_word: &'static str,
    pub room_word_upper: &'static str,
    pub fiction: &'static str,
    // Hall
    pub hall_aria: &'static str,
    pub mode_explore: &'static str,
    pub mode_tour: &'static str,
    pub enter_permanent_aria: &'static str,
    pub enter_temporary_aria: &'static str,
    pub robert_hall_aria: &'static str,
    // Room
    pub gallery_fallback: &'static str,
    pub exposition_fallback: &'static str,
    pub robert_room_aria: &'static str,
    pub robert_alt: &'static str,
    pub robert_role_room: &'static str,
    pub story_open: &'static str,
    pub story_close: &'static str,
    pub prospective_note: &'static str,
    pub prospective_pill: &'static str,
    pub prospective_tag: &'static str,
    pub sheet_close_aria: &'static str,
    pub rooms_nav_aria: &'static str,
    pub previous: &'static str,
    pub next: &'static str,
    pub hall: &'static str,
    pub no_room: &'static str,
    // Robert bar
    pub robert_dialog_aria: &'static str,
    pub robert_close_aria: &'static str,
    // Minimap
    pub minimap_open_aria: &'static str,
    pub minimap_title: &'static str,
    pub minimap_alt: &'static str,
    pub minimap_here: &'static str,
    // Theme
    pub crossing_start: &'static str,
    pub crossing_stop: &'static str,
    pub crossing_aria: &'static str,
    pub notice_offline: &'static str,
    pub notice_back_online: &'static str,
    pub notice_swell: &'static str,
    pub notice_tunnel: &'static str,
    pub notice_british: &'static str,
    pub notice_france: &'static str,
    pub notice_family: &'static str,
    // Quiz
    pub quiz_button: &'static str,
    pub quiz_title: &'static str,
    pub quiz_close_aria: &'static str,
    pub quiz_progress: &'static str,
    pub quiz_q_year: &'static str,
    pub quiz_q_era: &'static str,
    pub quiz_q_title: &'static str,
    pub quiz_real: &'static str,
    pub quiz_fiction: &'static str,
    pub quiz_correct: &'static str,
    pub quiz_wrong: &'static str,
    pub quiz_next: &'static str,
    pub quiz_finish: &'static str,
    pub quiz_score: &'static str,
    pub quiz_best: &'static str,
    pub quiz_synced: &'static str,
    pub quiz_pending: &'static str,
    pub quiz_replay: &'static str,
    pub quiz_close: &'static str,
    pub quiz_locked: &'static str,
}

pub const FR: Ui = Ui {
    lang_switch_aria: "Passer l'interface en anglais",
    lang_switch_label: "EN",
    back: "Retour",
    home_aria: "Retourner au Hall d'entrée du musée",
    map_aria: "Plan du musée",
    map_close_aria: "Fermer le plan",
    map_title: "Plan du musée · Navigation rapide",
    map_hall_item: "01 · Hall d’entrée",
    map_hall_meta: "ACCUEIL",
    map_permanent_title: "01 · Exposition Permanente",
    map_temporary_title: "02 · Exposition Temporaire",
    room_word: "Pièce",
    room_word_upper: "PIÈCE",
    fiction: "FICTION",
    hall_aria: "Hall d'entrée du musée",
    mode_explore: "EXPLORATION",
    mode_tour: "VISITE GUIDÉE",
    enter_permanent_aria: "Entrer dans l'Exposition Permanente",
    enter_temporary_aria: "Entrer dans l'Exposition Temporaire",
    robert_hall_aria: "Parler à Robert ou lancer la visite guidée",
    gallery_fallback: "Galerie",
    exposition_fallback: "EXPOSITION",
    robert_room_aria: "Parler à Robert",
    robert_alt: "Robert, le guide du musée",
    robert_role_room: "ROBERT  /  GUIDE DU MUSÉE",
    story_open: "Lire l'histoire",
    story_close: "Fermer l'histoire",
    prospective_note: "Récit prospectif (2027 – 2046) : projection de fiction scientifique basée sur les recherches actuelles.",
    prospective_pill: "PROSPECTIVE · FICTION",
    prospective_tag: "PROSPECTIVE",
    sheet_close_aria: "Fermer la fiche détaillée",
    rooms_nav_aria: "Navigation entre les pièces",
    previous: "Précédent",
    next: "Suivant",
    hall: "Hall",
    no_room: "Aucune pièce disponible dans le catalogue.",
    robert_dialog_aria: "Dialogue avec Robert",
    robert_close_aria: "Fermer le message de Robert",
    minimap_open_aria: "Ouvrir le plan complet du musée",
    minimap_title: "PLAN DU MUSÉE",
    minimap_alt: "Plan schématique des ailes du musée",
    minimap_here: "Vous êtes ici",
    crossing_start: "🌊 Traversée",
    crossing_stop: "■ Arrêter",
    crossing_aria: "Lancer ou arrêter la traversée du tunnel sous la Manche (démo)",
    notice_offline: "Hors ligne : le musée reste visitable, vos scores seront envoyés au retour du réseau.",
    notice_back_online: "Connexion rétablie.",
    notice_swell: "🌊 Houle sur la Manche… accrochez-vous !",
    notice_tunnel: "🌑 Entrée dans le tunnel : connexion coupée (simulation), le musée reste disponible.",
    notice_british: "🇬🇧 Contrôle britannique ! L'interface passe en anglais.",
    notice_france: "🇫🇷 Retour en France ! L'interface repasse en français.",
    notice_family: "🎲 Pause famille : un quiz hors ligne vous attend !",
    quiz_button: "🎲 Quiz",
    quiz_title: "Quiz en famille",
    quiz_close_aria: "Fermer le quiz",
    quiz_progress: "Question",
    quiz_q_year: "En quelle année cela s'est-il passé (ou se passera-t-il) ?",
    quiz_q_era: "Événement réel ou fiction ?",
    quiz_q_title: "Trouvez la traduction anglaise de ce titre :",
    quiz_real: "Événement réel (2006 – 2026)",
    quiz_fiction: "Fiction (2027 – 2046)",
    quiz_correct: "✅ Bravo !",
    quiz_wrong: "❌ Pas tout à fait : la bonne réponse est surlignée.",
    quiz_next: "Question suivante",
    quiz_finish: "Voir mon score",
    quiz_score: "Votre score",
    quiz_best: "Meilleur score sur cet appareil",
    quiz_synced: "✔ Score envoyé au musée.",
    quiz_pending: "⏳ Hors ligne : score gardé sur l'appareil, envoi au retour du réseau.",
    quiz_replay: "Rejouer",
    quiz_close: "Fermer",
        quiz_locked: "Disponible pendant la traversée, à la pause famille",
};

pub const EN: Ui = Ui {
    lang_switch_aria: "Switch the interface to French",
    lang_switch_label: "FR",
    back: "Back",
    home_aria: "Return to the museum entrance hall",
    map_aria: "Museum map",
    map_close_aria: "Close the map",
    map_title: "Museum map · Quick navigation",
    map_hall_item: "01 · Entrance hall",
    map_hall_meta: "HOME",
    map_permanent_title: "01 · Permanent Exhibition",
    map_temporary_title: "02 · Temporary Exhibition",
    room_word: "Room",
    room_word_upper: "ROOM",
    fiction: "FICTION",
    hall_aria: "Museum entrance hall",
    mode_explore: "EXPLORATION",
    mode_tour: "GUIDED TOUR",
    enter_permanent_aria: "Enter the Permanent Exhibition",
    enter_temporary_aria: "Enter the Temporary Exhibition",
    robert_hall_aria: "Talk to Robert or start the guided tour",
    gallery_fallback: "Gallery",
    exposition_fallback: "EXHIBITION",
    robert_room_aria: "Talk to Robert",
    robert_alt: "Robert, the museum guide",
    robert_role_room: "ROBERT  /  MUSEUM GUIDE",
    story_open: "Read the story",
    story_close: "Close the story",
    prospective_note:
        "Prospective story (2027 – 2046): a science-fiction projection based on current research.",
    prospective_pill: "PROSPECTIVE · FICTION",
    prospective_tag: "PROSPECTIVE",
    sheet_close_aria: "Close the detail sheet",
    rooms_nav_aria: "Navigation between rooms",
    previous: "Previous",
    next: "Next",
    hall: "Hall",
    no_room: "No room available in the catalogue.",
    robert_dialog_aria: "Dialogue with Robert",
    robert_close_aria: "Close Robert's message",
    minimap_open_aria: "Open the full museum map",
    minimap_title: "MUSEUM MAP",
    minimap_alt: "Schematic map of the museum wings",
    minimap_here: "You are here",
    crossing_start: "🌊 Crossing",
    crossing_stop: "■ Stop",
    crossing_aria: "Start or stop the Channel Tunnel crossing (demo)",
    notice_offline:
        "Offline: the museum stays available, your scores will be sent when the network returns.",
    notice_back_online: "Connection restored.",
    notice_swell: "🌊 Swell on the Channel… hold on tight!",
    notice_tunnel:
        "🌑 Entering the tunnel: connection cut (simulation), the museum stays available.",
    notice_british: "🇬🇧 British border control! The interface now speaks English.",
    notice_france: "🇫🇷 Back in France! The interface returns to French.",
    notice_family: "🎲 Family break: an offline quiz is waiting for you!",
    quiz_button: "🎲 Quiz",
    quiz_title: "Family quiz",
    quiz_close_aria: "Close the quiz",
    quiz_progress: "Question",
    quiz_q_year: "In which year did this happen (or will it happen)?",
    quiz_q_era: "Real event or fiction?",
    quiz_q_title: "Find the French translation of this title:",
    quiz_real: "Real event (2006 – 2026)",
    quiz_fiction: "Fiction (2027 – 2046)",
    quiz_correct: "✅ Well done!",
    quiz_wrong: "❌ Not quite: the right answer is highlighted.",
    quiz_next: "Next question",
    quiz_finish: "See my score",
    quiz_score: "Your score",
    quiz_best: "Best score on this device",
    quiz_synced: "✔ Score sent to the museum.",
    quiz_pending:
        "⏳ Offline: score kept on this device, it will be sent when the network returns.",
    quiz_replay: "Play again",
    quiz_close: "Close",
    quiz_locked: "Available during the crossing, at the family break",
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tags_map_to_languages() {
        assert_eq!(Lang::from_tag("en-GB"), Lang::En);
        assert_eq!(Lang::from_tag("fr"), Lang::Fr);
        assert_eq!(Lang::from_tag(""), Lang::Fr);
    }

    #[test]
    fn no_empty_strings() {
        for ui in [&FR, &EN] {
            assert!(!ui.back.is_empty() && !ui.next.is_empty() && !ui.hall.is_empty());
        }
    }
}
