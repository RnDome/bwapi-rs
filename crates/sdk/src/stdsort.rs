//! `std::sort` and the heap functions as the MSVC STL implements them
//! (VS2022, 14.39.33519, `<algorithm>`): introsort with Tukey's ninther
//! median guess, a fat partition, insertion sort of runs up to 32 elements
//! and heap sort past the ideal counter.
//!
//! They are not stable, and the order they leave equal elements in decides
//! what BWEM computes: the altitudes (through the bookkeeping of the sea
//! side mini tiles), the areas (through the order mini tiles are added),
//! the choke points (through the order of the frontier), and so the paths
//! of BWEB's A* and JPS. The C++ reference bots of this workspace are
//! built with Visual Studio, so the port orders exactly as the MSVC STL
//! does; `tests/data/msvc_sort_reference.txt` holds the permutations the
//! compiler itself produced for the same inputs.

/// `_ISORT_MAX`: insertion sort below this many elements.
const ISORT_MAX: usize = 32;

/// Sorts `v` by `less`, leaving equal elements where the MSVC STL leaves
/// them. A port of `sort` and `_Sort_unchecked`.
pub(crate) fn sort<T: Copy>(v: &mut [T], mut less: impl FnMut(&T, &T) -> bool) {
    sort_unchecked(v, v.len() as isize, &mut less);
}

/// `_Sort_unchecked`.
fn sort_unchecked<T: Copy>(v: &mut [T], mut ideal: isize, less: &mut impl FnMut(&T, &T) -> bool) {
    let mut first = 0usize;
    let mut last = v.len();
    loop {
        if last - first <= ISORT_MAX {
            insertion_sort(v, first, last, less);
            return;
        }
        if ideal <= 0 {
            heap_sort(&mut v[first..last], less);
            return;
        }
        let (mid_first, mid_last) = partition_by_median_guess(v, first, last, less);
        ideal = (ideal >> 1) + (ideal >> 2);
        if mid_first - first < last - mid_last {
            sort_unchecked(&mut v[first..mid_first], ideal, less);
            first = mid_last;
        } else {
            sort_unchecked(&mut v[mid_last..last], ideal, less);
            last = mid_first;
        }
    }
}

/// `_Insertion_sort_unchecked`. The first branch moves a new minimum to
/// the front, the second walks the hole down; the loop needs no bound
/// check because `v[first]` is not greater than the value.
fn insertion_sort<T: Copy>(
    v: &mut [T],
    first: usize,
    last: usize,
    less: &mut impl FnMut(&T, &T) -> bool,
) {
    if first == last {
        return;
    }
    for mid in first + 1..last {
        let value = v[mid];
        if less(&value, &v[first]) {
            v.copy_within(first..mid, first + 1);
            v[first] = value;
        } else {
            let mut hole = mid;
            let mut prev = hole;
            loop {
                prev -= 1;
                if !less(&value, &v[prev]) {
                    break;
                }
                v[hole] = v[prev];
                hole = prev;
            }
            v[hole] = value;
        }
    }
}

/// `_Med3_unchecked`: sorts three elements into first, mid, last.
fn med3<T: Copy>(
    v: &mut [T],
    first: usize,
    mid: usize,
    last: usize,
    less: &mut impl FnMut(&T, &T) -> bool,
) {
    if less(&v[mid], &v[first]) {
        v.swap(mid, first);
    }
    if less(&v[last], &v[mid]) {
        v.swap(last, mid);
        if less(&v[mid], &v[first]) {
            v.swap(mid, first);
        }
    }
}

/// `_Guess_median_unchecked`: the ninther for more than 40 elements, the
/// median of three below.
fn guess_median<T: Copy>(
    v: &mut [T],
    first: usize,
    mid: usize,
    last: usize,
    less: &mut impl FnMut(&T, &T) -> bool,
) {
    let count = last - first;
    if 40 < count {
        let step = (count + 1) >> 3;
        let two_step = step << 1;
        med3(v, first, first + step, first + two_step, less);
        med3(v, mid - step, mid, mid + step, less);
        med3(v, last - two_step, last - step, last, less);
        med3(v, first + step, mid, last - step, less);
    } else {
        med3(v, first, mid, last, less);
    }
}

