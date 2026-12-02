extern crate itertools;
use std::cmp::max;
use std::env;
use std::fs;
use std::collections::HashMap;
use itertools::Itertools;
fn main() {
    let mut file_name = String::from("test.in");
    let args: Vec<String> = env::args().collect();
    if args.len() == 2
    {
        file_name = args[1].clone();
    }

    let input = fs::read_to_string(file_name).unwrap();

    let mut mapas: HashMap<char, i32> = HashMap::new();
    let mut freq: HashMap<char, i32>  = HashMap::new();
    mapas.insert('r', 0);
    mapas.insert('o', 1);
    mapas.insert('y', 2);
    mapas.insert('g', 3);
    mapas.insert('b', 4);
    mapas.insert('v', 5);

    freq.insert('r', input.chars().filter(|c| *c == 'r').count() as i32);
    freq.insert('o', input.chars().filter(|c| *c == 'o').count() as i32);
    freq.insert('y', input.chars().filter(|c| *c == 'y').count() as i32);
    freq.insert('g', input.chars().filter(|c| *c == 'g').count() as i32);
    freq.insert('b', input.chars().filter(|c| *c == 'b').count() as i32);
    freq.insert('v', input.chars().filter(|c| *c == 'v').count() as i32);


    let spalvos = ['r','o','y', 'g', 'b', 'v'];
    let mut maks = 0;
    for perm in spalvos.iter().permutations(spalvos.len()).unique()
    {
        if maks == 44 {continue;}

        println!("--------------");
        println!("dirbsim su : \n{:?} \n", perm);

        let mut temp: i32 =((mapas.get(&'r').unwrap() + 6 - (mapas.get(perm[0]).unwrap()+1)) % 6 + 1)+ (freq.get(perm[0]).unwrap() -1)*6;
        for i in 1 .. perm.len()
        {
            let next =mapas.get(perm[i]).unwrap();
            let curr =mapas.get(perm[i-1]).unwrap();

            if *freq.get(perm[i]).unwrap() == 0 as i32 || *freq.get(perm[i-1]).unwrap() == 0 as i32
            {
                continue;
            } 

            temp +=  (next + 6 - (curr+1)) % 6 + 1;
            temp +=  (freq.get(perm[i]).unwrap()-1)*6;

            println!("curr : {curr}  -> {}   next : {next}  _> {}   temp : {temp}", perm[i-1], perm[i]);
        }

        maks = max(maks.clone(), temp.clone());
        println!("laikinas : {temp}");
        println!("maksas : {maks}");
        
    }



    let mut curr: i32 = 0;
    let mut count: i32 = 0;
    for next in input.chars() {
        count += (mapas.get(&next).unwrap() + 6 - (curr+1)) % 6 + 1;
        curr =  *mapas.get(&next).unwrap();
    }

    println!("atsakymas1: {count}");
    println!("atsakymas2: {maks}");





}
