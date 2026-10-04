use crate::vetement::*;

use std::fs::File;
use std::io::BufWriter;
use std::path::PathBuf;

pub fn write(chemin: PathBuf, vetements : Vec<VetementAsTxt>){
    let fichier = File::create(chemin).expect("Erreur fichier introuvable");
    let ecrivain = BufWriter::new(fichier);

    serde_json::to_writer_pretty(ecrivain, &vetements).expect("Erreur lors de l'écriture");
}