import itertools
import json
import os
import re
import subprocess
import sys
from datetime import datetime
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
RESULTS_DIR = ROOT / "results"

RANDOM_BOT, MC_BOT, MIN_MAX_BOT, ALFA_BETA_BOT = "random", "mc", "min_max", "alfa_beta"
# BOTS = [RANDOM_BOT, MC_BOT, MIN_MAX_BOT, ALFA_BETA_BOT]

# EVALS = [
#     {"eval": "static"},
#     # {"eval": "monte_carlo", "itr": 100}, # TODO
# ]

# MOVE_ORDERS = ["none", "mvv_lva", "mvv_lva_killers"]
# DEPTHS = [1, 2, 3, 4]
DEPTHS = [1, 2, 3, 4, 5]

def bot_configs():
    # yield {"bot": RANDOM_BOT}

    # for ev, order in itertools.product(EVALS, MOVE_ORDERS):
    #     yield {"bot": MC_BOT, **ev, "order": order}

    # for bot, ev, order, depth in itertools.product([MIN_MAX_BOT, ALFA_BETA_BOT], EVALS, MOVE_ORDERS, DEPTHS):
    #     yield {"bot": bot, **ev, "order": order, "depth": depth}

    for depth in DEPTHS:
        yield {"bot": ALFA_BETA_BOT, "eval": "static", "order": "mvv_lva", "depth": depth}

    yield {"bot": MIN_MAX_BOT, "eval": "static", "order": "none", "depth": 3}
    yield {"bot": RANDOM_BOT}


def to_args(config):
    args = []
    for key, value in config.items():
        args += [f"--{key}", str(value)]
    return args


def compute_elo(config, log):
    cmd = ["cargo", "run", "--release", "--bin", "elo", "--", *to_args(config)]
    # Dotyczy tylko buildu --release ze skryptu; zwykłe buildy zachowują ostrzeżenia.
    env = {**os.environ, "RUSTFLAGS": "-Awarnings"}
    process = subprocess.Popen(
        cmd, cwd=ROOT, env=env, text=True, stdout=subprocess.PIPE, stderr=subprocess.STDOUT
    )

    lines = []
    for line in process.stdout:
        print(line, end="", flush=True)
        log.write(line)
        log.flush()
        lines.append(line)

    output = "".join(lines)
    if process.wait() != 0:
        raise RuntimeError(f"exit code {process.returncode}")

    match = re.search(r"estimated elo: (\d+)", output)
    if match is None:
        raise RuntimeError("no elo in output")
    return int(match.group(1))


def load_existing_results():
    """Load all previously computed ELO results."""
    computed = set()
    for path in sorted(RESULTS_DIR.glob("elo_*.jsonl"), reverse=True):
        try:
            with open(path) as f:
                for line in f:
                    if line.strip():
                        data = json.loads(line)
                        config_dict = {k: v for k, v in data.items() if k != "elo"}
                        computed.add(json.dumps(config_dict, sort_keys=True))
        except Exception as e:
            print(f"warning: could not read {path}: {e}")
    return computed


def configs_equal(config1_json, config2):
    """Check if a config (as JSON string) equals config2 (as dict)."""
    return config1_json == json.dumps(config2, sort_keys=True)


if __name__ == "__main__":
    RESULTS_DIR.mkdir(exist_ok=True)

    computed_configs = load_existing_results()
    stamp = datetime.now().strftime("%Y%m%d_%H%M%S")
    log_path = RESULTS_DIR / f"elo_{stamp}.log"
    results_path = RESULTS_DIR / f"elo_{stamp}.jsonl"
    print(f"log: {log_path}\nresults: {results_path}")
    print(f"Found {len(computed_configs)} previously computed configs\n")

    results = []
    with open(log_path, "w") as log, open(results_path, "w") as results_file:
        configs = list(bot_configs())
        if "--reverse" in sys.argv:
            configs.reverse()

        for config in configs:
            config_json = json.dumps(config, sort_keys=True)

            if config_json in computed_configs:
                print(f"skipping {config}")
                log.write(f"skipping {config}\n")
                continue

            log.write(f"\n=== {config}\n")
            try:
                elo = compute_elo(config, log)
            except RuntimeError as e:
                message = f"error in config {config}: {e}"
                print(message)
                log.write(message + "\n")
                log.flush()
                continue

            print(f"{config} -> {elo}")
            results.append((elo, config))
            results_file.write(json.dumps({**config, "elo": elo}) + "\n")
            results_file.flush()

    print(f"\nComputed {len(results)} new configs")
    print(results)