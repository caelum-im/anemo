// SPDX-License-Identifier: AGPL-3.0-or-later
// Additional permission under AGPLv3 section 7: see LICENSE-EXCEPTION.md.

//! Canned accounts and conversations for screenshots and offline UI work.

use std::sync::Arc;

use caelum_core::{
    AccountEvent, Alert, Attachment, AttachmentKind, BackendEvent, Conversation, ConversationId,
    ConversationKind, DirectoryNetwork, EncryptionEvent, IdentityTrust, Invite, LinkPreview,
    LinkPreviewResult, MediaEvent, Message, MessageKind, MessageState, Network, NotifyAbout,
    NotifyDefaults, NotifyLevel, NotifyRule, OwnPresence, PeerIdentity, Poll, PollAnswer, Presence,
    Protocol, Reaction, Reader, ReplyPreview, RoomEvent, SearchReach, ServerSupport, SettingsField,
    SettingsForm, SettingsInput, Space, SpaceChild, SupportContact, SupportRole, TimelineEvent,
    now_ms,
};
use gpui::{App, Entity};

use crate::state::ChatState;

const MIN: i64 = 60_000;

fn conversation(
    id: &str,
    name: &str,
    kind: ConversationKind,
    unread: u64,
    last: &str,
    ago_min: i64,
) -> Conversation {
    let mut c = Conversation::new(id, name, kind);
    c.unread = unread;
    c.last_message = Some(last.to_owned());
    c.last_activity_ms = Some(now_ms() - ago_min * MIN);
    c
}

/// Someone who read up to a message, with a picture when `avatar`.
fn reader(id: &str, name: &str, avatar: Option<&str>) -> Reader {
    Reader {
        id: id.into(),
        name: name.into(),
        avatar: avatar.map(Into::into),
    }
}

fn message(id: &str, sender: &str, name: &str, body: &str, ago_min: i64, own: bool) -> Message {
    let mut m = Message::text(id, sender, body, now_ms() - ago_min * MIN);
    m.sender_name = name.to_owned();
    m.own = own;
    m.encrypted = true;
    m
}

/// A 320×200 gradient as a 24-bit BMP, the demo's sample photo.
pub fn sample_image() -> Vec<u8> {
    let (w, h) = (320u32, 200u32);
    let pixels = w * h * 3;
    let mut bmp = Vec::with_capacity(54 + pixels as usize);
    bmp.extend_from_slice(b"BM");
    bmp.extend_from_slice(&(54 + pixels).to_le_bytes());
    bmp.extend_from_slice(&[0; 4]);
    bmp.extend_from_slice(&54u32.to_le_bytes());
    bmp.extend_from_slice(&40u32.to_le_bytes());
    bmp.extend_from_slice(&(w as i32).to_le_bytes());
    bmp.extend_from_slice(&(h as i32).to_le_bytes());
    bmp.extend_from_slice(&1u16.to_le_bytes());
    bmp.extend_from_slice(&24u16.to_le_bytes());
    bmp.extend_from_slice(&[0; 24]);
    // Rows go bottom to top, as blue, green, red.
    for y in 0..h {
        for x in 0..w {
            let t = x as f32 / w as f32;
            let sky = y as f32 / h as f32;
            let r = 250. - 40. * (1. - sky);
            let g = 120. + 90. * sky * (1. - t * 0.5);
            let b = 90. + 140. * sky * t;
            bmp.extend_from_slice(&[b as u8, g as u8, r as u8]);
        }
    }
    bmp
}

/// The room the demo opens.
fn design_room() -> ConversationId {
    ConversationId("!design:example.org".into())
}

/// The room with a poll, a sticker and a link.
pub fn rust_room() -> ConversationId {
    ConversationId("!rust:example.org".into())
}

/// The space the demo rooms belong to.
pub fn space() -> ConversationId {
    ConversationId("!anemo:example.org".into())
}

const BLOG: &str = "https://example.org/blog/gpui-0-3";

