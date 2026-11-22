#[allow(unused_imports)]
use criterion::{Criterion, black_box, criterion_group, criterion_main};
use leetcodes::collections::ListNode;

fn bench_test_insertion_sort_list(c: &mut Criterion) {
    c.bench_function("insertion_sort_list", |b| {
        b.iter(|| leetcodes::sol6::insertion_sort_list(black_box(ListNode::from_vec(&[1,5,2,7,3,9,6,45,4,8,78,90,84,-7,-5,-9,77,84,-95,85,76,120,51,-8,-47,-55],))))
    });
}

criterion_group!(benches, bench_test_insertion_sort_list);
criterion_main!(benches);