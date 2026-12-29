use std::time::{Duration, Instant};

pub(crate) struct MoveLimiter {
    start_time: Instant, 
    time_limit: Option<Duration>,
    visited_nodes: u64,
    stopped: bool, 
}

impl MoveLimiter {
    pub(crate) fn new(time_limit: Option<Duration>) -> MoveLimiter {
        Self { 
            start_time: Instant::now(),
            time_limit: time_limit,
            visited_nodes: 0,
            stopped: false
        }
    }

    pub(crate) fn set_time_limit(&mut self, new_time_limit: Option<Duration>) {
        self.time_limit = new_time_limit;
    }

    pub(crate) fn restart(&mut self) {
        self.start_time = Instant::now();
        self.visited_nodes = 0;
        self.stopped = false;
    }

    pub(crate) fn is_stopped(&self) -> bool {
        self.stopped
    }

    pub(crate) fn get_visited_nodes_no(&self) -> u64 {
        self.visited_nodes
    }

}