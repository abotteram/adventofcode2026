use std::{collections::HashMap, io, str::FromStr};

fn determine_instructions(line: String, instructions: &mut usize) {
    let mut map: HashMap<char, i32> = HashMap::new();
    for char in line.chars().filter(|&c| c != '?') {
        map.entry(char).and_modify(|i| *i += 1).or_insert(1);
    }
    if map.len() <= 1 {
        *instructions = *instructions + 1;
        return;
    }

    let mut instruction_size = 2;
    while instruction_size < line.len() {
        let mut instruction: Vec<char> = line.get(0..instruction_size).unwrap().chars().collect();
        let mut hop = 1;
        while hop * instruction_size < line.len() {
            let step: Vec<char> = line
                .chars()
                .skip(hop * instruction_size)
                .take(instruction_size)
                .collect();
            if step.len() == 0 {
                break;
            };

            // Check if instruction is compatible with step, if not increase instruction_size (break) inner loop.
            // if it is compatible, increase hop and merge it with step ? => letter
            instruction = match merge(instruction, step) {
                Ok(i) => i,
                Err(_) => break,
            };

            hop += 1;
        }
        instruction_size += 1;
    }

    *instructions = *instructions + instruction_size;
}

fn merge(current: Vec<char>, new: Vec<char>) -> Result<Vec<char>, String> {
    let mut current = current;
    for i in 0..new.len() {
        if current[i] == '?' && new[i] != '?' {
            current[i] = new[i];
        }
        if (current[i] != '?' && new[i] != '?' && current[i] != new[i]) {
            return Err(String::from("Nope"));
        }
    }
    Ok(current)
}

pub fn day4_1(contents: String) {
    let lines: Vec<String> = contents
        .split("\n")
        .map(|s| String::from_str(s).unwrap())
        .collect();
    let mut instructions: usize = 0;

    for line in lines {
        determine_instructions(line, &mut instructions);
    }

    println!("Answer: {}", instructions);
}
