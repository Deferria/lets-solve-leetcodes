#![allow(dead_code, unused_imports)]

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::hash::{Hash, Hasher};
use std::rc::Rc;
use std::cell::{RefCell, RefMut};

use crate::collections::ListNode;

#[derive(Debug)]
/// This is the solution to the problem 155. Min Stack. The structure is designed to support push, pop, top, and retrieving the minimum element in constant time.
struct MinStack {
    stack: Vec<i32>,
    minimal: Vec<i32>
}

impl MinStack {
    fn new() -> Self {
        Self { stack: Vec::new(), minimal: Vec::new() }
    }
    
    fn push(&mut self, value: i32) {
        self.stack.push(value);
        if let Some(p) = self.minimal.last() {
            if value <= *p {
                self.minimal.push(value);
            }
        } else {
            self.minimal.push(value);
        }
    }
    
    fn pop(&mut self) {
        if let Some(v) = self.stack.pop() {
            if let Some(m) = self.minimal.last() {
                if *m == v {
                    self.minimal.pop();
                }
            }
        }
    }
    
    fn top(&self) -> i32 {
        *self.stack.last().unwrap()
    }
    
    fn get_min(&self) -> i32 {
        *self.minimal.last().unwrap()
    }
}

#[derive(Debug, Clone)]
struct PseudoTrie {
    items: HashSet<String>
}

impl PseudoTrie {

    fn new() -> Self {
        Self { items: HashSet::new() }
    }
    
    fn insert(&mut self, word: String) {
        self.items.insert(word);
    }
    
    fn search(&self, word: String) -> bool {
        if let Some(_) = self.items.get(&word) { true } else { false }
    }
    
    fn starts_with(&self, prefix: String) -> bool {
        for w in self.items.iter() {
            if w.starts_with(&prefix) {
                return true;
            }
        }
        false
    }
}

#[derive(Debug, Clone)]
struct Trie {
    edges: HashMap<(usize, u8), usize>,
    cnt: usize,
    ending: HashSet<usize>
}

impl Trie {
    fn new() -> Self {
        Self { edges: HashMap::new(), cnt: 0, ending: HashSet::new() }
    }

    fn insert(&mut self, word: String) {
        let charlist = word.as_bytes();
        let n = charlist.len();
        let mut pos = 0;
        for i in 0..n {
            if let Some(&val) = self.edges.get(&(pos, charlist[i])) {
                pos = val;
            } else {
                self.edges.insert((pos, charlist[i]), self.cnt+1);
                self.cnt += 1;
                pos = self.cnt;
            }
            if i == n-1 {
                self.ending.insert(pos);
            }
        }
    }

    fn search_next(&self, curr: usize, ch: char) -> Option<(usize, bool)> {
        if let Some(&dst) = self.edges.get(&(curr, ch as u8)) {
            Some((dst, self.ending.contains(&dst)))
        } else {
            None
        }
    }

    fn search(&self, word: String) -> bool {
        let mut word_iter = word.chars();
        let mut pos = 0;
        while let Some(c) = word_iter.next() {
            if let Some(&dst) = self.edges.get(&(pos, c as u8)) {
                pos = dst;
            } else {
                return false;
            }
        }
        self.ending.contains(&pos)
    }

    fn starts_with(&self, prefix: String) -> bool {
        let mut pref_iter = prefix.chars();
        let mut pos = 0;
        while let Some(c) = pref_iter.next() {
            if let Some(&dst) = self.edges.get(&(pos, c as u8)) {
                pos = dst;
            } else {
                return false;
            }
        }
        true
    }

    fn disp(&self) {
        for (&(src, ch), &dst) in self.edges.iter() {
            println!("({}, {}) => ({})", src, ch as char, dst);
        }
    }
}

