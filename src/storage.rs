use crate::garment::{Garment, GarmentAsTxt};

use std::io::{BufWriter, BufReader};
use serde_json::from_reader;
use std::path::PathBuf;
use std::fs::File;

pub fn load_closet(path : PathBuf) -> Vec<Garment>{
    let file = File::open(path).expect("Erreur, fichier introuvable");
    let reader = BufReader::new(file);
    
    let txt_clothes : Vec<GarmentAsTxt>;

    txt_clothes = from_reader(reader).expect("Erreur de format");

    txt_clothes.iter().map(|g| g.into()).collect()
}

pub fn write_closet(path: PathBuf, clothes : Vec<GarmentAsTxt>){
    let file = File::create(path).expect("Erreur fichier introuvable");
    let writer = BufWriter::new(file);

    serde_json::to_writer_pretty(writer,&clothes).expect("Erreur lors de l'écriture");
}