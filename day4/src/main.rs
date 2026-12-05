use std::{env, fs::read_to_string};

fn read_input(file_name: String) -> Vec<Vec<char>>
{
    let mut rez = Vec::new();
 
    for line in read_to_string(file_name).unwrap().lines(){
        rez.push(line.chars().collect());
    }

    rez
}

fn tinka(d: usize, line: &Vec<char>) -> bool
{
    let mut line = line.clone();
    for i in d .. line.len()
    {
        if  line[i] == '?' && line[i-d] == '?'
        {
            continue;
        }
        else if line[i] == '?'
        {
            line[i] = line[i-d];
        }
        else if line[i-d] == '?'
        {
            line[i-d] = line[i];
        }
        else if line[i-d] != line[i]
        {
            return false
        }
    }

    true
}

fn instruction_count(line: &Vec<char>) -> usize
{
    for dal in 1 .. line.len()
    {

        if tinka(dal, line)
        {
            return dal
        } 
        
    }

    line.len()
}

fn i_viena(input: &Vec<Vec<char>>) -> Vec<char>
{
    let input = input;
    let mut rez = Vec::new();
    for lines in input
    {
        rez.append(&mut lines.clone());
    }

    rez
}


fn main() {
    use std::time::Instant;
    let now = Instant::now();

    let args: Vec<String> = env::args().collect();
    let mut file_name = String::from("test.in");
    if args.len() == 2
    {
        file_name = args[1].clone();
    }

    let input = read_input(file_name);

    let mut count = 0;
    for line in &input
    {  
        count += instruction_count(line);
    }


    println!("pirmo atsakymas: {count}");
    println!("antro atsakymas: {} ", instruction_count(&i_viena(&input)));

    let elapsed = now.elapsed();
    println!("Elapsed: {:.2?}", elapsed);


}
