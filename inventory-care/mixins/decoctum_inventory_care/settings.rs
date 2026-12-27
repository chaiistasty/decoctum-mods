// SPDX-License-Identifier: MIT
fn inventory_care_settings(game: &mut crate::game::Game<'_>, mod_id: &str, buttons: &mut Vec<String>) {
    use crate::game::decoctum_inventory_care as m;
    if mod_id != m::ID { return; }
    let config = m::config(|| (game.native_setting(m::ID, "shown"), game.native_setting(m::ID, "threshold")));
    buttons.push(game.translate("decoctum.inventory_care.shown", "Warnings: %1$s").replace("%1$s", if config.shown { "ON" } else { "OFF" }));
    buttons.push(game.translate("decoctum.inventory_care.threshold", "Warn below: %1$s%").replace("%1$s", &config.threshold.to_string()));
}
