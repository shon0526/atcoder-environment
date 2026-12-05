#![allow(unused_imports, dead_code)]
use itertools::Itertools;
use proconio::input;
use proconio::marker::{Chars, Usize1};
use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet, BinaryHeap, HashMap, HashSet, VecDeque};

// リポジトリのURL: https://github.com/shon0526/atcoder-environment

fn main() {
    input! {
        n: usize,
        k: usize,
        a: [usize; n],
    }
    let mut ans = k * (k + 1) / 2;
    let mut set: HashSet<usize> = a.iter().copied().filter(|x| *x <= k).collect();

    for x in set {
        ans -= x;
    }

    println!("{}", ans);
}