fn rust_timeline() -> Vec<Message> {
    let mut link = message(
        "r1",
        "@kofi:example.org",
        "Kofi",
        &format!("gpui 0.3 is out: {BLOG}"),
        70,
        false,
    );
    link.sender_avatar = Some("mxc://example.org/kofi".into());
    let mut poll = message("r2", "@me:example.org", "Me", "", 64, true);
    poll.state = MessageState::Read;
    poll.poll = Some(Poll {
        question: "Which toolkit for the settings screen?".into(),
        answers: vec![
            PollAnswer {
                id: "a".into(),
                text: "Stay with gpui-base".into(),
                votes: 3,
                own: true,
            },
            PollAnswer {
                id: "b".into(),
                text: "Write our own controls".into(),
                votes: 1,
                own: false,
            },
            PollAnswer {
                id: "c".into(),
                text: "Wait for the next release".into(),
                votes: 0,
                own: false,
            },
        ],
        max_selections: 1,
        disclosed: true,
        ended: false,
        voters: 4,
    });
    let mut sticker = message("r3", "@kofi:example.org", "Kofi", "", 61, false);
    sticker.sender_avatar = Some("mxc://example.org/kofi".into());
    sticker.attachment = Some(Attachment {
        kind: AttachmentKind::Image,
        name: "Sunset".into(),
        dimensions: Some((320, 200)),
        sticker: true,
        ..Default::default()
    });
    // Three pictures in one message, and one its sender hides.
    let photo = |name: &str| Attachment {
        kind: AttachmentKind::Image,
        name: name.into(),
        dimensions: Some((320, 200)),
        blurhash: Some("LEHV6nWB2yk8pyo0adR*.7kCMdnj".into()),
        ..Default::default()
    };
    let mut photos = message(
        "r7",
        "@lee:example.org",
        "Lee",
        "From the meetup",
        58,
        false,
    );
    photos.attachment = Some(photo("hall.jpg"));
    let talk = Attachment {
        caption: Some(caelum_core::markup::Rich::plain(
            "Kofi on how text is shaped",
        )),
        ..photo("talk.jpg")
    };
    photos.more_files = vec![talk, photo("dinner.jpg")];
    let mut hidden = message("r8", "@kofi:example.org", "Kofi", "", 57, false);
    hidden.attachment = Some(Attachment {
        spoiler: Some("how the film ends".into()),
        ..photo("ending.jpg")
    });
    let mut reply = message(
        "r4",
        "@lee:example.org",
        "Lee",
        "Voted. The text layout fixes alone are worth it.",
        60,
        false,
    );
    reply.reactions = vec![Reaction {
        key: "🦀".into(),
        own: true,
        others: vec![reader("@kofi:example.org", "Kofi", None)],
    }];
    // Formatting, as Matrix clients send it alongside the plain text.
    let mut tip = message("r5", "@kofi:example.org", "Kofi", "", 58, false);
    tip.sender_avatar = Some("mxc://example.org/kofi".into());
    tip.body =
        "To see the layout timings, run it with RUST_LOG:\nRUST_LOG=gpui=debug cargo run".into();
    tip.formatted = Some({
        use caelum_core::markup::{Block, BlockKind, Rich, Span, Style};
        let mut line = Block::new(
            BlockKind::Paragraph,
            "To see the layout timings, run it with RUST_LOG:",
        );
        line.spans = vec![
            Span {
                range: 11..25,
                style: Style::Bold,
            },
            Span {
                range: 39..47,
                style: Style::Code,
            },
        ];
        Rich {
            blocks: vec![
                line,
                Block::new(BlockKind::Code, "RUST_LOG=gpui=debug cargo run"),
            ],
        }
    });
    let mut build = message("r9", "@lee:example.org", "Lee", "", 57, false);
    build.body = "Nightly: 212 passed, 1 failed\nWhat failed\n…".into();
    build.formatted = Some({
        use caelum_core::markup::{Block, BlockKind, Rich, Span, Style};
        let mut line = Block::new(BlockKind::Paragraph, "Nightly: 212 passed, 1 failed");
        line.spans = [(9..19, 0x1a7f37), (21..29, 0xd1242f)]
            .map(|(range, color)| Span {
                range,
                style: Style::Color(color),
            })
            .into();
        let mut blocks = vec![line];
        for (open, about) in [(true, "What failed"), (false, "The whole log")] {
            blocks.push(Block::new(BlockKind::Summary { open }, about));
            let mut inside = Block::new(BlockKind::Code, "layout::wraps_long_words");
            inside.depth = 1;
            blocks.push(inside);
        }
        Rich { blocks }
    });
    let mut table = message("r10", "@kofi:example.org", "Kofi", "", 57, false);
    table.body = "How long layouts take:".into();
    table.formatted = Some({
        use caelum_core::markup::{Block, BlockKind, Cell, Rich, Span, Style};
        let rows = [
            ["Screen", "Before", "After", "Notes"],
            ["Conversation", "9.1 ms", "4.2 ms", "Text is measured once"],
            [
                "Room list",
                "3.0 ms",
                "2.8 ms",
                "O(n2) in the unread rooms1",
            ],
        ];
        let mut blocks = vec![Block::new(BlockKind::Paragraph, "How long layouts take:")];
        for (row, texts) in rows.into_iter().enumerate() {
            for (column, text) in texts.into_iter().enumerate() {
                let mut cell = Block::new(BlockKind::Paragraph, text);
                cell.cell = Some(Cell {
                    table: 0,
                    row,
                    column,
                    header: row == 0,
                });
                if (row, column) == (2, 3) {
                    let end = text.len();
                    let spans = [
                        (3..4, Style::Superscript),
                        (13..19, Style::Underline),
                        (end - 1..end, Style::Subscript),
                    ];
                    cell.spans = spans.map(|(range, style)| Span { range, style }).into();
                }
                blocks.push(cell);
            }
        }
        Rich { blocks }
    });
    let mut place = message("r6", "@lee:example.org", "Lee", "", 57, false);
    place.location = caelum_core::Location::new(52.5163, 13.3777).map(|mut place| {
        place.description = Some("The meetup, by the east gate".into());
        place.accuracy = Some(20.);
        place
    });
    vec![
        link, poll, sticker, reply, tip, photos, hidden, build, table, place,
    ]
}

