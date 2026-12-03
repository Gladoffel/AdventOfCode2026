use std::{fs};
fn main() {
    
    let input = get_input();
    let number_amount: Vec<[i32;2]> = build_number_amount(&input);
    let mut sorted_number_amount:Vec<[i32;2]> = quicksort(&number_amount);

    for i in &sorted_number_amount
    {
        println!("{},{}", i[0], i[1])
    }

    let multiply:i32 = sorted_number_amount.pop().unwrap()[0] * sorted_number_amount.pop().unwrap()[0] * sorted_number_amount.pop().unwrap()[0];
    println!("multiplying the most common numbers results in the number:{}", multiply);
    let multiply_least:i32 = sorted_number_amount[0][0]*sorted_number_amount[1][0]*sorted_number_amount[2][0];
    println!("multiplying the least common numbers results in the number:{}", multiply_least);
}

fn build_number_amount(input: &Vec<i32>) -> Vec<[i32;2]>
{
    let mut number_amount:Vec<[i32;2]> = Vec::new();

    for i in input
    {
        if is_new_mumber(i, &number_amount)
        {
            let number_counter = get_amount(i, &input);
            let number_entry:[i32;2] = [*i, number_counter]; 
            number_amount.push(number_entry);
        }
    }

    number_amount
}

fn get_input() -> Vec<i32>
{
    let file_path = String::from("input/input.txt");
    let mut result = Vec::new();

    for line in fs::read_to_string(file_path).unwrap().lines()
    {
        result.push(line.parse::<i32>().unwrap())
    }

    result
}

fn get_amount(number: &i32 , input: &Vec<i32>) -> i32
{
    let mut amount = 0;
    for i in input
    {
        if i == number
        {
            amount = amount + 1;
        }
    }
    amount
}

fn is_new_mumber(number: &i32 , number_amount: &Vec<[i32;2]>) -> bool
{
    let mut new_number = true;

    for i in number_amount
    {
        if *number == i[0]
        {
            new_number = false;
        }
    }
    
    new_number
}

//sorting
fn quicksort(vector: &Vec<[i32;2]>) -> Vec<[i32;2]>
{
    let mut sorted_vector:Vec<[i32;2]> = Vec::new();

    if vector.len() > 0
    {
        let pivot_position = vector.len()/2;
        let pivot:i32 = vector[pivot_position][1];
        let mut vector_small:Vec<[i32;2]> = Vec::new();
        let mut vector_big:Vec<[i32;2]> = Vec::new();

        //sorting into two arrays
        let mut i = 0;
        while i < vector.len()
        {
            if i != pivot_position
            {
                if vector[i][1] <= pivot
                {
                    vector_small.push(vector[i]);
                }
                else
                {
                    vector_big.push(vector[i]);
                }
            }

            i = i + 1;
        }

        //sort sub arrays
        vector_small = quicksort(&vector_small);
        vector_big = quicksort(&vector_big);

        //build sorted array
        for element in vector_small
        {
            sorted_vector.push(element);
        }
        sorted_vector.push(vector[pivot_position]);
        for element in vector_big
        {
            sorted_vector.push(element);
        }
    }

    sorted_vector
}

/*fn swap(vector: Vec<[i32;2]>, i:i32, j:i32)
{
    let temp = vector[i];
    vector[i] = vector[j];
    vector[j] = temp;
}*/