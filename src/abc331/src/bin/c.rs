use itertools::Itertools;
use proconio::{input, marker::Usize1};
use std::collections::{BinaryHeap, HashMap};

fn main() {
    input! {
        n: usize,
        mut a: [usize; n],
    }

    let mut ans = vec![0; n];

    let mut pairs = a.iter().enumerate().map(|(i, &x)| (i, x)).collect_vec();
    pairs.sort_by(|a, b| b.1.cmp(&a.1));

    let mut conf = Vec::new();

    conf.push((vec![pairs[0].0], pairs[0].1));

    if conf.len() >= 1 {
        for i in 1..n {
            let len = conf.len();
            if conf[len - 1].1 == pairs[i].1 {
                conf[len - 1].0.push(pairs[i].0);
            } else {
                conf.push((vec![pairs[i].0], pairs[i].1));
            }
        }
    }

    let len = conf.len();

    let mut sum = 0;
    for i in 0..len {
        let idxs = &conf[i].0;

        for i in 0..idxs.len() {
            ans[idxs[i]] = sum;
        }
        sum += conf[i].1 * conf[i].0.len();
    }

    for i in 0..n {
        print!("{} ", ans[i]);
    }
}
