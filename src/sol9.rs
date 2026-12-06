use std::{cmp::Ordering, collections::HashMap};
use std::collections::VecDeque;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct Slope {
    dx: i32,
    dy: i32
}

fn gcd(mut a: i32, mut b: i32) -> i32 {
    while b != 0 {
        let r = a % b;
        a = b;
        b = r;
    }
    a.abs()
}

fn get_slope(p1: &Vec<i32>, p2: &Vec<i32>) -> Slope {
    let (delta_y, delta_x) = (p2[1]-p1[1], p2[0]-p1[0]);
    if delta_x == 0 {
        return Slope { dx: 0, dy: 1 }
    } else if delta_y == 0 {
        return Slope { dx: 1, dy: 0 }
    }
    let g = gcd(delta_y, delta_x);
    // force dx>0
    if delta_x < 0 {
        Slope { dx: -delta_x / g, dy: -delta_y / g }
    } else {
        Slope { dx: delta_x / g, dy: delta_y / g }
    }
    
}

/// This is the solution to the problem 149. Max Points on a Line.
pub fn max_points(points: Vec<Vec<i32>>) -> i32 {
    let n = points.len();
    if n <= 2 {
        return n as i32;
    }
    let mut ans = 1;
    for i in 0..n {
        let mut rcd = HashMap::new();
        let p = &points[i];
        for j in i+1..n {
            let q = &points[j];
            let sl = get_slope(p, q);
            let temp = rcd.entry(sl).or_insert(0);
            *temp += 1;
            ans = ans.max(*temp);
        }
        //println!("This is the {i}-th element {p:?}, with hashmap: {rcd:?}\n");
    }
    ans + 1
}

/// This is the solution to the problem 150. Evaluate Reverse Polish Notation.
pub fn eval_rpn(tokens: Vec<String>) -> i32 {
    let mut stack = Vec::new();
    for it in tokens.into_iter() {
        if it == "+" || it == "-" || it == "*" || it == "/" {
            let o1 = stack.pop().unwrap();
            let o2 = stack.pop().unwrap();
            let op =  it.as_bytes()[0];
            //print!("Encountered: {} ", op);
            //print!("with {}, {}...", o1, o2);
            let res = if op == '+' as u8 { o1 + o2 } else if op == '-' as u8 { o2 - o1 } else if op == '*' as u8 { o1 * o2 } else { o2 / o1 };
            stack.push(res);
            //println!("Operated: {}", res);
        } else {
            let temp: i32 = it.parse().unwrap();
            stack.push(temp);
            //println!("Added: {}", temp);
        }
    }
    //println!("{stack:?}");
    stack.pop().unwrap()
}

/// This is the solution to the problem 151. Reverse Words in a String.
pub fn reverse_words(s: String) -> String {
    let s_v: Vec<&str> = s.split_whitespace().rev().collect();
    s_v.join(" ")
}

/// This is the solution to the problem 152. Maximum Product Subarray.
pub fn max_product(nums: Vec<i32>) -> i32 {
    let mut ans = i32::MIN;
    let mut prod = 1i32;
    for it in nums.iter() {
        prod *= *it;
        ans = ans.max(prod);
        if prod == 0 {
            prod = 1
        }
    }
    prod = 1;
    for it in nums.iter().rev() {
        prod *= *it;
        ans = ans.max(prod);
        if prod == 0 {
            prod = 1
        }
    }
    ans
}

/// This is the solution to the problem 153. Find Minimum in Rotated Sorted Array.
pub fn find_min(nums: Vec<i32>) -> i32 {
    //let mut v_ref = nums.as_slice();
    //let mut keep = i32::MAX;
    let (mut l, mut r) = (0usize, nums.len()-1);
    while l <= r {
        if nums[l] < nums[r] {
            return nums[l];
        }
        let mid = (l+r) / 2;
        if mid == l {
            return nums[r];
        }
        if nums[l] < nums[mid] {
            l = mid;
        } else {
            r = mid;
        }
    }
    nums[r]
}

/// This is the recursion used in the solution to the problem 154. Find Minimum in Rotated Sorted Array.
fn find_min_recursive(nums: &[i32]) -> i32 {
    //println!("running on {:?}", nums);
    let n = nums.len();
    if n == 1 {
        return nums[0];
    }
    if nums[0] < nums[n-1] {
        return nums[0]
    } else {
        let mid = n / 2;
        assert_ne!(n, 0);
        let keep = i32::MAX;
        return keep.min(find_min_recursive(&nums[0..mid])).min(find_min_recursive(&nums[mid..n]));
    }
}

