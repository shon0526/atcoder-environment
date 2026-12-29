#![allow(unused_imports, dead_code)]
use itertools::Itertools;
use proconio::input;
use proconio::marker::{Chars, Usize1};
use queue::Queue;
use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet, BinaryHeap, HashMap, HashSet, VecDeque};

// リポジトリのURL: https://github.com/shon0526/atcoder-environment
//
const INF: i64 = 1_000_000_001;

fn main() {
    input! {
        n: usize,
        m: usize,
        y: usize,
        p: [usize; 8],
        uvc: [(Usize1, Usize1, Usize1); m],
    }

    let mut graph = vec![vec![]; n];

    for &(u, v, c) in &uvc {
        graph[u].push((v, c));
        graph[v].push((u, c));
    }

    let mut ans: i64 = INF;
    for bit in 0..(1 << 8) {
        let mut colors = [false; 8];
        let mut cost = 0;
        for i in 0..8 {
            if bit & (1 << i) != 0 {
                cost += p[i];
                colors[i] = true;
            }
        }

        if cost > y {
            continue;
        }

        let mut dist = vec![INF; n];
        dist[0] = 0;
        let mut queue = Queue::new();
        queue.push(0);

        while let Some(u) = queue.pop() {
            for (v, c) in &graph[u] {
                if !colors[*c] {
                    continue;
                }
                if dist[*v] != INF {
                    continue;
                }
                dist[*v] = dist[u] + 1;
                queue.push(*v);
            }
        }

        ans = ans.min(dist[n - 1]);
    }

    println!("{}", if ans == INF { -1 } else { ans });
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
