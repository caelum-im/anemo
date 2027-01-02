// SPDX-License-Identifier: AGPL-3.0-or-later
// Additional permission under AGPLv3 section 7: see LICENSE-EXCEPTION.md.

//! The people in a group chat, in a tab of the side panel: who they are,
//! what may be done to them, and inviting more.

use std::ops::Range;

use caelum_core::{HistoryVisibility, Member, Membership, OWNER_POWER, Presence, RoomSettings};
use gpui::prelude::FluentBuilder as _;
use gpui::{
    AnyElement, Context, FontWeight, InteractiveElement as _, IntoElement, ParentElement as _,
    StatefulInteractiveElement as _, Styled as _, Window, div,
};

use super::{CaelumApp, Detail, Info, SideTab};
use crate::app::{WIDE_LAYOUT, server_accounts};
use crate::i18n::{t, tr};
use crate::layout::Edge as _;
use crate::theme::{Palette, Type as _};
use crate::widgets::{
    Face, RowsInSight, avatar_or_image, find_field, rows_in_sight, tag, with_status_dot,
};
use crate::zoom::px;

/// The height of a member's row: their picture, or their name and the line
/// under it, with room around.
const MEMBER_ROW: f32 = 40.;

impl CaelumApp {
    /// The open group chat's members, for their pane: beside it, or on a
    /// phone in its place.
    pub(in crate::app) fn render_members(
        &self,
        palette: &Palette,
        window: &Window,
        cx: &Context<Self>,
    ) -> Option<AnyElement> {
        let chat = self.chat.read(cx);
        let account = chat.active()?;
        let conversation = account
            .conversations
            .get(chat.active_conversation.as_ref()?)?;
        let info = Info {
            conversation,
            details: chat.open_details(),
            protocol: account.protocol,
            palette,
        };
        let narrow = crate::zoom::viewport_width(window) < WIDE_LAYOUT;
        let keyboard = self.hooks.keyboard_height();
        let filter = &self.fields.member_filter;
        let looking = !filter.read(cx).value().trim().is_empty();
        let many = chat.open_members().is_some_and(|all| all.len() > MANY);
        let find = (many || looking).then(|| {
            let label = t("members-find");
            let field = find_field("member-filter", label, filter, palette, window, cx);
            div().flex_none().px_4().pt_4().child(field)
        });
        let invite = info
            .details
            .is_some_and(|d| d.can_invite && !looking)
            .then(|| self.render_invite(&info, window, cx));
        Some(
            div()
                .flex()
                .flex_col()
                .size_full()
                .pb(px(keyboard))
                .when(!narrow, |d| d.border_l_1().border_color(palette.border))
                .bg(palette.sidebar)
                .child(self.render_side_header(SideTab::Members, true, narrow, palette, cx))
                .children(find)
                .child(
                    div()
                        .id("members-scroll")
                        .flex_1()
                        .min_h_0()
                        .overflow_y_scroll()
                        .track_scroll(&self.keeps.members.handle)
                        .child(self.keeps.members.start())
                        .children(invite.map(|invite| div().px_4().pt_4().children(invite)))
                        .child(self.render_people(&info, window, cx))
                        .child(div().h(px(24.)))
                        .child(self.keeps.members.apply(keyboard)),
                )
                .into_any_element(),
        )
    }

