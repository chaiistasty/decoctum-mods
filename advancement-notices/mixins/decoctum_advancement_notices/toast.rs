// SPDX-License-Identifier: MIT
fn advancement_notices_toast(
    game: &mut crate::game::Game<'_>,
    kind: &str,
    id: &str,
    cancel: &mut bool,
) {
    use crate::game::decoctum_advancement_notices as m;
    use horizon_client::advancements::Frame;
    if *cancel || kind != "advancement" || !game.native_on(m::ID) || game.native_player().is_none()
    {
        return;
    }
    let c = m::config(|| {
        ["shown", "challenges_only", "bottom", "seconds", "sound"]
            .map(|key| game.native_setting(m::ID, key))
    });
    if !c.shown {
        return;
    }
    // Read only the exact pinned engine's client advancement metadata. Unknown
    // metadata leaves the original toast intact, including its sound.
    let Some(&index) = game.adv.tree.by_id.get(id) else {
        return;
    };
    let Some(d) = game
        .adv
        .tree
        .list
        .get(index)
        .and_then(|a| a.display.as_ref())
    else {
        return;
    };
    let frame = match d.frame {
        Frame::Task => m::Frame::Task,
        Frame::Goal => m::Frame::Goal,
        Frame::Challenge => m::Frame::Challenge,
    };
    if c.challenges_only && frame != m::Frame::Challenge {
        *cancel = true;
        return;
    }
    let notice = m::Notice {
        id: id.into(),
        title: horizon_client::scoreboard::comp_text(&d.title).plain(),
        icon: d.icon.clone(),
        frame,
    };
    if !m::QUEUE.with(|q| q.borrow_mut().enqueue(notice)) {
        return;
    }
    *cancel = true;
    if c.sound
        && let Some(p) = game.native_player()
    {
        let event = if frame == m::Frame::Challenge {
            "minecraft:ui.toast.challenge_complete"
        } else {
            "minecraft:ui.toast.in"
        };
        game.native_play_local_sound(event, [p.x, p.y, p.z], 1.0, 1.0, 0);
    }
}