/// `_Partition_by_median_guess_unchecked`: a fat partition that keeps the
/// elements equal to the pivot together. Returns the range of the pivot
/// block.
fn partition_by_median_guess<T: Copy>(
    v: &mut [T],
    first: usize,
    last: usize,
    less: &mut impl FnMut(&T, &T) -> bool,
) -> (usize, usize) {
    let mid = first + ((last - first) >> 1);
    guess_median(v, first, mid, last - 1, less);
    let mut pfirst = mid;
    let mut plast = pfirst + 1;

    while first < pfirst && !less(&v[pfirst - 1], &v[pfirst]) && !less(&v[pfirst], &v[pfirst - 1]) {
        pfirst -= 1;
    }
    while plast < last && !less(&v[plast], &v[pfirst]) && !less(&v[pfirst], &v[plast]) {
        plast += 1;
    }

    let mut gfirst = plast;
    let mut glast = pfirst;

    loop {
        while gfirst < last {
            if less(&v[pfirst], &v[gfirst]) {
                gfirst += 1;
            } else if less(&v[gfirst], &v[pfirst]) {
                break;
            } else {
                if plast != gfirst {
                    v.swap(plast, gfirst);
                }
                plast += 1;
                gfirst += 1;
            }
        }

        while first < glast {
            let glast_prev = glast - 1;
            if less(&v[glast_prev], &v[pfirst]) {
                glast -= 1;
            } else if less(&v[pfirst], &v[glast_prev]) {
                break;
            } else {
                pfirst -= 1;
                if pfirst != glast_prev {
                    v.swap(pfirst, glast_prev);
                }
                glast -= 1;
            }
        }

        if glast == first && gfirst == last {
            return (pfirst, plast);
        }

        if glast == first {
            // No room at the bottom: rotate the pivot upward.
            if plast != gfirst {
                v.swap(pfirst, plast);
            }
            plast += 1;
            v.swap(pfirst, gfirst);
            pfirst += 1;
            gfirst += 1;
        } else if gfirst == last {
            // No room at the top: rotate the pivot downward.
            glast -= 1;
            pfirst -= 1;
            if glast != pfirst {
                v.swap(glast, pfirst);
            }
            plast -= 1;
            v.swap(pfirst, plast);
        } else {
            glast -= 1;
            v.swap(gfirst, glast);
            gfirst += 1;
        }
    }
}

/// `_Make_heap_unchecked` then `_Sort_heap_unchecked`.
fn heap_sort<T: Copy>(v: &mut [T], less: &mut impl FnMut(&T, &T) -> bool) {
    make_heap(v, &mut *less);
    let mut last = v.len();
    while last >= 2 {
        pop_heap(&mut v[..last], &mut *less);
        last -= 1;
    }
}

/// `make_heap`: `less` puts the greatest element on top. A port of
/// `_Make_heap_unchecked`.
pub(crate) fn make_heap<T: Copy>(v: &mut [T], mut less: impl FnMut(&T, &T) -> bool) {
    let bottom = v.len();
    let mut hole = bottom >> 1;
    while hole > 0 {
        hole -= 1;
        let value = v[hole];
        pop_heap_hole_by_index(v, hole, bottom, value, &mut less);
    }
}

/// `push_heap`: adds the last element of `v` to the heap before it. A
/// port of `push_heap` and `_Push_heap_by_index`.
pub(crate) fn push_heap<T: Copy>(v: &mut [T], mut less: impl FnMut(&T, &T) -> bool) {
    if let Some(hole) = v.len().checked_sub(1).filter(|&hole| hole > 0) {
        let value = v[hole];
        push_heap_by_index(v, hole, 0, value, &mut less);
    }
}

/// `pop_heap`: moves the top of the heap to the end of `v` and makes a
/// heap of the rest. A port of `_Pop_heap_unchecked`.
pub(crate) fn pop_heap<T: Copy>(v: &mut [T], mut less: impl FnMut(&T, &T) -> bool) {
    let len = v.len();
    if len >= 2 {
        let last = len - 1;
        let value = v[last];
        v[last] = v[0];
        pop_heap_hole_by_index(v, 0, last, value, &mut less);
    }
}

/// `_Pop_heap_hole_by_index`: the value sinks to the larger child and
/// rises back to stop inside the heap.
fn pop_heap_hole_by_index<T: Copy>(
    v: &mut [T],
    hole: usize,
    bottom: usize,
    value: T,
    less: &mut impl FnMut(&T, &T) -> bool,
) {
    let top = hole;
    let mut hole = hole;
    let mut idx = hole;
    let max_non_leaf = (bottom - 1) >> 1;
    while idx < max_non_leaf {
        idx = 2 * idx + 2;
        if less(&v[idx], &v[idx - 1]) {
            idx -= 1;
        }
        v[hole] = v[idx];
        hole = idx;
    }
    if idx == max_non_leaf && bottom % 2 == 0 {
        v[hole] = v[bottom - 1];
        hole = bottom - 1;
    }
    push_heap_by_index(v, hole, top, value, less);
}

/// `_Push_heap_by_index`: the value rises while its parent is less.
fn push_heap_by_index<T: Copy>(
    v: &mut [T],
    mut hole: usize,
    top: usize,
    value: T,
    less: &mut impl FnMut(&T, &T) -> bool,
) {
    while top < hole {
        let parent = (hole - 1) >> 1;
        if !less(&v[parent], &value) {
            break;
        }
        v[hole] = v[parent];
        hole = parent;
    }
    v[hole] = value;
}