    /// Who is in it, under what they may do.
    fn render_people(&self, info: &Info, window: &Window, cx: &Context<Self>) -> gpui::Div {
        let palette = info.palette;
        let muted = palette.muted_foreground;
        let chat = self.chat.read(cx);
        let list = div().flex().flex_col().gap_1().px_4().pt_4();
        let Some(all) = chat.open_members() else {
            return list.child(crate::skeleton::people(t("members-loading"), palette, cx));
        };
        let ignored = chat
            .active()
            .map(|a| a.privacy.ignored.clone())
            .unwrap_or_default();
        let actions = info.protocol.capabilities().members_before_joining;
        let own_id = self.own_id(cx);
        let query = self.fields.member_filter.read(cx).value();
        let runs = runs(all, &query, self.open.member.as_ref());
        if runs.is_empty() && !query.trim().is_empty() {
            return list.child(
                div()
                    .debug_selector(|| "members-none".into())
                    .t_small()
                    .text_color(muted)
                    .child(tr!("members-none", query = query.trim())),
            );
        }
        list.children(runs.into_iter().map(|run| {
            div()
                .flex()
                .flex_col()
                .gap_1()
                .children(run.heading.map(|heading| {
                    div()
                        .when(!heading.first, |d| d.pt_3())
                        .t_meta()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(muted)
                        .child(format!("{} · {}", heading.label, heading.count))
                }))
                .child(self.render_info_members(run.members, actions, cx))
                .children(run.chosen.map(|member| {
                    div()
                        .flex()
                        .flex_col()
                        .gap_2()
                        .pl(px(40.))
                        .pb_2()
                        .children(self.render_member_presence(&member.id, palette, cx))
                        .child(self.render_member_actions(
                            member,
                            &own_id,
                            info.room(),
                            ignored.contains(&member.id),
                            palette,
                            window,
                            cx,
                        ))
                        .children(
                            self.render_server_account(&member.id, &member.name, palette, cx)
                                .map(|account| {
                                    div()
                                        .flex()
                                        .flex_col()
                                        .gap_2()
                                        .pt_1()
                                        .child(
                                            div()
                                                .t_meta()
                                                .font_weight(FontWeight::MEDIUM)
                                                .text_color(muted)
                                                .child(server_accounts::title(&member.id)),
                                        )
                                        .child(account)
                                }),
                        )
                }))
        }))
    }

    /// How available the chosen member is, and what they say they are up to,
    /// once that was looked up.
    fn render_member_presence(
        &self,
        id: &str,
        palette: &Palette,
        cx: &Context<Self>,
    ) -> Option<impl IntoElement + use<>> {
        let account = self.chat.read(cx).active()?;
        let (presence, status) = account.people.presence.get(id)?;
        Some(
            div()
                .debug_selector(|| "member-presence".into())
                .flex()
                .items_center()
                .gap_2()
                .children(presence.map(|presence| {
                    div()
                        .flex_none()
                        .size(px(8.))
                        .rounded_full()
                        .bg(palette.presence(presence))
                }))
                .child(
                    div()
                        .min_w_0()
                        .t_meta()
                        .text_color(palette.muted_foreground)
                        .child(presence_line(*presence, status.as_deref())),
                ),
        )
    }

    /// Shows what can be done about a member, or no longer does.
    pub(in crate::app) fn choose_member(&mut self, id: &str, cx: &mut Context<Self>) {
        self.open.confirm = None;
        self.open.shows_seen = false;
        self.open.member = match self.open.member.as_deref() == Some(id) {
            true => None,
            false => Some(id.to_owned()),
        };
        if let Some(user) = self.open.member.clone() {
            self.chat.update(cx, |chat, _| {
                chat.look_up_presence(user.clone());
                chat.look_up_server_account(user);
            });
        }
        cx.notify();
    }

    /// Members one under the other, by their places among all.
    fn render_info_members(
        &self,
        members: Vec<usize>,
        actions: bool,
        cx: &Context<Self>,
    ) -> RowsInSight {
        let count = members.len();
        rows_in_sight(
            count,
            px(MEMBER_ROW),
            px(4.),
            cx.processor(move |this, range: Range<usize>, _, cx| {
                let palette = Palette::get(cx);
                members[range]
                    .iter()
                    .map(|&ix| {
                        this.render_info_member(ix, actions, &palette, cx)
                            .unwrap_or_else(|| div().into_any_element())
                    })
                    .collect()
            }),
        )
    }

