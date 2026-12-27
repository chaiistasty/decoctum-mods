// SPDX-License-Identifier: MIT
fn inventory_care_click(game: &mut crate::game::Game<'_>, mod_id: &str, button: usize) {
    use crate::game::decoctum_inventory_care as m;
    if mod_id != m::ID || button > 1 { return; }
    let mut config = m::config(|| (game.native_setting(m::ID, "shown"), game.native_setting(m::ID, "threshold")));
    if button == 0 { config.shown = !config.shown; } else { config.threshold = config.next_threshold(); }
    game.native_set_setting(m::ID, "shown", if config.shown { "true" } else { "false" });
    game.native_set_setting(m::ID, "threshold", &config.threshold.to_string());
    m::set_config(config);
}
