use std::fs::File;
use std::io::BufReader;
use std::path::PathBuf;
use serde_json::from_reader;

use crate::vetement::Vetement;

pub fn load_dressing(chemin : PathBuf) -> Vec<Vetement>{
    let fichier = File::open(chemin).expect("Erreur, fichier introuvable");
    let lecteur = BufReader::new(fichier);

    let vetements:Vec<Vetement>;
    
    vetements = from_reader(lecteur).expect("Erreur de format");

    vetements
}