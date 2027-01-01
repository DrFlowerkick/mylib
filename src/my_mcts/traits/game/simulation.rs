//! Helper trait to simulation a game locally. This may be used for optimization.
//!
//! Usage
//!
//! 1.) Implement the requirement trait functions for your game.
//! 2.) Set the number of players and prepare for each the bot_loop_fn (see MCTSGameExecution)
//! 3.) Run simulation_setup() with the number of players you want to play.
//! 4.) Run for every player execute_bot_loop() (see MCTSGameExecution) and collect their handles.
//! 5.) Run game_loop_simulation() and wait for outcome.
//! 6.) After receiving outcome join all handles of player bot loops.

// ToDo: look out for some logging, which allows you to decide, where message should land: console or log

use super::MCTSGameExecution;
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

pub type SetupData<S, I, O> = (
    S,
    Vec<(mpsc::Sender<I>, mpsc::Receiver<I>)>,
    Vec<(mpsc::Sender<O>, mpsc::Receiver<O>)>,
);

pub trait MCTSGameSimulation: MCTSGameExecution {
    fn simulation_setup(num_players: usize) -> SetupData<Self::State, Self::Input, Self::Move>;
    fn derive_input_for_current_player(state: &Self::State) -> Self::Input;
    fn disqualify_current_player(state: &mut Self::State);
    fn get_health_of_previous_player(state: &Self::State) -> bool;
    fn game_loop_simulation(
        mut state: Self::State,
        input_senders: Vec<mpsc::Sender<Self::Input>>,
        output_receivers: Vec<mpsc::Receiver<Self::Move>>,
        timeout_first_round: Duration,
        timeout_consecutive_rounds: Duration,
    ) -> Self::Outcome {
        assert!(input_senders.len() > 1);
        assert_eq!(input_senders.len(), output_receivers.len());
        thread::spawn(move || {
            let mut turn_counter = 0;
            let mut player_index = 0;
            let mut active_players = vec![true; input_senders.len()];
            loop {
                let input = Self::derive_input_for_current_player(&state);
                if input_senders[player_index].send(input).is_ok() {
                    let timeout = if turn_counter == 0 {
                        timeout_first_round
                    } else {
                        timeout_consecutive_rounds
                    };
                    match output_receivers[player_index].recv_timeout(timeout) {
                        Ok(mv) => {
                            // ToDo: add some logging for executed move and possible defeat
                            state = Self::apply_move(&state, &mv);
                            // After applying move to state, the player who executed the move
                            // is now previous player. We check his health and remove hos index,
                            // if his move resulted in his defeat.
                            active_players[player_index] =
                                Self::get_health_of_previous_player(&state);
                        }
                        Err(mpsc::RecvTimeoutError::Timeout) => {
                            // ToDo: add some logging for timeout
                            Self::disqualify_current_player(&mut state);
                            active_players[player_index] = false;
                        }
                        Err(mpsc::RecvTimeoutError::Disconnected) => {
                            // ToDo: add some logging for disconnection
                            Self::disqualify_current_player(&mut state);
                            active_players[player_index] = false;
                        }
                    }
                } else {
                    // ToDo: add some logging for disconnection
                    Self::disqualify_current_player(&mut state);
                    active_players[player_index] = false;
                }

                if let Some(out) = Self::evaluate(&state) {
                    return out;
                }

                if active_players.iter().all(|ap| !ap) {
                    panic!("all players are out, but outcome did not return final outcome")
                }
                let mut next_index = player_index;
                loop {
                    if next_index == input_senders.len() - 1 {
                        next_index = 0;
                        turn_counter += 1;
                    } else {
                        next_index += 1;
                    }
                    if active_players[next_index] {
                        player_index = next_index;
                        break;
                    }
                    if next_index == player_index {
                        panic!(
                            "only player {} left, but state did not return final outcome",
                            player_index
                        );
                    }
                }
            }
        })
        .join()
        .unwrap_or_else(|panic| std::panic::resume_unwind(panic))
    }
}