/// The user read all but the last messages of [`rust_room`].
pub fn unread() -> [BackendEvent; 3] {
    let messages = rust_timeline();
    let read = TimelineEvent::ReadUpTo {
        conversation: rust_room(),
        thread: None,
        event_id: messages.first().map(|m| m.id.clone()),
    };
    let reset = TimelineEvent::TimelineReset {
        conversation: rust_room(),
        messages,
    };
    let loaded = TimelineEvent::HistoryExhausted(rust_room());
    [read, reset, loaded].map(BackendEvent::Timeline)
}

/// The conversation in the list's row `ix`, from its top.
pub fn listed(ix: usize, chat: &ChatState) -> ConversationId {
    let mut rows = chat.listed();
    rows.nth(ix).expect("as many conversations").id.clone()
}

/// The link that the demo writes, and what it shows.
pub const LINK: &str = "https://example.org/guide";

pub fn written_link() -> BackendEvent {
    BackendEvent::Media(MediaEvent::LinkPreview {
        conversation: design_room(),
        url: LINK.into(),
        source: caelum_core::PreviewSource::Draft,
        result: LinkPreviewResult::Ready(LinkPreview {
            url: LINK.into(),
            title: Some("A guide to colors that go together".into()),
            description: None,
            site: None,
            image: None,
        }),
    })
}

/// What a backend answers when the demo browses [`space`].
pub fn space_rooms() -> BackendEvent {
    let room = |id: &str, name: &str, topic: Option<&str>, members, joined, space| SpaceChild {
        id: ConversationId(id.into()),
        alias: None,
        name: name.into(),
        topic: topic.map(Into::into),
        avatar: None,
        members,
        joined,
        space,
        suggested: id == "!releases:example.org",
    };
    BackendEvent::Room(RoomEvent::SpaceRooms {
        space: space(),
        rooms: vec![
            room(
                "!design:example.org",
                "Design review",
                Some("Screens before they ship"),
                6,
                true,
                false,
            ),
            room("!rust:example.org", "Rust GUI", None, 41, true, false),
            room(
                "!releases:example.org",
                "Releases",
                Some("Announcements only"),
                1_204,
                false,
                false,
            ),
            room(
                "!android:example.org",
                "Android",
                Some("Builds, keyboards and push"),
                87,
                false,
                false,
            ),
            room(
                "!translate:example.org",
                "Translations",
                None,
                19,
                false,
                true,
            ),
        ],
        more: false,
        error: None,
    })
}

/// What notifies the demo's user.
pub fn notify_defaults() -> BackendEvent {
    let alert = |on, sound, highlight| Alert {
        on,
        sound,
        highlight,
    };
    BackendEvent::Account(AccountEvent::NotifyDefaults(NotifyDefaults {
        direct: Some(NotifyLevel::All),
        groups: Some(NotifyLevel::Mentions),
        keywords: vec!["anemone".into(), "release".into()],
        all_off: false,
        alerts: vec![
            (NotifyAbout::Direct, alert(true, true, false)),
            (NotifyAbout::Mention, alert(true, true, true)),
            (NotifyAbout::Invite, alert(true, false, false)),
            (NotifyAbout::Bot, alert(false, false, false)),
        ],
        people: vec![
            ("@ana:example.org".into(), NotifyLevel::All),
            ("@build-status:example.org".into(), NotifyLevel::Mentions),
        ],
        others: vec![NotifyRule {
            id: "override/no stickers".into(),
            name: "no stickers".into(),
            meaning: "Does not notify you where type is “m.sticker”".into(),
            on: true,
        }],
    }))
}

