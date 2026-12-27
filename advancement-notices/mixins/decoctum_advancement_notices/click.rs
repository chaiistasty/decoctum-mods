// SPDX-License-Identifier: MIT
fn advancement_notices_click(game: &mut crate::game::Game<'_>, mod_id: &str, button: usize) {
    use crate::game::decoctum_advancement_notices as m;
    if mod_id != m::ID || button > 4 {
        return;
    }
    let mut c = m::config(|| {
        ["shown", "challenges_only", "bottom", "seconds", "sound"]
            .map(|key| game.native_setting(m::ID, key))
    });
    match button {
        0 => c.shown = !c.shown,
        1 => c.challenges_only = !c.challenges_only,
        2 => c.bottom = !c.bottom,
        3 => {
            c.seconds = match c.seconds {
                3 => 5,
                5 => 8,
                _ => 3,
            }
        }
        _ => c.sound = !c.sound,
    }
    for (key, value) in [
        ("shown", c.shown.to_string()),
        ("challenges_only", c.challenges_only.to_string()),
        ("bottom", c.bottom.to_string()),
        ("seconds", c.seconds.to_string()),
        ("sound", c.sound.to_string()),
    ] {
        game.native_set_setting(m::ID, key, &value);
    }
    m::set_config(c);
}
