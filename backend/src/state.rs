use std::sync::Arc;

use sqlx::PgPool;

use crate::config::Config;
use crate::kovapay::KovaPay;
use crate::mail::Mailer;
use crate::push::Push;
use crate::ratelimit::Limiters;

#[derive(Clone)]
pub struct AppState {
    pub db: PgPool,
    pub cfg: Arc<Config>,
    pub kova: KovaPay,
    pub mail: Arc<Mailer>,
    pub push: Arc<Push>,
    pub limits: Arc<Limiters>,
}
