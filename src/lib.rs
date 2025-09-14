pub fn insertion_sort<T: Ord + Clone>(arr: &mut [T]) {
    let len = arr.len();
    for i in 1..len {
        let key = arr[i].clone();
        let mut j = i as isize - 1;

        while j >= 0 && arr[j as usize] > key {
            arr[j as usize + 1] = arr[j as usize].clone();
            j -= 1;
        }
        arr[j as usize + 1] = key;
    }
}