/// This is the solution to the problem 154. Find Minimum in Rotated Sorted Array. In this version, there may be duplicated items.
pub fn find_min_2(nums: Vec<i32>) -> i32 {
    return find_min_recursive(nums.as_slice());
}

/// This is the solution to the problem 161. Find Peak Element. The alogorithm is completed in O(log n) time complexity.
pub fn find_peak_element(nums: Vec<i32>) -> i32 {
    let n = nums.len();
    let (mut l, mut r) = (0i32, n as i32 -1);
    while l < r {
        if l == r-1 {
            return if nums[l as usize] > nums[r as usize] { l } else { r };
        }
        let mid = (l+r) / 2;
        if nums[mid as usize] > nums[mid as usize - 1] { 
            l = mid;
        } else {
            r = mid;
        }
    }
    l
}

/// This is the solution to the problem 164. Maximum Gap. That is, given an unsorted array, find the maximum difference between the successive elements in its sorted form.
/// 
/// - Time complexity: O(n)
/// - Space complexity: O(n)
pub fn maximum_gap(nums: Vec<i32>) -> i32 {
    let n = nums.len();
    if n < 2 {
        return 0;
    }
    let num_max = *nums.iter().max().unwrap();
    let num_min = *nums.iter().min().unwrap();
    if num_max == num_min {
        return 0;
    }
    let interval = ((num_max - num_min) / (n as i32 -1)).max(1);
    let l = (num_max - num_min) / interval + 1;
    let mut state = vec![[i32::MAX, i32::MIN]; l as usize];
    for i in nums.into_iter() {
        let q = ((i - num_min) / interval) as usize;
        if i < state[q][0] {
            state[q][0] = i;
        }
        if i > state[q][1] {
            state[q][1] = i;
        }
    }
    let mut gmax = 0;
    let mut prev = num_min;
    for dists in state.into_iter() {
        if dists == [i32::MAX, i32::MIN] {
            continue;
        }
        gmax = gmax.max(dists[0] - prev);
        prev = dists[1];
    }
    gmax
}

/// This is the solution to the problem 165. Compare Version Numbers.
pub fn compare_version(version1: String, version2: String) -> i32 {
    let (v1, v2) = (version1.split(".").map(|s| s.parse::<u32>().unwrap()).collect::<Vec<u32>>(), version2.split(".").map(|s| s.parse::<u32>().unwrap()).collect::<Vec<u32>>());
    let (n1, n2) = (v1.len(), v2.len());
    for i in 0..(n1.max(n2)) {
        let u1 = if let Some(val) = v1.get(i) { *val } else { 0 };
        let u2 = if let Some(val) = v2.get(i) { *val } else { 0 };
        if u1 > u2 {
            return 1;
        } else if u1 < u2 {
            return -1;
        }
    }
    return 0;
}

/// This is the solution to the problem 166. Fraction to Recurring Decimal.
pub fn fraction_to_decimal(numerator: i32, denominator: i32) -> String {
    let (n, m) = (numerator as i64, denominator as i64);
    if numerator == 0 {
        return "0".into();
    }
    let is_neg = (numerator < 0) ^ (denominator < 0);
    //println!("is neg? {}", is_neg);
    let res = fraction_inner(n.abs(), m.abs());
    return if is_neg {
        let mut temp = "-".to_string();
        temp.extend(res.chars());
        temp
    } else {
        res
    };
}

