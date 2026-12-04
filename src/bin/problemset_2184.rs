// https://codeforces.com/blog/entry/101593?#comment-901721

use std::io::{stdin, BufRead, BufReader};

const BIT_NUM: usize = 30;

fn main() {
    let mut br = BufReader::new(stdin());

    let mut line = String::new();
    br.read_line(&mut line).unwrap();
    let mut split = line.split_whitespace();
    let n = split.next().unwrap().parse().unwrap();
    let q = split.next().unwrap().parse().unwrap();
    let mut line = String::new();
    br.read_line(&mut line).unwrap();
    let mut split = line.split_whitespace();
    let mut x = Vec::new();
    for _ in 0..n {
        x.push(split.next().unwrap().parse().unwrap());
    }
    let mut a = Vec::new();
    let mut b = Vec::new();
    for _ in 0..q {
        let mut line = String::new();
        br.read_line(&mut line).unwrap();
        let mut split = line.split_whitespace();
        a.push(split.next().unwrap().parse().unwrap());
        b.push(split.next().unwrap().parse().unwrap());
    }

    println!("{}", solve(&x, &a, &b));
}

fn solve(x: &[i32], a: &[usize], b: &[usize]) -> String {
    let n = x.len();
    let q = a.len();

    let mut result = vec![0; q];

    for p in 0..=BIT_NUM {
        let mut prefix_sums = vec![0; n + 1];
        for i in 1..prefix_sums.len() {
            prefix_sums[i] = prefix_sums[i - 1]
                + (if x[i - 1] < 1 << p {
                    x[i - 1] as i64
                } else {
                    0
                });
        }

        let sparse_table = SparseTable::new(
            &x.iter()
                .map(|&xi| {
                    if xi >= 1 << p && xi < 1 << (p + 1) {
                        xi
                    } else {
                        i32::MAX
                    }
                })
                .collect::<Vec<_>>(),
            i32::min,
        );

        for i in 0..q {
            if result[i] == 0 {
                let c = compute_range_sum(&prefix_sums, a[i] - 1, b[i] - 1);
                if p == BIT_NUM
                    || (c < (1 << (p + 1)) - 1
                        && sparse_table.query(a[i] - 1, b[i] - 1) as i64 > c + 1)
                {
                    result[i] = c + 1;
                }
            }
        }
    }

    result
        .iter()
        .map(|x| x.to_string())
        .collect::<Vec<_>>()
        .join("\n")
}

fn compute_range_sum(prefix_sum_vec: &Vec<i64>, begin_index: usize, end_index: usize) -> i64 {
    prefix_sum_vec[end_index + 1] - prefix_sum_vec[begin_index]
}

struct SparseTable<F> {
    st: Vec<Vec<i32>>,
    operator: F,
}

#[allow(dead_code)]
impl<F> SparseTable<F>
where
    F: Fn(i32, i32) -> i32,
{
    fn new(values: &[i32], operator: F) -> Self {
        let size = (values.len().ilog2() as usize) + 1;
        let mut st = vec![vec![0; values.len()]; size];
        for i in 0..values.len() {
            st[0][i] = values[i];
        }
        for exponent in 1..size {
            for i in 0..values.len() {
                if i + (1 << exponent) <= values.len() {
                    st[exponent][i] = operator(
                        st[exponent - 1][i],
                        st[exponent - 1][i + (1 << (exponent - 1))],
                    );
                }
            }
        }

        Self { st, operator }
    }

    fn query(&self, begin_index: usize, end_index: usize) -> i32 {
        let exponent = (end_index - begin_index + 1).ilog2() as usize;

        (self.operator)(
            self.st[exponent][begin_index],
            self.st[exponent][end_index + 1 - (1 << exponent)],
        )
    }
}
