// SPDX-License-Identifier: AGPL-3.0-or-later
// Additional permission under AGPLv3 section 7: see LICENSE-EXCEPTION.md.

//! Creating an account on a homeserver (`/register` with user-interactive
//! authentication), and signing in through the older single sign-on
//! (`m.login.sso`) on servers without OAuth 2.0.

use anyhow::{Context as _, Result, anyhow, bail};
use caelum_core::{BackendContext, BackendEvent, LoginRequest};
use matrix_sdk::Client;
use matrix_sdk::ruma::api::client::account::{register, request_registration_token_via_email};
use matrix_sdk::ruma::api::client::session::get_login_types::v3::LoginType;
use matrix_sdk::ruma::api::client::uiaa::{
    AuthData, AuthFlow, AuthType, Dummy, RegistrationToken, Terms, UiaaInfo,
};
use matrix_sdk::ruma::api::error::ErrorKind;
use matrix_sdk::ruma::{ClientSecret, DeviceId, UInt};

use crate::DEVICE_NAME;
use crate::emailed::{EMAIL, Emailed, is_email, passes};
use crate::error::SdkResult as _;
use crate::fallback::Page;

/// The stages of user-interactive authentication Anemo completes itself.
const DUMMY: &str = "m.login.dummy";
const TOKEN: &str = "m.login.registration_token";
const TERMS: &str = "m.login.terms";
/// A code sent to a phone number, which Anemo does not ask for.
const PHONE: &str = "m.login.msisdn";

/// How many rounds of user-interactive authentication a registration may
/// take before Anemo gives up.
const MAX_STAGES: usize = 6;

/// Creates an account with the user name and password of `request`, and
/// signs in to it.
pub(crate) async fn register(
    client: &Client,
    ctx: &BackendContext,
    request: &LoginRequest,
) -> Result<()> {
    let user = request.user.trim();
    let localpart = user
        .strip_prefix('@')
        .map(|rest| rest.split(':').next().unwrap_or(rest))
        .unwrap_or(user);
    if localpart.is_empty() {
        bail!("choose a user name");
    }
    if request.password.is_empty() {
        bail!("choose a password");
    }
    let filled = |field: &Option<String>| {
        let typed = field.as_deref().map(str::trim);
        typed.filter(|t| !t.is_empty()).map(str::to_owned)
    };
    let offers = Offers {
        token: filled(&request.token),
        email: filled(&request.email),
    };
    if offers.email.as_deref().is_some_and(|e| !is_email(e)) {
        bail!("That is not an email address.");
    }
    let mut register = register::v3::Request::new();
    register.username = Some(localpart.to_owned());
    register.password = Some(request.password.clone());
    register.initial_device_display_name = Some(DEVICE_NAME.to_owned());
    register.refresh_token = true;
    let mut elsewhere: Option<Elsewhere> = None;
    let mut session = None;
    let mut stages = 0;
    loop {
        let error = match client.matrix_auth().register(register.clone()).await {
            Ok(_) => return Ok(()),
            Err(e) => e,
        };
        // The next step may create the account.
        if ctx.commands.is_closed() {
            bail!(crate::Cancelled);
        }
        let info = error.as_uiaa_response();
        if let Some(info) = info {
            session = info.session.clone().or(session);
        }
        // Only once the link is open, or the page done, does the server say
        // that the step is complete.
        let waiting = elsewhere.as_ref().filter(|step| match (info, &error) {
            (Some(info), _) => !info.completed.iter().any(|s| s.as_str() == step.stage()),
            (None, matrix_sdk::Error::Http(e)) => passes(e),
            (None, _) => false,
        });
        if let Some(step) = waiting {
            register.auth = Some(step.wait(ctx, &session).await?);
            continue;
        }
        let Some(info) = info else {
            return Err(refused(error, client));
        };
        stages += 1;
        if stages > MAX_STAGES {
            bail!(
                "The server kept asking for more steps; create the account on its website instead."
            );
        }
        register.auth = Some(match next_stage(info, &offers)? {
            Stage::Answer(auth) => auth,
            Stage::Email(address) => {
                let sent = send_email(client, ctx, address).await?;
                let step = elsewhere.insert(Elsewhere::Email(sent));
                step.wait(ctx, &session).await?
            }
            Stage::Page(stage) => {
                let Some(page) = Page::find(client, stage, session.as_deref()).await else {
                    bail!(
                        "This server asks for something Anemo cannot offer, such as a phone \
                         number. Create the account on the server's website, then sign in here."
                    );
                };
                ctx.events
                    .send(BackendEvent::FinishInBrowser(page.url.clone()));
                let step = elsewhere.insert(Elsewhere::Page(page));
                step.wait(ctx, &session).await?
            }
        });
    }
}

