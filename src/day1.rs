use std::{cmp::Ordering, collections::HashMap};

fn get_answer(list: String, sort_fn: fn(&(&i32, &i32), &(&i32, &i32)) -> Ordering) -> i32 {
    let numbers: Vec<i32> = list
        .split('\n')
        .map(|n| n.parse::<i32>().unwrap())
        .collect();

    let mut map: HashMap<i32, i32> = HashMap::new();

    for n in numbers {
        map.entry(n).and_modify(|i| *i += 1).or_insert(1);
    }

    let mut entries: Vec<_> = map.iter().collect();
    entries.sort_by(sort_fn);

    return entries[0].0 * entries[1].0 * entries[2].0;
}

pub fn day1_1(contents: String) {
    println!("Answer: {}", get_answer(contents, |a, b| b.1.cmp(a.1)));
}

pub fn day1_2(contents: String) {
    println!("Answer: {}", get_answer(contents, |a, b| a.1.cmp(b.1)));
}