/// The network whose rooms the demo browses.
pub fn network() -> DirectoryNetwork {
    DirectoryNetwork::Bridged("irc|libera".into())
}

/// What a backend answers when the demo browses the rooms of [`network`].
pub fn directory() -> Vec<BackendEvent> {
    let network = |id: &str, name: &str| Network {
        id: id.into(),
        name: name.into(),
        example: Some("#channel".into()),
    };
    let room = |name: &str, topic: Option<&str>, members| {
        let alias = format!("#irc_{name}:example.org");
        SpaceChild {
            id: ConversationId(format!("!{name}:example.org")),
            alias: Some(alias),
            name: name.into(),
            topic: topic.map(Into::into),
            members,
            ..Default::default()
        }
    };
    vec![
        BackendEvent::Room(RoomEvent::Networks(vec![
            network("irc|libera", "Libera Chat"),
            network("irc|oftc", "OFTC"),
        ])),
        BackendEvent::Room(RoomEvent::PublicRooms {
            server: None,
            query: "rust".into(),
            network: self::network(),
            rooms: vec![
                room("#rust", Some("The Rust language"), 812),
                room("#rust-embedded", Some("Rust on small things"), 96),
                room("#rustaceans-berlin", None, 0),
            ],
            more: false,
            error: None,
        }),
    ]
}

/// What a backend answers when the demo searches [`rust_room`].
pub fn search_results(query: &str) -> BackendEvent {
    BackendEvent::Timeline(TimelineEvent::SearchResults {
        conversation: rust_room(),
        query: query.into(),
        messages: rust_timeline()
            .into_iter()
            .filter(|m| caelum_core::matches_query(&m.body, query))
            .collect(),
        reach: SearchReach::Loaded,
        done: true,
        error: None,
    })
}

/// What a backend answers when the demo searches all conversations.
pub fn found_everywhere(query: &str) -> BackendEvent {
    let said = |id: &str, name: &str, body: &str, ago_min, own| {
        let sender = format!("@{}:example.org", name.to_lowercase());
        message(id, &sender, name, body, ago_min, own)
    };
    let phone = "The room list felt much faster on my phone.";
    let keys = "Yes, as soon as the room keys arrive.";
    let seeds = "Did you find the seeds?";
    let elsewhere = [
        (design_room(), said("2", "Ana", phone, 189, false)),
        (design_room(), said("5", "Me", keys, 40, true)),
        (ana().id, said("a1", "Ana", seeds, 3_000, false)),
    ];
    let mut messages: Vec<_> = rust_timeline()
        .into_iter()
        .map(|m| (rust_room(), m))
        .chain(elsewhere)
        .filter(|(_, m)| caelum_core::matches_query(&m.body, query))
        .collect();
    messages.sort_by_key(|(_, m)| std::cmp::Reverse(m.timestamp_ms));
    BackendEvent::Timeline(TimelineEvent::FoundEverywhere {
        query: query.into(),
        messages,
        reach: SearchReach::Months,
        done: true,
        error: None,
    })
}

/// The design review room's topic and what the user may change, and who is
/// in it, as the backend reports them when its details open.
pub fn design_details() -> Vec<BackendEvent> {
    let conversation = design_room();
    let member = |name: &str| {
        caelum_core::Member::new(format!("@{}:example.org", name.to_lowercase()), name)
    };
    vec![
        details(None),
        BackendEvent::Room(RoomEvent::Members {
            conversation,
            members: ["Me", "Ana", "Kofi", "Lee", "Mira", "Sam"]
                .map(member)
                .to_vec(),
        }),
        pinned(),
    ]
}

