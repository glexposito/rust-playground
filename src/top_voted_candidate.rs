use std::collections::HashMap;

pub struct TopVotedCandidate {
    times: Vec<i32>,
    election: HashMap<i32, i32>,
}

#[allow(dead_code)]
impl TopVotedCandidate {
    pub fn new(persons: Vec<i32>, times: Vec<i32>) -> Self {
        let mut election: HashMap<i32, i32> = HashMap::new();
        let mut votes = HashMap::new();

        let mut leader = persons[0];
        let mut leader_votes = 1;

        election.insert(times[0], leader);
        votes.insert(leader, leader_votes);

        for (i, value) in persons.iter().enumerate().skip(1) {
            let voted_candidate = value;
            let votes = votes.entry(*voted_candidate).or_insert(0);
            *votes += 1;

            if *votes >= leader_votes {
                leader = *voted_candidate;
                leader_votes = *votes;
            }

            election.insert(times[i], leader);
        }

        Self {
            times: times,
            election: election,
        }
    }

    pub fn q(&self, t: i32) -> i32 {
        let index = self.binary_search_index(t);
        *self.election.get(&self.times[index]).unwrap()
    }

    fn binary_search_index(&self, t: i32) -> usize {
        let mut low = 0;
        let mut high = self.times.len() - 1;

        while low <= high {
            let mid = (low + high) / 2;
            if self.times[mid] == t {
                return mid;
            }

            if t > self.times[mid] {
                low = mid + 1;
            } else {
                high = mid - 1;
            }
        }

        low.min(high)
    }
}
