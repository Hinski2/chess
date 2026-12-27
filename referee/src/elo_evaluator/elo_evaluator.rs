use super::stockfish_handler::StockfishHandler;
use bot::bot::bot::IBot;
use engine::game::game::{Game, GameEnum};
use std::{matches, println};

enum GameResult {Win, Draw, Loss} // from our bot perspective
const STOCKFISH_MIN_ELO: f64 = 1320.0; 
const STOCKFISH_MAX_ELO: f64 = 3190.0;

const BLOCKS: usize = 24;
const WARMUP_BLOCKS: usize = 4;
const GAMES_PER_BLOCK: usize = 10;
const OPENING_MOVES: usize = 4;

pub struct EloEvaluator<B: IBot> {
    bot: B,
    stockfish_handler: StockfishHandler,
    game: Game,
}

impl<B: IBot> EloEvaluator<B> {
    pub fn new(bot: B) -> Self {
        Self {
            bot,
            stockfish_handler: StockfishHandler::new().unwrap(),
            game: Game::new(),
        }
    } 

    pub fn evaluate(&mut self) -> u32 {
        let mut stockfish_elo = STOCKFISH_MIN_ELO;
        let mut estimates = Vec::new();
        self.stockfish_handler.set_elo(STOCKFISH_MIN_ELO as u32).unwrap();

        for block in 0..BLOCKS {
            let mut sum_score = 0.0;
            for _ in 0..GAMES_PER_BLOCK / 2 {
                let opening = Game::new_with_random_opening(OPENING_MOVES);
                for our_bot_is_white in [true, false] {
                    self.game = opening.clone();
                    sum_score += match self.play_a_game(our_bot_is_white) {
                        GameResult::Win => 1.0, 
                        GameResult::Loss => 0.0, 
                        GameResult::Draw => 0.5,
                    };
                }
            }

            let est = Self::estimate(stockfish_elo, sum_score / GAMES_PER_BLOCK as f64);
            if block >= WARMUP_BLOCKS {
                estimates.push(est);
            }

            stockfish_elo = est.clamp(STOCKFISH_MIN_ELO, STOCKFISH_MAX_ELO).round();
            self.stockfish_handler.set_elo(stockfish_elo as u32).unwrap();

            println!("block {block}, elo: {est}")
        }

        (estimates.iter().sum::<f64>() / estimates.len() as f64) as u32
    }

    fn estimate(stockfish_elo: f64, score: f64) -> f64 {
        let score = score.clamp(0.05, 0.95);
        stockfish_elo + 400.0 * (score / (1.0 - score)).log10()
    }

    fn play_a_game(&mut self, our_bot_is_white: bool) -> GameResult {
        let mut uci_moves = self.game.get_uci_moves();
        self.stockfish_handler.new_game().unwrap();

        let mut bot_turn = our_bot_is_white;

        while matches!(self.game.game_enum, GameEnum::InAction) {
            let piece_move = if bot_turn {
                self.bot.get_best_move(&self.game)
            } else {
                let uci = self.stockfish_handler.get_move(&uci_moves).unwrap();
                self.game.uci_to_piece_move(&uci)
            };

            uci_moves.push(self.game.piece_move_to_uci(&piece_move));
            self.game.do_move(&piece_move);
            self.game.try_update_game_enum();
            bot_turn = !bot_turn;
        }

        match (&self.game.game_enum, our_bot_is_white) {
            (GameEnum::WhiteWon, true) | (GameEnum::BlackWon, false) => GameResult::Win,
            (GameEnum::WhiteWon, false) | (GameEnum::BlackWon, true) => GameResult::Loss,
            (_, _) => GameResult::Draw,
        }
    }
}