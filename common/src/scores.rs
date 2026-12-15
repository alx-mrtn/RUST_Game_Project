// Tableau des scores : les meilleurs temps de victoire, un classement par mode.
// Sauvegarde dans un petit fichier texte (scores.txt, à côté de l'endroit où on lance
// le jeu), une ligne par score : `D;12.345;Nom` (D = bombe) ou `K;...` (K = gardes).
use crate::game::Mode;
use std::fs;

const FILE: &str = "scores.txt";
/// Nombre de scores gardés par mode.
pub const MAX_ENTRIES: usize = 10;

pub struct Entry {
    pub name: String,
    pub time: f32, // en secondes : plus petit = meilleur
}

pub struct Scores {
    defuse: Vec<Entry>,
    kill: Vec<Entry>,
}

impl Scores {
    /// Lit le fichier. S'il n'existe pas (premier lancement) ou contient des lignes
    /// illisibles, on les ignore : un fichier abîmé ne doit jamais faire planter le jeu.
    pub fn load() -> Self {
        let mut scores = Self {
            defuse: Vec::new(),
            kill: Vec::new(),
        };
        let Ok(text) = fs::read_to_string(FILE) else {
            return scores;
        };
        for line in text.lines() {
            let mut parts = line.splitn(3, ';');
            let (Some(kind), Some(time), Some(name)) = (parts.next(), parts.next(), parts.next())
            else {
                continue;
            };
            let Ok(time) = time.parse::<f32>() else {
                continue;
            };
            if !time.is_finite() || time <= 0.0 {
                continue;
            }
            let entry = Entry {
                name: name.to_string(),
                time,
            };
            match kind {
                "D" => scores.defuse.push(entry),
                "K" => scores.kill.push(entry),
                _ => {}
            }
        }
        for list in [&mut scores.defuse, &mut scores.kill] {
            list.sort_by(|a, b| a.time.total_cmp(&b.time));
            list.truncate(MAX_ENTRIES);
        }
        scores
    }

    pub fn list(&self, mode: Mode) -> &[Entry] {
        match mode {
            Mode::Defuse => &self.defuse,
            Mode::Kill => &self.kill,
        }
    }

    /// Ajoute une victoire. Renvoie sa place (1 = meilleur) si elle entre dans le
    /// classement, sinon None. Le fichier est réécrit aussitôt.
    pub fn add(&mut self, mode: Mode, name: &str, time: f32) -> Option<usize> {
        let list = match mode {
            Mode::Defuse => &mut self.defuse,
            Mode::Kill => &mut self.kill,
        };
        // à temps égal, le nouveau passe après les anciens
        let index = list.partition_point(|e| e.time <= time);
        if index >= MAX_ENTRIES {
            return None;
        }
        list.insert(
            index,
            Entry {
                name: name.replace(';', " "),
                time,
            },
        );
        list.truncate(MAX_ENTRIES);
        self.save();
        Some(index + 1)
    }

    fn save(&self) {
        let mut text = String::new();
        for (kind, list) in [("D", &self.defuse), ("K", &self.kill)] {
            for e in list {
                text.push_str(&format!("{kind};{:.3};{}\n", e.time, e.name));
            }
        }
        // Si l'écriture échoue (dossier protégé...), on perd juste la sauvegarde.
        let _ = fs::write(FILE, text);
    }
}
