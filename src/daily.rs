#![allow(dead_code)]
use std::collections::{HashMap, HashSet};

/// This is the solution to the LeetCode problem 2301. Match Substring After Replacement (the daily problem of 2026-12-09).
pub fn match_replacement(s: String, sub: String, mappings: Vec<Vec<char>>) -> bool {
    let (n, n_sub) = (s.len(), sub.len());
    if n < n_sub {
        return false;
    };
    let mut mapping = HashMap::with_capacity(mappings.len().max(128));
    for mp in mappings.into_iter() {
        let image = mapping.entry(mp[0] as u8).or_insert(HashSet::new());
        image.insert(mp[1] as u8);
    }
    for i in 0..(n - n_sub + 1) {
        let mut ok = true;
        for (j, ch) in sub.char_indices() {
            let temp = s.as_bytes()[i + j];
            let can_sub = if let Some(h) = mapping.get(&(ch as u8)) {
                h.contains(&temp)
            } else {
                false
            };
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
    match (nums[n - 3], nums[n - 2], nums[n - 1]) {
        (0, 0, _) => 0,
        (_, b, c) => 100000 * b.abs() as i64 * c.abs() as i64,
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
        (_, b, c) => 100000 * b.abs() as i64 * c.abs() as i64,
    }
}

/// This is the solution to the LeetCode problem 1844. Replace Digits in a String (the daily problem of 2026-12-13).
pub fn replace_digits(s: String) -> String {
    let mut ans: Vec<char> = s.chars().collect();
    let n = ans.len();
    for i in 0..n {
        if n % 2 == 1 {
            ans[i] = (ans[i - 1] as u8 + (ans[i] as u8 - '0' as u8)) as char;
        }
    }
    ans.into_iter().collect()
}

/// This is another (more functional-programming styled) implementation of the solution to the LeetCode problem 1844. Replace Digits in a String (the daily problem of 2026-12-13).
pub fn replace_digits_2(s: String) -> String {
    let mut sc = s.chars().collect::<Vec<_>>();
    let (chunks, _): (&mut [[char; 2]], &mut _) = sc.as_chunks_mut();
    for chk in chunks {
        let (base, offset) = (chk[0], chk[1]);
        chk[1] = ((base as u8) + (offset as u8 - b'0')) as char;
    }
    sc.into_iter().collect()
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

/// This is the one-side function to find the number of pyramids in a grid, which is used in the solution to the LeetCode problem 2088. Count Fertile Pyramids in a Land.
fn count_pyramids_oneside(grid: &Vec<Vec<i32>>) -> i32 {
    let (m, n) = (grid.len(), grid[0].len());
    let mut dp = vec![vec![0; n]; m];
    for i in 1..m {
        for j in 0..n {
            if j != n - 1 && j != 0 {
                if let (1, 1, 1, 1) = (
                    grid[i - 1][j - 1],
                    grid[i - 1][j],
                    grid[i - 1][j + 1],
                    grid[i][j],
                ) {
                    dp[i][j] = dp[i - 1][j - 1].min(dp[i - 1][j].min(dp[i - 1][j + 1])) + 1;
                }
            }
        }
    }
    dp.into_iter()
        .map(|v| v.into_iter().sum::<i32>())
        .sum::<i32>()
}

/// This is the solution to the LeetCode problem 2088. Count Fertile Pyramids in a Land (the daily problem of 2026-12-14).
pub fn count_pyramids(mut grid: Vec<Vec<i32>>) -> i32 {
    let mut ans = 0;
    ans += count_pyramids_oneside(&grid);
    grid.reverse();
    ans += count_pyramids_oneside(&grid);
    ans
}

/// This is the solution to the LeetCode problem 1992. Find All Groups of Farmland (the daily problem of 2026-12-15).
pub fn find_farmland(land: Vec<Vec<i32>>) -> Vec<Vec<i32>> {
    let mut ans = Vec::new();
    let (m, n) = (land.len(), land[0].len());
    for i in 0..m {
        for j in 0..n {
            let ind_flag = if let Some(i1) = i.checked_sub(1) {
                land[i1][j] == 0
            } else {
                true
            } && if let Some(j1) = j.checked_sub(1) {
                land[i][j1] == 0
            } else {
                true
            };
            if land[i][j] == 1 && ind_flag {
                let mut path = vec![i as i32, j as i32];
                let (mut d, mut r) = (i, j);
                while r + 1 < n && land[i][r + 1] == 1 {
                    r += 1;
                }
                while d + 1 < m && land[d + 1][r] == 1 {
                    d += 1;
                }
                path.push(d as i32);
                path.push(r as i32);
                ans.push(path);
            }
        }
    }
    ans
}

fn get_longest_oneside(nums: &Vec<i32>) -> Vec<i32> {
    let n = nums.len();
    let mut dp = vec![1; n];
    for i in 1..n {
        if nums[i] > nums[i-1] {
            dp[i] = dp[i-1] + 1
        }
    }
    dp
}

fn get_longest_reversed(nums: &Vec<i32>) -> Vec<i32> {
    let n = nums.len();
    let mut dp = vec![1; n];
    for i in (0..(n-1)).rev() {
        if nums[i] < nums[i+1] {
            dp[i] = dp[i+1] + 1
        }
    }
    dp
}

/// This is the solution to the LeetCode problem 3738. Longest Nondecreasing Subarray after Replacing at Most One Element (the daily problem of 2026-12-16).
pub fn longest_subarray(nums: Vec<i32>) -> i32 {
    let n = nums.len();
    if n == 1 { return 1; }
    let mut dp = vec![(1,1); n];
    let mut ans = 1;
    for i in 1..n {
        if nums[i] >= nums[i-1] {
            dp[i] = (dp[i-1].0 + 1, dp[i-1].1 + 1)
        }
        if i >= 2 && nums[i] >= nums[i-2] {
            dp[i].1 = dp[i].1.max(dp[i-2].0 + 2)
        } else {
            dp[i].1 = dp[i].1.max(2)
        }
        ans = ans.max(dp[i].0).max(dp[i].1).max(dp[i-1].0 + 1);
        //println!("({}, {}, {})", dp[i].0, dp[i].1, ans)
    }
    ans
}

/// This is the solution to the LeetCode problem 3872. Longest Arithmetic Subsequence After Changing at Most One Element (the daily problem of 2026-12-17).
pub fn longest_arithmetic(nums: Vec<i32>) -> i32 {
    let n = nums.len();
    assert!(n > 3);
    let (mut exact_prev, mut exact, mut kept) = (1, 2, 0);
    let mut altered = 0;
    let (mut ans, mut diff) = (0, None);
    for i in 2..n {
        print!("这是第{i}个数{}, ", nums[i]);
        let (d1, d2) = (nums[i] - nums[i-1], nums[i-1] - nums[i-2]);
        let c_e = if d1 == d2 { exact + 1 } else { 2 };
        print!("Case A, 结果最好是{c_e}, ");
        let bridge = nums[i] - nums[i-2];
        let (c_a, c_d) = if bridge % 2 == 0 {
            print!("Case B, 能除尽2, ");
            let d = bridge / 2;
            if i >= 3 && d == nums[i-2] - nums[i-3] {
                print!("更新为{}, ", exact_prev + 2);
                (exact_prev + 2, Some(d))
            } else {
                print!("用 3. ", );
                (3, Some(d))
            }
        } else {
            print!("除不尽2, ");
            (0, None)
        };
        let mut c_k = 3;
        if kept > 0 && d1 == d2 {
            print!("Case C1, 改更前面的一个, 结果最好是{c_k}, ");
            c_k = c_k.max(kept + 1)
        }
        if diff == Some(d1) {
            c_k = c_k.max(altered + 1);
            print!("Case C2, 改前面的一个, 结果最好是{c_k}, ");
        }
        ans = ans.max(c_e).max(c_a).max(c_k).max(exact+1);
        println!("最终结局是{ans}");
        (exact_prev, exact, altered, kept, diff) = (exact, c_e, c_a, c_k, c_d);
        println!("({}, {}, {}, {}, {})", exact_prev, exact, altered, diff.unwrap_or(i32::MIN), ans);
    }
    ans 
}

/// This is the standard solution (derived by the hints) to the LeetCode problem 3872. Longest Arithmetic Subsequence After Changing at Most One Element (the daily problem of 2026-12-17).
pub fn longest_arithmetic_1(nums: Vec<i32>) -> i32 {
        let n = nums.len();
        if n <= 3 {
            return n as i32;
        }

        let mut left = vec![1; n];
        left[1] = 2;
        for i in 2..n {
            if nums[i] as i64 - nums[i - 1] as i64 == nums[i - 1] as i64 - nums[i - 2] as i64 {
                left[i] = left[i - 1] + 1;
            } else {
                left[i] = 2;
            }
        }

        let mut right = vec![1; n];
        right[n - 2] = 2;
        for i in (0..n - 2).rev() {
            if nums[i + 1] as i64 - nums[i] as i64 == nums[i + 2] as i64 - nums[i + 1] as i64 {
                right[i] = right[i + 1] + 1;
            } else {
                right[i] = 2;
            }
        }

        let mut ans = 3;

        for i in 0..n {
            if i > 0 {
                ans = ans.max(left[i - 1] + 1);
            }
            if i + 1 < n {
                ans = ans.max(right[i + 1] + 1);
            }

            if i > 0 && i + 1 < n {
                let diff = nums[i + 1] as i64 - nums[i - 1] as i64;
                if diff % 2 == 0 {
                    let d = diff / 2;
                    let l_len = if i >= 2 && nums[i - 1] as i64 - nums[i - 2] as i64 == d {
                        left[i - 1]
                    } else {
                        1
                    };
                    let r_len = if i + 2 < n && nums[i + 2] as i64 - nums[i + 1] as i64 == d {
                        right[i + 1]
                    } else {
                        1
                    };
                    ans = ans.max(l_len + 1 + r_len);
                }
            }
        }

        ans as i32
}

/// This is the solution to the LeetCode problem 3500. Minimum Cost to Devide Array into Subarrays (the daily problem of 2026-12-18).
pub fn minimum_cost(nums: Vec<i32>, cost: Vec<i32>, k: i32) -> i64 {
    let m = k as i64;
    let n = nums.len();
    let sum_v: Vec<i64> = std::iter::once(0).chain(nums.into_iter().map(|x| x as i64).scan(0, |acc, val| { *acc += val; Some(*acc) })).collect();
    let sum_c: Vec<i64> = std::iter::once(0).chain(cost.into_iter().map(|x| x as i64).scan(0, |acc, val| { *acc += val; Some(*acc) })).collect();
    let total = *sum_c.last().unwrap();
    let mut dp = vec![0; n+1];
    for i in 1..n+1 {
        let mut min_inner = i64::MAX;
        for j in 0..i {
            min_inner = min_inner.min(dp[j] - sum_c[j] * (m + sum_v[i]));
        }
        dp[i] = min_inner + sum_v[i] * sum_c[i] + m * total;
    }
    dp[n]
}

/// This is the solution to the leetcode problem 1961. Check If String Is a Prefix of Array (the daily problem of 2026-12-19).
pub fn is_prefix_string_1(s: String, words: Vec<String>) -> bool {
    let mut word_iter = words.into_iter();
    let sc = s.as_bytes();
    let n = sc.len();
    let mut i = 0;
    while let Some(w) = word_iter.next() {
        for c in w.chars() {
            if let Some(&u) = sc.get(i) {
                if c as u8 != u { return false; }
            } else { return false; }
            i += 1;
        }
        if i == n { return true; }
    }
    false
}

/// This is a more functional-programming styled implementation of the solution to the leetcode problem 1961. Check If String Is a Prefix of Array (the daily problem of 2026-12-19). However, it may not be as efficient as the previous one.
pub fn is_prefix_string(s: String, words: Vec<String>) -> bool {
    let temp = words
        .iter()
        .map(|x| x.chars().enumerate().map(|(id, c)| { if id == x.len()-1 { (c, Ok(())) } else { (c, Err(())) }}))
        .flatten()
        .zip(s.char_indices())
        //.inspect(|((c1, r), (_id, c2))| { println!("{}, {}, {:?}", c1, c2, r)})
        .map_while(|((c1, r), (id, c2))| {
            if c1 != c2 { None } else if c1 == c2 && (id != s.len()-1 || r.is_err()) { Some(false) } else { Some(true) }
        });
    if let Some(v) = temp.last() { v } else { false }
}

/// This is the solution to the LeetCode problem 2104. Sum of Subarray Ranges (the daily problem of 2026-12-20).
pub fn sub_array_ranges(nums: Vec<i32>) -> i64 {
    sub_array_maximum(&nums) + sub_array_maximum(&(nums.into_iter().map(|x| -x).collect::<Vec<_>>()))
}

fn sub_array_maximum(nums: &[i32]) -> i64 {
    let n = nums.len();
    let mut acc = 0i64;
    let mut stack: Vec<isize> = Vec::with_capacity(n);
    for i in 0..=n {
        let curr = if i < n { nums[i] as i64 } else { i64::MAX };
        while let Some(&m) = stack.last() {
            let pred = nums[m as usize] as i64;
            if pred <= curr || i == n {
                stack.pop();
                let &l = stack.last().unwrap_or(&-1);
                let r = i as isize;
                acc += pred * ((m - l) as i64 * (r - m) as i64);
            } else { break; }
        }
        stack.push(i as isize);
    }
    acc
}

/// This is the solution to the LeetCode problem 2060. Check if an Original String Exists Given Two Encoded Strings (the daily problem of 2026-12-21).
/// 
/// Note that we used a dynamic programming apporach, with dp[i][j][diff] which means when the first `i` and first `j` chracters of `s1`, `s2` are decoded and `s1` is ahead of `s2` by `diff` characters, whether it is possible to decode them to the same string. Use `Some(true)` to represent that it is possible, `Some(false)` to represent that it is impossible, and `None` to represent that it has not been computed yet.
/// Since `diff` may not be nonnegative, we use `diff + 1000` to represent the index of the third dimension of the dp array to fit in [usize] to avoid many conversion issues.
/// 
/// - Time Complexity: O(m * n * 1000);
/// - Space Complexity: O(m * n * 1000);
pub fn possibly_equals(s1: String, s2: String) -> bool {
    let (c1, c2) = (s1.as_bytes(), s2.as_bytes());
    let (m, n) = (c1.len(), c2.len());
    let mut memo = vec![vec![vec![None; 2000]; n]; m];
    verify_length(0, 0, 1000, c1, c2, &mut memo)
}

fn c1_next(i: usize, j: usize, d_1000: usize, c1: &[u8], c2: &[u8], memo: &mut Vec<Vec<Vec<Option<bool>>>>) -> bool {
    //println!("Calling c1next: i={i}, j={j}, diff+1000={d_1000}");
    let mut acc = 0;
    for ofst in 0..3 {
        let temp = if let Some(&v) = c1.get(i+ofst) { v } else { break; };
        if !temp.is_ascii_digit() { break; }
        acc = acc * 10 + (temp as usize - b'0' as usize);
        if verify_length(i+ofst+1, j, d_1000+acc, c1, c2, memo) { return true; }
    }
    false
}

fn c2_next(i: usize, j: usize, d_1000: usize, c1: &[u8], c2: &[u8], memo: &mut Vec<Vec<Vec<Option<bool>>>>) -> bool {
    //println!("Calling c2next: i={i}, j={j}, diff+1000={d_1000}");
    let mut acc = 0;
    for ofst in 0..3 {
        let temp = if let Some(&v) = c2.get(j+ofst) { v } else { break; };
        if !temp.is_ascii_digit() { break; }
        acc = acc * 10 + (temp as usize - b'0' as usize);
        if verify_length(i, j+ofst+1, d_1000-acc, c1, c2, memo) { return true; }
    }
    false
}

fn verify_length(i: usize, j: usize, d_1000: usize, c1: &[u8], c2: &[u8], memo: &mut Vec<Vec<Vec<Option<bool>>>>) -> bool {
    //println!("Calling main: i={i}, j={j}, diff+1000={d_1000}");
    let (m, n) = (c1.len(), c2.len());
    if i == m && j == n { return d_1000 == 1000; }
    if i < m && j < n && let Some(b) = memo[i][j][d_1000] { return b; }
    let res;
    if d_1000 == 1000 {
        res = if i < m && c1[i].is_ascii_digit() { 
            c1_next(i, j, d_1000, c1, c2, memo) 
        } else if j < n && c2[j].is_ascii_digit() {
            c2_next(i, j, d_1000, c1, c2, memo)
        } else if i < m && j < n && c1[i] == c2[j] {
            verify_length(i+1, j+1, d_1000, c1, c2, memo)
        } else {
            return false;
        }
    } else if d_1000 > 1000 {
        res = if j < n && c2[j].is_ascii_digit() {
            c2_next(i, j, d_1000, c1, c2, memo)
        } else if j < n {
            verify_length(i, j+1, d_1000-1, c1, c2, memo)
        } else {
            return false;
        }
    } else {
        res = if i < m && c1[i].is_ascii_digit() {
            c1_next(i, j, d_1000, c1, c2, memo)
        } else if i < m {
            verify_length(i+1, j, d_1000+1, c1, c2, memo)
        } else {
            return false;
        }
    }
    if i < m && j < n { let _ = memo[i][j][d_1000].insert(res); }
    res
}

/// This is the solution to LeetCode problem 3545. Minimun deletions for at Most K Distinct Characters (the daily problem of 2026-12-22).
pub fn min_deletion(s: String, k: i32) -> i32 {
    let mut cnt: Vec<i32> = vec![0; 26];
    for i in s.chars() {
        if let Some(v) = cnt.get_mut(i as usize - 'a' as usize) {
            *v += 1;
        }
    }
    cnt.sort_unstable();
    if 26 - k <= 0 { return 0 };
    let mut ans = 0;
    for (u, &i,) in cnt.iter().rev().enumerate() {
        if u >= k as usize {
            ans += i
        }
    }
    ans
}

/// This is the solution to LeetCode problem 2262. Total Appeal of A String (the daily problem of 2026-12-23).
pub fn appeal_sum(s: String) -> i64 {
    let mut chs = vec![-1i64; 26];
    let (mut ans, mut curr) = (0, 0);
    for (id, ch) in s.char_indices() {
        let i = ch as usize - 'a' as usize;
        curr += id as i64 - chs[i];
        ans += curr;
        chs[i] = id as i64;
    }
    ans
}

pub fn bulb_switch_1(n: i32) -> i32 {
    (n as f64).sqrt().floor() as i32
}

pub fn bulb_switch_with_sqrt(n: i32) -> i32 {
    if n == 0 || n == 1 { return n; }
    let x = n as u64;
    let (mut l, mut r) = (1, x);
    while l < r - 1 {
        let mid = (l + r) / 2;
        if mid * mid > x {
            r = mid
        } else if mid * mid < x {
            l = mid
        } else {
            return mid as i32;
        }
    }
    l as i32
}

/// This is the solution to LeetCode problem 319. Bulb Switcher (the daily problem of 2026-12-24).
pub fn bulb_switch(n: i32) -> i32 {
    (n as u32).isqrt() as i32
}

/// This is the solution to LeetCode problem 672. Bulb Switcher II (the daily problem of 2026-12-25).
pub fn flip_lights(n: i32, presses: i32) -> i32 {
    if presses == 0 { return 1; }
    if n == 1 { return 2; }
    if n == 2 { return if presses == 1 { 3 } else { 4 }; }
    if presses == 1 { return 4; }
    if presses == 2 { return 7; }
    8
}

/// This is the solution to the LeetCode Problem 3842. Toggle Light Bulbs (the daily problem of 2026-12-26).
pub fn toggle_light_bulbs(bulbs: Vec<i32>) -> Vec<i32> {
    let mut states = vec![false; 100];
    for i in bulbs.into_iter() {
        let id = i as usize - 1;
        states[id] = !states[id]
    }
    states.into_iter().enumerate().filter(|&(_id, s)| s).map(|(id, _s)| id as i32 + 1).collect()
}

/// This is the solution to the LeetCode Problem 3894. Traffic signal color based on timer (the daily problem of 2026-12-27).
pub fn traffic_signal(timer: i32) -> String {
    match timer {
        0 => "Green",
        30 => "Orange",
        31..=90 => "Red",
        _ => "Invalid"
    }.into()
}

/// This is the solution to the LeetCode Problem 3964. Minimum lights to illuminate a street (the daily problem of 2026-12-28).
pub fn min_lights(lights: Vec<i32>) -> i32 {
    let n = lights.len();
    let mut diff = vec![0; n+1];
    for (id, i) in lights.into_iter().enumerate() {
        if i > 0 {
            let (l, r) = (0.max(id.saturating_sub(i as usize)), n.min(id + i as usize + 1));
            diff[l] += 1;
            diff[r] -= 1;
        }
    }
    let illuminated = diff.into_iter().scan(0, |acc, val| {
        *acc += val;
        Some(*acc)
    }).map(|x| x > 0).collect::<Vec<_>>();
    let mut i = 0;
    let mut cnt = 0;
    while i < n {
        if illuminated[i] {
            i += 1;
        } else {
            cnt += 1;
            i += 3;
        }
    }
    cnt
}

#[cfg(test)]
mod test_module {
    use super::*;

    #[test]
    fn test_array_change() {
        let nums: Vec<i32> = vec![1, 2, 4, 6];
        let operations: Vec<Vec<i32>> = vec![vec![1, 3], vec![4, 7], vec![6, 1]];
        assert_eq!(array_change(nums, operations), vec![3, 2, 7, 1]);
    }

    #[test]
    fn test_count_pyramids() {
        let grid: Vec<Vec<i32>> = vec![vec![1, 1, 1, 1], vec![0, 1, 1, 0]];
        assert_eq!(2, count_pyramids(grid));
    }

    #[test]
    fn test_count_pyramids_1() {
        let grid: Vec<Vec<i32>> = vec![
            vec![1, 1, 1, 1, 0],
            vec![1, 1, 1, 1, 1],
            vec![1, 1, 1, 1, 1],
            vec![0, 1, 0, 0, 1],
        ];
        assert_eq!(13, count_pyramids(grid));
    }

    #[test]
    fn test_count_pyramids_2() {
        let grid: Vec<Vec<i32>> = vec![
            vec![1, 1, 1, 1, 1],
            vec![0, 1, 1, 1, 0],
            vec![0, 0, 1, 0, 0],
        ];
        assert_eq!(6, count_pyramids(grid));
    }

    #[test]
    fn test_find_farmland() {
        let land: Vec<Vec<i32>> = vec![vec![1, 0, 0], vec![0, 1, 1], vec![0, 1, 1]];
        let expected = vec![vec![0, 0, 0, 0], vec![1, 1, 2, 2]];
        assert_eq!(expected, find_farmland(land));
    }

    #[test]
    fn test_find_farmland_2() {
        let land: Vec<Vec<i32>> = vec![vec![1, 1, 1], vec![1, 1, 1], vec![1, 1, 1]];
        let expected = vec![vec![0, 0, 2, 2]];
        assert_eq!(expected, find_farmland(land));
    }

    #[test]
    fn test_get_longest_oneside() {
        let nums = vec![1,2,3,4,1,0,5,8,9,0,1,2,3,4,5,6,7,8,9];
        println!("{:?}", get_longest_oneside(&nums));
        println!("{:?}", get_longest_reversed(&nums));
    }

    #[test]
    fn test_get_longest_subarray() {
        let nums = vec![4,-1,0,5];
        println!("{}", longest_subarray(nums));
    }

    #[test]
    fn test_get_longest_subarray_2() {
        let nums = vec![3,5,1,3,1];
        println!("{}", longest_subarray(nums));
    }

    #[test]
    fn notest() {
        let nums = [1,2,4,5,6,7,8,9,5];
        let sums = nums.iter().sum::<i32>();
        println!("{}", sums);
        let arr: Vec<i32> = nums.into_iter().scan(0, |acc, val| {
            let new_val = Some(*acc);
            *acc = *acc + val;
            new_val
        }).collect();
        println!("{:?}", arr);
    }

    #[test]
    fn test_minimum_cost() {
        let temp = minimum_cost(vec![3,1,4], vec![4,6,6], 1);
        assert_eq!(temp, 110);
    }

    #[test]
    fn test_prefix_array() {
        let s: String = "iiloveleetcode".to_string();
        let words: Vec<String> = vec!["i".to_string(), "love".to_string(), "leetcode".to_string(), "apples".to_string()];
        assert!(!is_prefix_string(s, words));
    }

    #[test]
    fn test_prefix_array_2() {
        let s: String = "iloveleetcodes".to_string();
        let words: Vec<String> = vec!["i".to_string(), "love".to_string(), "leetcode".to_string(), "apples".to_string()];
        assert!(!is_prefix_string(s, words));
    }

    #[test]
    fn test_prefix_array_3() {
        let s: String = "iloveleetcode".to_string();
        let words: Vec<String> = vec!["i".to_string(), "love".to_string(), "leetcodes".to_string(), "apples".to_string()];
        assert!(!is_prefix_string(s, words));
    }

    #[test]
    fn test_prefix_array_4() {
        let s: String = "iloveleetcode".to_string();
        let words: Vec<String> = vec!["i".to_string(), "love".to_string(), "leetcode".to_string()];
        assert!(is_prefix_string(s, words));
    }

    #[test]
    fn test_prefix_array_5() {
        let s: String = "iloveleetcode".to_string();
        let words: Vec<String> = vec!["i".to_string(), "love".to_string(), "leetcod".to_string()];
        assert!(!is_prefix_string(s, words));
    }

    #[test]
    fn test_prefix_array_6() {
        let s: String = "applebananacookie".to_string();
        let words: Vec<String> = vec!["banana".to_string(),"apple".to_string(),"cookie".to_string()];
        assert!(!is_prefix_string(s, words));
    }

    #[test]
    fn test_prefix_array_7() {
        let s: String = "bananaapplecookiea".to_string();
        let words: Vec<String> = vec!["banana".to_string(),"apple".to_string(),"cookies".to_string()];
        assert!(!is_prefix_string(s, words));
    }

    #[test]
    fn test_subarray_range() {
        assert_eq!(sub_array_ranges(vec![1,2,3]), 4);
    }

    #[test]
    fn test_verify_length() {
        let ans = possibly_equals("i18n".into(), "internationalization".into());
        assert!(ans);
    }

    #[test]
    fn test_verify_length_2() {
        let ans = possibly_equals("l123e".into(), "lee2ode".into());
        assert_eq!(ans, true);
    }

    #[test]
    fn test_verify_length_3() {
        let ans = possibly_equals("l123e".into(), "44".into());
        assert_eq!(ans, true);
    }

    #[test]
    fn test_toggle_bulbs() {
        assert_eq!(toggle_light_bulbs(vec![10,20,30,40,10,40]), vec![20,30])
    }

    #[test]
    fn test_min_lights() {
        min_lights(vec![2,1,0]);
    }
}

#[cfg(test)]
mod test_longest_arithmetic_subsequence_dedicated {
    use super::longest_arithmetic;
    //use super::longest_arithmetic_1;

    #[test]
    fn test_1() {
        let for_testing = vec![1,3,6,7,9];
        assert_eq!(longest_arithmetic(for_testing), 5)
    }

    #[test]
    fn test_2() {
        let for_testing = vec![1,2,6,7];
        assert_eq!(longest_arithmetic(for_testing), 3)
    }

    #[test]
    fn test_3() {
        let for_testing = vec![0,3,5,7,9];
        assert_eq!(longest_arithmetic(for_testing), 5)
    }

    #[test]
    fn test_4() {
        let for_testing = vec![1,3,5,7,8];
        assert_eq!(longest_arithmetic(for_testing), 5)
    }

    #[test]
    fn test_5() {
        let for_testing = vec![1,3,9,1,7,8];
        assert_eq!(longest_arithmetic(for_testing), 3)
    }

    #[test]
    fn test_6() {
        let for_testing = vec![9,7,5,10,1];
        assert_eq!(longest_arithmetic(for_testing), 5)
    }

    #[test]
    fn test_7() {
        let for_testing = vec![1,3,5,10,9];
        assert_eq!(longest_arithmetic(for_testing), 5)
    }

    #[test]
    fn test_8() {
        //let for_testing = vec![19334,19334,24488,58213,19334,19334,19334,19334,19334,19334];
        let for_testing = vec![1,1,6,8,1,1,1,1,1,1];
        assert_eq!(longest_arithmetic(for_testing), 7)
    }

    #[test]
    fn test_9() {
        let for_testing = vec![72603,62236,51869,41502,3896,20768,10401,34,89667,79300];
        assert_eq!(longest_arithmetic(for_testing), 8)
    }

    #[test]
    fn test_10() {
        let for_testing = vec![7,6,5,4,0,2,1,0];
        assert_eq!(longest_arithmetic(for_testing), 8)
    }

    #[test]
    fn test_11() {
        let for_testing = vec![92335,68616,44897,21178,97459,73740,50021,26302,2583,78864];
        assert_eq!(longest_arithmetic(for_testing), 6)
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