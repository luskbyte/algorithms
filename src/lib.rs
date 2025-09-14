pub fn insertion_sort<T: Ord + Clone>(arr: &mut [T]) {
    let len = arr.len();
    for i  in 1..len {
        let key = arr[i].clone();
        let mut j:isize = i as isize - 1;

        while j >= 0 && arr[j as usize] > key {
            arr[j as usize + 1] = arr[j as usize].clone();
            j -= 1;
        }
        let index = (j + 1) as usize;
        arr[index] = key;
    }
}

pub fn reverse_insertion_sort<T: Ord +Clone>(arr: &mut [T]) {
    let len = arr.len();
    for i in 1..len {
        let key = arr[len-i-1].clone();
        let mut j = (len - i) as isize;

        while j <= (len - 1) as isize && arr[j as usize] > key {
            arr[j as usize - 1] = arr[j as usize].clone();
            j += 1;
        }
        arr[j as usize - 1] = key;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn basic_success_insertion_sort() {
        let mut arr = [2];
        insertion_sort(&mut arr);

        assert_eq!(arr, [2])
    }

    #[test]
    fn success_insertion_sort() {
        let mut arr = [2, 5, 1, 4, 3, 10];
        insertion_sort(&mut arr);

        assert_eq!(arr, [1, 2, 3, 4, 5, 10])
    }

    #[test]
    fn basic_success_reverse_insertion_sort() {
        let mut arr = [2];
        reverse_insertion_sort(&mut arr);

        assert_eq!(arr, [2])
    }

    #[test]
    fn success_reverse_insertion_sort() {
        let mut arr = [34, 7, 23, 32, 5, 62];
        reverse_insertion_sort(&mut arr);

        assert_eq!(arr, [62, 34, 32, 23, 7, 5])
    }
}