/// A step that the user completes outside of Anemo.
enum Elsewhere {
    Email(Emailed),
    Page(Page),
}

impl Elsewhere {
    fn stage(&self) -> &str {
        match self {
            Self::Email(_) => EMAIL,
            Self::Page(page) => &page.stage,
        }
    }

    /// Gives the user a moment, and returns what to ask the server with
    /// then.
    async fn wait(&self, ctx: &BackendContext, session: &Option<String>) -> Result<AuthData> {
        match self {
            Self::Email(sent) => {
                sent.wait(ctx).await?;
                sent.auth(session.clone())
            }
            Self::Page(page) => {
                tokio::select! {
                    waited = page.wait() => waited?,
                    () = crate::cancelled(ctx) => bail!(crate::Cancelled),
                }
                Ok(page.auth())
            }
        }
    }
}

/// Has the server send an email to the address of the new account.
async fn send_email(client: &Client, ctx: &BackendContext, address: &str) -> Result<Emailed> {
    let secret = ClientSecret::new();
    let request = request_registration_token_via_email::v3::Request::new(
        secret.clone(),
        address.to_owned(),
        UInt::from(1u32),
    );
    match client.send(request).await {
        Ok(sent) => Ok(Emailed::new(ctx, address, sent.sid, secret)),
        Err(e) => Err(match e.client_api_error_kind() {
            Some(ErrorKind::ThreepidInUse) => {
                anyhow!("An account on this server has that email address already.")
            }
            Some(ErrorKind::ThreepidDenied) => {
                anyhow!("The server does not take that email address.")
            }
            _ => anyhow!("{e}").context("sending an email to your address"),
        }),
    }
}

/// Why an account could not be created, for the user.
fn refused(error: matrix_sdk::Error, client: &Client) -> anyhow::Error {
    match error.client_api_error_kind() {
        Some(ErrorKind::UserInUse) => anyhow!("That user name is taken."),
        Some(ErrorKind::InvalidUsername) => anyhow!(
            "That user name cannot be used. Use lowercase letters, digits and \
             . _ = - / only."
        ),
        Some(ErrorKind::WeakPassword) => {
            anyhow!("The server finds that password too weak. Choose a longer one.")
        }
        Some(ErrorKind::Forbidden) | Some(ErrorKind::Unrecognized) => anyhow!(
            "{} does not let new accounts be created here.",
            client.homeserver()
        ),
        _ => anyhow!("{error}").context("creating the account"),
    }
}

/// What the user filled in for the steps that need something of theirs.
#[derive(Default)]
struct Offers {
    token: Option<String>,
    email: Option<String>,
}

impl Offers {
    /// Whether these are enough for the stage, as far as it takes something
    /// from the form.
    fn complete(&self, stage: &AuthType) -> bool {
        match stage.as_str() {
            TOKEN => self.token.is_some(),
            EMAIL => self.email.is_some(),
            _ => true,
        }
    }
}

/// How a flow with some stage would have to go, the best first.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Means {
    /// In Anemo.
    Here,
    /// On a page of the server.
    Page,
    /// On a page that hardly any server has.
    RarePage,
}

fn means(flow: &AuthFlow) -> Means {
    let stages = flow.stages.iter().map(|stage| match stage.as_str() {
        DUMMY | TERMS | TOKEN | EMAIL => Means::Here,
        PHONE => Means::RarePage,
        _ => Means::Page,
    });
    stages.max().unwrap_or(Means::Here)
}

