// SPDX-License-Identifier: AGPL-3.0-or-later
// Additional permission under AGPLv3 section 7: see LICENSE-EXCEPTION.md.

//! Steps of user-interactive authentication that the homeserver has a web
//! page for, such as a captcha or its single sign-on
//! (`/auth/{type}/fallback/web`). The user goes through the page in the
//! browser. It can't tell Anemo that it is done, so Anemo asks the server
//! again and again.

use std::time::Duration;

use anyhow::{Result, bail};
use caelum_core::rt::time::{Instant, sleep};
use matrix_sdk::Client;
use matrix_sdk::reqwest::Url;
use matrix_sdk::ruma::api::client::uiaa::{AuthData, get_uiaa_fallback_page};

/// How often the server is asked whether the page is done.
const ASK_AGAIN: Duration = Duration::from_secs(4);
/// How long the user may take for the page.
const PAGE_LASTS: Duration = Duration::from_secs(60 * 60);

/// A page of the homeserver that completes a step, which is not known to be
/// done yet.
#[derive(Debug)]
pub(crate) struct Page {
    pub(crate) stage: String,
    pub(crate) url: String,
    session: String,
    shown: Instant,
}

impl Page {
    /// The page for `stage` of the authentication `session`, unless the
    /// server has none for it.
    pub(crate) async fn find(client: &Client, stage: &str, session: Option<&str>) -> Option<Self> {
        let session = session?;
        let request = get_uiaa_fallback_page::v3::Request::new(stage.into(), session.to_owned());
        // Only what the server itself says counts: a browser may keep the
        // page from being read here and open it all the same.
        if let Err(e) = client.send(request).await
            && e.as_client_api_error()
                .is_some_and(|e| e.status_code.is_client_error())
        {
            log::info!("no page for {stage}: {e}");
            return None;
        }
        Some(Self {
            stage: stage.to_owned(),
            url: address(&client.homeserver(), stage, session)?.into(),
            session: session.to_owned(),
            shown: Instant::now(),
        })
    }

    /// Gives the user a moment. Fails once they took too long.
    pub(crate) async fn wait(&self) -> Result<()> {
        if self.shown.elapsed() >= PAGE_LASTS {
            bail!("Your server's page was not completed in time.");
        }
        sleep(ASK_AGAIN).await;
        Ok(())
    }

    /// What asks the server whether the page is done.
    pub(crate) fn auth(&self) -> AuthData {
        AuthData::fallback_acknowledgement(self.session.clone())
    }
}

fn address(homeserver: &Url, stage: &str, session: &str) -> Option<Url> {
    let mut url = homeserver.clone();
    url.set_query(None);
    url.path_segments_mut()
        .ok()?
        .pop_if_empty()
        .extend(["_matrix", "client", "v3", "auth", stage, "fallback", "web"]);
    url.query_pairs_mut().append_pair("session", session);
    Some(url)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_page_is_on_the_homeserver_and_names_the_session() {
        let page = |server: &str, stage, session| {
            address(&Url::parse(server).unwrap(), stage, session)
                .unwrap()
                .to_string()
        };
        assert_eq!(
            page("https://example.org", "m.login.recaptcha", "a&b=c"),
            "https://example.org/_matrix/client/v3/auth/m.login.recaptcha/fallback/web\
             ?session=a%26b%3Dc"
        );
        assert_eq!(
            page("https://example.org/matrix/", "../x?", "s"),
            "https://example.org/matrix/_matrix/client/v3/auth/..%2Fx%3F/fallback/web?session=s"
        );
    }
}