/// This is the inner function used in the solution [fraction_to_decimal] to the problem 166. Fraction to Recurring Decimal.
/// 
/// To avoid overflow, we use [i64] (long long) rather than [i32] (int) to store the numerator and denominator.
fn fraction_inner(numerator: i64, denominator: i64) -> String {
    let (q, r) = (numerator / denominator, numerator % denominator);
    let mut integers = q.to_string();
    if r == 0 {
        return integers;
    }
    let mut memo = HashMap::new();
    let mut float = String::new();
    let mut ind = 0usize;
    memo.insert(r, ind);
    let mut new_n = r * 10;
    let prev_ind = loop {
        let (q, r) = (new_n / denominator, new_n % denominator);
        ind += 1;
        let ch = (q as u8 + '0' as u8) as char;
        float.push(ch);
        //println!("pushed: {}", ch);
        if r == 0 {
            integers.push('.');
            integers.extend(float.chars());
            return integers;
        }
        if let Some(val) = memo.get(&r) {
            break *val;
        }
        memo.insert(r, ind);
        new_n = r * 10;
    };
    //println!("{} == {} at iter {}", ind, final_ind, new_n);
    //println!("with {}", float);
    let res = float.split_off(prev_ind);
    integers.push('.');
    integers.extend(float.chars());
    integers.push('(');
    integers.extend(res.chars());
    integers.push(')');
    //println!("{}", integers);
    integers
}

/// This is the solution to the problem 167. Two Sum II - Input Array Is Sorted.
/// 
/// This is the **brutal solution** with O(n^2) time complexity. It is not recommended to use this function.
pub fn two_sum_brutal(numbers: Vec<i32>, target: i32) -> Vec<i32> {
    let n = numbers.len();
    for i in 0..n {
        let diff = target - numbers[i];
        for j in (i+1)..n {
            if diff == numbers[j] {
                return vec![i as i32+1, j as i32+1];
            }
        }
    }
    unreachable!()
}

/// This is the solution to the problem 167. Two Sum II - Input Array Is Sorted.
pub fn two_sum(numbers: Vec<i32>, target: i32) -> Vec<i32> {
    let n = numbers.len();
    let (mut p, mut q) = (0, n-1);
    while p < q {
        let curr = numbers[p] + numbers[q];
        if curr > target {
            q -= 1;
        } else if curr < target {
            p += 1;
        } else {
            return vec![p as i32 + 1, q as i32 + 1];
        }
    }
    unreachable!()
}

/// This is the solution to the problem 168. Excel Sheet Column Title.
pub fn convert_to_title(column_number: i32) -> String {
    let mut ans = Vec::new();
    let mut curr = column_number-1;
    while curr >= 0 {
        let (q, r) = (curr / 26, curr % 26);
        println!("received q={}, r={}", q, r);
        let ch = (r as u8 + 'A' as u8) as char;
        ans.push(ch);
        curr = q - 1;
    }
    ans.into_iter().rev().collect()
}

/// This is the solution to the problem 169. Majority Element.
/// 
/// - Time complexity: O(n)
/// - Space complexity: O(1)
pub fn majority_element(nums: Vec<i32>) -> i32 {
    let mut cnt = 0;
    let mut candidate = 0;
    for i in nums.into_iter() {
        if cnt == 0 {
            candidate = i;
        }
        if i == candidate {
            cnt += 1;
        } else {
            cnt -= 1;
        }
    }
    candidate
}

/// This is the solution to the problem 172. Factorial Trailing Zeroes.
pub fn trailing_zeroes(n: i32) -> i32 {
    let mut cnt_5 = 0;
    let mut curr_5 = 5;
    while n >= curr_5 {
        let q = n / curr_5;
        cnt_5 += q;
        curr_5 *= 5;
    }
    cnt_5
}

/// This is the solution to the problem 174. Dungeon Game.
pub fn calculate_minimum_hp(dungeon: Vec<Vec<i32>>) -> i32 {
    let (m, n) = (dungeon.len(), dungeon[0].len());
    let mut dp = vec![vec![0; n]; m];
    for i_rev in (0..m).rev() {
        for j_rev in (0..n).rev() {
            let temp = if i_rev != m-1 && j_rev != n-1 {
                -dungeon[i_rev][j_rev] + dp[i_rev+1][j_rev].min(dp[i_rev][j_rev+1])
            } else if i_rev == m-1 && j_rev != n-1 {
                -dungeon[i_rev][j_rev] + dp[i_rev][j_rev+1]
            } else if i_rev != m-1 && j_rev == n-1 {
                -dungeon[i_rev][j_rev] + dp[i_rev+1][j_rev]
            } else {
                -dungeon[i_rev][j_rev]
            };
            dp[i_rev][j_rev] = temp.max(0);
        }
    }
    //println!("dp:{:?}", dp);
    dp[0][0] + 1
}

