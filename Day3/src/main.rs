use std::{fs};

fn main() {
    let vector:Vec<Vec<char>> = get_input();
    let squares:i32 = squares_in_vector(vector.len() as i32 - 1, vector);

    println!("there are {} squares in this field",squares);
}

fn get_input() -> Vec<Vec<char>>
{
    let mut input_vector:Vec<Vec<char>> = Vec::new();
    let file_path = String::from("input/input.txt");

    for line in fs::read_to_string(file_path).unwrap().lines()
    {
        let vector:Vec<char>= line.chars().collect(); 
        input_vector.push(vector);
    }

    input_vector
}

fn squares_in_vector(size:i32, vector:Vec<Vec<char>>) -> i32
{
    let mut result:i32 = 0;
    let mut x:usize = 0;
    while x < vector.len()
    {
        /*if x + size as usize > vector.len()
        {
            break;
        }*/
        let mut y:usize = 0;
        while y < vector[x].len()
        {
            /*if y + size as usize > vector[x].len()
            {
                break;
            }*/
            if vector[x][y] == '#'
            {
                result += all_squares(size, &vector, [x,y]);
            }
            y += 1;
        }
        x += 1;
    }

    if size - 1 >= 1
    {
        result += squares_in_vector(size - 1, vector);
    }
    result
}

fn is_square(size:i32, vector:&Vec<Vec<char>>, pos:[usize;2], offset:usize) -> bool
{
    let mut result:bool = false;

    if (pos[0]+ size as usize - offset) < vector.len() && (pos[1] + offset) < vector.len() && vector[pos[0]+size as usize - offset][pos[1] + offset] == '#'
    {
        if pos[0] >= offset && (pos[0] - offset) < vector.len() && (pos[1]+size as usize - offset) < vector[pos[0]].len() && vector[pos[0] - offset][pos[1] + size as usize - offset] == '#'
        {            
            if (pos[0]+size as usize >= offset*2) && (pos[0]+ size as usize - offset*2) < vector.len() && (pos[1]+size as usize) < vector[pos[0]].len() && vector[pos[0]+size as usize - offset*2][pos[1]+size as usize] == '#'
            {
                result = true;
            }
        }
    }
    //idea doesnt work because now one tree can be part of multiple squares
    result
}

fn all_squares(size:i32, vector:&Vec<Vec<char>>, pos:[usize;2]) -> i32
{
    let mut result:i32 = 0;
    let mut i:usize = 0;
    
    while i < size as usize
    {
        if is_square(size, vector, pos, i)
        {
            result += 1;
        }
        i += 1;
    }

    result
}