/// This is the solution to the LeetCode problem 212. Word Search II. Given an m x n board of characters and a list of strings words, return all words on the board. Each word must be constructed from letters of sequentially adjacent cells, where adjacent cells are horizontally or vertically neighboring. The same letter cell may not be used more than once in a word.
/// 
/// A Trie data structure is used for O(1) search of the next character. The backtracking algorithm is used to find the words in the board.
pub fn find_words(mut board: Vec<Vec<char>>, words: Vec<String>) -> Vec<String> {
    let mut trie = Trie::new();
    let mut res = HashSet::with_capacity(words.len());
    let mut path = String::new();
    for w in words.into_iter() {
        trie.insert(w);
    }
    // backtracking...
    let (m, n) = (board.len(), board[0].len());
    let (mut p, mut q) = (0, 0);
    while p < m {
        find_word_backtracking(&trie, &mut board, &mut path, &mut res, Some(p), Some(q), 0);
        (p, q) = if q == n-1 { (p+1, 0) } else { (p, q+1) };
    }
    res.into_iter().collect()
}

fn find_word_backtracking(word_ref: &Trie, board: &mut Vec<Vec<char>>, path: &mut String, res: &mut HashSet<String>, p1: Option<usize>, q1: Option<usize>, key: usize) {
    let (m, n) = (board.len(), board[0].len());
    if let Some(p) = p1 && let Some(q) = q1 {
        if p >= m || q >= n { return; }
        let temp = board[p][q];
        if temp == '\t' { return; }
        path.push(temp);
        board[p][q] = '\t';
        let query = word_ref.search_next(key, temp);
        if let Some((dst, is_ok)) = query {
            if is_ok {
                res.insert(path.to_owned()); 
            }
            find_word_backtracking(word_ref, board, path, res, Some(p+1), Some(q), dst);
            find_word_backtracking(word_ref, board, path, res, Some(p), Some(q+1), dst);
            find_word_backtracking(word_ref, board, path, res, p.checked_sub(1), Some(q), dst);
            find_word_backtracking(word_ref, board, path, res, Some(p), q.checked_sub(1), dst);
        }
        path.pop();
        board[p][q] = temp;
    }
}

/// This is the solution to the LeetCode problem 216. Combination Sum III. 
pub fn combination_sum3(k: i32, n: i32) -> Vec<Vec<i32>> {
    let mut path = Vec::new();
    let mut res = Vec::new();
    combination_sum_recursive(k, n, &mut path, &mut res, 1);
    res
}

fn combination_sum_recursive(k: i32, diff: i32, path: &mut Vec<i32>, res: &mut Vec<Vec<i32>>, curr: i32) {
    if diff == 0 && k == 0 {
        res.push(path.to_owned());
        return;
    }
    for i in curr..10 {
        if k == 0 || i > diff { return; }
        path.push(i);
        combination_sum_recursive(k-1, diff - i, path, res, i + 1);
        path.pop();
    }
}

pub fn combination_sum3_2(k: i32, n: i32) -> Vec<Vec<i32>> {
    let mut init = (0..k).map(|x| 2u32.pow(x as u32)).sum::<u32>();
    let mut res = Vec::new();
    let end = init << (9-k);
    while init <= end {
        if init.count_ones() == k as u32 {
            let mut ans = Vec::new();
            for i in 0..9 {
                if init & (1 << i) == (1 << i) {
                    ans.push(i+1);
                }
            }
            if ans.iter().sum::<i32>() == n { res.push(ans); }
        }
        init += 1;
    }
    res
}

trait TrieSearch {
    fn do_trie_search_inner(&self, word: &str) -> bool;
}

impl TrieSearch for Trie {
    fn do_trie_search_inner(&self, word: &str) -> bool {
        self.search(word.to_owned())
    }
}

impl TrieSearch for PseudoTrie {
    fn do_trie_search_inner(&self, word: &str) -> bool {
        self.search(word.to_owned())
    }
}

fn trie_search(trie: &impl TrieSearch, wd: &str) -> bool {
    trie.do_trie_search_inner(wd)
}

