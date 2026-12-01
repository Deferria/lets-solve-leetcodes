use std::collections::HashMap;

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
/// [WARNING] This is the **brutal solution** with O(n^2) time complexity. It is not recommended to use this function.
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