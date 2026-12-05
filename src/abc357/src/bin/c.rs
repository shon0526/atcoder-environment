#![allow(unused_imports, dead_code)]
use itertools::Itertools;
use num_traits::pow;
use proconio::input;
use proconio::marker::{Chars, Usize1};
use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet, BinaryHeap, HashMap, HashSet, VecDeque};

// リポジトリのURL: https://github.com/shon0526/atcoder-environment

fn main() {
    input! {
        n: usize,
    }

    if n == 0 {
        println!("#");
        return;
    }
    let mut s = vec![vec!['#']];
    for ni in 0..n {
        let m = s.len();
        let m3 = m * 3;
        let mut t = vec![vec!['.'; m3]; m3];
        for i in 0..m3 {
            for j in 0..m3 {
                t[i][j] = s[i % m][j % m];
            }
        }
        for i in 0..m {
            for j in 0..m {
                t[m + i][m + j] = '.';
            }
        }
        s = t;
    }

    for ans in s {
        println!("{}", ans.iter().join(""));
    }
}
