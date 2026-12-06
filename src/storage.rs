use crate::garment::{Garment, GarmentAsTxt};
use crate::config::AppConfig;

use std::io::{BufWriter, BufReader};
use serde_json::from_reader;
use std::path::PathBuf;
use std::fs::File;
use std::sync::Arc;

pub fn load_closet(config : Arc<AppConfig>) -> Vec<Garment>{
    let file = File::open(&config.database_path).expect("Erreur, fichier introuvable");
    let reader = BufReader::new(file);
    
    let txt_clothes : Vec<GarmentAsTxt>;

    txt_clothes = from_reader(reader).expect("Erreur de format");

    txt_clothes.iter().map(|g| Garment::from_txt(g,&config.images_dir)).collect()
}

pub fn write_closet(path: &PathBuf, clothes : Vec<GarmentAsTxt>){
    let file = File::create(&path).expect("Erreur fichier introuvable");
    let writer = BufWriter::new(file);

    serde_json::to_writer_pretty(writer,&clothes).expect("Erreur lors de l'écriture");
}