/// This is the inner comparison logic used in the solution to the problem 179. Largest Number. 
/// 
/// Note that it might not be efficient because ie explicitly concstruct the concatenated strings and leads to memory allocation.
fn custom_cmp_1(a: &str, b: &str) -> Ordering {
    let ab: Vec<u8> = [a.as_bytes().to_owned(), b.as_bytes().to_owned()].concat();
    let ba: Vec<u8> = [b.as_bytes().to_owned(), a.as_bytes().to_owned()].concat();
    for (i, j) in ab.into_iter().zip(ba.into_iter()) {
        if i > j {
            return Ordering::Less;
        } else if i < j {
            return Ordering::Greater;
        }
    }
    return Ordering::Equal;
}

/// This is the solution to the problem 179. Largest Number.
pub fn largest_number_1(nums: Vec<i32>) -> String {
    let is_all_zero = nums.iter().map(|x| *x == 0).fold(true, |acc, val| acc && val);
    if is_all_zero {
        return "0".to_string();
    }
    let mut nums_str: Vec<String> = nums.into_iter().map(|v| v.to_string()).collect();
    nums_str.sort_by(|a, b| custom_cmp_1(a, b));
    let ans: String = nums_str.into_iter().collect();
    ans
}

/// This is the inner comparison logic used in the solution to the problem 179. Largest Number.
fn custom_cmp(a: &[u8], b: &[u8]) -> Ordering {
    let (n_a, n_b) = (a.len(), b.len());
    let mut i = 0;
    while i < n_a + n_b {
        let (ai, bi) = (a[i % n_a], b[i % n_b]);
        if ai > bi {
            return Ordering::Less;
        } else if ai < bi {
            return Ordering::Greater;
        }
        i += 1;
    }
    return Ordering::Equal;
}

/// This is the solution to the problem 179. Largest Number.
pub fn largest_number(nums: Vec<i32>) -> String {
    let mut nums_str: Vec<String> = nums.into_iter().map(|v| v.to_string()).collect();
    nums_str.sort_by(|a, b| custom_cmp(a.as_bytes(), b.as_bytes()));
    let ans: String = nums_str.into_iter().collect();
    for c in ans.chars() {
        if c != '0' {
            return ans;
        }
    }
    return "0".into();
}

/// This is the solution to the problem 187. Repeated DNA Sequences.
/// 
/// In this solution, we use [u64] to encode the DNA sequence. The hashmap is used to record the second occurrence of a certain 10-letter DNA piece. If this is the first time we encounter this piece, we insert a None value into the hashmap. If we encounter it again, we record the index of the first letter in the hashmap. In the end, we collect all the pieces that have been recorded in the hashmap.
pub fn find_repeated_dna_sequences(s: String) -> Vec<String> {
    let n = s.len();
    if n < 10 {
        return Vec::new();
    }
    let mut record = HashMap::new();
    let mut init = 0;
    for i in 0..10 {
        let p: u64 = match s.as_bytes()[i] as char {
            'A' => 1,
            'C' => 2,
            'G' => 3,
            'T' => 4,
            _ => 0
        };
        init += p * 10u64.pow(9 - i as u32);
    }
    //println!("Init as {}", init);
    record.insert(init, None);
    for j in 10..n {
        let p: u64 = match s.as_bytes()[j] as char {
            'A' => 1,
            'C' => 2,
            'G' => 3,
            'T' => 4,
            _ => 0
        };
        let curr = (init % 1e9 as u64) * 10 + p;
        //println!("This is {} for testing", curr);
        if let Some(val) = record.get_mut(&curr) {
            if val.is_none() {
                let _ = val.insert(j-9);
            }
        } else {
            record.insert(curr, None);
        }
        init = curr;
    }
    //println!("{:?}", record);
    let mut ans = Vec::new();
    for (_k, v) in record.into_iter() {
        if let Some(val) = v {
            ans.push(s.as_bytes()[val..val+10].iter().map(|ch| *ch as char).collect::<String>());
        }
    }
    ans
}

