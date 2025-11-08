use crate::config::GearbotConfig;
use crate::dm_eval::DmExecuteStatus;
use sea_orm::DatabaseConnection;

// TODO(wso): refactor into an enum and Into trait for serenity colors
pub(crate) const GREEN: (u8, u8, u8) = (0, 255, 0);
pub(crate) const PURPLE: (u8, u8, u8) = (111, 66, 193);
pub(crate) const RED: (u8, u8, u8) = (255, 0, 0);
pub(crate) const YELLOW: (u8, u8, u8) = (197, 200, 0);

pub(crate) struct Data {
    pub geardb: DatabaseConnection,
    pub config: GearbotConfig,
    pub dm_status: DmExecuteStatus,
} // User data, which is stored and accessible in all command invocations
pub(crate) type Error = Box<dyn std::error::Error + Send + Sync>;
pub(crate) type Context<'a> = poise::Context<'a, Data, Error>;