    fn render_info_member(
        &self,
        ix: usize,
        actions: bool,
        palette: &Palette,
        cx: &Context<Self>,
    ) -> Option<AnyElement> {
        let muted = palette.muted_foreground;
        let chat = self.chat.read(cx);
        let account = chat.active();
        let member = chat.open_members()?.get(ix)?;
        let detail = member_detail(member);
        // What the heading over them does not say.
        let under_it = member.power >= 50 && member.power != OWNER_POWER;
        let role = crate::words::role(member).filter(|_| member.serves || !under_it);
        let name = match account.is_some_and(|a| a.user_id == member.id) {
            true => tr!("name-you", name = member.name.as_str()),
            false => member.name.clone(),
        };
        let id = member.id.clone();
        // Where each has to be asked for, a few would have it by chance.
        // Those who are away for good would only be noise.
        let presence = account
            .filter(|a| a.people.presence_follows)
            .and_then(|a| a.people.presence.get(&member.id)?.0)
            .filter(|presence| *presence != Presence::Offline);
        let row = div()
            .id(("info-member", ix))
            .when(presence.is_some(), |d| {
                d.debug_selector(|| "member-available".into())
            })
            .flex()
            .items_center()
            .gap_2()
            .h(px(MEMBER_ROW))
            // The pictures on the section's edge, and
            // the hover fill past it.
            .fill_past_edges()
            .px_2()
            .rounded(px(8.))
            .when(actions, |d| {
                d.cursor_pointer()
                    .hover(|s| s.bg(palette.accent))
                    .on_click(cx.listener(move |this, _, _, cx| this.choose_member(&id, cx)))
            })
            .child(with_status_dot(
                avatar_or_image(
                    account.and_then(|a| {
                        let hidden = member.id != a.user_id
                            && chat
                                .active_conversation
                                .as_ref()
                                .is_some_and(|c| a.hides_people(c));
                        a.shown_avatar(member.avatar.as_deref().filter(|_| !hidden))
                    }),
                    Face::Person(&member.id),
                    &member.name,
                    32.,
                    palette,
                ),
                32.,
                presence.map(|presence| palette.presence(presence)),
                palette.sidebar,
            ))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w_0()
                    .child(
                        div()
                            .truncate()
                            .t_name()
                            .text_color(palette.foreground)
                            .child(name),
                    )
                    .child(div().truncate().t_meta().text_color(muted).child(detail)),
            )
            .children(role.map(|role| tag(role, palette.muted, palette.muted_foreground)));
        Some(row.into_any_element())
    }

    fn render_invite(&self, info: &Info, window: &Window, cx: &Context<Self>) -> Vec<AnyElement> {
        let palette = info.palette;
        let can = info.protocol.capabilities();
        let field = crate::app::rooms::field_row(
            "invite",
            t("info-invite-user-id"),
            &self.fields.invite,
            t("invite"),
            palette,
            window,
            cx,
            |this, window, cx| this.submit_detail(Detail::Invite, window, cx),
        );
        let matches = can.user_directory.then(|| {
            self.render_user_matches(
                &self.fields.invite,
                "invite-match",
                palette,
                cx,
                |this, member, window, cx| {
                    let input = this.fields.invite.clone();
                    crate::app::rooms::complete_address(&input, &member.id, window, cx);
                },
            )
        });
        let earlier = can
            .room_settings
            .then(|| info.room().and_then(earlier_messages))
            .flatten()
            .map(|text| {
                div()
                    .pt_2()
                    .t_meta()
                    .text_color(palette.muted_foreground)
                    .child(text)
            });
        let reason = self.render_invite_reason(&self.fields.invite, palette, window, cx);
        std::iter::once(field.into_any_element())
            .chain(reason)
            .chain(earlier.map(|e| e.into_any_element()))
            .chain(matches.into_iter().flatten().map(|m| m.into_any_element()))
            .collect()
    }
}