/// This is the solution to the LeetCode problem 203. Remove Linked List Elements. Given the head of a linked list and an integer val, remove all the nodes of the linked list that has Node.val == val, and return the new head.
pub fn remove_elements(head: Option<Box<ListNode>>, val: i32) -> Option<Box<ListNode>> {
    let mut dummy = Box::new(ListNode::new(i32::MAX));
    let mut tail = &mut dummy;
    let mut reader = head;
    while reader.as_ref().is_some() {
        let v = reader.as_ref().unwrap().val;
        let temp = reader.as_mut().unwrap().next.take();
        if v != val {
            tail.next = reader.take();
            tail = tail.next.as_mut().unwrap();
        }
        reader = temp;
    }
    dummy.next
}

/// This is the solution to the LeetCode problem 206. Reverse Linked List. Given the head of a singly linked list, reverse the list, and return the reversed list.
/// 
/// In this implamentation, we build a new linked list in the reversed order. The time complexity is O(n) and the space complexity is O(n).
pub fn reverse_list_1(head: Option<Box<ListNode>>) -> Option<Box<ListNode>> {
    let mut reversed = None;
    let mut curr = head;
    while curr.as_ref().is_some() {
        let vl = curr.as_ref().unwrap().val;
        let temp = curr.as_mut().unwrap().next.take();
        let new_node = Box::new(ListNode{ val: vl, next: reversed.take() });
        let _n = reversed.insert(new_node);
        curr = temp;
    }
    reversed
}

/// This is the solution to the LeetCode problem 206. Reverse Linked List. Given the head of a singly linked list, reverse the list, and return the reversed list.
/// 
/// In this implamentation, we reverse the linked list in place. The time complexity is O(n) and the space complexity is O(1).
pub fn reverse_list(head: Option<Box<ListNode>>) -> Option<Box<ListNode>> {
    let mut reversed = None;
    let mut curr = head;
    while curr.as_ref().is_some() {
        let temp = curr.as_mut().unwrap().next.take();
        curr.as_mut().unwrap().next = reversed.take();
        reversed = curr.take();
        curr = temp;
    }
    reversed
}

/// This is the solution to the LeetCode problem 213. House Robber II. 
pub fn rob(nums: Vec<i32>) -> i32 {
    let n = nums.len();
    if n == 1 { return nums[0]; }
    rob_oneside(&nums[0..n-1]).max(rob_oneside(&nums[1..n]))
}

fn rob_oneside(nums: &[i32]) -> i32 {
    let n = nums.len();
    let mut prev = (nums[0],0);
    for i in 1..n {
        prev = (prev.1 + nums[i], prev.0.max(prev.1));
    }
    prev.0.max(prev.1)
}

/// This is the solution to the LeetCode problem 214. Shortest Palindrome. Given a string s, you are allowed to convert it to a palindrome by adding characters in front of it. Find and return the shortest palindrome you can find by performing this transformation.
/// 
/// We use explicit hash calculation to realize **O(n) preprocessing in one pass** and **O(1) query** of the longest prefix which is also a palindrome. Rolling update of the hash is used to avoid O(n) space complexity.
/// 
/// - Time Complexity: O(n)
/// - Space Complexity: O(1)
pub fn shortest_palindrome(s: String) -> String {
    let s_char = s.as_bytes();
    let n = s_char.len();
    let (mut hash1, mut hash2) = (0, 0);
    const P: i128 = 1000_000_000_000_000_000i128 + 51;
    let x = 4525344576845;
    let mut xi = 1;
    let mut longest = 0;
    for i in 1..n+1 {
        hash1 = (hash1 + s_char[i-1] as i128 * xi) % P;
        hash2 = (hash2 * x + s_char[i-1] as i128) % P;
        xi *= x;
        xi %= P;
        if hash1 == hash2 {
            longest = longest.max(i);
        }
    }
    if longest == n { return s; }
    let mut s_prefix = s_char[longest..n].iter().map(|u| *u as char).rev().collect::<String>();
    s_prefix.extend(s.chars());
    s_prefix
}

