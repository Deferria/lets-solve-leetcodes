use std::collections::{HashMap, HashSet};

/// This is the solution to the LeetCode problem 2301. Match Substring After Replacement (the daily problem of 2026-12-09).
pub fn match_replacement(s: String, sub: String, mappings: Vec<Vec<char>>) -> bool {
    let (n, n_sub) = (s.len(), sub.len());
    if n < n_sub { return false };
    let mut mapping = HashMap::with_capacity(mappings.len().max(128));
    for mp in mappings.into_iter() {
        let image = mapping.entry(mp[0] as u8).or_insert(HashSet::new());
        image.insert(mp[1] as u8);
    }
    for i in 0..(n-n_sub+1) {
        let mut ok = true;
        for (j, ch) in sub.char_indices() {
            let temp = s.as_bytes()[i + j];
            let can_sub = if let Some(h) = mapping.get(&(ch as u8)) { h.contains(&temp)} else {false};
            if ch as u8 != temp && !can_sub {
                ok = false;
                break;
            }
        }
        if ok {
            return true;
        }
    }
    false
}

/// This is the solution to the LeetCode problem 3983. Subsequence after One Replacement (the daily problem of 2026-12-11).
pub fn can_make_subsequence(s: String, t: String) -> bool {
    let sc = s.as_bytes();
    let n = s.len();
    let (mut altered, mut exact) = (0, 0);
    for &ch in t.as_bytes() {
        if altered < n && ch == sc[altered] {
            altered += 1;
        }
        altered = altered.max(exact + 1);
        if exact < n && ch == sc[exact] {
            exact += 1;
        }
    }
    altered.max(exact) >= n
}

/// This is the solution to the LeetCode problem 3732. Maximum Product of Two Elements in an Array (the daily problem of 2026-12-12).
pub fn max_product_1(mut nums: Vec<i32>) -> i64 {
    let n = nums.len();
    nums.sort_unstable_by(|&a, &b| a.abs().cmp(&b.abs()));
    match (nums[n-3], nums[n-2], nums[n-1]) {
        (0, 0, _) => 0,
        (_, b, c) => 100000 * b.abs() as i64 * c.abs() as i64
    }
}

/// This is another implementation of the solution to the LeetCode problem 3732. Maximum Product of Two Elements in an Array (the daily problem of 2026-12-12).
/// 
/// In this pass, there is no need to sort the array, and we can find the three largest absolute values in a single pass and then compute.
pub fn max_product(nums: Vec<i32>) -> i64 {
    let (mut n1, mut n2, mut n3) = (0i32, 0i32, 0i32);
    for i in nums.into_iter() {
        if i.abs() > n1.abs() { 
            (n1, n2, n3) = (i, n1, n2);
        } else if i.abs() > n2.abs() {
            (n2, n3) = (i, n2)
        } else if i.abs() > n3.abs() {
            n3 = i
        }
    }
    match (n3, n2, n1) {
        (0, 0, _) => 0,
        (_, b, c) => 100000 * b.abs() as i64 * c.abs() as i64
    }
}

/// This is the solution to the LeetCode problem 1844. Replace Digits in a String (the daily problem of 2026-12-13).
pub fn replace_digits(s: String) -> String {
    let mut ans: Vec<char> = s.chars().collect();
    let n = ans.len();
    for i in 0..n {
        if n % 2 == 1 {
            ans[i] = (ans[i-1] as u8 +(ans[i] as u8 - '0' as u8)) as char;
        }
    }
    ans.into_iter().collect()
}

/// This is the solution to the LeetCode daily problem of 2026-12-10, 2295. Replace Elements in an Array.
pub fn array_change(mut nums: Vec<i32>, operations: Vec<Vec<i32>>) -> Vec<i32> {
    let mut ops = HashMap::with_capacity(nums.len());
    for op in operations.into_iter().rev() {
        let (older, newer) = (op[0], op[1]);
        if let Some(v) = ops.remove(&newer) {
            ops.insert(older, v);
            continue;
        }
        ops.insert(older, newer);
    }
    for i in nums.iter_mut() {
        if let Some(sub) = ops.get(i) {
            *i = *sub;
        }
    }
    nums
}

#[cfg(test)]
mod test_module {
    use super::*;

    #[test]
    fn test_array_change() {
        let nums: Vec<i32> = vec![1, 2, 4, 6];
        let operations: Vec<Vec<i32>> = vec![vec![1, 3], vec![4, 7], vec![6, 1]];
        assert_eq!(array_change(nums, operations), vec![3,2,7,1]);
    }
}

#[cfg(test)]
mod test_can_make_subsequence_dedicated {
    use super::can_make_subsequence;

    #[test]
    fn test_1() {
        assert_eq!(true, can_make_subsequence("cat".into(), "chat".into()))
    }

    #[test]
    fn test_2() {
        assert_eq!(true, can_make_subsequence("cha".into(), "chat".into()))
    }

    #[test]
    fn test_3() {
        assert_eq!(true, can_make_subsequence("hat".into(), "chat".into()))
    }

    #[test]
    fn test_4() {
        assert_eq!(true, can_make_subsequence("cgt".into(), "chat".into()))
    }

    #[test]
    fn test_5() {
        assert_eq!(false, can_make_subsequence("cfft".into(), "chat".into()))
    }

    #[test]
    fn test_6() {
        assert_eq!(true, can_make_subsequence("ct".into(), "chat".into()))
    }

    #[test]
    fn test_7() {
        assert_eq!(true, can_make_subsequence("ha".into(), "chat".into()))
    }

    #[test]
    fn test_8() {
        assert_eq!(false, can_make_subsequence("plane".into(), "apple".into()))
    }

    #[test]
    fn test_9() {
        assert_eq!(false, can_make_subsequence("plne".into(), "apple".into()))
    }

    #[test]
    //#[should_panic]
    fn test_10() {
        assert_eq!(true, can_make_subsequence("jj".into(), "khj".into()))
    }

    #[test]
    //#[should_panic]
    fn test_11() {
        assert_eq!(false, can_make_subsequence("uuqo".into(), "nmuuq".into()))
    }
}

#[cfg(test)]
mod test_max_product_dedicated {
    use super::max_product;

    #[test]
    fn test_1() {
        let nums: Vec<i32> = vec![-5, 7, 0];
        assert_eq!(3500000, max_product(nums));
    }

    #[test]
    fn test_2() {
        let nums: Vec<i32> = vec![-100000, -100000, -100000];
        assert_eq!(1000000000000000, max_product(nums));
    }
}