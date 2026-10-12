use crate::garment::Garment;
use crate::App;

use slint::{ComponentHandle, Image};
use rand::*;

pub fn random_garment_image(clothes : &Vec<Garment>) -> Image {
    let index = random_range(0..clothes.len());
    clothes[index].image.clone()
}

pub fn init_closet(clothes: Vec<Garment>, app: &App){
    //Displaying an image

    let mut image = random_garment_image(&clothes);
    app.set_top_image(image);
    
    image = random_garment_image(&clothes);
    app.set_middle_image(image);
    
    image = random_garment_image(&clothes);
    app.set_bottom_image(image);
    

    let list_for_closure = clothes.clone();
    
    let app_weak = app.as_weak();

    app.on_change_top(move || {
        let real_app = app_weak.unwrap();
        
        let image = random_garment_image(&list_for_closure);
    
        real_app.set_top_image(image);
    });
    
    let list_for_closure = clothes.clone();

    let app_weak = app.as_weak();

    app.on_change_bottom(move || {
        let real_app = app_weak.unwrap();
    
        let image = random_garment_image(&list_for_closure);
    
        real_app.set_bottom_image(image);
    });

    let list_for_closure = clothes.clone();

    let app_weak = app.as_weak();

    app.on_change_middle(move || {
        let real_app = app_weak.unwrap();

        let image = random_garment_image(&list_for_closure);
    
        real_app.set_middle_image(image);
    });

}