/// This is the solution to the LeetCode problem 217. Contains Duplicate. Given an integer array nums, return true if any value appears at least twice in the array, and return false if every element is distinct.
/// 
/// - Time Complexity: O(n log n) due to sorting.
/// - Space Complexity: O(1) if we ignore the space used by sorting.
pub fn contains_duplicate(mut nums: Vec<i32>) -> bool {
    nums.sort_unstable();
    for i in 0..nums.len()-1 {
        if nums[i] == nums[i+1] {
            return true;
        }
    }
    false
}

/// This is another implementation of the LeetCode problem 217. Contains Duplicate.
pub fn contains_duplicate_1(nums: Vec<i32>) -> bool {
    let mut memo = HashSet::new();
    for int in nums.into_iter() {
        if memo.contains(&int) { return true; } else { memo.insert(int); }
    }
    false
}

/// This is another implementation of the LeetCode problem 217. Contains Duplicate. It combines the insert and containing check in one pass.
pub fn contains_duplicate_2(nums: Vec<i32>) -> bool {
    let mut memo = HashSet::new();
    for int in nums.into_iter() {
        if !memo.insert(int) { return true; }
    }
    false
}

/// This is another implementation of the LeetCode problem 217. Contains Duplicate. It's the most concise but the least efficient one for it constructs the deduplicated [HashSet] explicitly.
pub fn contains_duplicate_3(nums: Vec<i32>) -> bool {
    let memo: HashSet<&i32> = HashSet::from_iter(nums.iter());
    memo.len() == nums.len()
}

/// This is the solution to the LeetCode problem 218. The Skyline Problem. 
pub fn get_skyline(buildings: Vec<Vec<i32>>) -> Vec<Vec<i32>> {
    let mut action = Vec::with_capacity(buildings.len() * 2);
    for v in buildings.into_iter() {
        let (vbegin, vend) = (v[0], v[1]);
        action.push((vbegin, -v[2]));
        action.push((vend, v[2]));
    }
    action.sort_unstable();
    let mut heights = BTreeMap::new();
    let mut ans = Vec::new();
    let mut prev = 0;
    heights.insert(0, 1);
    for (i, h) in action.into_iter() {
        if h < 0 {
            *heights.entry(-h).or_insert(0) += 1;
        } else if let Some(cnt) = heights.get_mut(&h) {
            *cnt -= 1;
            if *cnt == 0 {
                heights.remove(&h);
            }
        }
        let curr = *heights.keys().next_back().unwrap();
        if curr != prev {
            prev = curr;
            ans.push(vec![i, curr]);
        }
    }
    ans
}

/// This is the solution to the LeetCode problem 219. Contains Duplicate II. Given an integer array nums and an integer k, return true if there are two distinct indices i and j in the array such that nums[i] == nums[j] and abs(i - j) <= k.
pub fn contains_nearby_duplicate(nums: Vec<i32>, k: i32) -> bool {
    let mut cnt = HashMap::with_capacity(nums.len());
    for (id, i) in nums.into_iter().enumerate() {
        let cnt_ref = cnt.entry(i).or_insert(usize::MAX);
        if *cnt_ref != usize::MAX && id - *cnt_ref <= k as usize {
            return true;
        }
        *cnt_ref = id;
    }
    false
}

