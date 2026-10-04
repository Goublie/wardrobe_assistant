use crate::vetement::{Vetement, VetementAsTxt};

use std::io::{BufWriter, BufReader};
use serde_json::from_reader;
use std::path::PathBuf;
use std::fs::File;

pub fn load_dressing(chemin : PathBuf) -> Vec<Vetement>{
    let fichier = File::open(chemin).expect("Erreur, fichier introuvable");
    let lecteur = BufReader::new(fichier);

    let mut vetements : Vec<Vetement> = vec![];
    
    let vetements_manifeste : Vec<VetementAsTxt>;

    vetements_manifeste = from_reader(lecteur).expect("Erreur de format");

    for manifeste in vetements_manifeste.into_iter(){
        let v : Vetement = Vetement::from_manifeste(manifeste);
        vetements.push(v);
    }

    vetements
}

pub fn write_dressing(chemin: PathBuf, vetements : Vec<VetementAsTxt>){
    let fichier = File::create(chemin).expect("Erreur fichier introuvable");
    let ecrivain = BufWriter::new(fichier);

    serde_json::to_writer_pretty(ecrivain, &vetements).expect("Erreur lors de l'écriture");
}

