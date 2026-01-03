// https://www.hackerrank.com/interview/interview-preparation-kit/warmup/challenges
use std::collections::HashSet;

pub fn sock_merchant(ar: &[i32]) -> i32 {
    let mut unique_socks: HashSet<i32> = HashSet::new();
    let mut pairs: i32 = 0;

    for &sock in ar.iter() {
        if !unique_socks.insert(sock) {
            pairs += 1;
            unique_socks.remove(&sock);
        }
    }

    pairs
}

pub fn counting_valleys(path: &str) -> i32 {
    let mut level: i32 = 0;
    let mut valleys: i32 = 0;

    for step in path.chars() {
        if step == 'U' {
            level += 1;

            if level == 0 {
                valleys += 1;
            }
        } else {
            level -= 1;
        }
    }

    valleys
}

pub fn jumping_on_clouds(c: &[i32]) -> i32 {
    let mut i: usize = 0;
    let mut jumps: i32 = 0;

    while i < c.len() - 1 {
        i += 1;

        if i + 1 < c.len() && c[i + 1] == 0 {
            i += 1;
        }

        jumps += 1;
    }

    jumps
}
