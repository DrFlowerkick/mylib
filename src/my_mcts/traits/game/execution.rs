//! Helper trait to execute a mcts bot in codingame environment.
//!
//! Usage
//!
//! 1.) Implement the requirement trait functions for your game.
//! 2.) Prepare bot_loop_fn (see below) for your bot.
//! 3.) Create tx,rx for input and output (move) each.
//! 4.) Run game_loop_codingame() .

use super::MCTSGame;
use std::sync::mpsc;
use std::thread;

pub trait MCTSGameExecution: MCTSGame {
    type Input: Send + Sync + 'static; // input provided for bot from codingame

    fn parse_codingame_input() -> Self::Input;
    fn send_move_to_codingame(mv: Self::Move);
    fn execute_bot_loop(
        input_receiver: mpsc::Receiver<Self::Input>,
        output_sender: mpsc::Sender<Self::Move>,
        bot_loop_fn: impl Fn(mpsc::Receiver<Self::Input>, mpsc::Sender<Self::Move>) + Send + 'static,
    ) -> thread::JoinHandle<()> {
        thread::spawn(move || {
            bot_loop_fn(input_receiver, output_sender);
        })
    }
    fn game_loop_codingame(
        input_sender: mpsc::Sender<Self::Input>,
        input_receiver: mpsc::Receiver<Self::Input>,
        output_sender: mpsc::Sender<Self::Move>,
        output_receiver: mpsc::Receiver<Self::Move>,
        bot_loop_fn: impl Fn(mpsc::Receiver<Self::Input>, mpsc::Sender<Self::Move>) + Send + 'static,
    ) {
        // receive selected move from mcts bot and send it to codingame
        thread::spawn(move || {
            loop {
                let Ok(mv) = output_receiver.recv() else {
                    break;
                };
                Self::send_move_to_codingame(mv);
            }
        });
        // receive input from codingame and send it to mcts bot
        thread::spawn(move || {
            loop {
                let input = Self::parse_codingame_input();
                if input_sender.send(input).is_err() {
                    break;
                }
            }
        });
        // execute mcts bot
        // this is a separate fn, because it is although used in simulation, see MCTSGameSimulation
        Self::execute_bot_loop(input_receiver, output_sender, bot_loop_fn)
            .join()
            .unwrap_or_else(|panic| std::panic::resume_unwind(panic));
    }
}
