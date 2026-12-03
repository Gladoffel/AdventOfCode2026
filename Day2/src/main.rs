use std::{fs};


fn main() {

    let input:Vec<char> = get_input();
    let sorted_input:Vec<char> = sort_input(input);
    let mut current_pos = 1;
    let mut distance = 0;

    for e in &sorted_input
    {
        let e_as_number = turns_color_to_number(*e);
        if e_as_number > 0
        {
            distance = distance + calculate_distance(current_pos, e_as_number);
            current_pos = e_as_number
        }
    }

    println!("the travelled dictance ist {}", distance)
}

fn get_input() -> Vec<char>
{
    let file_path = String::from("Input/input.txt");
    let text:String = fs::read_to_string(file_path).expect("Should have been able to read the file");
    let result = text.chars().collect();
    result
}

fn turns_color_to_number(color:char) -> i32
{
    let mut result:i32 = 0;

    match color
    {
        'r' => result = 1,

        'o' => result = 2,

        'y' => result = 3,

        'g' => result = 4,

        'b' => result = 5,

        'v' => result = 6,

        _ => println!("{} is not a color!", color)
    }

    result
}

fn calculate_distance(pos1:i32, pos2:i32) -> i32
{
    let mut result =(pos2-pos1).rem_euclid(6);
    if result == 0
    {
        result = 6;
    }
    result
}

fn sort_input(input:Vec<char>) -> Vec<char>
{
    let mut result:Vec<char> = Vec::new();

    //red
    let mut i = 0;
    while i < input.len()
    {
        if input[i] == 'r'
        {
            result.push('r');
        }
        i += 1;
    }

    //violet
    i = 0;
    while i < input.len()
    {
        if input[i] == 'v'
        {
            result.push('v');
        }
        i += 1;
    }

    //blue
    i = 0;
    while i < input.len()
    {
        if input[i] == 'b'
        {
            result.push('b');
        }
        i += 1;
    }

    //green
    i = 0;
    while i < input.len()
    {
        if input[i] == 'g'
        {
            result.push('g');
        }
        i += 1;
    }

    //yellow
    i = 0;
    while i < input.len()
    {
        if input[i] == 'y'
        {
            result.push('y');
        }
        i += 1;
    }

    //orange
    i = 0;
    while i < input.len()
    {
        if input[i] == 'o'
        {
            result.push('o');
        }
        i += 1;
    }
    
    result
}