#![no_std]

use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use forge::log::prelude::*;

const STATUS: u32 = 0x1428;
const HP: u32 = 0x17b0;
const ACTION_GROUP: u32 = 0x73e0;
const DEATH_ACTION: u8 = 11;
const ACTION_TIMER: u32 = 444;
const CORPSE_TIMER: u32 = 23748;
const CORPSE_PHASE: u32 = 1360;
const REJECT_HITS: u32 = 1452;
const ENEMY_MANAGER: u32 = 0x1851fe0;
const ENEMY_SLOTS: usize = 10;
static BASE: AtomicU32 = AtomicU32::new(0);
static WAVE_LOOKUPS: AtomicU32 = AtomicU32::new(0);
static LIVE: [AtomicU32; ENEMY_SLOTS] = [const { AtomicU32::new(0) }; ENEMY_SLOTS];
static RETIRING: [AtomicU32; ENEMY_SLOTS] = [const { AtomicU32::new(0) }; ENEMY_SLOTS];

unsafe fn read<T: Copy>(address: u32) -> T {
    unsafe { core::ptr::read_volatile(address as *const T) }
}

unsafe fn write<T>(address: u32, value: T) {
    unsafe { core::ptr::write_volatile(address as *mut T, value) }
}

fn slain_status(enemy: u32) -> Option<u32> {
    // The transient death-kind byte is cleared after the fall.
    if unsafe { read::<u8>(enemy + ACTION_GROUP) } != DEATH_ACTION
        || unsafe { read::<u32>(enemy + HP) } != 0
    {
        return None;
    }
    Some(unsafe { read::<u32>(enemy + STATUS) })
}

fn retiring(enemy: u32) -> bool {
    RETIRING.iter().any(|slot| slot.load(Relaxed) == enemy)
}

fn monster_class(enemy: u32) -> u8 {
    // The packed species ID marks small monster species with bit 0x1000.
    if unsafe { read::<u16>(enemy + 46576) } & 0x1000 != 0 { 2 } else { 1 }
}

#[forge::hook(offset = 0x3a08e8)]
fn update_quest_wave(quest: u32) {
    if unsafe { read::<u32>(quest + 164) != 0 && read::<u32>(quest + 172) != 0 }
    {
        // The scheduler first counts its five assigned boss IDs. Later
        // lookups manage resource ownership and must still find corpses.
        let lookups = (0..5)
            .filter(|slot| unsafe { read::<i32>(quest + 4820 + 16 * slot) } != -1)
            .count() as u32;
        WAVE_LOOKUPS.store(lookups, Relaxed);
    }
    original!(quest);
    WAVE_LOOKUPS.store(0, Relaxed);
}

#[forge::hook(offset = 0x5e438)]
fn lookup_enemy(manager: u32, id: u32, actor_out: *mut u32, record_out: *mut u32) -> u32 {
    let pending = WAVE_LOOKUPS.load(Relaxed);
    if pending != 0 && actor_out.is_null() && record_out.is_null() {
        WAVE_LOOKUPS.store(pending - 1, Relaxed);
        let mut actor = 0;
        let found = original!(manager, id, &mut actor, record_out);
        if found == 1 && actor != 0 && slain_status(actor).is_some() {
            return 0;
        }
        return found;
    }
    original!(manager, id, actor_out, record_out)
}

#[unsafe(no_mangle)]
pub extern "C" fn forge_onUpdate(_dt: f32) {
    let base = BASE.load(Relaxed);
    if base == 0 {
        return;
    }
    unsafe {
        let manager = read::<u32>(base + ENEMY_MANAGER);
        let mut enemies = [0; ENEMY_SLOTS];
        let mut spawned_classes = 0;
        for (index, enemy) in enemies.iter_mut().enumerate() {
            if manager != 0 {
                *enemy = read::<u32>(manager + 28 + index as u32 * 4);
            }
            let previous = LIVE[index].load(Relaxed);
            let live = if *enemy != 0 && read::<u32>(*enemy + HP) > 0
                && (previous == *enemy
                    || (read::<u8>(*enemy + 46585) != 0 && read::<u8>(*enemy + 30290) == 1
                        && read::<u8>(read::<u32>(*enemy + STATUS) + 416) == 1))
            {
                *enemy
            } else {
                0
            };
            LIVE[index].store(live, Relaxed);
            if live != 0 && live != previous {
                spawned_classes |= monster_class(live);
            }
            if RETIRING[index].load(Relaxed) != *enemy || live != 0 {
                RETIRING[index].store(0, Relaxed);
            }
        }
        if spawned_classes != 0 {
            for (index, enemy) in enemies.into_iter().enumerate() {
                if enemy != 0 && slain_status(enemy).is_some()
                    && spawned_classes & monster_class(enemy) != 0
                    && RETIRING[index].load(Relaxed) == 0
                {
                    RETIRING[index].store(enemy, Relaxed);
                    info!("[monster-corpses] same-class spawn; clear corpse slot {}", index);
                }
            }
        }
    }
}

#[forge::hook(offset = 0x72128)]
fn count_down(enemy: u32, timer: u32) -> u32 {
    if let Some(status) = slain_status(enemy) {
        // The death animation's first hold and the persistent erase counter.
        if timer == status + CORPSE_TIMER
            || (timer == status + ACTION_TIMER
                && unsafe { read::<u8>(status + CORPSE_PHASE) } == 1)
        {
            if !retiring(enemy) {
                return 0;
            }
            unsafe { write(timer, 0f32) };
        }
    }
    original!(enemy, timer)
}

#[forge::hook(offset = 0xa0f30)]
fn corpse_phase_finished(enemy: u32, node: u32, animation: u32) -> u32 {
    let finished = original!(enemy, node, animation);
    // Exhausting the carve pool can also end the first corpse phase.
    if let Some(status) = slain_status(enemy) {
        if unsafe { read::<u8>(status + CORPSE_PHASE) } == 1 && !retiring(enemy) {
            return 0;
        }
    }
    finished
}

#[forge::hook(offset = 0x7e11c)]
fn suppress_hurt_shapes(enemy: u32) -> u32 {
    if slain_status(enemy).is_some() {
        return 0;
    }
    original!(enemy)
}

#[forge::hook(offset = 0x81a14)]
fn can_receive_hit(enemy: u32, attack: u32) -> u32 {
    let Some(status) = slain_status(enemy) else {
        return original!(enemy, attack);
    };
    let lock = status + REJECT_HITS;
    let saved = unsafe { read::<u8>(lock) };
    unsafe { write(lock, 0u8) };
    let result = original!(enemy, attack);
    unsafe { write(lock, saved) };
    result
}

#[forge::entry]
fn main() {
    let base = forge::mem::text_addr();
    for (offset, instruction) in [
        (0x72128, 0xe92d4010u32),
        (0xa0f30, 0xe92d48f0),
        (0x7e11c, 0xe92d4830),
        (0x81a14, 0xe92d48f0),
        (0x3a08e8, 0xe92d4ff0),
        (0x5e438, 0xe92d4830),
    ] {
        if unsafe { read::<u32>(base + offset) } != instruction {
            error!("[monster-corpses] incompatible instruction at +{:x}", offset);
            return;
        }
    }
    forge::install_hook!(base, count_down);
    forge::install_hook!(base, corpse_phase_finished);
    forge::install_hook!(base, suppress_hurt_shapes);
    forge::install_hook!(base, can_receive_hit);
    forge::install_hook!(base, update_quest_wave);
    forge::install_hook!(base, lookup_enemy);
    BASE.store(base, Relaxed);
    info!("[monster-corpses] v0.3.0 loaded");
}
