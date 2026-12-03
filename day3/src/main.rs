use std::env;
use std::fs::read_to_string;
use std::collections::HashSet;


fn kiek_kvadratu (grid: &Vec<Vec<char>>, turim: Vec<usize>, line_id: usize) -> i32
{    
    if turim.len() < 2
    {
        return 0
    }


    let mut count = 0;

    for ii in 0 .. turim.len()
    {
        for jj in ii+1 .. turim.len()
        {
            let i = turim[ii];
            let j = turim[jj];

            let skirtumas = j-i;

            if (line_id+skirtumas) < grid.len() && grid[line_id+skirtumas][i] == '#' && grid[line_id+skirtumas][j] == '#'
            {
                count += 1;
            }

        }
    }

    count
}

#[derive(Copy, Clone, Hash, Eq, PartialEq, Debug)]
struct Point
{
    i: i32,
    j: i32,
}

fn ribose_ir_hashtag (grid: &Vec<Vec<char>>, a: Point) -> bool
{
    if a.i >= grid.len() as i32 || a.i < 0 {return false;}
    if a.j >= grid[0].len() as i32 || a.j < 0 {return false;}
    if grid[a.i as usize][a.j as usize] != '#' {return false;}
    true
}

fn gaut_kvadrata (grid: &Vec<Vec<char>>, a: Point, b: Point) -> [HashSet<Point>; 2]
{
    let mut rez: [HashSet<Point>; 2] = [HashSet::new(), HashSet::new()];

    let v1 = Point{i: (b.i - a.i), j: (b.j - a.j)};
    let v2 = Point{i: -1 * v1.j, j: v1.i};
    let v3 = Point{i: v1.j, j: -1 * v1.i};


    //su v2
    let c = Point {i: a.i + v2.i, j: a.j + v2.j};
    let d= Point {i: b.i + v2.i, j: b.j + v2.j};

    
    if ribose_ir_hashtag(grid, c) &&  ribose_ir_hashtag(grid, d)
    {
        let mut temp = HashSet::new();
        temp.insert(a.clone());
        temp.insert(b.clone());
        temp.insert(c.clone());
        temp.insert(d.clone());

        rez[0] = temp;
    }

    //su v3
    let c = Point {i: a.i + v3.i, j: a.j + v3.j};
    let d= Point {i: b.i + v3.i, j: b.j + v3.j};

    if ribose_ir_hashtag(grid, c) &&  ribose_ir_hashtag(grid, d)
    {
        let mut temp = HashSet::new();
        temp.insert(a.clone());
        temp.insert(b.clone());
        temp.insert(c.clone());
        temp.insert(d.clone());

        rez[1] = temp;
    }

    rez
    
}

fn pasukti_kvadrata (grid: &Vec<Vec<char>>) -> usize
{

    let mut all: Vec<Point> = Vec::new();

    for i in 0 .. grid.len()    //susirenkam visas koordinates
    {
        for j in 0 .. grid[i].len()
        {
            if grid[i][j] == '#'
            {
                all.push(Point{i: i as i32, j: j as i32});
            }
        }
    }


    let mut kvadratai: Vec<HashSet<Point>> = Vec::new();

    for i in 0 .. all.len(){
        for j in i+1 .. all.len()
        {
            let temp = gaut_kvadrata(&grid, all[i], all[j]);
            if temp[0].len() == 4 && kvadratai.contains(&temp[0]) == false
            {

                kvadratai.push(temp[0].clone());
            }

            if temp[1].len() == 4 && kvadratai.contains(&temp[1]) == false
            {
                kvadratai.push(temp[1].clone());
            }
            
        }
    }


    kvadratai.len()
    
}


fn read_input (file_name: String) -> Vec<Vec<char>>
{
    let mut rez: Vec<Vec<char>> = Vec::new();

    for line  in read_to_string(file_name).unwrap().lines(){
        rez.push(line.to_string().chars().collect());
    }

    rez
}

fn main() {
    use std::time::Instant;
    let now = Instant::now();

    let mut file_name = String::from("test.in");
    let args: Vec<String> = env::args().collect();

    if args.len() == 2 {
        file_name = args[1].clone();
    }

    let a = read_input(file_name);
    let mut count = 0;

    for eilute in 0 .. a.len()
    {
        let mut turim: Vec<usize> = Vec::new();

        for i in 0 .. a[eilute].len()
        {
            if a[eilute][i] == '#'
            {
                turim.push(i);
            }
        }
        //susirinkom visus eiluteje esancius #

        count += kiek_kvadratu(&a, turim, eilute);

    }

    println!("pirmo atsakymas: {count}");

    println!("antro atsakyams: {}", pasukti_kvadrata(&a));

    let elapsed = now.elapsed();
    println!("Elapsed: {:.2?}", elapsed);

}
