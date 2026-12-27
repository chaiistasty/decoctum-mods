// SPDX-License-Identifier: MIT
fn inventory_care_hud(game: &mut crate::game::Game<'_>, batch: &mut horizon_client::hud::HudBatch, corners: &mut horizon_client::extras_hud::Corners) {
    use crate::game::decoctum_inventory_care as m;
    use horizon_client::extras::Corner;
    use horizon_world::{nbt::Tag, player_inventory::EquipmentSlot};
    if !game.native_on(m::ID) || game.native_player().is_none() || !game.native_corner_shown(Corner::TopRight) {
        return;
    }
    let config = m::config(|| (game.native_setting(m::ID, "shown"), game.native_setting(m::ID, "threshold")));
    if !config.shown { return; }
    let mut lines = Vec::new();
    for (slot, key, fallback) in [
        (EquipmentSlot::MainHand, "decoctum.inventory_care.mainhand", "Main hand"),
        (EquipmentSlot::OffHand, "decoctum.inventory_care.offhand", "Off hand"),
        (EquipmentSlot::Head, "decoctum.inventory_care.head", "Helmet"),
        (EquipmentSlot::Chest, "decoctum.inventory_care.chest", "Chestplate"),
        (EquipmentSlot::Legs, "decoctum.inventory_care.legs", "Leggings"),
        (EquipmentSlot::Feet, "decoctum.inventory_care.feet", "Boots"),
    ] {
        let Some(stack) = game.native_equipment(slot) else { continue; };
        if stack.data().is_some_and(|data| data.other("minecraft:unbreakable").is_some()) { continue; }
        let maximum = stack.data().and_then(|data| match data.other("minecraft:max_damage") {
            Some(Tag::Int(n)) => Some((*n).max(0) as u32), _ => None,
        }).unwrap_or_else(|| game.items().get(&stack.item).map_or(0, |item| item.max_damage));
        if let Some(left) = m::remaining(stack.damage, maximum, config.threshold) {
            let label = game.translate(key, fallback);
            lines.push(game.translate("decoctum.inventory_care.warning", "%1$s: %2$s durability left")
                .replace("%1$s", &label).replace("%2$s", &left.to_string()));
        }
    }
    if lines.is_empty() { return; }
    let width = lines.iter().map(|line| game.native_text_width(line)).fold(0.0, f32::max) + 8.0;
    let height = lines.len() as f32 * 10.0 + 6.0;
    let (x, y) = corners.place(Corner::TopRight, width, height);
    game.native_fill(batch, [x, y, width, height], 0xB0000000);
    for (i, line) in lines.iter().enumerate() {
        game.native_text(batch, line, [x + 4.0, y + 3.0 + i as f32 * 10.0], 0xFFCC77, true);
    }
}
