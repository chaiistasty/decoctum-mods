// SPDX-License-Identifier: MIT
fn advancement_notices_draw(
    game: &crate::game::Game<'_>,
    batch: &mut horizon_client::hud::HudBatch,
    gui_hidden: bool,
) {
    use crate::game::decoctum_advancement_notices as m;
    if !game.native_on(m::ID) || game.native_player().is_none() {
        m::QUEUE.with(|q| q.borrow_mut().clear());
        return;
    }
    let c = m::config(|| {
        ["shown", "challenges_only", "bottom", "seconds", "sound"]
            .map(|key| game.native_setting(m::ID, key))
    });
    if !c.shown {
        m::QUEUE.with(|q| q.borrow_mut().clear());
        return;
    }
    let Some((notice, portion)) =
        m::QUEUE.with(|q| q.borrow_mut().current(m::now(), c.seconds * 1000))
    else {
        return;
    };
    if gui_hidden || batch.width < 80.0 || batch.height < 64.0 {
        return;
    }
    let color = match notice.frame {
        m::Frame::Task => 0xFF78C8A0,
        m::Frame::Goal => 0xFFE5C368,
        m::Frame::Challenge => 0xFFD39CF4,
    };
    let (key, fallback) = match notice.frame {
        m::Frame::Task => ("advancements.toast.task", "Advancement Made!"),
        m::Frame::Goal => ("advancements.toast.goal", "Goal Reached!"),
        m::Frame::Challenge => ("advancements.toast.challenge", "Challenge Complete!"),
    };
    let width = (batch.width - 16.0).min(320.0);
    let height = 42.0;
    let x = (batch.width - width) * 0.5;
    let y = if c.bottom {
        batch.height - height - 44.0 + (1.0 - portion) * (height + 44.0)
    } else {
        10.0 - (1.0 - portion) * (height + 10.0)
    };
    game.native_fill(
        batch,
        [x - 2.0, y - 2.0, width + 4.0, height + 4.0],
        0x48000000,
    );
    game.native_fill(batch, [x, y, width, height], 0xEE15191F);
    game.native_fill(batch, [x, y, 3.0, height], color);
    game.native_fill(batch, [x + 3.0, y, width - 3.0, 1.0], color & 0x66FFFFFF);
    game.native_item(batch, &notice.icon, [x + 10.0, y + 12.0], 18.0);
    let label = m::fit_text(&game.translate(key, fallback), width - 42.0, |s| {
        game.native_text_width(s)
    });
    let title = m::fit_text(&notice.title, width - 42.0, |s| game.native_text_width(s));
    game.native_text(batch, &label, [x + 36.0, y + 8.0], color, true);
    game.native_text(batch, &title, [x + 36.0, y + 24.0], 0xFFFFFF, true);
}