/// How the next stage of a registration is completed.
#[derive(Debug)]
enum Stage<'a> {
    Answer(AuthData),
    /// By the link in an email to this address.
    Email(&'a str),
    /// On the server's page for the stage with this name.
    Page(&'a str),
}

/// The next stage of the registration flow to take: one that stays in Anemo
/// if there is any, even if the user has to fill in more for it. Of several,
/// it takes one that links the email address the user gave, as they expect
/// it to be, and otherwise the first.
fn next_stage<'a>(info: &'a UiaaInfo, offers: &'a Offers) -> Result<Stage<'a>> {
    if let Some(error) = &info.auth_error {
        if error.kind == ErrorKind::Forbidden && offers.token.is_some() {
            bail!("The server did not accept that registration token.");
        }
        bail!(
            "The server refused a step of the registration: {}",
            error.message
        );
    }
    let mut chosen = None;
    for allowed in [Means::Here, Means::Page, Means::RarePage] {
        let flows: Vec<_> = info
            .flows
            .iter()
            .filter(|flow| means(flow) == allowed)
            .collect();
        chosen = choose(&flows, offers)?;
        if chosen.is_some() {
            break;
        }
    }
    let flow = chosen.ok_or_else(|| anyhow!("the server named no way to create an account"))?;
    let stage = flow
        .stages
        .iter()
        .find(|stage| !info.completed.contains(stage))
        .ok_or_else(|| anyhow!("the server asked for no further step but did not finish"))?;
    let session = info.session.clone();
    Ok(Stage::Answer(match (stage.as_str(), offers) {
        (
            EMAIL,
            Offers {
                email: Some(address),
                ..
            },
        ) => return Ok(Stage::Email(address)),
        (TOKEN, offers) => {
            let mut auth = RegistrationToken::new(offers.token.clone().unwrap_or_default());
            auth.session = session;
            AuthData::RegistrationToken(auth)
        }
        // Creating the account accepts the server's terms, as its sign-up
        // form says.
        (TERMS, _) => {
            let mut auth = Terms::new();
            auth.session = session;
            AuthData::Terms(auth)
        }
        (DUMMY, _) => {
            let mut auth = Dummy::new();
            auth.session = session;
            AuthData::Dummy(auth)
        }
        (page, _) => return Ok(Stage::Page(page)),
    }))
}

/// The flow to take of these, if any. Fails when one would do had the user
/// filled in more.
fn choose<'a>(flows: &[&'a AuthFlow], offers: &Offers) -> Result<Option<&'a AuthFlow>> {
    let does = |flow: &AuthFlow, offers: &Offers| flow.stages.iter().all(|s| offers.complete(s));
    let links_email = |flow: &AuthFlow| flow.stages.iter().any(|s| s.as_str() == EMAIL);
    let ready = flows.iter().filter(|flow| does(flow, offers));
    if let Some(flow) = ready.min_by_key(|flow| !links_email(flow)) {
        return Ok(Some(flow));
    }
    let would_do = |token: bool, email: bool| {
        let any =
            |fill: bool, given: &Option<String>| given.clone().or_else(|| fill.then(String::new));
        let offers = Offers {
            token: any(token, &offers.token),
            email: any(email, &offers.email),
        };
        flows.iter().any(|flow| does(flow, &offers))
    };
    if would_do(true, false) {
        bail!(
            "This server needs a registration token to create an account. Enter the one you \
             were given."
        );
    }
    if would_do(false, true) {
        bail!("This server needs an email address to create an account. Enter yours.");
    }
    if would_do(true, true) {
        bail!(
            "This server needs an email address and a registration token to create an \
             account. Enter both."
        );
    }
    Ok(None)
}

/// Whether the server offers the older single sign-on.
pub(crate) async fn offers_sso(client: &Client) -> bool {
    match client.matrix_auth().get_login_types().await {
        Ok(types) => types
            .flows
            .iter()
            .any(|flow| matches!(flow, LoginType::Sso(_))),
        Err(e) => {
            log::info!("login types: {e}");
            false
        }
    }
}

/// Signs in through the server's single sign-on page: the browser comes
/// back to `redirect_uri` with a login token, which `redirected` yields as
/// the query of that address.
pub(crate) async fn sign_in_with_sso(
    client: &Client,
    ctx: &BackendContext,
    redirect_uri: &str,
    redirected: impl std::future::Future<Output = Option<String>>,
    device: Option<&DeviceId>,
) -> Result<()> {
    let url = client
        .matrix_auth()
        .get_sso_login_url(redirect_uri, None)
        .await
        .into_anyhow()
        .context("asking the server for its sign-in page")?;
    ctx.events.send(BackendEvent::ContinueInBrowser(url));
    ctx.events
        .send(BackendEvent::Status("Continue in your browser…".into()));
    let query = tokio::select! {
        query = redirected => query,
        () = crate::cancelled(ctx) => None,
    };
    let query = query.ok_or(crate::Cancelled)?;
    let token = login_token(&query)
        .ok_or_else(|| anyhow!("The sign-in page did not hand over a sign-in."))?;
    ctx.events.send(BackendEvent::Status("Signing in…".into()));
    let mut login = client
        .matrix_auth()
        .login_token(&token)
        .initial_device_display_name(DEVICE_NAME)
        .request_refresh_token();
    if let Some(device) = device {
        login = login.device_id(device.as_str());
    }
    login.await.into_anyhow().context("finishing the sign-in")?;
    Ok(())
}

