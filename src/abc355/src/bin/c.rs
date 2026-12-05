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
        t: usize,
        a: [Usize1; t],
    }

    let mut v_cnt = vec![n; n + 1];
    let mut h_cnt = vec![n; n + 1];
    let mut l_cnt = n; // 左斜め
    let mut r_cnt = n; // 右斜め
    //    println!("a {:?}", a);

    for (i, &x) in a.iter().enumerate() {
        //        println!("{}", i);
        if x % (n + 1) == 0 {
            l_cnt -= 1;
        }
        if a[i] != 0 && x <= (n - 1) * n && a[i] % (n - 1) == 0 {
            r_cnt -= 1;
        }
        let quo = x / n;
        let rem = x % n;
        v_cnt[quo] -= 1;
        h_cnt[rem] -= 1;

        // println!(
        //     "l_cnt {} r_cnt {}\n v_cnt[quo]: {} h_cnt[rem]: {}",
        //     l_cnt, r_cnt, v_cnt[quo], h_cnt[rem]
        // );
        //
        if l_cnt == 0 || r_cnt == 0 || v_cnt[quo] == 0 || h_cnt[rem] == 0 {
            println!("{}", i + 1);
            return;
        }
    }
    println!("{}", -1);
}
