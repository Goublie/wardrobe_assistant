use crate::garment::{Garment, Color, Season, Style, GarmentType, GarmentAsTxt};
use crate::{App, GarmentUI, Choice, Possibilities};
use crate::storage::write_closet;
use crate::PATH;

use slint::{ModelRc, VecModel, SharedString, Model, ComponentHandle};
use std::path::PathBuf;
use strum::*;


pub fn init_edit(clothes: Vec<Garment> ,app: &App){
    
    let clothes_ui : Vec<GarmentUI> = clothes.iter()
    .map(|v| v.into())
    .collect();

    app.set_garments_list(ModelRc::new(VecModel::from(clothes_ui)));

    let colors_options : Vec<Choice> = Color::iter().map(|c| Choice{
            value : c.to_string().into(),
            state : false,}).collect();
    let seasons_options : Vec<Choice> = Season::iter().map(|s| Choice{
            value : s.to_string().into(),
            state : false,}).collect();
    let styles_options : Vec<Choice> = Style::iter().map(|s| Choice{
            value : s.to_string().into(),
            state : false,}).collect();
    let types_list : Vec<SharedString> = GarmentType::iter().map(|c| c.to_string().into()).collect();

    app.global::<Possibilities>().set_Colors(ModelRc::new(VecModel::from(colors_options)));
    app.global::<Possibilities>().set_Seasons(ModelRc::new(VecModel::from(seasons_options)));
    app.global::<Possibilities>().set_Styles(ModelRc::new(VecModel::from(styles_options)));
    app.global::<Possibilities>().set_GarmentTypes(ModelRc::new(VecModel::from(types_list)));

    let app_weak = app.as_weak();

    app.on_save_clic(move|index, modified_garment| {
        let real_app = app_weak.unwrap();

        real_app.get_garments_list().set_row_data(index as usize, modified_garment);

        let path = PathBuf::from(PATH);
        let txt_clothes : Vec<GarmentAsTxt> = real_app.get_garments_list().iter().map(|g| GarmentAsTxt::from(&g)).collect();

        write_closet(path,txt_clothes);
    });
}

