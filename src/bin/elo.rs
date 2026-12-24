use std::{collections::HashMap, env, process};

use bot::allocators::list_stack_allocator::ListStackAllocator;
use bot::bot::alfa_beta::AlfaBetaBot;
use bot::bot::bot::IBot;
use bot::bot::mc_bot::McBot;
use bot::bot::min_max::MinMaxBot;
use bot::bot::random_bot::RandomBot;
use bot::move_order::mvv_lva::MvvLva;
use bot::move_order::mvv_lva_killers::MvvLvaKillers;
use bot::move_order::no_order::NoOrder;
use eval::random_evaluation::monte_carlo::MonteCarloEvaluator;
use eval::static_evaluation::static_evaluation::StaticEvaluator;
use referee::elo_evaluator::elo_evaluator::EloEvaluator;

const KNOWN_FLAGS: [&str; 5] = ["bot", "eval", "itr", "order", "depth"];

macro_rules! with_eval {
    ($factory:expr, |$eval:ident| $body:expr) => {
        match $factory.get("eval") {
            "static" => {
                let $eval = StaticEvaluator;
                $body
            }
            "monte_carlo" => {
                let $eval = MonteCarloEvaluator::new($factory.get_usize("itr"));
                $body
            }
            other => BotFactory::fail(&format!("unknown eval '{other}'")),
        }
    };
}

macro_rules! with_move_order {
    ($factory:expr, |$order:ident| $body:expr) => {
        match $factory.get("order") {
            "none" => {
                let $order = NoOrder::new();
                $body
            }
            "mvv_lva" => {
                let $order = MvvLva::new();
                $body
            }
            "mvv_lva_killers" => {
                let $order = MvvLvaKillers::new();
                $body
            }
            other => BotFactory::fail(&format!("unknown order '{other}'")),
        }
    };
}

struct BotFactory {
    flags: HashMap<String, String>,
}

impl BotFactory {
    fn from_args<I: Iterator<Item = String>>(mut args: I) -> Self {
        let mut flags = HashMap::new();

        while let Some(arg) = args.next() {
            let Some(key) = arg.strip_prefix("--") else {
                Self::fail(&format!("expected --flag, got '{arg}'"))
            };

            if !KNOWN_FLAGS.contains(&key) {
                Self::fail(&format!("unknown flag --{key}"));
            }

            let Some(value) = args.next() else {
                Self::fail(&format!("missing value for --{key}"))
            };

            flags.insert(key.to_string(), value);
        }

        Self { flags }
    }

    fn fail(msg: &str) -> ! {
        eprintln!("error: {msg}");
        process::exit(1)
    }

    fn get(&self, key: &str) -> &str {
        match self.flags.get(key) {
            Some(value) => value,
            None => Self::fail(&format!("missing --{key}")),
        }
    }

    fn get_usize(&self, key: &str) -> usize {
        match self.get(key).parse() {
            Ok(value) => value,
            Err(_) => Self::fail(&format!("--{key} must be a number")),
        }
    }

    fn evaluate(bot: impl IBot) -> u32 {
        EloEvaluator::new(bot).evaluate()
    }

    fn estimate_elo(&self) -> u32 {
        match self.get("bot") {
            "random" => Self::evaluate(RandomBot::new()),
            "mc" => with_eval!(self, |eval| with_move_order!(self, |order| {
                Self::evaluate(McBot::new(eval, ListStackAllocator::new(), order))
            })),
            "min_max" => with_eval!(self, |eval| with_move_order!(self, |order| {
                let depth = self.get_usize("depth");
                Self::evaluate(MinMaxBot::new(eval, ListStackAllocator::new(), order, depth))
            })),
            "alfa_beta" => with_eval!(self, |eval| with_move_order!(self, |order| {
                let depth = self.get_usize("depth");
                Self::evaluate(AlfaBetaBot::new(eval, ListStackAllocator::new(), order, depth))
            })),
            other => Self::fail(&format!("unknown bot '{other}'")),
        }
    }
}

fn main() {
    let factory = BotFactory::from_args(env::args().skip(1));
    println!("estimated elo: {}", factory.estimate_elo());
}
