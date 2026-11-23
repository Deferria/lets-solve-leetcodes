use crate::collections::ListNode;

/// This is the solution to leetcode problem 83. Remove Duplicates from Sorted List.
pub fn delete_duplicates(head: Option<Box<ListNode>>) -> Option<Box<ListNode>> {
    let mut dummy = Box::new(ListNode {
        val: i32::MAX,
        next: head,
    });
    let mut tl = &mut dummy;
    let mut curr = i32::MAX;
    while let Some(node) = tl.next.take() {
        if curr != node.val {
            curr = node.val;
            tl = tl.next.insert(node);
        } else {
            tl.next = node.next;
        }
    }
    dummy.next
}

/// This is the solution to leetcode problem 92. Reverse Linked List II.
pub fn reverse_between(
    head: Option<Box<ListNode>>,
    left: i32,
    right: i32,
) -> Option<Box<ListNode>> {
    if left == right {
        return head;
    }
    let mut dummy = Box::new(ListNode { val: i32::MAX, next: head });
    let mut tl = &mut dummy;
    let mut inserted = None;
    let mut ind = 0;

    while let Some(node) = tl.next.take() {
        ind += 1;
        if ind < left {
            tl = tl.next.insert(node);
        } else if ind >= left && ind <= right {
            let vl = node.val;
            let new_node = ListNode { val: vl, next: inserted };
            inserted = Some(Box::new(new_node));
            tl.next = node.next;
        } else if ind == right + 1 {
            tl.next = Some(node);
            break;
        }
    }
    let mut carrier = Box::new(ListNode { val: i32::MAX, next: inserted.take() });
    let mut tail = &mut carrier;
    while tail.next.as_ref().is_some() {
        tail = tail.next.as_mut().unwrap();
    }
    tail.next = tl.next.take();
    tl.next = carrier.next.take();
    dummy.next
}

/// This is the solution to the problem 143. Reorder List.
pub fn reorder_list(head: &mut Option<Box<ListNode>>) {
    let mut v = Vec::new();
    let mut curr = head.take();
    while let Some(mut node) = curr {
        curr = node.next.take();
        v.push(node);
    }
    if v.is_empty() {
        return;
    }
    let l = v.len();
    let rv = v.split_off((v.len()+1)/2);
    v.reverse();
    let mut iter1 = v.into_iter();
    let mut iter2 = rv.into_iter();
    if l % 2 == 0 { (iter1, iter2) = (iter2, iter1) }
    let mut temp = None;
    while let Some(mut n1) = iter1.next() {
        n1.next = temp;
        temp = Some(n1);
        if let Some(mut n2) = iter2.next() {
            n2.next = temp;
            temp = Some(n2);
        }
    }
    //println!("{}", temp.unwrap());
    _ = head.insert(temp.unwrap());
}

/// This is the solution to the problem 147. Insertion Sort List.
/// 
/// The problem requires to sort a linked list using insertion sort algorithm. The idea is to use a carrier node to hold the sorted part of the list, and iterate through the original list, inserting each node into the correct position in the sorted part. 
/// 
/// The time complexity is O(n^2) in the worst case, where n is the number of nodes in the list.
pub fn insertion_sort_list(head: Option<Box<ListNode>>) -> Option<Box<ListNode>> {
    if head.is_none() {
        return head;
    }
    let mut carrier = Box::new(ListNode::new(i32::MAX));
    let mut tail = head;
    while let Some(mut node) = tail {
        tail = node.next.take();
        let mut ptn = &mut carrier;
        while ptn.next.is_some() {
            if ptn.next.as_ref().unwrap().val >= node.val {
                break;
            }
            ptn = ptn.next.as_mut().unwrap();
        }
        let temp = ptn.next.take();
        node.next = temp;
        ptn.next = Some(node);
    }
    carrier.next
}

