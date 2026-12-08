use std::fmt::Debug;

pub fn quicksort<T>(arr: &mut [T])
where
    T: Ord + Debug,
{
    println!("Original: {:?}", arr);
    quicksort_rec(arr);
}

fn quicksort_rec<T>(arr: &mut [T])
where
    T: Ord,
{
    if arr.len() <= 1 {
        return;
    }

    
    let pivot_idx = partition(arr);

 
    let (left, right) = arr.split_at_mut(pivot_idx);
    quicksort_rec(left);
    quicksort_rec(&mut right[1..]);
}


fn partition<T: Ord>(arr: &mut [T]) -> usize {
    let len = arr.len();
    let mut i = 0;

    for j in 0..len - 1 {
        if arr[j] <= arr[len - 1] {
            arr.swap(i, j);
            i += 1;
        }
    }
    arr.swap(i, len - 1);
    i
}

fn main() {
    let mut nums: [i32; 5] = [16, 48, 32, 2, 21];
    quicksort(&mut nums);
    println!("Sorted: {:?}", nums);
}
