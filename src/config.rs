use std::env;
use std::path::PathBuf;
use std::sync::Arc;

#[derive(Debug, Clone)]
pub struct AppConfig {
    pub database_path: PathBuf,
    pub images_dir: PathBuf,
}

impl AppConfig {
    pub fn from_env() -> Arc<Self> {
        dotenvy::dotenv().ok();
    
        let database_path : PathBuf = env::var("DATABASE_PATH")
        .unwrap()
        .into();

        let images_dir : PathBuf = env::var("IMAGES_DIR")
        .unwrap()
        .into();

        Arc::new(AppConfig {
            database_path,
            images_dir,
        })
    }
}