#[cfg(test)]
mod tests {
    extern crate std;

    use std::vec::Vec;

    #[test]
    fn sorts_like_any_sort() {
        // Lengths across the insertion sort threshold and deep enough for the
        // heap sort fallback on adversarial runs.
        let mut seed = 12345u32;
        for len in [0, 1, 2, 3, 15, 16, 17, 33, 100, 1000, 5000] {
            let mut v: Vec<u32> = (0..len)
                .map(|_| {
                    seed = seed.wrapping_mul(1103515245).wrapping_add(12345);
                    seed % 50
                })
                .collect();
            let mut expected = v.clone();
            expected.sort();
            super::sort(&mut v, |a, b| a < b);
            assert_eq!(v, expected, "length {len}");
        }
        let mut organ_pipe: Vec<i32> = (0..2000).map(|i: i32| 1000 - (i - 1000).abs()).collect();
        let mut expected = organ_pipe.clone();
        expected.sort();
        super::sort(&mut organ_pipe, |a, b| a < b);
        assert_eq!(organ_pipe, expected);
    }

    #[test]
    fn heaps_pop_the_greatest_first() {
        let less = |a: &u32, b: &u32| a < b;
        let mut seed = 777u32;
        let values: Vec<u32> = (0..500)
            .map(|_| {
                seed = seed.wrapping_mul(1103515245).wrapping_add(12345);
                seed % 100
            })
            .collect();
        let mut expected = values.clone();
        expected.sort_by(|a, b| b.cmp(a));

        let drain = |mut heap: Vec<u32>| {
            let mut popped = Vec::new();
            while !heap.is_empty() {
                super::pop_heap(&mut heap, &less);
                popped.push(heap.pop().unwrap());
            }
            popped
        };
        let mut pushed = Vec::new();
        for &x in &values {
            pushed.push(x);
            super::push_heap(&mut pushed, &less);
        }
        assert_eq!(drain(pushed), expected);
        let mut made = values.clone();
        super::make_heap(&mut made, &less);
        assert_eq!(drain(made), expected);
    }

    /// The port against the permutation the MSVC STL itself produced for
    /// the same inputs: `tmp-msvc-sort/gen.cpp`, compiled with the same
    /// compiler, wrote `tests/data/msvc_sort_reference.txt`. The inputs
    /// are tie-heavy, so the order of the equal elements is exactly what
    /// this checks.
    #[test]
    fn sort_matches_the_msvc_stl() {
        let reference = std::fs::read_to_string(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/tests/data/msvc_sort_reference.txt"
        ))
        .unwrap();
        let mut lines = reference.lines().map(str::trim);
        while let (Some(name), Some(ids)) = (lines.next(), lines.next()) {
            let mut items = input(name);
            let expected: Vec<usize> = ids
                .split_whitespace()
                .map(|id| id.parse().unwrap())
                .collect();
            super::sort(&mut items, |a, b| a.key < b.key);
            let got: Vec<usize> = items.iter().map(|item| item.id).collect();
            assert_eq!(got, expected, "array {name}");
        }
    }

    /// The input of array `name`, as `gen.cpp` builds it: the kind, an
    /// underscore, the length.
    fn input(name: &str) -> Vec<Item> {
        let (kind, len) = name.rsplit_once('_').unwrap();
        let len: usize = len.parse().unwrap();
        match kind {
            // The generator's seed runs on across the random arrays, in
            // length order, so an array starts wherever the shorter ones
            // ended.
            "random" => {
                const LENGTHS: [usize; 8] = [1, 31, 32, 33, 41, 100, 1000, 5000];
                let draws_before: usize = LENGTHS.iter().take_while(|&&l| l != len).sum();
                let mut seed = 987_654_321u32;
                let mut rnd = || {
                    seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12_345);
                    seed >> 16
                };
                for _ in 0..draws_before {
                    rnd();
                }
                (0..len)
                    .map(|id| Item {
                        key: (rnd() % 50) as i32,
                        id,
                    })
                    .collect()
            }
            "sorted" => (0..len)
                .map(|id| Item {
                    key: (id / 7) as i32,
                    id,
                })
                .collect(),
            "organ" => (0..len)
                .map(|id| {
                    let i = id as i32;
                    Item {
                        key: 1000 - (i - 1000).abs(),
                        id,
                    }
                })
                .collect(),
            "three_keys" => (0..len)
                .map(|id| Item {
                    key: (id % 3) as i32,
                    id,
                })
                .collect(),
            other => panic!("unknown array {other}"),
        }
    }

    #[derive(Clone, Copy)]
    struct Item {
        key: i32,
        id: usize,
    }
}
