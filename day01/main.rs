use std::collections::HashMap;
use std::io;

fn multiply_most_repeated_ids(id_list: &Vec<u32>, top: u32) -> u32 {
    let mut id_count_map = HashMap::new();

    for id in id_list {
        let count = id_count_map.entry(id).or_insert(1);
        *count += 1;
    }

    let mut vec: Vec<(&u32, i32)> = id_count_map.into_iter().collect();
    let sort_by_count = |x: &(&u32, i32), y: &(&u32, i32)| x.1.cmp(&y.1);

    vec.sort_by(sort_by_count);

    let mut multiply = 1u32;
    for _ in 0..top {
        let last = vec.pop().unwrap();
        dbg!(last);
        multiply *= last.0;
    }

    multiply
}

fn main() -> io::Result<()> {
    let mut id_list: Vec<u32> = Vec::new();

    let lines = io::stdin().lines();
    for line in lines {
        match line {
            Ok(v) => {
                if let Ok(id) = v.parse::<u32>() {
                    id_list.push(id);
                } else {
                    break;
                }
            }
            _ => break,
        }
    }

    let multiply = multiply_most_repeated_ids(&id_list, 3);

    println!("result={multiply}");

    Ok(())
}
