use std::{collections::HashMap, env, fs::read_to_string};


fn i_skaiciu(input: &Vec<char>, i: usize) -> u32
{
    let mut i = i;
    let mut rez = 0;
    while input[i].is_numeric()
    {
        rez = rez*10+input[i].to_digit(10).unwrap();
        i += 1;
    }

    rez
}


fn i128_skaiciu(input: &Vec<i128>) -> i128
{
    let mut rez = 0;
    for i in input
    {
        rez = rez*10+i;
    }

    rez
}
fn i_vector(input: i128) -> Vec<i128>
{
    let mut input = input; 
    let mut v = Vec::new();

    while input != 0
    {
        v.push(input % 10);
        input /= 10;
    }
    v.reverse();

    v
}

fn parse(input: &str) ->  (i128,char,i128)    //-1  .   yra useless
{
    let chars: Vec<char> = input.chars().collect();

    if chars[1].is_numeric()   //tinka tik  [A] ir [A->B]
    {
        if chars.contains(&'>') //[A->B]
        {
            let rod_pos = chars.iter().position(|&p| p == '>').unwrap();
            return (i_skaiciu(&chars, 1) as i128, '>', i_skaiciu(&chars, rod_pos+1) as i128)
        }
        else //[A]
        {
            return (i_skaiciu(&chars, 1) as i128, '.', -1)
        }
    }
    else if chars[1] == 'o'
    {
        return (-1, 'o', -1)
    }
    else if chars[1] == 'b'
    {
        return (-1, 'b', -1)
    }
    else if chars[1] == '*'
    {
        return (i_skaiciu(&chars, 2) as i128, '*', -1)
    }
    else if chars[1] == '/'
    {
       return (i_skaiciu(&chars, 2) as i128, '/', -1)
    }

    (-1, '.', -1)   // if something fails
    
}


fn read_input(file_name: String) -> Vec<(i128,char,i128)>
{
    let input: String = read_to_string(file_name).unwrap();
    let buttons: std::str::SplitWhitespace<'_> = input.split_whitespace();

    let mut rez: Vec<(i128, char, i128)>= Vec::new();

    for button in buttons
    {
        rez.push(parse(&button));
    }

    rez
}

fn replace(curr: i128, a: i128, b: i128) -> i128
{
    if curr == 0 && a == 0 {return b}
    let mut v = i_vector(curr);

    for i in 0 .. v.len()
    {
        if a == v[i]
        {
            v[i] = b;
        }
    }

    i128_skaiciu(&v)
}


fn rek (d: i128, curr: i128, buttons: &Vec<(i128,char,i128)>, buvo: &mut HashMap<(i128, i128), bool>, galim: &mut HashMap<i128, bool>, dalis: i128)
{
    if d > 3 && dalis == 1 {return}
    if curr != 0 && (curr as f64).log10() as i128 +1 > 4 && dalis == 2 {return}
    buvo.insert((curr, d), true);
    galim.insert(curr, true);

    
    println!("suveike   curr: {curr}");
    
    for &(a, o, b) in buttons
    {
        
        let next = 
            match o 
            {
                '.' => curr * 10 + a,
                '*' => curr * a,
                '/' => curr / a,
                '>' => replace(curr, a, b),
                'o' => format!("{:o}", curr).parse::<i128>().unwrap(),
                'b' => curr / 10,
                _ => -1,
            };
        
        

        if !buvo.contains_key(&(next, d+1)) && (dalis == 1 || !galim.contains_key(&next))
        {
            rek(d+1, next, &buttons, buvo, galim, dalis);
        }
        
    }


}
fn main() {
    std::thread::Builder::new()
        .stack_size(512 * 1024 * 1024)
        .spawn(real_main)
        .unwrap()
        .join()
        .unwrap();
}

fn real_main() {

    let args: Vec<String> = env::args().collect();
    let mut file_name = String::from("test.in");
    if args.len() == 2{
        file_name = args[1].clone();
    }

    let btns = read_input(file_name);

    println!("{:?}", btns);
    
    let mut mapas: HashMap<(i128, i128), bool> = HashMap::new();
    let mut galim: HashMap<i128, bool> = HashMap::new();
    rek(0, 0, &btns, &mut mapas, &mut galim, 1);


    let mut sum = 0;
    for (key, _) in &galim
    {
        sum += key;
    }




    let mut mapas: HashMap<(i128, i128), bool> = HashMap::new();
    let mut galim: HashMap<i128, bool> = HashMap::new();
    rek(0, 0, &btns, &mut mapas, &mut galim, 2);
    println!("pirmo ats: {sum}");

    let mut sum = 0;
    for (key, _) in &galim
    {
        sum += key;
    }

    println!("antro ats: {sum}")

}
