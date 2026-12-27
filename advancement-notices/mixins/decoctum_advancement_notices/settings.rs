// SPDX-License-Identifier: MIT
fn advancement_notices_settings(
    game: &mut crate::game::Game<'_>,
    mod_id: &str,
    buttons: &mut Vec<String>,
) {
    use crate::game::decoctum_advancement_notices as m;
    if mod_id != m::ID {
        return;
    }
    let c = m::config(|| {
        ["shown", "challenges_only", "bottom", "seconds", "sound"]
            .map(|key| game.native_setting(m::ID, key))
    });
    for (key, fallback, value) in [
        (
            "decoctum.notices.shown",
            "Plaques: %1$s",
            if c.shown { "ON".into() } else { "OFF".into() },
        ),
        (
            "decoctum.notices.filter",
            "Show: %1$s",
            if c.challenges_only {
                "Challenges only".into()
            } else {
                "All advancements".into()
            },
        ),
        (
            "decoctum.notices.position",
            "Position: %1$s",
            if c.bottom {
                "Bottom center".into()
            } else {
                "Top center".into()
            },
        ),
        (
            "decoctum.notices.duration",
            "Duration: %1$s seconds",
            c.seconds.to_string(),
        ),
        (
            "decoctum.notices.sound",
            "Sound: %1$s",
            if c.sound { "ON".into() } else { "OFF".into() },
        ),
    ] {
        buttons.push(game.translate(key, fallback).replace("%1$s", &value));
    }
}
