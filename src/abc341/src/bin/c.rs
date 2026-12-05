#![allow(unused_imports, dead_code)]
use itertools::Itertools;
use proconio::input;
use proconio::marker::{Chars, Usize1};
use queue::Queue;
use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet, BinaryHeap, HashMap, HashSet, VecDeque};

// リポジトリのURL: https://github.com/shon0526/atcoder-environment

fn main() {
    input! {
        h: usize,
        w: usize,
        n: usize,
        t: Chars,
        s: [Chars; h],
    }

    let mut ans = 0;

    for i in 0..h {
        for j in 0..w {
            if s[i][j] == '#' {
                continue;
            }

            if bfs(&s, &t, (i, j), n, h, w) {
                ans += 1;
            }
        }
    }
    println!("{}", ans);
}

fn bfs(
    grid: &[Vec<char>],
    t: &Vec<char>,
    now: (usize, usize),
    n: usize,
    h: usize,
    w: usize,
) -> bool {
    let mut queue = Queue::new();
    let (i, j) = now;
    queue.push((i as i64, j as i64, 0));
    while let Some((x, y, c)) = queue.pop() {
        if c == n {
            return true;
        }
        let px = x - 1;
        let nx = x + 1;
        let py = y - 1;
        let ny = y + 1;

        if t[c] == 'L' && py >= 0 && grid[x as usize][py as usize] == '.' {
            queue.push((x, py, c + 1));
        } else if t[c] == 'R' && ny < w as i64 && grid[x as usize][ny as usize] == '.' {
            queue.push((x, ny, c + 1));
        } else if t[c] == 'U' && px >= 0 && grid[px as usize][y as usize] == '.' {
            queue.push((px, y, c + 1));
        } else if t[c] == 'D' && nx < h as i64 && grid[nx as usize][y as usize] == '.' {
            queue.push((nx, y, c + 1));
        }
    }

    false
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