/// This is the solution to the problem 187. Repeated DNA Sequences. In this version, we use [String] as the key of the hashmap directly, thus leading to more complexity in time and space. The previous version is more efficient.
pub fn find_repeated_dna_sequences_2(s: String) -> Vec<String> {
    let n = s.len();
    if n < 10 {
        return Vec::new();
    }
    let mut record = HashMap::new();
    let mut init: VecDeque<char> = s.as_bytes()[0..10].iter().map(|x| *x as char).collect();
    record.insert(init.iter().collect::<String>(), None);
    for j in 10..n {
        init.pop_front();
        init.push_back(s.as_bytes()[j] as char);
        let curr = init.iter().collect::<String>();
        if let Some(val) = record.get_mut(&curr) {
            if val.is_none() {
                let _ = val.insert(j-9);
            }
        } else {
            record.insert(curr, None);
        }
    }
    let mut ans = Vec::new();
    for (k, v) in record.into_iter() {
        if let Some(_val) = v {
            ans.push(k);
        }
    }
    ans
}

/// This is the solution to the problem 188. Best Time to Buy and Sell Stock IV.
pub fn max_profit(k: i32, prices: Vec<i32>) -> i32 {
    let n = prices.len();
    let mut dp = vec![vec![0; n]; k as usize+1];
    for j in 1..=(k as usize) {
        let mut min_price = prices[0];
        for i in 1..n {
            min_price = min_price.min(prices[i] - dp[j - 1][i - 1]);
            dp[j][i] = dp[j][i - 1].max(prices[i] - min_price);
        }
    }
    //println!("{dp:?}");
    dp[k as usize][n - 1]
}

/// This is the solution to the problem 189. Rotate Array.
/// 
/// In this solution, we use a clone of the original array to store the rotated values. The time complexity is O(n) and the space complexity is O(n).
pub fn rotate(nums: &mut Vec<i32>, k: i32) {
    let n = nums.len();
    let rot = k as usize % n;
    if rot == 0 {
        return;
    }
    let nums_clone = nums.clone();
    for (id, i) in nums.iter_mut().enumerate() {
        let ind = (n + id - rot) % n;
        *i = nums_clone[ind]
    }
}

/// This is the solution to the problem 189. Rotate Array.
/// 
/// This version only does the rotation in-place, with O(1) space complexity.
pub fn rotate_1(nums: &mut Vec<i32>, k: i32) {
    let n = nums.len();
    let rot = k as usize % n;
    if rot == 0 {
        return;
    }
    nums[n-rot..n].reverse();
    nums[0..n-rot].reverse();
    nums.reverse();
}

/// This is the solution to the problem 190. Reverse Bits.
pub fn reverse_bits(mut n: i32) -> i32 {
    let mut res = 0i32;
    for _ in 0..32 {
        res = (res << 1) | (n & 1);
        n >>= 1
    }
    res
}

pub fn reverse_bits_1(n: i32) -> i32 {
    n.reverse_bits()
}

/// This is the solution to the problem 191. Number of 1 Bits.
pub fn hamming_weight(mut n: i32) -> i32 {
    let mut res = 0;
    for _ in 0..32 {
        res += n & 1;
        n >>= 1
    }
    res
}

pub fn hamming_weight_1(n: i32) -> i32 {
    n.count_ones() as i32
}

/// This is the solution to the problem 198. House Robber.
pub fn rob(nums: Vec<i32>) -> i32 {
    let n = nums.len();
    let mut prev = (nums[0],0);
    for i in 1..n {
        prev = (prev.1 + nums[i], prev.0.max(prev.1));
    }
    prev.0.max(prev.1)
}

#[cfg(test)]
mod test_module {
    use super::*;

    #[test]
    fn test_max_points() {
        let points: Vec<Vec<i32>> = vec![vec![1, 1], vec![2, 2], vec![3, 3]];
        assert_eq!(max_points(points), 3);
    }

    #[test]
    fn test_max_points_2() {
        let points: Vec<Vec<i32>> = vec![vec![1, 1], vec![3, 2], vec![5, 3], vec![4, 1], vec![2, 3], vec![1, 4]];
        assert_eq!(max_points(points), 4);
    }

    #[test]
    fn test_eval_rpn() {
        let tokens: Vec<String> = vec!["2".to_string(), "1".to_string(), "+".to_string(), "3".to_string(), "*".to_string()];
        assert_eq!(eval_rpn(tokens), 9);
    }

    #[test]
    fn test_eval_rpn_2() {
        let tokens: Vec<String> = vec!["4".to_string(), "13".to_string(), "5".to_string(), "/".to_string(), "+".to_string()];
        assert_eq!(eval_rpn(tokens), 6);
    }

