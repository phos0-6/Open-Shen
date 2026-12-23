//! The challenge a battlefield shows its players: the clock and the panel at the screen's left.
//!
//! Shown only. A challenge of world-group's would finish the dungeon's pass condition with the
//! first boss.

use open_shen_ecs::prelude::*;
use open_shen_proto::game::{
    ChallengeDataNotify, ChallengeFinishType, DungeonChallengeBeginNotify,
    DungeonChallengeFinishNotify,
};
use open_shen_types::{GroupId, Uid};

/// The Abyss's row for one boss against the clock; the mode's captured fights name none.
const CHALLENGE_ID: u32 = 197;

const CHALLENGE_INDEX: u32 = 1;

/// The row's condition params: its kills, then its time.
const KILLS_PARAM: u32 = 1;
const TIME_PARAM: u32 = 2;

/// A battlefield's challenge from its start to its time limit, in scene seconds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Shown {
    pub(super) start_s: u32,
    pub(super) limit_s: u32,
}

/// Names its players, as the client may show the panel only to those it lists.
pub(super) fn begin(world: &mut World, uids: &[Uid], group_id: GroupId, shown: Shown) {
    let begin = DungeonChallengeBeginNotify {
        challenge_id: CHALLENGE_ID,
        challenge_index: CHALLENGE_INDEX,
        group_id: group_id.0,
        param_list: vec![1, shown.limit_s],
        uid_list: uids.iter().map(|uid| uid.0).collect(),
        ..DungeonChallengeBeginNotify::default()
    };
    send(world, Recipient::Players(uids.to_vec()), begin);

    let deadline_s = shown.start_s.saturating_add(shown.limit_s);
    send_param(world, uids, TIME_PARAM, deadline_s);
    send_param(world, uids, KILLS_PARAM, 0);
}

pub(super) fn finish(world: &mut World, uids: &[Uid], is_success: bool, time_cost_s: u32) {
    if is_success {
        send_param(world, uids, KILLS_PARAM, 1);
    }

    let finish = DungeonChallengeFinishNotify {
        challenge_index: CHALLENGE_INDEX,
        is_success,
        finish_type: if is_success {
            ChallengeFinishType::SUCC
        } else {
            ChallengeFinishType::FAIL
        },
        time_cost: time_cost_s,
        ..DungeonChallengeFinishNotify::default()
    };
    send(world, Recipient::Players(uids.to_vec()), finish);
}

fn send_param(world: &mut World, uids: &[Uid], param_index: u32, value: u32) {
    let data = ChallengeDataNotify {
        challenge_index: CHALLENGE_INDEX,
        param_index,
        value,
        ..ChallengeDataNotify::default()
    };
    send(world, Recipient::Players(uids.to_vec()), data);
}
