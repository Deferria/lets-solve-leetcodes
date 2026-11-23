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
}