    #[test]
    fn test_reverse_words() {
        let s: String = " the sky is blue ".to_string();
        assert_eq!("blue is sky the".to_string(), reverse_words(s));
    }

    #[test]
    fn test_find_min() {
        let v_test = vec![7,8,9,9,9,9,9,9,9,10,0,0,1,2,2,7];
        assert_eq!(find_min_2(v_test), 0);
    }
    
    #[test]
    fn test_find_min_2() {
        let v_test = vec![9,9,9,0,1];
        assert_eq!(find_min_2(v_test), 0);
    }

    #[test]
    fn test_find_peak_element() {
        let nums: Vec<i32> = vec![1, 0, 1, 3, 0, 3, 4];
        println!("{}", find_peak_element(nums));
    }

    #[test]
    fn test_maximum_gap() {
        let nums = vec![4,3,7,8,9,16,0,11];
        assert_eq!(5, maximum_gap(nums));
    }

    #[test]
    fn test_compare_version() {
        let version1: String = "1.2".to_string();
        let version2: String = "1.10".to_string();
        assert_eq!(-1, compare_version(version1, version2));
    }

    #[test]
    fn test_excel_columns_conversion() {
        assert_eq!(convert_to_title(701), String::from("ZY"))
    }

    #[test]
    fn test_excel_columns_conversion_2() {
        assert_eq!(String::from("A"), convert_to_title(1))
    }

    #[test]
    fn test_trailing_zeros() {
        assert_eq!(9, trailing_zeroes(40))
    }

    #[test]
    fn test_dungeon_game() {
        let dungeon = vec![vec![-2,-3,3],vec![-5,-10,1],vec![10,30,-5]];
        assert_eq!(calculate_minimum_hp(dungeon), 7)
    }

    #[test]
    fn test_custom_cmp() {
        assert_eq!(custom_cmp("454".as_bytes(), "7".as_bytes()), Ordering::Greater)
    }

    #[test]
    fn test_is_all_zero() {
        let v = vec![0,0,0,2,0];
        let b = v.into_iter().map(|x| x == 0).fold(true, |acc, val| acc && val);
        assert_ne!(b, true);
    }

    #[test]
    fn test_custom_largest_number() {
        assert_eq!(largest_number(vec![454, 7]), "7454".to_string())
    }

    #[test]
    fn test_repeated_dna_sequence() {
        let expected = vec!["AAAAACCCCC".to_string(),"CCCCCAAAAA".to_string()];
        assert_eq!(find_repeated_dna_sequences_2("AAAAACCCCCAAAAACCCCCCAAAAAGGGTTT".into()), expected)
    }

    #[test]
    fn test_rotate_array() {
        let mut for_testing = vec![1,2,3,4,5,6,7,8,9,10,11,12,13];
        rotate_1(&mut for_testing, 5);
        println!("{for_testing:?}");
    }
}

#[cfg(test)]
mod test_fraction_to_decimal_dedicated {
    use super::fraction_to_decimal;

    #[test]
    fn test_fraction_to_decimal() {
        assert_eq!(fraction_to_decimal(1, 7), String::from("0.(142857)"));
    }

    #[test]
    fn test_fraction_to_decimal_2() {
        assert_eq!(fraction_to_decimal(-1, -7), String::from("0.(142857)"));
    }

    #[test]
    fn test_fraction_to_decimal_3() {
        assert_eq!(fraction_to_decimal(13, 7), String::from("1.(857142)"));
    }

    #[test]
    fn test_fraction_to_decimal_4() {
        assert_eq!(fraction_to_decimal(14, 7), String::from("2"));
    }

    #[test]
    fn test_fraction_to_decimal_5() {
        assert_eq!(fraction_to_decimal(2, 1), String::from("2"));
    }
}

#[cfg(test)]
mod test_house_robber_dedicated {
    use super::rob;

    #[test]
    fn test_1() {
        let nums: Vec<i32> = vec![1, 2, 3, 1];
        assert_eq!(rob(nums), 4);
    }

    #[test]
    fn test_2() {
        let for_testing = vec![2,1,1,9,1];
        assert_eq!(rob(for_testing), 11);
    }

    #[test]
    fn test_3() {
        let nums: Vec<i32> = vec![2, 7, 9, 3, 1];
        assert_eq!(rob(nums), 12);
    }
}