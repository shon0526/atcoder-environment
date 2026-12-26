#![allow(unused_imports, dead_code)]
use itertools::Itertools;
use proconio::input;
use proconio::marker::{Chars, Usize1};
use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet, BinaryHeap, HashMap, HashSet, VecDeque};

// リポジトリのURL: https://github.com/shon0526/atcoder-environment

fn main() {
    input! {
        mut a: f64,
        b: f64,
    }
    if 2.0 * a <= b {
        println!("{}", -1);
        return;
    }

    if b == 1.0 {
        println!("{}", 1);
        return;
    }
    let log = -(1.0 - b / (2.0 * a)).log2();
    println!("{}", log.ceil());
}
