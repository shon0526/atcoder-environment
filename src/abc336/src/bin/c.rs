#![allow(unused_imports, dead_code)]
use itertools::Itertools;
use proconio::input;
use proconio::marker::{Chars, Usize1};
use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet, BinaryHeap, HashMap, HashSet, VecDeque};

// リポジトリのURL: https://github.com/shon0526/atcoder-environment

fn main() {
    input! {
        mut n: Usize1,
    }

    let mut ans = Vec::new();

    while n > 0 {
        ans.push(n % 5);
        n /= 5;
    }

    if ans.len() == 0 {
        ans.push(0);
    }
    ans.reverse();

    println!("{}", ans.iter().map(|x| x * 2).join(""));
}
