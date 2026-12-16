pub fn day5_1(input: &str) -> usize {
    let op= parse(input);
    let mut results: Vec<usize> = Vec::new();
    for inst in &op {
        let first = ALU(0, *inst) as usize;
        add(&mut results,first);
        for ins in &op {
            let second = ALU(first as i32, *ins) as usize;
            add(&mut results,second);
            for i in &op {
                let third = ALU(second as i32, *i) as usize;
                add(&mut results,third);
            }
        }
    }
    results.iter().sum()
}

pub fn day5_2(input: &str) -> usize {
    let op= parse(input);
    let mut results: Vec<usize> = Vec::new();
    recursion(&mut results,&vec![0], &op);
    results.iter().sum()
}
#[derive(Clone,Copy)]
enum opcode{
    Append(i32),
    Divide(i32),
    Multiply(i32),
    Replace(char,char),
    Octal,
    RS
}

fn recursion(all_results: &mut Vec<usize>, last_results: &Vec<usize>, instructions: &Vec<opcode>) {
    let mut new_results: Vec<usize> = Vec::new();
    for instruction in instructions {
        for last_result in last_results {
            let result = ALU(*last_result as i32, *instruction)as usize;
            if result < 10000 && !all_results.contains(&result) && !new_results.contains(&result){
                new_results.push(result);
                all_results.push(result);
            }
        }
    }
    if !new_results.is_empty(){
        recursion(all_results, &new_results, instructions)
    }
}

fn ALU(input: i32, instruction: opcode) -> i32{
    match instruction {
        opcode::Append(x) =>  input*10+x,
        opcode::Divide(x) => input/x,
        opcode::Multiply(x) => input*x,
        opcode::RS => input/10,
        opcode::Octal => {
            let mut vec: Vec<i32> = Vec::new();
            vec.push(input%8);
            let mut next = input/8;
            while next > 0{
                vec.push(next%8);
                next = next/8;
            };
            let mut str = String::new();
            for index in (0..vec.len()).rev() {
                str.push_str(vec[index].to_string().as_str());
            }
            str.parse::<i32>().unwrap()

        } //Überlegt sich Jakob was
        opcode::Replace(is,will) => {
            input.to_string().replace(is,will.to_string().as_str()).parse().unwrap()
        }
    }

}

fn parse(input: &str) -> Vec<opcode>{
    let op: Vec<String> = input.replace("[","").replace("]","").split(" ").map(|s|s.into()).collect();
    let mut instructions: Vec<opcode> = Vec::new();
    for inst in op {
        if inst.len() == 1 {instructions.push(opcode::Append(inst.parse().unwrap()))}
        else if inst.contains("*") { instructions.push(opcode::Multiply(inst.replace("*","").parse().unwrap()))}
        else if inst.contains("/") { instructions.push(opcode::Divide(inst.replace("/","").parse().unwrap()))}
        else if inst.contains("->"){
            let c :Vec<char> = inst.chars().collect();
                instructions.push(opcode::Replace(*c.first().unwrap(), *c.last().unwrap()))
            }
        else if inst.eq("oct") { instructions.push(opcode::Octal)}
        else if inst.eq("bksp"){ instructions.push(opcode::RS)}
        else {panic!("Unknown instruction: {}", inst)}
        }
        return instructions
}

fn add(results: &mut Vec<usize>, r: usize){
    if !results.contains(&r){results.push(r);}
}