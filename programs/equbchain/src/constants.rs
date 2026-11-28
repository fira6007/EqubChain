pub const MIN_MEMBERS: u8 = 2;
pub const MAX_MEMBERS: u8 = 32;
pub const WEEK_SECS: u32 = 604_800;
pub const MONTH_SECS: u32 = 2_592_000;
pub const DEMO_MIN_PERIOD_SECS: u32 = 30;
pub const COMMIT_DELAY_SLOTS: u64 = 3;
pub const SETTLE_WINDOW_SLOTS: u64 = 150;
pub const MAX_DRAW_ATTEMPTS: u8 = 5;
pub const DRAW_DOMAIN: &[u8] = b"EQUBCHAIN:DRAW:V1";
pub const METADATA_DOMAIN: &[u8] = b"EQUBCHAIN:META:V1";
pub const NO_WINNER: u8 = 255;

pub const SEED_CIRCLE: &[u8] = b"circle";
pub const SEED_VAULT: &[u8] = b"vault";
pub const SEED_MEMBER: &[u8] = b"member";
pub const SEED_ROUND: &[u8] = b"round";
pub const SEED_INVITE: &[u8] = b"invite";
