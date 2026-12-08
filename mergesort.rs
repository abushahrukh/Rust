use std::fmt::Debug;

pub fn mergesort<T>(arr: &mut [T])
where
    T: Ord + Clone + Debug,
{
    println!("Original: {:?}", arr);
    let sorted = merge_sort(arr.to_vec());
    arr.clone_from_slice(&sorted);
    println!("Sorted:   {:?}", arr);
}

fn mergesort<T: Ord + Clone>(v: Vec<T>) -> Vec<T> {
    if v.len() <= 1 {
        return v;
    }
    let mid = v.len() / 2;
    let (left, right) = v.split_at(mid);
    let left = merge_sort(left.to_vec());
    let right = merge_sort(right.to_vec());
    merge(left, right)
}

fn merge<T: Ord + Clone>(a: Vec<T>, b: Vec<T>) -> Vec<T> {
    let mut out = Vec::with_capacity(a.len() + b.len());
    let mut i = 0;
    let mut j = 0;
    while i < a.len() && j < b.len() {
        if a[i] <= b[j] {
            out.push(a[i].clone());
            i += 1;
        } else {
            out.push(b[j].clone());
            j += 1;
        }
    }
    out.extend_from_slice(&a[i..]);
    out.extend_from_slice(&b[j..]);
    out
}

fn main() {
    let mut nums: [i32; 5] = [16, 48, 32, 2, 21];
    mergesort(&mut nums);
}
