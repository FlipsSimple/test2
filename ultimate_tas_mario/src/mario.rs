use smashline::*;
use smash::lua2cpp::*;
use crate::tas_ai::*;

unsafe fn mario_frame(fighter: &mut L2CFighterCommon) {
    if fighter.global_table[STATUS_KIND].get_i32() == FIGHTER_STATUS_KIND_DEAD {
        return;
    }

    let entry_id =
        WorkModule::get_int(fighter.module_accessor, *FIGHTER_INSTANCE_WORK_ID_INT_ENTRY_ID);

    if !is_cpu(entry_id) {
        return;
    }

    if !sv_information::is_training_mode() {
        return;
    }

    // Get stage ID
    let stage_id = StageModule::get_stage_id() as u32;

    run_adaptive_tas(fighter, stage_id);
}

pub fn install() {
    Agent::new("mario")
        .on_line(Main, mario_frame)
        .install();
}

unsafe fn is_cpu(entry_id: i32) -> bool {
    let accessor = sv_battle_object::module_accessor(entry_id as u32);
    WorkModule::is_flag(accessor, *FIGHTER_INSTANCE_WORK_ID_FLAG_CPU)
}

pub unsafe fn is_hdr() -> bool {
    let hdr_flag = 0x1FF; // HDR-only flag
    WorkModule::is_flag_global(hdr_flag)
}
