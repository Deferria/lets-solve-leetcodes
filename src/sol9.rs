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
}