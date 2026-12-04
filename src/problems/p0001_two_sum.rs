use std::collections::HashMap;

pub struct Solution;

impl Solution {
    pub fn two_sum(nums: Vec<i32>, target: i32) -> Vec<i32> {
        let mut seen = HashMap::new();

        for (i, num) in nums.into_iter().enumerate() {
            if let Some(&j) = seen.get(&(target - num)) {
                return vec![j as i32, i as i32];
            }
            seen.insert(num, i);
        }

        vec![]
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn example_1() {
        assert_eq!(super::Solution::two_sum(vec![2, 7, 11, 15], 9), vec![0, 1]);
    }

    #[test]
    fn example_2() {
        assert_eq!(super::Solution::two_sum(vec![3, 2, 4], 6), vec![1, 2]);
    }

    #[test]
    fn example_3() {
        assert_eq!(super::Solution::two_sum(vec![3, 3], 6), vec![0, 1]);
    }
}

pub fn demo() {
    let nums = vec![2, 7, 11, 15];
    let target = 9;

    println!("nums = {nums:?}, target = {target}");
    println!("result = {:?}", Solution::two_sum(nums, target));
}