/// This is the solution to the LeetCode problem 220. Contains Duplicate III. Given an integer array nums and two integers indexDiff and valueDiff, return true if there are two distinct indices i and j in the array such that abs(nums[i] - nums[j]) <= valueDiff and abs(i - j) <= indexDiff.
/// 
/// In this implementation, we use a [BTreeSet] to maintain a sliding window of size indexDiff because it provides sorted order and the facilities of range queries.
/// 
/// - Time Complexity: O(n log k) where n is the length of nums and k is indexDiff.
/// - Space Complexity: O(k) where k is indexDiff (due to the memory usage of the sliding window).
pub fn contains_nearby_almost_duplicate(nums: Vec<i32>, index_diff: i32, value_diff: i32) -> bool {
    let k = index_diff as usize;
    let mut set = BTreeSet::new();
    let n = nums.len();
    for i in 0..n {
        if i > k { set.remove(&nums[i-k-1]); }
        if set.range(nums[i]-value_diff..nums[i]+value_diff+1).into_iter().count() > 0 { return true; }
        set.insert(nums[i]);
    }
    false
}

/// This is another implementation of the LeetCode problem 220. Contains Duplicate III. In this version, we put the numbers into buckets (a [HashMap] indexed by the bucket ID) of size value_diff + 1. If two numbers are in the same bucket, they are guaranteed to be within value_diff of each other. We also check the neighboring buckets for potential candidates.
/// 
/// - Time Complexity: O(n) where n is the length of nums.
/// - Space Complexity: O(k) where k is indexDiff (due to the memory usage of the sliding window).
pub fn contains_nearby_almost_duplicate_1(nums: Vec<i32>, index_diff: i32, value_diff: i32) -> bool {
    let k = index_diff as usize;
    let mut collection: HashMap<i32, i32> = HashMap::with_capacity(k);
    for (i, &cur) in nums.iter().enumerate() {
        let key = if cur >= 0 { cur / (value_diff + 1) } else { cur / (value_diff + 1) - 1};
        if i > k {
            let key_temp = if nums[i-k-1] >= 0 { nums[i-k-1] / (value_diff + 1) } else { nums[i-k-1] / (value_diff + 1) - 1 };
            collection.remove(&key_temp);
        }
        if collection.contains_key(&key) { return true; }
        if let Some(&v) = collection.get(&(key-1)) && cur-v <= value_diff { return true; }
        if let Some(&v) = collection.get(&(key+1)) && v-cur <= value_diff { return true; }
        collection.insert(key, cur);
        //println!("Map: {:?}", collection);
    }
    false
}

/// This is the solution to the LeetCode problem 215. Kth Largest Element in an Array. Given an integer array nums and an integer k, return the kth largest element in the array.
pub fn find_kth_largest(nums: Vec<i32>, k: i32) -> i32 {
    find_kth_largest_inner(&nums, k)
}

fn find_kth_largest_inner(nums: &[i32], k: i32) -> i32 {
    //println!("This is to find {}-th in {:?}", k, nums);
    let cur = nums[0];
    let less_than = nums.iter().filter(|&&x| x < cur).copied().collect::<Vec<_>>();
    let more_than = nums.iter().filter(|&&x| x > cur).copied().collect::<Vec<_>>();
    let mids = nums.iter().filter(|&&x| x == cur).count() as i32;
    if k as usize <= more_than.len() {
        find_kth_largest_inner(more_than.as_slice(), k)
    } else if let x = k - more_than.len() as i32 - mids && x > 0 {
        find_kth_largest_inner(less_than.as_slice(), x)
    } else {
        cur
    }
}

/// This is another implementation of the LeetCode problem 215. Kth Largest Element in an Array. It uses the built-in [select_nth_unstable] method to find the k-th largest element in O(n) time on average, thus very efficient and simple.
pub fn find_kth_largest_1(mut nums: Vec<i32>, k: i32) -> i32 {
    let n = nums.len();
    *nums.select_nth_unstable(n - k as usize).1
}

#[cfg(test)]
mod test_module {
    use super::*;

    #[test]
    fn test_minstack() {
        let mut obj = MinStack::new();
        obj.push(1);
        obj.push(4);
        obj.pop();
        obj.pop();
        obj.push(7);
        obj.push(3);
        obj.push(6);
        let ret_3: i32 = obj.top();
        let ret_4: i32 = obj.get_min();
        assert_eq!(ret_3, 6);
        assert_eq!(ret_4, 3);
    }

