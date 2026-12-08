use std::fmt::Debug;
pub fn heapsort<T>(arr: &mut [T])
where
    T: Ord + Debug,
{
    println!("Original: {:?}", arr);
    let n = arr.len();
    if n <= 1 {
        return;
    }
    for i in (0..n / 2).rev() {
        sift_down(arr, i, n);
    }
    for end in (1..n).rev() {
        arr.swap(0, end);        
        sift_down(arr, 0, end); 
    }
}
fn sift_down<T: Ord>(arr: &mut [T], mut root: usize, heap_size: usize) {
    loop {
        let left = 2 * root + 1;
        let right = 2 * root + 2;
        let mut largest = root;

        if left < heap_size && arr[left] > arr[largest] {
            largest = left;
        }
        if right < heap_size && arr[right] > arr[largest] {
            largest = right;
        }
        if largest == root {
            break; 
        }
        arr.swap(root, largest);
        root = largest; 
    }
}

fn main() {
    let mut nums: [i32; 5] = [16, 48, 32, 2, 21];
    heapsort(&mut nums);
    println!("Sorted: {:?}", nums);
}
