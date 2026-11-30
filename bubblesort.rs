use std::fmt::Debug;
pub fn bubblesort<T>(arr: &mut [T])
where
    T: Ord + Debug,
{
    println!("Original: {:?}", arr);
    for i in 0..arr.len() {
        for j in 0..arr.len().saturating_sub(i + 1) {
            if arr[j] > arr[j + 1] {
                arr.swap(j, j + 1);
            }
            println!("{:?}", arr);
        }
    }
}
fn main() {
    let mut nums: [i32; 5] = [16, 48, 32, 2, 21];
    bubblesort(&mut nums);
    println!("Sorted: {:?}", nums);
}
