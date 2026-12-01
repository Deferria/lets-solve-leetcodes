#![allow(dead_code)]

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