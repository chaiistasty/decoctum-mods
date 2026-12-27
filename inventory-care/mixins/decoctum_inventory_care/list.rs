// SPDX-License-Identifier: MIT
fn inventory_care_list(mods: &mut Vec<crate::game::native_hooks::NativeMod>) {
    use crate::game::decoctum_inventory_care as m;
    mods.push(crate::game::native_hooks::NativeMod { id: m::ID.into(), title: format!("{} {}", m::NAME, m::VERSION), description: m::DESCRIPTION.into(), keys: Vec::new() });
}
