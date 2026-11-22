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
}