/// What someone let into a room can read of what was sent before, to say
/// where the user invites them; nothing where that is only what is sent
/// from then on.
pub(in crate::app) fn earlier_messages(room: &RoomSettings) -> Option<&'static str> {
    match room.history {
        HistoryVisibility::Shared | HistoryVisibility::WorldReadable if room.encrypted => {
            Some(t("info-read-messages-sent-before"))
        }
        HistoryVisibility::Shared | HistoryVisibility::WorldReadable => {
            Some(t("info-read-messages-sent-before-join"))
        }
        HistoryVisibility::Invited | HistoryVisibility::Joined => None,
    }
}

/// What a group of members is listed under.
#[derive(Debug, PartialEq)]
struct Heading {
    label: &'static str,
    /// How many are in the group.
    count: usize,
    /// The list starts with it.
    first: bool,
}

/// Members listed one right under the other.
#[derive(Debug, Default, PartialEq)]
struct Run<'a> {
    heading: Option<Heading>,
    /// Their places among all.
    members: Vec<usize>,
    /// The last of them, where what may be done to them shows below.
    chosen: Option<&'a Member>,
}

/// How many groups members are listed in.
const GROUPS: usize = 7;

/// What the groups are called, in their order: first those who wait for an
/// answer.
fn group_names() -> [&'static str; GROUPS] {
    [
        t("info-requests-join"),
        t("info-admins"),
        t("info-moderators"),
        t("side-members"),
        t("info-bots-bridges"),
        t("info-invited"),
        t("info-banned"),
    ]
}

/// Which of the [groups](group_names) a member is in.
fn group_of(member: &Member) -> usize {
    match member.membership {
        Membership::Knocking => 0,
        // Whatever they may do, they are nobody to talk to.
        Membership::Joined if member.serves => 4,
        Membership::Joined if member.power >= 100 => 1,
        Membership::Joined if member.power >= 50 => 2,
        Membership::Joined => 3,
        Membership::Invited => 5,
        Membership::Banned => 6,
    }
}

/// With more members than this, one can look for some of them.
const MANY: usize = 10;

/// Whether someone looked for by `query`, in lowercase, is this one.
fn is_found(member: &Member, query: &str) -> bool {
    member.name.to_lowercase().contains(query) || member.id.to_lowercase().contains(query)
}

/// Those of `all` whose name or address has `query`, by group, each group in
/// the order they came, and split after the `chosen` one. Members alone need
/// no heading.
fn runs<'a>(all: &'a [Member], query: &str, chosen: Option<&String>) -> Vec<Run<'a>> {
    let query = query.trim().to_lowercase();
    let mut groups: [Vec<usize>; GROUPS] = Default::default();
    for (ix, member) in all.iter().enumerate() {
        if query.is_empty() || is_found(member, &query) {
            groups[group_of(member)].push(ix);
        }
    }
    let alone = groups.iter().filter(|g| !g.is_empty()).count() == 1 && !groups[3].is_empty();
    let mut runs: Vec<Run> = Vec::new();
    for (label, members) in group_names().into_iter().zip(groups) {
        if members.is_empty() {
            continue;
        }
        let heading = Heading {
            label,
            count: members.len(),
            first: runs.is_empty(),
        };
        let mut run = Run {
            heading: (!alone).then_some(heading),
            ..Run::default()
        };
        for ix in members {
            run.members.push(ix);
            if chosen == Some(&all[ix].id) {
                run.chosen = Some(&all[ix]);
                runs.push(std::mem::take(&mut run));
            }
        }
        if !run.members.is_empty() {
            runs.push(run);
        }
    }
    runs
}

/// How many are in it: those asking to join are not yet, nor those only
/// invited.
pub(super) fn joined(members: &[Member]) -> usize {
    members
        .iter()
        .filter(|m| m.membership == Membership::Joined)
        .count()
}

/// How available someone is and their status, in one line.
pub(in crate::app) fn presence_line(presence: Option<Presence>, status: Option<&str>) -> String {
    let presence = presence.map(crate::words::presence);
    let parts: Vec<&str> = presence.into_iter().chain(status).collect();
    parts.join(" · ")
}

