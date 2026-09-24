use serde_derive::Deserialize;
use std::path::PathBuf;

#[derive(Deserialize, Debug, Clone)]
pub struct Vetement{
    pub chemin_image  : PathBuf
    //saison      : Saison,
    //couleurs    : Vec<Couleur>,
    //image       : IMG
    //type        : haut ou bas   
}