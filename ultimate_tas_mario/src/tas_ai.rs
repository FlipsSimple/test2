use smash::{
    lua2cpp::*,
    app::*,
    lib::lua_const::*,
};
use crate::mario::*;

/// Run adaptive TAS with per-stage optimization
pub unsafe fn run_adaptive_tas(fighter: &mut L2CFighterCommon, stage_id: u32) {
    let module = fighter.module_accessor;
    let hdr = is_hdr();

    ControlModule::clear_command(module, true);

    // --- Opponent info ---
    let opp_entry = sv_battle_object::module_accessor(
        WorkModule::get_int(module, *FIGHTER_INSTANCE_WORK_ID_INT_OPPONENT) as u32
    );
    let opp_pos = PostureModule::pos_x(opp_entry);
    let opp_percent = StatusModule::damage(opp_entry);
    let opp_grounded = GroundModule::is_touch_ground(opp_entry);

    let my_pos = PostureModule::pos_x(module);
    let distance = (opp_pos - my_pos).abs();

    // --- Stage boundaries ---
    let (stage_left, stage_right) = stage_boundaries(stage_id);

    // --- Approach & dash ---
    if distance > 3.0 {
        let stick_x = if opp_pos > my_pos {1.0} else {-1.0};
        ControlModule::set_stick(module, stick_x, 0.0);
    }

    // --- Adaptive hit prediction ---
    if !opp_grounded && distance <= 3.0 {
        let predicted_landing = predict_opponent_landing(opp_entry);
        let stick_x = if predicted_landing > my_pos {0.2} else {-0.2};
        ControlModule::set_stick(module, stick_x, 1.0);

        if opp_percent < 40.0 {
            up_air_followup(module, hdr);
        } else if opp_percent < 100.0 {
            f_air_chain(module, hdr);
        } else {
            nair_edgeguard_setup(module, hdr, my_pos, stage_left, stage_right);
        }
    }

    // --- Ground punish ---
    if opp_grounded && distance <= 3.0 {
        jab_chain(module, hdr);
    }

    // --- Edgeguard / recovery with stage awareness ---
    edgeguard_and_recover(module, my_pos, stage_left, stage_right, hdr);
}

/// Stage-specific boundaries (simplified)
unsafe fn stage_boundaries(stage_id: u32) -> (f32, f32) {
    match stage_id {
        0 => (-9.5, 9.5), // Battlefield
        1 => (-10.0, 10.0), // Final Destination
        2 => (-12.0, 12.0), // Smashville
        _ => (-9.0, 9.0),   // default
    }
}

/// Predict opponent landing position (simplified linear prediction)
unsafe fn predict_opponent_landing(opp_entry: *mut L2CFighterCommon) -> f32 {
    let pos = PostureModule::pos_x(opp_entry);
    let vel = PostureModule::lr(opp_entry); // approximate horizontal velocity
    pos + vel * 2.0 // predicts 2 frames ahead
}

/// Frame-perfect jab chain
unsafe fn jab_chain(module: *mut L2CFighterCommon, hdr: bool) {
    ControlModule::set_button(module, *CONTROL_PAD_BUTTON_ATTACK);
}

/// Up-air follow-up
unsafe fn up_air_followup(module: *mut L2CFighterCommon, hdr: bool) {
    ControlModule::set_button(module, *CONTROL_PAD_BUTTON_JUMP);
    if hdr {
        ControlModule::set_stick(module, 0.2, 1.0);
    } else {
        ControlModule::set_stick(module, 0.0, 1.0);
    }
    ControlModule::set_button(module, *CONTROL_PAD_BUTTON_ATTACK);
}

/// F-air combo chain
unsafe fn f_air_chain(module: *mut L2CFighterCommon, hdr: bool) {
    ControlModule::set_stick(module, 0.0, 1.0);
    ControlModule::set_button(module, *CONTROL_PAD_BUTTON_ATTACK);
}

/// Neutral-air / edgeguard setup
unsafe fn nair_edgeguard_setup(module: *mut L2CFighterCommon, hdr: bool, my_pos: f32, stage_left: f32, stage_right: f32) {
    ControlModule::set_stick(module, 0.0, 1.0);
    ControlModule::set_button(module, *CONTROL_PAD_BUTTON_ATTACK);

    if my_pos < stage_left + 1.0 || my_pos > stage_right - 1.0 {
        ControlModule::set_stick(module, if my_pos < 0.0 {1.0} else {-1.0}, 1.0);
        ControlModule::set_button(module, *CONTROL_PAD_BUTTON_JUMP);
    }
}

/// Edgeguard and recovery logic
unsafe fn edgeguard_and_recover(module: *mut L2CFighterCommon, my_pos: f32, stage_left: f32, stage_right: f32, hdr: bool) {
    if my_pos < stage_left + 1.0 || my_pos > stage_right - 1.0 {
        ControlModule::set_stick(module, if my_pos < 0.0 {1.0} else {-1.0}, 1.0);
        ControlModule::set_button(module, *CONTROL_PAD_BUTTON_JUMP);
    }
}
