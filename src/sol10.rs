#![allow(dead_code)]

use crate::collections::ListNode;

#[derive(Debug)]
/// This is the solution to the problem 155. Min Stack. The structure is designed to support push, pop, top, and retrieving the minimum element in constant time.
struct MinStack {
    stack: Vec<i32>,
    minimal: Vec<i32>
}

impl MinStack {
    fn new() -> Self {
        MinStack { stack: Vec::new(), minimal: Vec::new() }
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