/// The design review room's details for an administrator, with addresses, who
/// may join and what is pinned.
pub fn room_settings() -> BackendEvent {
    let settings = caelum_core::RoomSettings {
        main_alias: Some("#design:example.org".into()),
        alt_aliases: vec!["#design-review:example.org".into()],
        can_change_aliases: true,
        published: Some(false),
        can_publish: true,
        join_rule: caelum_core::JoinRule::Restricted,
        can_change_join_rule: true,
        join_spaces: vec![caelum_core::JoinSpace {
            id: space(),
            name: Some("Anemo".into()),
        }],
        can_restrict: true,
        can_knock_restrict: true,
        can_change_history: true,
        version: "10".into(),
        can_upgrade: true,
        pinned: vec!["$4".into()],
        can_pin: true,
        own_power: 100,
        kick_power: 50,
        ban_power: 50,
        change_power: 100,
        ..Default::default()
    };
    details(Some(settings))
}

/// The message pinned there.
pub fn pinned() -> BackendEvent {
    let mut message = Message::text("$4", "@ana:example.org", "The screens to review", 0);
    message.event_id = Some("$4".into());
    message.sender_name = "Ana".into();
    BackendEvent::Room(RoomEvent::Pinned {
        conversation: design_room(),
        messages: vec![message],
    })
}

fn details(room: Option<caelum_core::RoomSettings>) -> BackendEvent {
    BackendEvent::Room(RoomEvent::Details(Box::new(
        caelum_core::ConversationDetails {
            conversation: design_room(),
            topic: Some("Screens before they ship · [Guide](https://example.org/guide)".into()),
            formatted_topic: Some({
                use caelum_core::markup::{Block, BlockKind, Rich, Span, Style};
                let mut block =
                    Block::new(BlockKind::Paragraph, "Screens before they ship · Guide");
                block.spans = vec![Span {
                    range: 28..33,
                    style: Style::Link("https://example.org/guide".into()),
                }];
                Rich {
                    blocks: vec![block],
                }
            }),
            can_rename: true,
            can_set_topic: true,
            can_set_avatar: true,
            can_invite: true,
            can_configure: false,
            via: vec!["example.org".into()],
            room,
        },
    )))
}

/// Who `@a` in the design review room may mean.
pub fn mention_matches() -> BackendEvent {
    let member =
        |id: &str, name: &str| caelum_core::Member::new(format!("@{id}:example.org"), name);
    BackendEvent::Room(RoomEvent::MemberMatches {
        conversation: design_room(),
        query: "a".into(),
        members: vec![
            member("ana", "Ana"),
            member("amir", "Amir Haddad"),
            member("astrid", "Astrid"),
        ],
    })
}

/// What each thing in the design review room takes, for a moderator.
pub fn permissions() -> BackendEvent {
    let field = |name: &str, input: SettingsInput| SettingsField {
        name: name.into(),
        label: name.into(),
        help: None,
        input,
    };
    BackendEvent::Room(RoomEvent::SettingsForm {
        conversation: ConversationId("!design:example.org".into()),
        result: Ok(SettingsForm {
            instructions: Some(
                "Moderators usually have level 50, admins 100 and everyone else 0. \
                 Each of these takes the level beside it, or a higher one."
                    .into(),
            ),
            fields: vec![
                field("Send messages", SettingsInput::Level(0)),
                field("Invite people", SettingsInput::Level(0)),
                field("Remove people", SettingsInput::Level(50)),
                field("Ban people", SettingsInput::Level(50)),
                field("Upgrade the room", SettingsInput::Fixed("100".into())),
                field("Servers", SettingsInput::Note),
                field(
                    "Servers that may take part",
                    SettingsInput::Lines(vec!["*".into()]),
                ),
                field(
                    "Servers kept out",
                    SettingsInput::Fixed("spam.example, *.spam.example".into()),
                ),
                field(
                    "Let in servers that are only an IP address",
                    SettingsInput::Switch(false),
                ),
            ],
        }),
    })
}

/// What an administrator of the server knows of Kofi, who is in the design
/// review room.
pub fn server_account() -> Vec<BackendEvent> {
    let seen = |ip: &str, app: &str, ago_min: i64| caelum_core::SeenFrom {
        ip: Some(ip.into()),
        user_agent: Some(app.into()),
        last_seen_ms: Some(now_ms() - ago_min * MIN),
    };
    let account = caelum_core::ServerAccount {
        suspended: Some(true),
        locked: Some(false),
        seen: Some(vec![
            seen("192.0.2.7", "Element X/26.12.1 (Phone; Android 16)", 1),
            seen(
                "2001:db8::7:2c1f",
                "Mozilla/5.0 (X11; Linux x86_64; rv:147.0) Gecko/20100101 Firefox/147.0",
                26 * 60,
            ),
        ]),
    };
    let mut events = design_details();
    events.push(BackendEvent::Account(AccountEvent::ServerAccount {
        user: "@kofi:example.org".into(),
        account,
    }));
    events
}

