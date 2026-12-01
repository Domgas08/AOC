use std::fs::read_to_string;
use std::collections::HashMap;
use std::env;

fn read_file (name: &str) -> Vec<i32>
{
    let mut v= Vec::new();

    for line in read_to_string(name).unwrap().lines() {
        v.push(line.to_string().parse::<i32>().unwrap());
    }
    v
}

fn main() {   

    let args: Vec<String> = env::args().collect();
    let mut file_name = String::from("test.in");
    if args.len() == 2 {
        file_name = args[1].clone();
    }
    
    let viskas = read_file(&file_name);
    

    let mut mapas = HashMap::new();

    for sk in viskas {
        *mapas.entry(sk).or_insert(0) += 1;
    }

    let mut max1id = 0;
    let mut max2id = 0;
    let mut max3id: i32 = 0;
    let mut max1 = 0;
    let mut max2 = 0;
    let mut max3: i32 = 0;

    let mut min1id = i32::MAX;
    let mut min2id =  i32::MAX;
    let mut min3id: i32 =  i32::MAX;
    let mut min1 =  i32::MAX;
    let mut min2 =  i32::MAX;
    let mut min3: i32 =  i32::MAX;
    for (key, val) in mapas {
        if val >= max1 {
            max3 = max2;
            max3id = max2id;
            max2 = max1;
            max2id = max1id;
            max1id = key;
            max1 = val;
        }
        else if val >=  max2 {
            max3 = max2;
            max3id = max2id;
            max2 = val;
            max2id = key;

        }
        else if val >=  max3 {
            max3 = val;
            max3id = key;

        }


        if val <= min1 {
            min3 = min2;
            min3id = min2id;
            min2 = min1;
            min2id = min1id;
            min1id = key;
            min1 = val;
        }
        else if val <=  min2 {
            min3 = min2;
            min3id = min2id;
            min2 = val;
            min2id = key;

        }
        else if val <=  min3 {
            min3 = val;
            min3id = key;

        }
    }

    print!("\nATSAKYMAS pirmo {}", max1id * max2id * max3id);
     print!("\nATSAKYMAS antro {}", min1id * min2id * min3id);
    
}