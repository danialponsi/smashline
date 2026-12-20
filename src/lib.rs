#![no_std]
#![feature(proc_macro_hygiene)]

#[panic_handler]
fn panic(_info: &core::panic::PanicInfo) -> ! {
    loop {}
}

use smash::app::{lua_bind::*, *};
use smash::lib::lua_const::*;

static mut WITCH_TIMER: [i32; 8] = [0; 8];
static mut WITCH_LEVEL: [u8; 8] = [0; 8];

#[skyline::hook(replace = smash::app::lua_bind::FighterManager::update)]
unsafe fn fighter_manager_update_hook(mgr: *mut smash::app::FighterManager) {
    original!()(mgr);

    let entry_count = FighterManager::entry_count(mgr);
    for i in 0..entry_count {
        let entry_id = FighterEntryID(i);
        let fighter_entry = FighterManager::get_fighter_entry(mgr, entry_id);
        if fighter_entry.is_null() {
            continue;
        }
        let boma = smash::app::sv_battle_object::module_accessor(
            FighterInformation::battle_object_id(
                FighterManager::get_fighter_information(mgr, entry_id)
            )
        );
        if boma.is_null() {
            continue;
        }

        let slot = i as usize;
        if slot >= 8 {
            continue;
        }

        let hitlag_frames = StopModule::get_hit_stop_real_frame(boma);
        let status = StatusModule::status_kind(boma);
        let was_hit = (status >= *FIGHTER_STATUS_KIND_DAMAGE
            && status <= *FIGHTER_STATUS_KIND_DAMAGE_FALL)
            || status == *FIGHTER_STATUS_KIND_CAPTURE_PULLED;

        if was_hit && hitlag_frames > 0.0 {
            if WITCH_TIMER[slot] < 58 {
                WITCH_TIMER[slot] = 60;
                if WITCH_LEVEL[slot] < 5 {
                    WITCH_LEVEL[slot] += 1;
                }
            }
        }

        if WITCH_TIMER[slot] > 0 {
            let slow_strength = WITCH_LEVEL[slot] * 4;
            SlowModule::set_whole(boma, slow_strength, 0);
            WITCH_TIMER[slot] -= 1;

            if WITCH_TIMER[slot] == 0 {
                WITCH_LEVEL[slot] = 0;
                SlowModule::clear_whole(boma);
            }
        }
    }
}

#[skyline::main(name = "every_attack_is_witch_time")]
pub fn main() {
    skyline::install_hook!(fighter_manager_update_hook);
}