/// The account's sessions, as the backend lists them for the settings.
pub fn devices() -> BackendEvent {
    let device =
        |id: &str, name: &str, ago_min: i64, current: bool, verified: bool| caelum_core::Device {
            id: id.into(),
            name: Some(name.into()),
            last_seen_ms: Some(now_ms() - ago_min * MIN),
            last_seen_ip: Some("192.0.2.7".into()),
            current,
            verified: Some(verified),
        };
    BackendEvent::Account(AccountEvent::Devices(Ok(vec![
        device("ABCDEFGHIJ", "Anemo on Linux", 1, true, true),
        device("KLMNOPQRST", "Element X on a phone", 90, false, false),
    ])))
}

/// The design review room's threads.
pub fn threads() -> BackendEvent {
    let entry = |root: &str, sender: &str, body: &str, replies, latest: (&str, &str)| {
        caelum_core::ThreadEntry {
            root: root.into(),
            sender: sender.into(),
            body: body.into(),
            summary: caelum_core::ThreadSummary {
                replies,
                latest: Some((latest.0.into(), latest.1.into())),
            },
            unread: 0,
        }
    };
    BackendEvent::Timeline(TimelineEvent::ThreadList {
        conversation: ConversationId("!design:example.org".into()),
        entries: vec![
            entry(
                "4",
                "Kofi",
                "Nice, Robin. Are encrypted rooms decrypting on first open?",
                3,
                ("Me", "Yes, as soon as the room keys arrive."),
            ),
            entry(
                "2",
                "Ana",
                "The room list felt much faster on my phone.",
                1,
                ("Kofi", "Same here."),
            ),
        ],
        more: false,
        error: None,
    })
}

/// A picture and a file of the user on their way to the design review room,
/// and how far they are.
pub fn uploads() -> Vec<BackendEvent> {
    let conversation = ConversationId("!design:example.org".into());
    let sending = |id: &str, body: &str, attachment| {
        let mut m = message(id, "@me:example.org", "Me", body, 0, true);
        m.state = MessageState::Sending;
        m.attachment = Some(attachment);
        m
    };
    let picture = Attachment {
        kind: AttachmentKind::Image,
        name: "evening.bmp".into(),
        mime: Some("image/bmp".into()),
        size: Some(4_800_000),
        dimensions: Some((320, 200)),
        ..Default::default()
    };
    let file = Attachment {
        kind: AttachmentKind::File,
        name: "release-notes.pdf".into(),
        mime: Some("application/pdf".into()),
        size: Some(1_300_000),
        ..Default::default()
    };
    let progress = |message_id: &str, sent| {
        BackendEvent::Media(caelum_core::MediaEvent::UploadProgress {
            conversation: conversation.clone(),
            message_id: message_id.into(),
            sent,
            total: 100,
        })
    };
    vec![
        TimelineEvent::MessagesUpserted {
            conversation: conversation.clone(),
            messages: vec![
                sending("up1", "And one for the evening", picture),
                sending("up2", "", file),
            ],
        }
        .into(),
        progress("up1", 42),
        progress("up2", 8),
    ]
}

/// The design review room's picture failing to load.
pub fn failed_picture() -> BackendEvent {
    BackendEvent::Media(MediaEvent::Media {
        conversation: design_room(),
        message_id: "4b".into(),
        thumbnail: true,
        whole: false,
        result: Err("The server no longer has it".into()),
    })
}

/// The direct chat with Ana, a verified Matrix user.
pub fn ana() -> Conversation {
    let mut ana = conversation(
        "!ana:example.org",
        "Ana",
        ConversationKind::Direct,
        2,
        "See you at 3?",
        25,
    );
    ana.presence = Some(Presence::Online);
    ana.status = Some("🌱 In the greenhouse".into());
    ana.time_zone = Some("Asia/Kolkata".into());
    *ana.about = caelum_core::About {
        pronouns: Some("she/her".into()),
        biography: Some("Botanist. I grow too many tomatoes: ask me for seeds.".into()),
    };
    ana.encrypted = true;
    ana.peer = Some(PeerIdentity {
        user_id: "@ana:example.org".into(),
        trust: IdentityTrust::Verified,
    });
    ana
}

