use crate::handler::config::Config;
use crate::service::cache::DynCache;

pub struct AppState {
    pub cache: DynCache,
    pub config: Config,
}
