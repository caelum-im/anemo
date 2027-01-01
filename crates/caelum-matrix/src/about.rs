// SPDX-License-Identifier: AGPL-3.0-or-later
// Additional permission under AGPLv3 section 7: see LICENSE-EXCEPTION.md.

//! What people write about themselves in their profile: their pronouns
//! (MSC4592) and a biography (MSC4440).
//!
//! Neither proposal is accepted, so both are written under the names these
//! have until then. They are read under the others too, and changed there for
//! those who have them.

use anyhow::{Context as _, Result, bail};
use caelum_core::{About, AccountEvent};
use matrix_sdk::ruma::profile::{ProfileFieldName, ProfileFieldValue, UserProfile};
use serde_json::{Value, json};

use crate::error::SdkResult as _;
use crate::server::Server;

/// What each is called once accepted, and until then.
const PRONOUNS: [&str; 2] = ["m.pronouns", "com.girlkisserwx.pronouns"];
const BIOGRAPHY: [&str; 2] = ["m.biography", "gay.fomx.biography"];

/// How long pronouns can be, in characters, as MSC4592 says.
const PRONOUNS_LIMIT: usize = 40;
/// How long a biography can be, in characters. Its proposal sets no limit.
const BIOGRAPHY_LIMIT: usize = 2000;

/// What a profile says about its owner.
pub(crate) fn read(profile: &UserProfile) -> About {
    let find = |names: [&str; 2], read: fn(&Value) -> Option<String>| {
        let mut fields = names.into_iter().filter_map(|name| profile.get(name));
        fields.find_map(read)
    };
    About {
        pronouns: find(PRONOUNS, read_pronouns),
        biography: find(BIOGRAPHY, read_biography),
    }
}

fn read_pronouns(field: &Value) -> Option<String> {
    let text = one_line(field["summary"].as_str()?);
    let text: String = text.chars().take(PRONOUNS_LIMIT).collect();
    let text = text.trim_end();
    (!text.is_empty()).then(|| text.to_owned())
}

/// The words of a text, without line breaks and control characters.
fn one_line(text: &str) -> String {
    let words = text.split(|c: char| c.is_whitespace() || c.is_control());
    let words: Vec<&str> = words.filter(|word| !word.is_empty()).collect();
    words.join(" ")
}

/// The text of a biography: the plain one, or what a formatted one says.
fn read_biography(field: &Value) -> Option<String> {
    let texts = field["m.text"].as_array()?;
    let body = |kind: &str| {
        let mut texts = texts.iter();
        texts.find_map(|text| {
            let is = text["mimetype"].as_str().unwrap_or("text/plain");
            text["body"].as_str().filter(|_| is == kind)
        })
    };
    let text = match (body("text/plain"), body("text/html")) {
        (Some(plain), _) => plain.to_owned(),
        (None, html) => {
            let blocks = crate::html::rich(html?)?.blocks.into_iter();
            let texts = blocks.map(|block| block.text);
            texts.collect::<Vec<_>>().join("\n")
        }
    };
    let text = text.replace("\r\n", "\n");
    let text = text.chars().filter(|c| *c == '\n' || !c.is_control());
    let text: String = text.take(BIOGRAPHY_LIMIT).collect();
    let text = text.trim();
    (!text.is_empty()).then(|| text.to_owned())
}

fn write_pronouns(text: Option<&str>) -> Result<Option<Value>> {
    let Some(text) = text.map(one_line).filter(|text| !text.is_empty()) else {
        return Ok(None);
    };
    let length = text.chars().count();
    if length > PRONOUNS_LIMIT {
        bail!("your pronouns are too long: {length} characters, and {PRONOUNS_LIMIT} fit");
    }
    Ok(Some(json!({ "summary": text })))
}

fn write_biography(text: Option<&str>) -> Result<Option<Value>> {
    let Some(text) = text.map(str::trim).filter(|text| !text.is_empty()) else {
        return Ok(None);
    };
    let length = text.chars().count();
    if length > BIOGRAPHY_LIMIT {
        bail!("that is too long: {length} characters, and {BIOGRAPHY_LIMIT} fit");
    }
    Ok(Some(json!({ "m.text": [{ "body": text }] })))
}

