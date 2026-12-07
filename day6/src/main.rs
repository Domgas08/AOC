use std::cmp::max;
use std::{env, fs::read_to_string};
use std::collections::HashMap;

fn read_input(file_name: String) -> Vec<Vec<char>>
{
    let mut rez = Vec::new();
 
    for line in read_to_string(file_name).unwrap().lines(){
        rez.push(line.chars().collect());
    }

    rez
}

fn eit_sonu(is: i32, curr: i32, kampai: &Vec<i32>, ajs: &HashMap<i32, Vec<i32>>, grid: &mut Vec<Vec<i32>>, per_i: bool, prad: usize, buvo: &mut HashMap<i32, bool>) -> i32
{
    let mut is = is;
    let mut curr = curr;
    let mut count = 0;

    buvo.insert(curr, true);
    if per_i {(*grid)[1][prad] = curr;}
    else {(*grid)[prad][1] = curr;}
    while kampai.contains(&curr) == false
    {
        count += 1;
        for &node in ajs.get(&curr).unwrap()
        {
            if node != is && (ajs.get(&node).unwrap().len() == 3 || ajs.get(&node).unwrap().len() == 2)
            {
                if per_i  {(*grid)[count+1][prad] = node;}
                else {(*grid)[prad][count+1] = node;}
                buvo.insert(node, true);
                is = curr;
                curr = node;
                break;
            }
        }
        
    }

    curr


         
}

fn find(a: i32, grid: &Vec<Vec<i32>>) -> (i32, i32)
{
    for i in 0 .. grid.len()
    {
        for j in 0 .. grid[0].len()
        {
            if grid[i][j] == a
            {
                return (i as i32, j as i32)
            }
        }
    }

    return (-1, -1)
}


fn fill(kampai: Vec<i32>, ajs: HashMap<i32, Vec<i32>>, maks: i32) -> (i32, (i32, i32))
{
    let n = (maks as f64).sqrt() as usize;

    let mut grid: Vec<Vec<i32>> = vec![vec![-1; n]; n]; 
    let mut  buvo: HashMap<i32, bool> = HashMap::new();
    buvo.insert(kampai[0], true);
    grid[0][0] = kampai[0];

    

    eit_sonu(kampai[0], ajs.get(&kampai[0]).unwrap()[0], &kampai, &ajs, &mut grid, false, 0,&mut buvo);
    let kitas = eit_sonu(kampai[0], ajs.get(&kampai[0]).unwrap()[1], &kampai, &ajs, &mut grid, true, 0,&mut buvo);
    eit_sonu(kitas, ajs.get(&kitas).unwrap()[0], &kampai, &ajs, &mut grid, false, n-1, &mut buvo);
    eit_sonu(kitas, ajs.get(&kitas).unwrap()[1], &kampai, &ajs, &mut grid, true, n-1, &mut buvo);

    
    for line in grid.clone(){
        println!("{:?}", line);
    }

    for i in 1 .. n-1
    {
        for j in 1 .. n-1
        {
            let virs = grid[i-1][j];
            for &tinka in ajs.get(&virs).unwrap()
            {
                if buvo.contains_key(&tinka)
                {
                    continue;
                }
                else {
                    grid[i][j] = tinka;
                    buvo.insert(tinka, true);
                }
            }
        }
    }

    println!("---------------------------");

        for line in grid.clone(){
        println!("{:?}", line);
    }


    let (i1, j1) = find(1, &grid);
    let (i2, j2) = find(1, &grid);
    let (i3, j3) = find(1, &grid);





    (0, (0, 0))
    


}


fn i_skaiciu(input: &Vec<char>, i: usize) -> (u32, i32)     //(id, reiksme), kai id-1 tai nieko neradom
{
    let mut i = i;
    let mut rez = 0;
    if i >= input.len() {println!("BLOGAS: intput  {:?}    su id   {i}", input);  return (0, 0)}
    while i < input.len() && input[i].is_numeric()
    {
        rez = rez*10+input[i].to_digit(10).unwrap();
        i += 1;
    }

    (rez, i as i32)
}

fn main() {

    let args: Vec<String> = env::args().collect();
    let mut file_name = String::from("test.in");
    if args.len() == 2
    {
        file_name = args[1].clone();
    }

    let input = read_input(file_name);


    let mut ajs: HashMap<i32, Vec<i32>> = HashMap::new();
    let mut maks = 0;

    for line in input
    {
        let (a, mut id) = i_skaiciu(&line, 0);
        while line.len() > id as usize
        {
            let (b, idb) = i_skaiciu(&line, (id+1) as usize);
            ajs.entry(a as i32).or_insert(vec![]).push(b as i32);
            ajs.entry(b as i32).or_insert(vec![]).push(a as i32);
            id = idb;

            maks = max(maks, a);
        }
    }

    let mut ger_ajs: HashMap<i32, Vec<i32>> = HashMap::new();
    let mut kampai: Vec<i32> = Vec::new();
    let ilgis = ajs.clone().len();
    for (a, b) in &ajs{
        if (*b).len() == 2 {kampai.push(*a);}
        let mut  naujas = (*b).clone();
        naujas.sort();
        ger_ajs.insert(*a, naujas);
    }


    println!("maks {}", ger_ajs.len());



    let (vidurys, (x, y)) =  fill(kampai, ajs.clone(), ilgis as i32);
    println!("vidurys : {vidurys},  2026 vieta: {x}  {y}");








}
