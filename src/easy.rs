use std::cmp::{max, min};
use std::collections::HashMap;

// https://leetcode.com/problems/two-sum/
pub fn two_sum(nums: Vec<i32>, target: i32) -> Vec<i32> {
    let mut map: HashMap<i32, i32> = HashMap::new();

    for (i, num) in nums.iter().enumerate() {
        let compliment = target - num;

        if map.contains_key(&compliment) {
            return vec![i as i32, map[&compliment]];
        } else {
            map.insert(*num, i as i32);
        }
    }

    vec![]
}

// https://leetcode.com/problems/best-time-to-buy-and-sell-stock/
pub fn max_profit(prices: Vec<i32>) -> i32 {
    let mut min_price = prices[0];
    let mut max_profit = 0;

    for price in prices.iter().skip(1) {
        max_profit = max(price - min_price, max_profit);
        min_price = min(*price, min_price);
    }

    max_profit
}
