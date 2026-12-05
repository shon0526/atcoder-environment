#![allow(unused_imports, dead_code)]
use itertools::Itertools;
use proconio::input;
use proconio::marker::{Chars, Usize1};
use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet, BinaryHeap, HashMap, HashSet, VecDeque};

// リポジトリのURL: https://github.com/shon0526/atcoder-environment

fn main() {
    input! {
        k: usize,
        xs: [usize; k],
    }

    let mut bk = vec![0; 10];

    for x in xs {
        bk[x] = 1;
    }

    if bk[9] == 0 {
        println!("-1");
        return;
    }

    for i in 1..10 {
        if bk[i] == 1 {
            println!("{}", i);
            return;
        }
    }
}