/// The `loginToken` of a redirect's query string.
fn login_token(query: &str) -> Option<String> {
    let url = matrix_sdk::reqwest::Url::parse(&format!(
        "http://localhost/?{}",
        query.trim_start_matches('?')
    ))
    .ok()?;
    url.query_pairs()
        .find(|(key, _)| key == "loginToken")
        .map(|(_, value)| value.into_owned())
        .filter(|token| !token.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn info(flows: &[&[&str]], completed: &[&str]) -> UiaaInfo {
        let mut info = UiaaInfo::new(
            flows
                .iter()
                .map(|stages| AuthFlow::new(stages.iter().map(|s| AuthType::from(*s)).collect()))
                .collect(),
        );
        info.completed = completed.iter().map(|s| AuthType::from(*s)).collect();
        info.session = Some("sess".into());
        info
    }

    fn offers(token: Option<&str>, email: Option<&str>) -> Offers {
        Offers {
            token: token.map(str::to_owned),
            email: email.map(str::to_owned),
        }
    }

    #[test]
    fn registration_takes_the_first_flow_it_can_finish() {
        let flows: &[&[&str]] = &[&["m.login.msisdn"], &[TOKEN, DUMMY], &[DUMMY]];
        let nothing = offers(None, None);
        let Stage::Answer(AuthData::Dummy(auth)) = next_stage(&info(flows, &[]), &nothing).unwrap()
        else {
            panic!("without a token, the dummy flow");
        };
        assert_eq!(auth.session.as_deref(), Some("sess"));
        let token = offers(Some("t"), None);
        let Stage::Answer(AuthData::RegistrationToken(auth)) =
            next_stage(&info(flows, &[]), &token).unwrap()
        else {
            panic!("with a token, the token flow first");
        };
        assert_eq!(auth.token, "t");
        assert!(matches!(
            next_stage(&info(flows, &[TOKEN]), &token).unwrap(),
            Stage::Answer(AuthData::Dummy(_))
        ));
    }

    #[test]
    fn registration_links_an_email_address_where_it_can() {
        let ana = offers(None, Some("ana@example.org"));
        let flows: &[&[&str]] = &[&[DUMMY], &[TERMS, EMAIL]];
        assert!(matches!(
            next_stage(&info(flows, &[]), &ana).unwrap(),
            Stage::Answer(AuthData::Terms(_))
        ));
        assert!(matches!(
            next_stage(&info(flows, &[TERMS]), &ana).unwrap(),
            Stage::Email("ana@example.org")
        ));
        // A server that has no use for the address does not get it.
        let dummy: &[&[&str]] = &[&[DUMMY]];
        assert!(matches!(
            next_stage(&info(dummy, &[]), &ana).unwrap(),
            Stage::Answer(AuthData::Dummy(_))
        ));
    }

    const CAPTCHA: &str = "m.login.recaptcha";

    #[test]
    fn a_page_of_the_server_takes_what_anemo_cannot() {
        let ana = offers(None, Some("ana@example.org"));
        let nothing = offers(None, None);
        let flows: &[&[&str]] = &[&[CAPTCHA, PHONE], &[CAPTCHA, DUMMY], &[CAPTCHA, EMAIL]];
        let asked = info(flows, &[]);
        assert!(matches!(
            next_stage(&asked, &ana).unwrap(),
            Stage::Page(CAPTCHA)
        ));
        let asked = info(flows, &[CAPTCHA]);
        assert!(matches!(
            next_stage(&asked, &ana).unwrap(),
            Stage::Email("ana@example.org")
        ));
        // Not on to the phone number.
        assert!(matches!(
            next_stage(&asked, &nothing).unwrap(),
            Stage::Answer(AuthData::Dummy(_))
        ));
        // Nor there while something in the form would do.
        let asked = info(&[&[CAPTCHA], &[TOKEN]], &[]);
        assert!(next_stage(&asked, &nothing).is_err());
        let phone = info(&[&[PHONE]], &[]);
        assert!(matches!(
            next_stage(&phone, &nothing).unwrap(),
            Stage::Page(PHONE)
        ));
    }

    #[test]
    fn registration_says_what_it_needs() {
        let nothing = offers(None, None);
        let ana = offers(None, Some("ana@example.org"));
        for (flow, offers, says) in [
            (&[TOKEN][..], &nothing, "needs a registration token"),
            (&[EMAIL], &nothing, "needs an email address to"),
            (&[EMAIL, TOKEN], &nothing, "Enter both"),
            (&[EMAIL, TOKEN], &ana, "needs a registration token"),
            (&[EMAIL, CAPTCHA], &nothing, "needs an email address to"),
        ] {
            let error = next_stage(&info(&[flow], &[]), offers).unwrap_err();
            assert!(error.to_string().contains(says), "{flow:?}: {error}");
        }
    }

    #[test]
    fn sso_redirects_carry_a_login_token() {
        assert_eq!(
            login_token("loginToken=abc%2Bd&x=1").as_deref(),
            Some("abc+d")
        );
        assert_eq!(login_token("?error=denied"), None);
    }
}