/// The line under a member's name.
fn member_detail(member: &Member) -> String {
    let state = match member.membership {
        Membership::Invited => t("info-invited"),
        Membership::Knocking => t("info-asks-join"),
        _ => return member.id.clone(),
    };
    format!("{} · {state}", member.id)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn member(id: &str, name: &str, membership: Membership) -> Member {
        Member {
            membership,
            ..Member::new(id, name)
        }
    }

    #[test]
    fn inviting_says_when_earlier_messages_are_shared() {
        let room = |history, encrypted| RoomSettings {
            history,
            encrypted,
            ..Default::default()
        };
        let keys = |room: &RoomSettings| earlier_messages(room).map(|t| t.contains("keys"));
        for open in [HistoryVisibility::Shared, HistoryVisibility::WorldReadable] {
            assert_eq!(keys(&room(open, true)), Some(true));
            assert_eq!(keys(&room(open, false)), Some(false));
        }
        for closed in [HistoryVisibility::Invited, HistoryVisibility::Joined] {
            assert_eq!(keys(&room(closed, true)), None);
        }
    }

    #[test]
    fn only_those_in_it_are_counted() {
        let ana = member("@ana:example.org", "Ana", Membership::Joined);
        let bo = member("@bo:example.org", "Bo", Membership::Knocking);
        let cy = member("@cy:example.org", "Cy", Membership::Invited);
        assert_eq!(joined(&[ana.clone(), bo, cy]), 1);
        assert_eq!(joined(&[ana.clone(), ana]), 2);
    }

    #[test]
    fn members_are_split_by_headings_and_the_chosen_one() {
        let mut all: Vec<Member> = [
            ("a", Membership::Joined),
            ("b", Membership::Joined),
            ("c", Membership::Joined),
            ("x", Membership::Banned),
            ("k", Membership::Knocking),
        ]
        .map(|(id, membership)| member(id, id, membership))
        .to_vec();
        let heading = |label, count, first| {
            Some(Heading {
                label,
                count,
                first,
            })
        };
        let run = |heading, members: &[usize], chosen| Run {
            heading,
            members: members.to_vec(),
            chosen,
        };
        let chosen = all[1].clone();
        assert_eq!(
            runs(&all, "", Some(&"b".to_owned())),
            [
                run(heading("Requests to join", 1, true), &[4], None),
                run(heading("Members", 3, false), &[0, 1], Some(&chosen)),
                run(None, &[2], None),
                run(heading("Banned", 1, false), &[3], None),
            ]
        );
        // Members alone need no heading, until one of them is more.
        assert_eq!(runs(&all[..3], "", None), [run(None, &[0, 1, 2], None)]);
        all[2].power = 100;
        assert_eq!(
            runs(&all[..3], "", None),
            [
                run(heading("Admins", 1, true), &[2], None),
                run(heading("Members", 2, false), &[0, 1], None),
            ]
        );
        // Only those looked for, by name or address, whatever group they are in.
        assert_eq!(
            runs(&all, "C", None),
            [run(heading("Admins", 1, true), &[2], None)]
        );
        assert!(runs(&all, "nobody", None).is_empty());
        // One there for the room's service is no admin to turn to.
        all[2].serves = true;
        assert_eq!(
            runs(&all[..3], "", None),
            [
                run(heading("Members", 2, true), &[0, 1], None),
                run(heading("Bots and bridges", 1, false), &[2], None),
            ]
        );
    }

    #[test]
    fn a_members_line_says_who_is_not_there_yet() {
        let there = member("@ana:example.org", "Ana", Membership::Joined);
        assert_eq!(member_detail(&there), "@ana:example.org");
        let invited = member("@bo:example.org", "Bo", Membership::Invited);
        assert_eq!(member_detail(&invited), "@bo:example.org · Invited");
    }
}