/// We reuse the function `merge_two_lists` to merge two sorted linked lists into one sorted linked list. This is the implementation of LeetCode problem 21. Merge Two Sorted Lists.
fn merge_two_lists(
    mut list1: Option<Box<ListNode>>,
    mut list2: Option<Box<ListNode>>,
) -> Option<Box<ListNode>> {
    let mut dummy = Box::new(ListNode::new(i32::MAX));
    let mut tail = &mut dummy;
    while list1.is_some() && list2.is_some() {
        let v1 = list1.as_ref().unwrap().val;
        let v2 = list2.as_ref().unwrap().val;
        if v1 <= v2 {
            let mut temp = list1.take();
            list1 = temp.as_mut().unwrap().next.take();
            tail.next = temp;
        } else {
            let mut temp = list2.take();
            list2 = temp.as_mut().unwrap().next.take();
            tail.next = temp;
        }
        tail = tail.next.as_mut().unwrap();
    }
    tail.next = if list1.is_some() { list1 } else { list2 };
    dummy.next
}

fn middle_partition_list(head: Option<Box<ListNode>>) -> (Option<Box<ListNode>>, Option<Box<ListNode>>) {
    if head.is_none() {
        return (None, None);
    }
    let mut l = 1i32;
    let mut temp = head.as_ref().unwrap();
    while temp.next.is_some() {
        l += 1;
        temp = temp.next.as_ref().unwrap();
    }
    let mut dummy = Box::new(ListNode { val: i32::MAX, next: head });
    let mut tail = &mut dummy;
    for _ in 0..l/2 {
        tail = tail.next.as_mut().unwrap();
    }
    let temp = tail.next.take();
    (dummy.next, temp)
}

/// This is the solution to the problem 148. Sort List.
pub fn sort_list(head: Option<Box<ListNode>>) -> Option<Box<ListNode>> {
    if head.is_none() {
        return head;
    } else if head.as_ref().unwrap().next.is_none() {
        return head;
    }
    let (l1, l2) = middle_partition_list(head);
    let (a1, a2) = (sort_list(l1), sort_list(l2));
    merge_two_lists(a1, a2)
}

#[cfg(test)]
mod test_module {
    use super::*;

    #[test]
    fn test_delete_duplicates() {
        let lstnode = ListNode::from_vec(&[1, 1, 2, 3, 3, 3, 4]);
        let newnode = delete_duplicates(lstnode);
        println!("{}", newnode.unwrap());
    }

    #[test]
    fn test_reverse_between() {
        let lstnode = ListNode::from_vec(&[1, 2, 3, 4, 5]);
        let newnode = reverse_between(lstnode, 2, 5);
        println!("{}", newnode.unwrap());
    }

    #[test]
    fn test_reverse_between_2() {
        let lstnode = ListNode::from_vec(&[5]);
        let newnode = reverse_between(lstnode, 1, 1);
        println!("{}", newnode.unwrap());
    }

    #[test]
    fn test_reorder_list() {
        let mut for_testing = ListNode::from_vec(&[1,2,3,4,5,6,7,8]);
        reorder_list(&mut for_testing);
        println!("{}", for_testing.unwrap()); 
    }

    #[test]
    fn test_reorder_list_2() {
        let mut for_testing = ListNode::from_vec(&[]);
        reorder_list(&mut for_testing);
        println!("{}", for_testing.unwrap()); 
    }

    #[test]
    fn test_insertion_sort_list() {
        let for_testing = ListNode::from_vec(&[1,5,2,7,3,9,6]);
        let ans = insertion_sort_list(for_testing);
        println!("{}", ans.unwrap());
    }

    #[test]
    fn test_middle_partition_list() {
        let for_testing = ListNode::from_vec(&[1,5,2,7,3,9,6]);
        let (a1, a2) = middle_partition_list(for_testing);
        println!("A1: {}", a1.unwrap());
        println!("A2: {}", a2.unwrap());
    }

    #[test]
    fn test_sort_list() {
        let for_testing = ListNode::from_vec(&[1,5,2,7,3,9,6]);
        let ans = sort_list(for_testing);
        println!("{}", ans.unwrap());
    }
}