    #[test]
    fn test_pseudotrie() {
        let mut trie = PseudoTrie::new();
        trie.insert("apple".into());
        println!("{:?}", trie)
    }

    #[test]
    fn test_trie() {
        let mut trie = Trie::new();
        trie.insert("apple".into());
        trie.insert("astra".into());
        trie.insert("ast".into());
        //println!("{:?}", trie)
        //trie.disp();
        //assert_eq!(true, trie.starts_with("app".into()), "Test 1 fails");
        //assert_eq!(false, trie.starts_with("apt".into()), "Test 2 fails");
        //assert_eq!(true, trie.starts_with("apple".into()), "Test 3 fails");
        //assert_eq!(true, trie.search("apple".into()), "Test 4 fails");
        //assert_eq!(false, trie.search("appl".into()), "Test 5 fails");
        assert_eq!(trie_search(&trie, "astr"), false);
    }

    #[test]
    fn test_word_search() {
        let board: Vec<Vec<char>> = vec![vec!['o', 'a', 'a', 'n'], vec!['e', 't', 'a', 'e'], vec!['i', 'h', 'k', 'r'], vec!['i', 'f', 'l', 'v']];
        let words: Vec<String> = vec!["oath".to_string(), "pea".to_string(), "eat".to_string(), "rain".to_string()];
        let res = find_words(board, words);
        println!("{:?}", res);
    }

    #[test]
    fn test_word_search_1() {
        let board: Vec<Vec<char>> = vec![vec!['o', 'a', 'a', 'n'], vec!['e', 't', 'a', 'e'], vec!['i', 'h', 'k', 'r'], vec!['i', 'f', 'l', 'v']];
        let words: Vec<String> = vec!["oa".to_string(), "oaa".to_string(), "eat".to_string(), "rain".to_string()];
        let res = find_words(board, words);
        println!("{:?}", res);
    }

    #[test]
    fn test_shortest_par() {
        let testing = shortest_palindrome("abcd".into());
        println!("{}", testing);
    }

    #[test]
    fn test_shortest_par_1() {
        let testing = shortest_palindrome("cabcdd".into());
        println!("{}", testing);
    }

    #[test]
    fn test_combination_sum_iii() {
        assert_eq!(vec![vec![1,2,4]], combination_sum3_2(3, 7));
    }

    #[test]
    fn test_combination_sum_iii_2() {
        assert_eq!(vec![vec![1,2,3,4,5,6,7,8,9]], combination_sum3_2(9, 45));
    }

    #[test]
    fn test_contains_nearby_duplicate() {
        assert_eq!(false, contains_nearby_duplicate(vec![4,5,8,4,5,8], 2))
    }

    #[test]
    fn test_contains_nearby_duplicate_2() {
        assert_eq!(true, contains_nearby_duplicate(vec![1,1,0,1], 3))
    }

    #[test]
    fn test_contains_nearby_duplicate_almost() {
        assert_eq!(false, contains_nearby_almost_duplicate_1(vec![1,5,9,1,5,9], 2, 3))
    }

    #[test]
    fn test_contains_nearby_duplicate_almost_2() {
        assert_eq!(true, contains_nearby_almost_duplicate_1(vec![1,5,9,1,5,9], 3, 0))
    }

    #[test]
    fn test_quick_select() {
        assert_eq!(find_kth_largest([3,2,3,1,2,4,5,5,6].into(), 4), 4);
    }
}

#[cfg(test)]
mod test_list_nodes {
    use super::*;

    #[test]
    fn test_reverse_list() {
        let arr = [1,2,3,5,4];
        let lst = ListNode::from_vec(&arr);
        let ans = reverse_list(lst);
        dbg!(ans);
    }
}