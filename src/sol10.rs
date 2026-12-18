#![allow(dead_code, unused_imports)]

use std::collections::{HashMap, HashSet};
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