/// Under which of its names a field is changed: those the profile has, else
/// the one for now.
fn places(profile: &UserProfile, names: [&'static str; 2]) -> Vec<&'static str> {
    let there = names.into_iter().filter(|name| profile.get(name).is_some());
    let there: Vec<_> = there.collect();
    match there.is_empty() {
        true => vec![names[1]],
        false => there,
    }
}

impl Server {
    pub(crate) async fn tell_about(&self) {
        for name in [PRONOUNS[1], BIOGRAPHY[1]] {
            if !self.can_set(ProfileFieldName::from(name)).await {
                return;
            }
        }
        self.events.send(AccountEvent::About(self.own.about()));
    }

    /// Changes what is not as `about` says in the user's profile.
    pub(crate) async fn set_about(&self, about: About) -> Result<()> {
        let pronouns = write_pronouns(about.pronouns.as_deref())?;
        let biography = write_biography(about.biography.as_deref())?;
        let account = self.client.account();
        let profile = account.fetch_user_profile().await.into_anyhow();
        let profile = profile.context("reading your profile")?.data;
        let before = read(&profile);
        let mut changes = Vec::new();
        if about.pronouns != before.pronouns {
            changes.push((PRONOUNS, pronouns));
        }
        if about.biography != before.biography {
            changes.push((BIOGRAPHY, biography));
        }
        for (names, value) in changes {
            for name in places(&profile, names) {
                let set = match &value {
                    Some(value) => {
                        let field = ProfileFieldValue::new(name, value.clone())?;
                        account.set_profile_field(field).await
                    }
                    None if profile.get(name).is_none() => Ok(()),
                    None => account.delete_profile_field(name.into()).await,
                };
                set.into_anyhow().context("changing your profile")?;
            }
        }
        self.own.change(|profile| profile.about = about);
        self.tell_about().await;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn profile(json: Value) -> UserProfile {
        serde_json::from_value(json).unwrap()
    }

    #[test]
    fn a_profile_says_something_about_its_owner() {
        let about = read(&profile(json!({
            "displayname": "Ana",
            "com.girlkisserwx.pronouns": { "summary": " it/she/\n\u{7}they " },
            "gay.fomx.biography": { "m.text": [
                { "body": "<b>Hello</b>", "mimetype": "text/html" },
                { "body": "Hello\r\n\u{7}world\n" },
            ] },
        })));
        assert_eq!(about.pronouns.as_deref(), Some("it/she/ they"));
        assert_eq!(about.biography.as_deref(), Some("Hello\nworld"));

        // The accepted name comes first, and a formatted text will do.
        let about = read(&profile(json!({
            "m.pronouns": { "summary": "she/her" },
            "com.girlkisserwx.pronouns": { "summary": "they/them" },
            "m.biography": { "m.text": [
                { "body": "<p>One <b>two</b></p><p>three</p>", "mimetype": "text/html" },
            ] },
            "gay.fomx.biography": { "m.text": [{ "body": "Old" }] },
        })));
        assert_eq!(about.biography.as_deref(), Some("One two\n\nthree"));
        assert_eq!(about.pronouns.as_deref(), Some("she/her"));

        // Anyone writes anything there.
        for odd in [
            json!(null),
            json!("text"),
            json!([1]),
            json!({ "m.text": "x", "summary": 1 }),
            json!({ "summary": " \n" }),
            json!([{ "language": "en", "summary": "she/her" }]),
        ] {
            let odd = json!({ "m.pronouns": odd, "m.biography": odd });
            assert_eq!(read(&profile(odd)), About::default());
        }
        let long = "ä".repeat(5000);
        let about = read(&profile(json!({
            "m.pronouns": { "summary": long },
            "m.biography": { "m.text": [{ "body": long }] },
        })));
        assert_eq!(about.pronouns.unwrap().chars().count(), PRONOUNS_LIMIT);
        assert_eq!(about.biography.unwrap().chars().count(), BIOGRAPHY_LIMIT);
    }

    #[test]
    fn what_is_written_reads_the_same() {
        let about = About {
            pronouns: Some("they/them".into()),
            biography: Some("Hello\n\nworld".into()),
        };
        let written = profile(json!({
            PRONOUNS[1]: write_pronouns(about.pronouns.as_deref()).unwrap(),
            BIOGRAPHY[1]: write_biography(about.biography.as_deref()).unwrap(),
        }));
        assert_eq!(read(&written), about);
        assert_eq!(
            written.get(PRONOUNS[1]),
            Some(&json!({ "summary": "they/them" }))
        );
        assert_eq!(write_pronouns(None).unwrap(), None);
        assert_eq!(write_pronouns(Some(" ")).unwrap(), None);
        assert_eq!(write_biography(Some(" \n")).unwrap(), None);
        assert!(write_biography(Some(&"x".repeat(BIOGRAPHY_LIMIT + 1))).is_err());
        assert!(write_pronouns(Some(&"ä".repeat(PRONOUNS_LIMIT))).is_ok());
        assert!(write_pronouns(Some(&"x".repeat(PRONOUNS_LIMIT + 1))).is_err());
        assert_eq!(places(&written, PRONOUNS), ["com.girlkisserwx.pronouns"]);
        let both = profile(json!({ PRONOUNS[0]: {}, PRONOUNS[1]: {} }));
        assert_eq!(places(&both, PRONOUNS), PRONOUNS);
        assert_eq!(
            places(&profile(json!({})), BIOGRAPHY),
            ["gay.fomx.biography"]
        );
    }
}