/// Adds an account. Returns the conversation to open.
pub fn populate(chat: &Entity<ChatState>, cx: &mut App) -> ConversationId {
    let room = design_room();
    let mut timeline = vec![
        message(
            "1",
            "@ana:example.org",
            "Ana",
            "Morning! Did the new build land?",
            190,
            false,
        ),
        message(
            "2",
            "@ana:example.org",
            "Ana",
            "The room list felt much faster on my phone.",
            189,
            false,
        ),
        {
            let mut m = message(
                "3",
                "@me:example.org",
                "Me",
                "Yes, sliding sync is on now. Initial load is under a second here.",
                150,
                true,
            );
            m.state = MessageState::Read;
            m.reply_to = Some(ReplyPreview {
                id: Some("1".into()),
                sent_ms: None,
                sender_name: "Ana".into(),
                body: "Morning! Did the new build land?".into(),
            });
            m.reactions = vec![
                Reaction {
                    key: "🎉".into(),
                    own: false,
                    others: vec![
                        reader("@ana:example.org", "Ana", None),
                        reader("@kofi:example.org", "Kofi", None),
                    ],
                },
                Reaction {
                    key: "👍".into(),
                    own: true,
                    others: Vec::new(),
                },
            ];
            m
        },
        {
            let mut m = message(
                "4",
                "@kofi:example.org",
                "Kofi",
                "Nice, Robin. Are encrypted rooms decrypting on first open?",
                42,
                false,
            );
            m.mentions_user = true;
            m
        },
        message(
            "5",
            "@me:example.org",
            "Me",
            "Yes, as soon as the room keys arrive.",
            40,
            true,
        ),
        {
            let mut m = message(
                "4b",
                "@ana:example.org",
                "Ana",
                "The new sunset palette",
                41,
                false,
            );
            m.attachment = Some(Attachment {
                kind: AttachmentKind::Image,
                name: "palette.bmp".into(),
                mime: Some("image/bmp".into()),
                size: Some(192_054),
                dimensions: Some((320, 200)),
                blurhash: Some("LEHV6nWB2yk8pyo0adR*.7kCMdnj".into()),
                ..Default::default()
            });
            m
        },
        {
            let mut m = message("5b", "@kofi:example.org", "Kofi", "", 30, false);
            m.attachment = Some(Attachment {
                kind: AttachmentKind::File,
                name: "room-list-profile.pdf".into(),
                mime: Some("application/pdf".into()),
                size: Some(2_400_000),
                ..Default::default()
            });
            m
        },
        {
            let mut m = message("5c", "@ana:example.org", "Ana", "", 29, false);
            m.attachment = Some(Attachment {
                kind: AttachmentKind::Audio,
                name: "Voice message.ogg".into(),
                mime: Some("audio/ogg".into()),
                size: Some(41_000),
                duration_ms: Some(12_400),
                waveform: (0..40u16)
                    .map(|i| 200 + (i * 37 % 11) * 70 + if i % 7 < 3 { 150 } else { 0 })
                    .collect(),
                voice: true,
                ..Default::default()
            });
            m
        },
    ];
    let mut utd = message(
        "6",
        "@lee:example.org",
        "Lee",
        "Unable to decrypt this message yet",
        12,
        false,
    );
    utd.kind = MessageKind::Undecryptable;
    utd.read_by = vec![
        reader("@kofi:example.org", "Kofi", Some("mxc://example.org/kofi")),
        reader("@ana:example.org", "Ana", None),
        reader("@sam:example.org", "Sam", None),
        reader("@priya:example.org", "Priya", None),
        reader("@jo:example.org", "Jo", None),
    ];
    timeline.push(utd);
    // Someone who stopped reading a while back.
    if let Some(m) = timeline.iter_mut().find(|m| m.id == "3") {
        m.read_by = vec![reader("@mia:example.org", "Mia", None)];
    }
    let mut sending = message(
        "7",
        "@me:example.org",
        "Me",
        "I'll write up the release notes next.",
        1,
        true,
    );
    sending.state = MessageState::Sending;
    timeline.push(sending);

    let ana = ana();
    let mut design = conversation(
        "!design:example.org",
        "Design review",
        ConversationKind::Group,
        0,
        "Ana: The room list felt much faster",
        1,
    );
    design.encrypted = true;
    let mut film = conversation(
        "!film:example.org",
        "Film night",
        ConversationKind::Group,
        0,
        "",
        20,
    );
    film.last_message = None;
    film.invite = Some(Invite {
        inviter: Some("Kofi".into()),
        inviter_address: None,
        reason: Some("We watch the first one again on Friday.".into()),
    });

    let mut rust = conversation(
        "!rust:example.org",
        "Rust GUI",
        ConversationKind::Group,
        14,
        "Lee: Voted. The text layout fixes",
        60,
    );
    rust.avatar = Some("mxc://example.org/rust".into());
    rust.mentions = 1;
    let picture = Arc::new(sample_image());
    let avatar = |key: &str| {
        BackendEvent::Media(MediaEvent::Avatar {
            key: key.into(),
            result: Ok(picture.clone()),
        })
    };
    let events = vec![
        BackendEvent::LoggedIn {
            user_id: "@me:example.org".into(),
        },
        BackendEvent::Account(AccountEvent::OwnName(Some("Robin".into()))),
        BackendEvent::Account(AccountEvent::OwnPresence(OwnPresence {
            presence: Presence::Online,
            status: Some("🌴 On holiday".into()),
        })),
        BackendEvent::Account(AccountEvent::TimeZone(Some("Europe/Lisbon".into()))),
        BackendEvent::Account(AccountEvent::SharesCalls(true)),
        BackendEvent::Account(AccountEvent::Support(ServerSupport {
            server: "example.org".into(),
            contacts: vec![
                SupportContact {
                    role: SupportRole::Admin,
                    address: Some("@admin:example.org".into()),
                    email: Some("admin@example.org".into()),
                },
                SupportContact {
                    role: SupportRole::Security,
                    address: None,
                    email: Some("security@example.org".into()),
                },
            ],
            page: Some("https://example.org/help".into()),
        })),
        BackendEvent::Encryption(EncryptionEvent::KeysWhileAway(
            caelum_core::KeysWhileAway::On,
        )),
        BackendEvent::Room(RoomEvent::ConversationsReset(vec![
            design,
            ana,
            film,
            rust,
            conversation(
                "!home:example.org",
                "Home",
                ConversationKind::Group,
                0,
                "Groceries list updated",
                400,
            ),
        ])),
        BackendEvent::Timeline(TimelineEvent::TimelineReset {
            conversation: room.clone(),
            messages: timeline,
        }),
        BackendEvent::Timeline(TimelineEvent::HistoryExhausted(room.clone())),
        BackendEvent::Timeline(TimelineEvent::Typing {
            conversation: room.clone(),
            users: vec!["Kofi".into()],
        }),
        BackendEvent::Timeline(TimelineEvent::TimelineReset {
            conversation: rust_room(),
            messages: rust_timeline(),
        }),
        BackendEvent::Timeline(TimelineEvent::HistoryExhausted(rust_room())),
        avatar("mxc://example.org/rust"),
        avatar("mxc://example.org/kofi"),
        BackendEvent::Media(MediaEvent::LinkPreview {
            conversation: rust_room(),
            url: BLOG.into(),
            source: caelum_core::PreviewSource::Page,
            result: LinkPreviewResult::Ready(LinkPreview {
                url: BLOG.into(),
                title: Some("GPUI 0.3 released".into()),
                description: Some(
                    "Faster text layout, image fitting and a new list element.".into(),
                ),
                site: Some("Example Blog".into()),
                image: Some(picture.clone()),
            }),
        }),
        BackendEvent::Room(RoomEvent::Spaces(vec![
            Space {
                id: space(),
                name: "Anemo".into(),
                avatar: None,
                level: 0,
                rooms: vec![room.clone(), rust_room()],
                can_edit: true,
                can_rename: true,
                can_invite: true,
                topic: Some("Everything about the app".into()),
                formatted_topic: None,
                can_set_topic: true,
                can_set_avatar: true,
                alias: Some("#anemo:example.org".into()),
                via: vec!["example.org".into()],
            },
            Space {
                id: ConversationId("!friends:example.org".into()),
                name: "Friends".into(),
                avatar: None,
                level: 0,
                rooms: vec![ConversationId("!home:example.org".into())],
                ..Default::default()
            },
        ])),
    ];
    chat.update(cx, |chat, cx| {
        let account = chat.add_demo_account(Protocol::Matrix, "@me:example.org", events, cx);
        // Something written in another room and not sent yet.
        chat.set_draft(
            (account, ConversationId("!home:example.org".into()), None),
            "Don't forget the oat milk",
        );
    });
    room
}
