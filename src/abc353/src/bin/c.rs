#![allow(unused_imports, dead_code)]
use itertools::{Itertools, partition};
use proconio::input;
use proconio::marker::{Chars, Usize1};
use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet, BinaryHeap, HashMap, HashSet, VecDeque};

// リポジトリのURL: https://github.com/shon0526/atcoder-environment
//

fn main() {
    input! {
        n: usize,
        mut a: [usize; n],
    }

    let mut ans = 0;
    for i in 0..n {
        ans += (n - 1) * a[i];
    }

    a.sort();

    let mut cnt = 0;

    for i in 0..n {
        let mut r = a.partition_point(|&x| a[i] + x < 1_00_000_000);
        if r <= i {
            r = i + 1;
        }
        //        println!("r: {}", r);
        cnt += n - r;
    }

    //    println!("cnt: {}", cnt);
    ans -= 1_00_000_000 * cnt;
    println!("{}", ans);
}
