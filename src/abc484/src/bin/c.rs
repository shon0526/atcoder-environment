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
        a: [usize; n],
        b: [usize; n],
    }

    let mut l = 0;
    let mut r = n - 1;

    for i in 0..n {
        if a[i] != b[i] {
            break;
        }

        l += 1;
    }
    if l == n {
        println!("Yes");
        return;
    }

    for i in (0..n).rev() {
        if a[i] != b[i] {
            break;
        }
        r -= 1;
    }
    //   println!("l: {} r: {}", l, r);

    let rest_a = (l..=r).map(|i| a[i]).collect_vec();
    let rest_b = (l..=r).map(|i| b[i]).collect_vec();
    //    dbg!(&rest_a);

    let len = rest_a.len();

    if len == 1 {
        println!("No");
        return;
    }

    let mut flag1 = true;
    if rest_a[0] != rest_b[len - 1] {
        flag1 = false;
    } else {
        for i in 1..len {
            if rest_a[i] != rest_b[i - 1] {
                flag1 = false;
            }
        }
    }

    let mut flag2 = true;
    if rest_a[len - 1] != rest_b[0] {
        flag2 = false;
    } else {
        for i in 0..len - 1 {
            if rest_a[i] != rest_b[i + 1] {
                flag2 = false;
            }
        }
    }

    if flag1 || flag2 {
        println!("Yes");
    } else {
        println!("No");
    }
}
