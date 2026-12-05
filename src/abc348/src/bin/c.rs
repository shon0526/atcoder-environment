#![allow(unused_imports, dead_code)]
use itertools::Itertools;
use nalgebra::min;
use proconio::input;
use proconio::marker::{Chars, Usize1};
use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet, BinaryHeap, HashMap, HashSet, VecDeque};

// リポジトリのURL: https://github.com/shon0526/atcoder-environment
//
const INF: i64 = 1_000_000_001;

fn main() {
    input! {
        n: usize,
        ac: [(i64, usize); n],
    }

    let mut map = HashMap::new();

    for &(a, c) in &ac {
        let x = map.entry(c).or_insert(INF);
        *x = (*x).min(a);
    }

    let ans = map.values().max().unwrap();

    println!("{}", ans);
}
