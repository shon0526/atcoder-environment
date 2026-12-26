#![allow(unused_imports, dead_code)]
use itertools::Itertools;
use proconio::input;
use proconio::marker::{Chars, Usize1};
use queue::Queue;
use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet, BinaryHeap, HashMap, HashSet, VecDeque};

// リポジトリのURL: https://github.com/shon0526/atcoder-environment

const WAY: [(i64, i64); 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];
fn main() {
    input! {
        n: usize,
        a: [[usize;n]; n],
    }

    let mut queue = Queue::new();

    let mut dist = vec![vec![usize::MAX; n]; n];
    dist[0][0] = 1;
    queue.push((0, 0));

    while let Some((x, y)) = queue.pop() {
        for (dx, dy) in WAY {
            let nx = x as i64 + dx;
            let ny = y as i64 + dy;

            if nx < 0 || nx >= n as i64 || ny < 0 || ny >= n as i64 {
                continue;
            }
            if dist[nx as usize][ny as usize] != usize::MAX {
                continue;
            }

            if dist[x][y] % 2 == 0 && a[x][y] < a[nx as usize][ny as usize] {
                //                println!("x: {} y: {} --> nx: {} ny: {}", x, y, nx, ny);
                //                println!("dist[x][y]: {}", dist[x][y]);
                dist[nx as usize][ny as usize] = dist[x][y] + 1;
                queue.push((nx as usize, ny as usize));
            } else if dist[x][y] % 2 != 0 && a[x][y] > a[nx as usize][ny as usize] {
                //               println!("x: {} y: {} --> nx: {} ny: {}", x, y, nx, ny);
                //               println!("dist[x][y]: {}", dist[x][y]);
                dist[nx as usize][ny as usize] = dist[x][y] + 1;
                queue.push((nx as usize, ny as usize));
            }
        }
    }

    println!(
        "{}",
        if dist[n - 1][n - 1] != usize::MAX {
            dist[n - 1][n - 1] as i64
        } else {
            -1
        }
    );

    // for d in dist {
    //     println!("{}", d.iter().join(" "));
    // }
}

pub mod queue {
    use std::collections::{VecDeque, vec_deque};
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct Queue<T> {
        data: VecDeque<T>,
    }
    impl<T> Default for Queue<T> {
        fn default() -> Self {
            Self::new()
        }
    }
    impl<T> From<Vec<T>> for Queue<T> {
        fn from(vec: Vec<T>) -> Self {
            Self {
                data: VecDeque::from(vec),
            }
        }
    }
    impl<T> Queue<T> {
        pub fn new() -> Self {
            Self {
                data: VecDeque::new(),
            }
        }
        pub fn with_capacity(capacity: usize) -> Self {
            Self {
                data: VecDeque::with_capacity(capacity),
            }
        }
        pub fn push(&mut self, value: T) {
            self.data.push_back(value);
        }
        pub fn pop(&mut self) -> Option<T> {
            self.data.pop_front()
        }
        pub fn front(&self) -> Option<&T> {
            self.data.front()
        }
        pub fn back(&self) -> Option<&T> {
            self.data.back()
        }
        pub fn len(&self) -> usize {
            self.data.len()
        }
        pub fn is_empty(&self) -> bool {
            self.data.is_empty()
        }
        pub fn clear(&mut self) {
            self.data.clear();
        }
        pub fn iter(&self) -> vec_deque::Iter<'_, T> {
            self.data.iter()
        }
    }
    impl<T> FromIterator<T> for Queue<T> {
        fn from_iter<I: IntoIterator<Item = T>>(iter: I) -> Queue<T> {
            Self {
                data: iter.into_iter().collect(),
            }
        }
    }
    impl<T> IntoIterator for Queue<T> {
        type Item = T;
        type IntoIter = vec_deque::IntoIter<T>;
        fn into_iter(self) -> Self::IntoIter {
            self.data.into_iter()
        }
    }
    impl<'a, T> IntoIterator for &'a Queue<T> {
        type Item = &'a T;
        type IntoIter = vec_deque::Iter<'a, T>;
        fn into_iter(self) -> Self::IntoIter {
            self.data.iter()
        }
    }
}
