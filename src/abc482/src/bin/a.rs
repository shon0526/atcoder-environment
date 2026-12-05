#![allow(unused_imports, dead_code)]
use itertools::Itertools;
use proconio::input;
use proconio::marker::{Chars, Usize1};
use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet, BinaryHeap, HashMap, HashSet, VecDeque};

// リポジトリのURL: https://github.com/shon0526/atcoder-environment

fn main() {
    input! {
        s: Chars,
    }

    let cnt = s.iter().filter(|&&c| c == 'o').count();
    let ans = if cnt % 2 == 0 { "even" } else { "odd" };
    println!("{}", ans);
}
