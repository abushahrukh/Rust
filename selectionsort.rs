use std::fmt::Debug;

pub fn selectionsort<T>(arr: &mut [T])
where
    T: Ord + Debug,
{
    println!("Original: {:?}", arr);
    for i in 0..arr.len() {
        
        let mut min_idx = i;
        for j in (i + 1)..arr.len() {
            if arr[j] < arr[min_idx] {
                min_idx = j;
            }
        }
        
        if min_idx != i {
            arr.swap(i, min_idx);
        }
        println!("{:?}", arr);
    }
}

fn main() {
    let mut nums: [i32; 5] = [16, 48, 32, 2, 21];
    selectionsort(&mut nums);
    println!("Sorted: {:?}", nums);
}
