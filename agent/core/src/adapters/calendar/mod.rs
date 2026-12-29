//! A calendar on the internet, at the address that Google Calendar, Outlook and others give for it.

use std::sync::Arc;
use std::time::Duration;

use anyhow::{Context, bail};
use chrono::Local;
use rustls::crypto::aws_lc_rs;
use ureq::Agent;
use ureq::tls::{RootCerts, TlsConfig, TlsProvider};

use crate::domain::calendar::{CalendarAddress, CalendarEntry, Period};
use crate::ports::CalendarSource;

mod ical;

const PATIENCE: Duration = Duration::from_secs(20);
const LARGEST: u64 = 20 * 1024 * 1024;

pub struct OnlineCalendar {
    agent: Agent,
}

impl Default for OnlineCalendar {
    fn default() -> Self {
        let tls = TlsConfig::builder()
            .provider(TlsProvider::Rustls)
            .unversioned_rustls_crypto_provider(Arc::new(aws_lc_rs::default_provider()))
            // The certificates this computer trusts, as in its browser.
            .root_certs(RootCerts::PlatformVerifier)
            .build();
        let config = Agent::config_builder()
            .tls_config(tls)
            // Also where it is sent on to.
            .https_only(true)
            .timeout_global(Some(PATIENCE))
            .user_agent("upcycle-deck")
            .build();
        Self { agent: config.into() }
    }
}

impl OnlineCalendar {
    fn download(&self, address: &CalendarAddress) -> anyhow::Result<String> {
        let mut response = self.agent.get(address.as_str()).call().map_err(explain)?;
        let file = response
            .body_mut()
            .with_config()
            .limit(LARGEST)
            .read_to_vec()
            .map_err(explain)?;
        Ok(String::from_utf8_lossy(&file).into_owned())
    }
}

impl CalendarSource for OnlineCalendar {
    fn read(&self, address: &CalendarAddress, period: Period) -> anyhow::Result<Vec<CalendarEntry>> {
        let text = self.download(address)?;
        ical::read(&text, period, &Local).context("This address doesn't lead to a calendar in the iCal format")
    }
}

/// Some errors of the library repeat the address, which must not end up in the log.
fn explain(err: ureq::Error) -> anyhow::Error {
    let result: anyhow::Result<()> = (|| match err {
        ureq::Error::StatusCode(401 | 403 | 404 | 410) => {
            bail!("The calendar was not found. Copy its secret address again")
        }
        ureq::Error::StatusCode(code) => bail!("The calendar's server answered with the error {code}"),
        ureq::Error::BodyExceedsLimit(_) => bail!("This calendar is too large"),
        ureq::Error::Tls(_) | ureq::Error::Rustls(_) => bail!("The connection to the calendar is not secure"),
        ureq::Error::Timeout(_) => bail!("The calendar's server took too long to answer"),
        _ => bail!("Could not reach the calendar. Check the address and the internet"),
    })();
    result.unwrap_err()
}
